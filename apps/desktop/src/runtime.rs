use avc_core::{
    ActionPlan, CancellationToken, CommandEngine, EngineError, ExecutionContext, IntentProvider,
    PolicyDecision, SafetyPolicy,
};
use avc_platform_windows::{WindowsExecutor, foreground_context};
use avc_provider::{OpenAiCompatibleProvider, ProviderConfig};
use avc_speech::{
    ModelDownloadError, ModelSpec, PttEvent, WhisperRecognizer, download_model,
    model_download::{DownloadProgress, MODEL_SOURCE_ATTRIBUTION},
    spawn_right_control_listener,
};
use crossbeam_channel::{Receiver, Sender, never, select, unbounded};
use parking_lot::Mutex;
use std::{
    env, fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

#[derive(Debug)]
pub enum UserCommand {
    Text(String),
    Confirm,
    Dismiss,
    Stop,
    DownloadModel,
    CancelDownload,
}

#[derive(Debug, Clone)]
pub enum UiEvent {
    Status(String),
    Recording(bool),
    Transcript(String),
    Activity(String),
    Response(String),
    ConfirmationRequired(String),
    Question(String),
    ModelReady(bool),
    ModelDownloadProgress {
        downloaded_bytes: u64,
        total_bytes: Option<u64>,
    },
    ModelDownloadFinished,
    ClearPending,
    Error(String),
}

#[derive(Clone)]
struct PendingPlan {
    plan: ActionPlan,
    context: ExecutionContext,
}

#[derive(Clone)]
struct WorkerContext {
    events: Sender<UiEvent>,
    engine: Arc<CommandEngine>,
    executor: Arc<WindowsExecutor>,
    provider: Option<Arc<dyn IntentProvider>>,
    active: Arc<AtomicBool>,
    pending: Arc<Mutex<Option<PendingPlan>>>,
    pending_question: Arc<Mutex<Option<(String, String)>>>,
    download_token: CancellationToken,
    downloading: Arc<AtomicBool>,
    model_path: PathBuf,
}

pub struct RuntimeHandle {
    pub commands: Sender<UserCommand>,
    pub events: Receiver<UiEvent>,
}

pub fn start() -> RuntimeHandle {
    let (command_tx, command_rx) = unbounded();
    let (event_tx, event_rx) = unbounded();
    thread::Builder::new()
        .name("avc-runtime".into())
        .spawn(move || run_worker(command_rx, event_tx))
        .expect("Could not start AVC runtime thread");
    RuntimeHandle {
        commands: command_tx,
        events: event_rx,
    }
}

fn app_data_paths() -> anyhow::Result<(PathBuf, PathBuf, PathBuf)> {
    let local = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("LOCALAPPDATA is not available"))?;
    let root = local.join("AdvancedVoiceControl");
    let config_dir = root.join("config");
    let models_dir = root.join("models");
    let logs_dir = root.join("logs");
    for path in [&config_dir, &models_dir, &logs_dir] {
        fs::create_dir_all(path)?;
    }
    Ok((config_dir.join("settings.toml"), models_dir, logs_dir))
}

fn run_worker(command_rx: Receiver<UserCommand>, events: Sender<UiEvent>) {
    let (config_path, models_dir, logs_dir) = match app_data_paths() {
        Ok(paths) => paths,
        Err(error) => {
            let _ = events.send(UiEvent::Error(error.to_string()));
            return;
        }
    };

    let default_config = include_str!("../../../config/default.toml");
    if !config_path.exists()
        && let Err(error) = fs::write(&config_path, default_config)
    {
        let _ = events.send(UiEvent::Error(format!(
            "Could not create settings file: {error}"
        )));
        return;
    }

    let raw_config = match fs::read_to_string(&config_path) {
        Ok(raw) => raw,
        Err(error) => {
            let _ = events.send(UiEvent::Error(format!("Could not read settings: {error}")));
            return;
        }
    };
    let config: toml::Value = match toml::from_str(&raw_config) {
        Ok(value) => value,
        Err(error) => {
            let _ = events.send(UiEvent::Error(format!("Invalid settings.toml: {error}")));
            return;
        }
    };

    let model_name = config
        .get("speech")
        .and_then(|value| value.get("model"))
        .and_then(toml::Value::as_str)
        .unwrap_or("ggml-small.bin");
    let model_path = env::var_os("AVC_WHISPER_MODEL")
        .map(PathBuf::from)
        .unwrap_or_else(|| models_dir.join(model_name));
    let language = config
        .get("speech")
        .and_then(|value| value.get("language"))
        .and_then(toml::Value::as_str)
        .unwrap_or("auto");
    let threads = config
        .get("speech")
        .and_then(|value| value.get("threads"))
        .and_then(toml::Value::as_integer)
        .unwrap_or(6) as i32;

    let recognizer = match WhisperRecognizer::load(&model_path, language, threads) {
        Ok(model) => {
            let _ = events.send(UiEvent::ModelReady(true));
            let _ = events.send(UiEvent::Activity("Local Whisper model loaded.".into()));
            Some(model)
        }
        Err(error) => {
            let _ = events.send(UiEvent::ModelReady(false));
            let _ = events.send(UiEvent::Activity(format!(
                "Whisper model not installed: {error}"
            )));
            None
        }
    };

    let ai_enabled = config
        .get("ai")
        .and_then(|value| value.get("enabled"))
        .and_then(toml::Value::as_bool)
        .unwrap_or(false);
    let provider: Option<Arc<dyn IntentProvider>> = if ai_enabled {
        match ProviderConfig::from_environment()
            .and_then(|settings| OpenAiCompatibleProvider::new(settings).ok())
        {
            Some(client) => {
                let _ = events.send(UiEvent::Activity("Optional AI provider enabled.".into()));
                Some(Arc::new(client))
            }
            None => {
                let _ = events.send(UiEvent::Activity(
                    "AI is enabled in settings, but AVC_API_KEY is missing or the provider configuration is invalid."
                        .into(),
                ));
                None
            }
        }
    } else {
        None
    };

    let max_actions = config
        .get("agent")
        .and_then(|value| value.get("max_actions"))
        .and_then(toml::Value::as_integer)
        .unwrap_or(12) as usize;
    let engine = Arc::new(CommandEngine {
        policy: SafetyPolicy {
            max_actions: max_actions.clamp(1, 24),
            confirm_high_risk: true,
        },
        cancel: CancellationToken::new(),
    });
    let default_browser = config
        .get("browser")
        .and_then(|value| value.get("default"))
        .and_then(toml::Value::as_str)
        .unwrap_or("brave")
        .to_owned();
    let executor = Arc::new(WindowsExecutor { default_browser });
    let context = WorkerContext {
        events: events.clone(),
        engine,
        executor,
        provider,
        active: Arc::new(AtomicBool::new(false)),
        pending: Arc::new(Mutex::new(None)),
        pending_question: Arc::new(Mutex::new(None)),
        download_token: CancellationToken::new(),
        downloading: Arc::new(AtomicBool::new(false)),
        model_path: model_path.clone(),
    };

    let input_device = config
        .get("audio")
        .and_then(|value| value.get("input_device"))
        .and_then(toml::Value::as_str)
        .unwrap_or("")
        .to_owned();
    let ptt_rx = if recognizer.is_some() {
        let (ptt_tx, ptt_rx) = unbounded();
        spawn_right_control_listener(input_device, ptt_tx);
        ptt_rx
    } else {
        let _ = events.send(UiEvent::Activity(
            "Push-to-talk is disabled until a local Whisper model is installed. Restart AVC after downloading the model.".into(),
        ));
        never()
    };

    let _ = events.send(UiEvent::Status("Ready · hold Right Ctrl to speak".into()));
    let _ = events.send(UiEvent::Activity(format!(
        "Logs directory: {}",
        logs_dir.display()
    )));

    loop {
        select! {
            recv(command_rx) -> message => match message {
                Ok(UserCommand::Text(text)) => process_text(text, &context),
                Ok(UserCommand::Confirm) => {
                    let stored = context.pending.lock().take();
                    if let Some(stored) = stored
                        && !context.active.swap(true, Ordering::SeqCst)
                    {
                        let _ = events.send(UiEvent::Status("Executing confirmed action…".into()));
                        execute_plan(stored, true, context.clone());
                    }
                }
                Ok(UserCommand::Dismiss) => {
                    context.pending.lock().take();
                    context.pending_question.lock().take();
                    let _ = events.send(UiEvent::ClearPending);
                    let _ = events.send(UiEvent::Status("Ready".into()));
                    let _ = events.send(UiEvent::Activity("Pending request dismissed.".into()));
                }
                Ok(UserCommand::Stop) => {
                    context.engine.cancel.cancel();
                    context.download_token.cancel();
                    context.pending.lock().take();
                    context.pending_question.lock().take();
                    let _ = events.send(UiEvent::ClearPending);
                    let _ = events.send(UiEvent::Status("Cancellation requested".into()));
                    let _ = events.send(UiEvent::Activity("User requested cancellation.".into()));
                }
                Ok(UserCommand::DownloadModel) => start_model_download(&context),
                Ok(UserCommand::CancelDownload) => {
                    context.download_token.cancel();
                    let _ = events.send(UiEvent::Status(
                        "Cancelling model download…".into(),
                    ));
                    let _ = events.send(UiEvent::Activity(
                        "Model download cancellation requested. Any existing model will be kept."
                            .into(),
                    ));
                }
                Err(_) => break,
            },
            recv(ptt_rx) -> message => match message {
                Ok(PttEvent::RecordingStarted) => {
                    let _ = events.send(UiEvent::Recording(true));
                    let _ = events.send(UiEvent::Status("Listening… release Right Ctrl to send".into()));
                }
                Ok(PttEvent::RecordingStopped(samples)) => {
                    let _ = events.send(UiEvent::Recording(false));
                    if let Some(model) = recognizer.as_ref() {
                        match model.transcribe(&samples) {
                            Ok(transcript) => process_text(transcript, &context),
                            Err(error) => {
                                let _ = events.send(UiEvent::Error(error.to_string()));
                                let _ = events.send(UiEvent::Status("Ready".into()));
                            }
                        }
                    } else {
                        let _ = events.send(UiEvent::Error(format!(
                            "Whisper model is missing. Download ggml-small.bin into {} to enable voice input.",
                            models_dir.display()
                        )));
                    }
                }
                Ok(PttEvent::Error(error)) => {
                    let _ = events.send(UiEvent::Recording(false));
                    let _ = events.send(UiEvent::Error(error));
                }
                Err(_) => break,
            }
        }
    }
}

fn start_model_download(worker: &WorkerContext) {
    if worker.downloading.swap(true, Ordering::SeqCst) {
        let _ = worker.events.send(UiEvent::Activity(
            "A model download is already in progress.".into(),
        ));
        return;
    }
    worker.download_token.reset();
    let downloading = worker.downloading.clone();
    let events = worker.events.clone();
    let worker = worker.clone();
    let spawned = thread::Builder::new()
        .name("avc-model-download".into())
        .spawn(move || {
            let spec = ModelSpec::whisper_small();
            let token = worker.download_token.clone();
            let events = worker.events.clone();
            // The downloader reports every chunk; forward at most roughly
            // one update per MiB so the UI channel stays small.
            let mut last_sent: u64 = 0;
            let mut on_progress = move |update: DownloadProgress| {
                let complete = update.total_bytes == Some(update.downloaded_bytes);
                if complete || update.downloaded_bytes >= last_sent.saturating_add(1024 * 1024) {
                    last_sent = update.downloaded_bytes;
                    let _ = events.send(UiEvent::ModelDownloadProgress {
                        downloaded_bytes: update.downloaded_bytes,
                        total_bytes: update.total_bytes,
                    });
                }
            };
            let result = download_model(
                &spec,
                &worker.model_path,
                &move || token.is_cancelled(),
                &mut on_progress,
            );
            worker.downloading.store(false, Ordering::SeqCst);
            match result {
                Ok(path) => {
                    let _ = worker.events.send(UiEvent::Activity(format!(
                        "Model downloaded and verified ({MODEL_SOURCE_ATTRIBUTION}): {}. Restart AVC to enable voice input.",
                        path.display()
                    )));
                    let _ = worker.events.send(UiEvent::Status(
                        "Model downloaded and verified · restart AVC".into(),
                    ));
                }
                Err(ModelDownloadError::Cancelled) => {
                    let _ = worker.events.send(UiEvent::Activity(
                        "Model download cancelled. Any existing model was kept unchanged."
                            .into(),
                    ));
                    let _ = worker.events.send(UiEvent::Status("Ready".into()));
                }
                Err(error) => {
                    let _ = worker.events.send(UiEvent::Error(format!(
                        "Model download failed: {error} Any existing model was kept unchanged."
                    )));
                    let _ = worker.events.send(UiEvent::Status("Ready".into()));
                }
            }
            let _ = worker.events.send(UiEvent::ModelDownloadFinished);
        });
    if let Err(error) = spawned {
        downloading.store(false, Ordering::SeqCst);
        let _ = events.send(UiEvent::Error(format!(
            "Could not start the model download: {error}"
        )));
        let _ = events.send(UiEvent::ModelDownloadFinished);
    }
}

fn process_text(text: String, worker: &WorkerContext) {
    let transcript = text.trim().to_owned();
    if transcript.is_empty() {
        return;
    }
    let _ = worker.events.send(UiEvent::Transcript(transcript.clone()));
    let _ = worker
        .events
        .send(UiEvent::Activity(format!("Command: {transcript}")));

    if let Some(local_plan) = avc_core::parse_local(&transcript)
        && local_plan
            .actions
            .iter()
            .any(|action| matches!(action, avc_core::Action::Stop))
    {
        worker.engine.cancel.cancel();
        worker.pending.lock().take();
        worker.pending_question.lock().take();
        let _ = worker.events.send(UiEvent::ClearPending);
        let _ = worker
            .events
            .send(UiEvent::Status("Cancellation requested by voice".into()));
        let _ = worker
            .events
            .send(UiEvent::Activity("Voice stop command received.".into()));
        return;
    }

    if worker.active.swap(true, Ordering::SeqCst) {
        let _ = worker.events.send(UiEvent::Activity(
            "A task is already running. Say 'para' or use Stop.".into(),
        ));
        return;
    }

    if worker.pending.lock().take().is_some() {
        let _ = worker.events.send(UiEvent::ClearPending);
        let _ = worker.events.send(UiEvent::Activity(
            "A new request discarded the previous unconfirmed action.".into(),
        ));
    }
    worker.engine.cancel.reset();
    let worker = worker.clone();
    let follow_up = worker.pending_question.lock().take();
    let original_request = follow_up
        .as_ref()
        .map(|(request, _)| request.clone())
        .unwrap_or_else(|| transcript.clone());

    let _worker = thread::Builder::new()
        .name("avc-command-plan".into())
        .spawn(move || {
            let (app, title) = foreground_context();
            let execution_context = ExecutionContext {
                locale: "pt-PT".into(),
                foreground_application: app,
                foreground_title: title,
            };
            let provider_ref = worker
                .provider
                .as_deref()
                .map(|value| value as &dyn IntentProvider);

            let plan_result = if let Some((previous_request, previous_question)) = follow_up {
                match provider_ref {
                    Some(client) => client.interpret(
                        &format!(
                            "Original request: {previous_request}\nYour clarification question: {previous_question}\nUser answer: {transcript}\nContinue the original request using this answer. Return the next safe action plan."
                        ),
                        &execution_context,
                    ),
                    None => Err("A follow-up answer requires an enabled AI provider.".into()),
                }
            } else {
                worker
                    .engine
                    .plan(&transcript, &execution_context, provider_ref)
                    .map_err(|error| error.to_string())
            };

            let plan = match plan_result {
                Ok(plan) => plan,
                Err(error) => {
                    let _ = worker.events.send(UiEvent::Error(error));
                    worker.active.store(false, Ordering::SeqCst);
                    let _ = worker.events.send(UiEvent::Status("Ready".into()));
                    return;
                }
            };
            if let Err(reason) = plan.validate_shape(worker.engine.policy.max_actions) {
                let _ = worker.events.send(UiEvent::Error(reason.into()));
                worker.active.store(false, Ordering::SeqCst);
                let _ = worker.events.send(UiEvent::Status("Ready".into()));
                return;
            }

            if let Some(action) = plan.actions.iter().find(|action| !WindowsExecutor::supports(action)) {
                let _ = worker.events.send(UiEvent::Error(format!(
                    "This action is not available in the current release: {action:?}"
                )));
                worker.active.store(false, Ordering::SeqCst);
                let _ = worker.events.send(UiEvent::Status("Ready".into()));
                return;
            }

            if let Some(question) = plan.question.as_ref()
                && plan.actions.is_empty()
            {
                *worker.pending_question.lock() =
                    Some((original_request, question.clone()));
                let _ = worker.events.send(UiEvent::Question(question.clone()));
                let _ = worker
                    .events
                    .send(UiEvent::Status("Waiting for your reply".into()));
                worker.active.store(false, Ordering::SeqCst);
                return;
            }

            if let PolicyDecision::NeedsConfirmation { actions } =
                worker.engine.policy.evaluate(&plan, false)
            {
                let preview = actions.iter()
                    .filter_map(|index| plan.actions.get(*index))
                    .map(|action| format!("{action:?}"))
                    .collect::<Vec<_>>()
                    .join("\n");
                *worker.pending.lock() = Some(PendingPlan {
                    plan,
                    context: execution_context,
                });
                let _ = worker.events.send(UiEvent::ConfirmationRequired(format!(
                    "Review the exact action below. It will not run until you confirm:\n{preview}"
                )));
                let _ = worker
                    .events
                    .send(UiEvent::Status("Waiting for confirmation".into()));
                worker.active.store(false, Ordering::SeqCst);
                return;
            }

            match worker.engine.execute(
                &plan,
                &execution_context,
                worker.executor.as_ref(),
                false,
            ) {
                Ok(report) => {
                    for summary in report.summaries {
                        let _ = worker.events.send(UiEvent::Activity(summary));
                    }
                    if let Some(response) = report.response {
                        let _ = worker.events.send(UiEvent::Response(response));
                    }
                    let status = if report.cancelled { "Cancelled" } else { "Ready" };
                    let _ = worker.events.send(UiEvent::Status(status.into()));
                }
                Err(EngineError::Cancelled) => {
                    let _ = worker.events.send(UiEvent::Status("Cancelled".into()));
                }
                Err(error) => {
                    let _ = worker.events.send(UiEvent::Error(error.to_string()));
                    let _ = worker
                        .events
                        .send(UiEvent::Status("Action not completed".into()));
                }
            }
            worker.active.store(false, Ordering::SeqCst);
        });
}

fn execute_plan(stored: PendingPlan, confirmed: bool, worker: WorkerContext) {
    let _worker = thread::Builder::new()
        .name("avc-confirmed-action".into())
        .spawn(move || {
            match worker.engine.execute(
                &stored.plan,
                &stored.context,
                worker.executor.as_ref(),
                confirmed,
            ) {
                Ok(report) => {
                    for summary in report.summaries {
                        let _ = worker.events.send(UiEvent::Activity(summary));
                    }
                    let _ = worker
                        .events
                        .send(UiEvent::Response("Confirmed action finished.".into()));
                    let _ = worker.events.send(UiEvent::Status("Ready".into()));
                }
                Err(EngineError::Cancelled) => {
                    let _ = worker.events.send(UiEvent::Status("Cancelled".into()));
                }
                Err(error) => {
                    let _ = worker.events.send(UiEvent::Error(error.to_string()));
                    let _ = worker
                        .events
                        .send(UiEvent::Status("Action not completed".into()));
                }
            }
            worker.active.store(false, Ordering::SeqCst);
        });
}
