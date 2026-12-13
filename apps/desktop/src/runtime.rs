use avc_core::{
    ActionPlan, CancellationToken, CommandEngine, EngineError, ExecutionContext, IntentProvider,
    PolicyDecision, SafetyPolicy,
};
use avc_platform_windows::{WindowsExecutor, foreground_context};

use avc_speech::{PttEvent, WhisperRecognizer, listen};
use crossbeam_channel::{Receiver, Sender, select, unbounded};
use parking_lot::Mutex;
use std::{
    env, fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread,
};

#[derive(Debug)]
pub enum UserCommand {
    Text(String),
    Confirm,
    Dismiss,
    Stop,
}

#[derive(Debug, Clone)]
pub enum UiEvent {
    Grid,
    Cell(u8),
    Status(String),
    Recording(bool),
    Transcript(String),
    Activity(String),
    Response(String),
    ConfirmationRequired(String),
    Question(String),
    ModelReady(bool),
    ClearPending,
    Error(String),
}

#[derive(Clone)]
struct PendingPlan {
    since: std::time::Instant,
    plan: ActionPlan,
    context: ExecutionContext,
}

#[derive(Clone)]
struct WorkerContext {
    events: Sender<UiEvent>,
    engine: Arc<CommandEngine>,
    executor: Arc<WindowsExecutor>,
    provider: Option<Arc<dyn IntentProvider>>,
    speak: bool,
    clarify: bool,
    active: Arc<AtomicBool>,
    pending: Arc<Mutex<Option<PendingPlan>>>,
    pending_question: Arc<Mutex<Option<(String, String)>>>,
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
        .expect("Não foi possível iniciar o motor do AdvancedVoiceControl.");
    RuntimeHandle {
        commands: command_tx,
        events: event_rx,
    }
}

fn app_data_paths() -> anyhow::Result<(PathBuf, PathBuf, PathBuf)> {
    let local = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| {
            anyhow::anyhow!("A variável LOCALAPPDATA não está disponível nesta sessão do Windows.")
        })?;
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
    let (config_path, models_dir, _logs_dir) = match app_data_paths() {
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
            "Não foi possível criar o ficheiro de definições: {error}"
        )));
        return;
    }

    let raw_config = match fs::read_to_string(&config_path) {
        Ok(raw) => raw,
        Err(error) => {
            let _ = events.send(UiEvent::Error(format!(
                "Não foi possível ler as definições: {error}"
            )));
            return;
        }
    };
    let config: toml::Value = match toml::from_str(&raw_config) {
        Ok(value) => value,
        Err(error) => {
            let _ = events.send(UiEvent::Error(format!(
                "O ficheiro settings.toml é inválido: {error}"
            )));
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
            let _ = events.send(UiEvent::Activity("Modelo Whisper local carregado.".into()));
            Some(Arc::new(model))
        }
        Err(error) => {
            let _ = events.send(UiEvent::ModelReady(false));
            let _ = events.send(UiEvent::Activity(format!(
                "Modelo Whisper não instalado: {error}"
            )));
            None
        }
    };

    let ai_settings = config.get("ai");
    let ai_enabled = ai_settings
        .and_then(|value| value.get("enabled"))
        .and_then(toml::Value::as_bool)
        .unwrap_or(false);
    let ai_base_url = ai_settings
        .and_then(|value| value.get("base_url"))
        .and_then(toml::Value::as_str)
        .unwrap_or("https://api.deepseek.com");
    let ai_model = ai_settings
        .and_then(|value| value.get("model"))
        .and_then(toml::Value::as_str)
        .unwrap_or("deepseek-chat");
    let ai_max_tokens = ai_settings
        .and_then(|value| value.get("max_tokens"))
        .and_then(toml::Value::as_integer)
        .unwrap_or(220)
        .clamp(1, 512) as u32;
    let cancel = CancellationToken::new();
    let provider: Option<Arc<dyn IntentProvider>> = if ai_enabled {
        match crate::vault::client(ai_base_url, ai_model, ai_max_tokens).ok() {
            Some(mut client) => {
                client.cancel = cancel.clone();
                let _ = events.send(UiEvent::Activity(
                    "Fornecedor de IA opcional ativado.".into(),
                ));
                Some(Arc::new(client))
            }
            None => {
                let _ = events.send(UiEvent::Activity(
                    "A IA está ativa nas definições, mas falta a chave ou a configuração do fornecedor é inválida."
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
        cancel,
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
        speak: ai_settings
            .and_then(|v| v.get("speak"))
            .and_then(toml::Value::as_bool)
            .unwrap_or(false),
        clarify: ai_settings
            .and_then(|v| v.get("clarify"))
            .and_then(toml::Value::as_bool)
            .unwrap_or(true),
        active: Arc::new(AtomicBool::new(false)),
        pending: Arc::new(Mutex::new(None)),
        pending_question: Arc::new(Mutex::new(None)),
    };

    let input_device = config
        .get("audio")
        .and_then(|value| value.get("input_device"))
        .and_then(toml::Value::as_str)
        .unwrap_or("")
        .to_owned();
    let settings = crate::settings::AppSettings::load(&config_path);
    let epoch = Arc::new(AtomicU64::new(0));
    let (ptt_tx, ptt_rx) = unbounded();
    let enabled = settings.ptt_enabled && recognizer.is_some();
    listen(
        input_device,
        enabled.then_some(settings.ptt.clone()),
        settings.emergency.clone(),
        epoch.clone(),
        ptt_tx,
    );
    let (tx, rx) = crossbeam_channel::bounded::<(Vec<f32>, u64)>(1);
    let (result_tx, result_rx) = unbounded();
    let counter = epoch.clone();
    thread::spawn(move || {
        while let Ok((samples, id)) = rx.recv() {
            let stale = || counter.load(Ordering::Acquire) != id;
            if !stale()
                && let Some(model) = &recognizer
            {
                let result = model.interruptible(&samples, &stale);
                let _ = result_tx.send((result, id));
            }
        }
    });
    let _ = events.send(UiEvent::Status(if enabled {
        format!("Paragem de emergência · {}", settings.emergency)
    } else {
        "Comandos por texto disponíveis".into()
    }));
    let stop = || {
        epoch.fetch_add(1, Ordering::AcqRel);
        context.engine.cancel.cancel();
        context.pending.lock().take();
        context.pending_question.lock().take();
        let _ = events.send(UiEvent::Recording(false));
        let _ = events.send(UiEvent::ClearPending);
        let _ = events.send(UiEvent::Status("Cancelado".into()));
    };
    loop {
        select! {
            recv(command_rx) -> message => match message {
                Ok(UserCommand::Text(text)) => if is_stop(&text){stop()}else{process_text(text, &context)},
                Ok(UserCommand::Confirm) => {
                    let stored = context.pending.lock().take();
                    if let Some(stored) = stored
                        && !context.active.swap(true, Ordering::SeqCst)
                    {
                        let _ = events.send(UiEvent::Status("A executar a ação confirmada…".into()));
                        execute_plan(stored, true, context.clone());
                    }
                }
                Ok(UserCommand::Dismiss) => {
                    context.pending.lock().take();
                    context.pending_question.lock().take();
                    let _ = events.send(UiEvent::ClearPending);
                    let _ = events.send(UiEvent::Status("Pronto".into()));
                    let _ = events.send(UiEvent::Activity("Pedido pendente descartado.".into()));
                }
                Ok(UserCommand::Stop) => stop(),
                Err(_) => break,
            },
            recv(result_rx)->message=>if let Ok((result,id))=message&&epoch.load(Ordering::Acquire)==id{
                match result{
                    Ok(text) if is_stop(&text)=>stop(),
                    Ok(text)=>process_text(text,&context),
                    Err(e)=>{let _=events.send(UiEvent::Error(e.to_string()));}
                }
            },
            recv(ptt_rx) -> message => match message {
                Ok(PttEvent::RecordingStarted) => {
                    let _ = events.send(UiEvent::Recording(true));
                    let _ = events.send(UiEvent::Status("A ouvir… larga o atalho para enviar".into()));
                }
                Ok(PttEvent::Emergency)=>stop(),
                Ok(PttEvent::RecordingStopped(samples,id))=>{
                    let _=events.send(UiEvent::Status("A transcrever…".into()));
                    let _=events.send(UiEvent::Recording(false));
                    if tx.try_send((samples,id)).is_err(){let _=events.send(UiEvent::Error("Transcrição ocupada. Usa a tecla de emergência para interromper.".into()));}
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

fn is_stop(text: &str) -> bool {
    avc_core::parse_local(text).is_some_and(|p| p.actions == [avc_core::Action::Stop])
}
fn answer(text: &str) -> Option<bool> {
    match avc_core::normalize_command(text).trim_end_matches('.') {
        "sim" | "confirmo" | "yes" | "si" => Some(true),
        "nao" | "no" => Some(false),
        _ => None,
    }
}
#[test]
fn exact_answers() {
    assert_eq!(answer("Sim."), Some(true));
    assert_eq!(answer("Não!"), Some(false));
    assert_eq!(answer("sim mas espera"), None);
    assert!(is_stop("Pára!"));
}
fn process_text(text: String, worker: &WorkerContext) {
    let transcript = text.trim().to_owned();
    if transcript.is_empty() {
        return;
    }
    let _ = worker.events.send(UiEvent::Transcript(transcript.clone()));
    let _ = worker
        .events
        .send(UiEvent::Activity(format!("Comando: {transcript}")));

    let normalized = avc_core::normalize_command(&transcript);
    let command = normalized.trim_end_matches('.');
    if let Some(event) = match command {
        "mostra a grelha" | "mostrar grelha" | "show grid" | "mostrar cuadricula" => {
            Some(UiEvent::Grid)
        }
        _ => [
            "clica no numero ",
            "click number ",
            "haz clic en el numero ",
        ]
        .iter()
        .find_map(|prefix| command.strip_prefix(prefix))
        .map(|n| {
            UiEvent::Cell(match n {
                "um" => 1,
                "dois" => 2,
                "tres" => 3,
                "quatro" => 4,
                "cinco" => 5,
                "seis" => 6,
                "sete" => 7,
                "oito" => 8,
                "nove" => 9,
                _ => n.parse().unwrap_or(0),
            })
        }),
    } {
        if !worker.active.load(Ordering::SeqCst) {
            worker.pending.lock().take();
            worker.pending_question.lock().take();
            let _ = worker.events.send(event);
        }
        return;
    }
    if worker.active.swap(true, Ordering::SeqCst) {
        let _ = worker.events.send(UiEvent::Activity(
            "Já existe uma tarefa em execução. Diz «para» ou usa o botão Parar.".into(),
        ));
        return;
    }

    if let Some(stored) = worker.pending.lock().take() {
        if let Some(yes) = answer(&transcript) {
            let _ = worker.events.send(UiEvent::ClearPending);
            if yes {
                execute_plan(stored, true, worker.clone())
            } else {
                worker.active.store(false, Ordering::SeqCst);
                let _ = worker.events.send(UiEvent::Status("Cancelado".into()));
            }
            return;
        }
        let _ = worker.events.send(UiEvent::ClearPending);
        let _ = worker.events.send(UiEvent::Activity(
            "Um novo pedido descartou a ação anterior ainda não confirmada.".into(),
        ));
    }
    worker.engine.cancel.reset();
    let worker = worker.clone();
    let follow_up = worker
        .pending_question
        .lock()
        .take()
        .filter(|_| avc_core::parse_local(&transcript).is_none());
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
                    None => Err("Uma resposta de seguimento requer um fornecedor de IA ativo.".into()),
                }
            } else {
                worker
                    .engine
                    .plan(&transcript, &execution_context, provider_ref)
                    .map_err(|error| error.to_string())
            };

            if worker.engine.cancel.is_cancelled(){worker.active.store(false,Ordering::SeqCst);return}
            let plan = match plan_result {
                Ok(plan) => plan,
                Err(error) => {
                    let _ = worker.events.send(UiEvent::Error(error));
                    worker.active.store(false, Ordering::SeqCst);
                    let _ = worker.events.send(UiEvent::Status("Pronto".into()));
                    return;
                }
            };
            if let Err(reason) = plan.validate_shape(worker.engine.policy.max_actions) {
                let _ = worker.events.send(UiEvent::Error(reason.into()));
                worker.active.store(false, Ordering::SeqCst);
                let _ = worker.events.send(UiEvent::Status("Pronto".into()));
                return;
            }

            if let Some(action) = plan.actions.iter().find(|action| !WindowsExecutor::supports(action)) {
                let _ = worker.events.send(UiEvent::Error(format!(
                    "Esta ação ainda não está disponível nesta versão: {action:?}"
                )));
                worker.active.store(false, Ordering::SeqCst);
                let _ = worker.events.send(UiEvent::Status("Pronto".into()));
                return;
            }

            if let Some(question) = plan.question.as_ref()
                && plan.actions.is_empty()
            {
                if !worker.clarify{
                    let _=worker.events.send(UiEvent::Error("Pedido ambíguo. Reformula o comando.".into()));
                    worker.active.store(false,Ordering::SeqCst);
                    return;
                }
                let mut pending=worker.pending_question.lock();
                if worker.engine.cancel.is_cancelled(){worker.active.store(false,Ordering::SeqCst);return}
                *pending =
                    Some((original_request, question.clone()));
                let _ = worker.events.send(UiEvent::Question(question.clone()));
                let _ = worker
                    .events
                    .send(UiEvent::Status("À espera da tua resposta".into()));
                worker.active.store(false, Ordering::SeqCst);
                return;
            }

            if let PolicyDecision::NeedsConfirmation { actions } =
                worker.engine.policy.evaluate(&plan, false)
            {
                let preview = actions.iter()
                    .filter_map(|index| plan.actions.get(*index))
                    .map(|action| match action{
                        avc_core::Action::NamedTab{site,..}=>format!("Fechar o separador de {} na janela ativa?",site.to_uppercase()),
                        avc_core::Action::BrowserCloseTab=>"Fechar o separador selecionado na janela ativa?".into(),
                        avc_core::Action::CloseApp{app}=>format!("Fechar a janela de {app}?"),
                        _=>"Ação não reconhecida".into()
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                let mut pending=worker.pending.lock();
                if worker.engine.cancel.is_cancelled(){worker.active.store(false,Ordering::SeqCst);return}
                *pending = Some(PendingPlan {
                    since:std::time::Instant::now(),plan,
                    context: execution_context,
                });
                let _ = worker.events.send(UiEvent::ConfirmationRequired(format!(
                    "{preview}\nResponde «sim» ou «não» sem mudar de janela."
                )));
                let _ = worker
                    .events
                    .send(UiEvent::Status("À espera de confirmação".into()));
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
                    if let Some(last)=report.summaries.last(){let _=worker.events.send(UiEvent::Response(last.clone()));}
                    for summary in &report.summaries {
                        let _ = worker.events.send(UiEvent::Activity(summary.clone()));
                    }
                    if let Some(response) = report.response && report.summaries.is_empty() {
                        let _ = worker.events.send(UiEvent::Response(response.clone()));
                        if worker.speak && avc_platform_windows::speak(&response,&worker.engine.cancel).is_err()&&!worker.engine.cancel.is_cancelled(){
                            let _=worker.events.send(UiEvent::Activity("Voz do Windows indisponível.".into()));
                        }
                    }
                    let status = if report.cancelled { "Cancelado" } else { "Pronto" };
                    let _ = worker.events.send(UiEvent::Status(status.into()));
                }
                Err(EngineError::Cancelled) => {
                    let _ = worker.events.send(UiEvent::Status("Cancelado".into()));
                }
                Err(error) => {
                    let _ = worker.events.send(UiEvent::Error(error.to_string()));
                    let _ = worker
                        .events
                        .send(UiEvent::Status("Ação não concluída".into()));
                }
            }
            worker.active.store(false, Ordering::SeqCst);
        });
}

fn execute_plan(stored: PendingPlan, confirmed: bool, worker: WorkerContext) {
    let _worker = thread::Builder::new()
        .name("avc-confirmed-action".into())
        .spawn(move || {
            if stored.since.elapsed() > std::time::Duration::from_secs(60) {
                let _ = worker.events.send(UiEvent::Error(
                    "A confirmação expirou. Repete o pedido.".into(),
                ));
                worker.active.store(false, Ordering::SeqCst);
                return;
            }
            match worker.engine.execute(
                &stored.plan,
                &stored.context,
                worker.executor.as_ref(),
                confirmed,
            ) {
                Ok(report) => {
                    if let Some(last) = report.summaries.last() {
                        let _ = worker.events.send(UiEvent::Response(last.clone()));
                    }
                    for summary in &report.summaries {
                        let _ = worker.events.send(UiEvent::Activity(summary.clone()));
                    }

                    let _ = worker.events.send(UiEvent::Status("Pronto".into()));
                }
                Err(EngineError::Cancelled) => {
                    let _ = worker.events.send(UiEvent::Status("Cancelado".into()));
                }
                Err(error) => {
                    let _ = worker.events.send(UiEvent::Error(error.to_string()));
                    let _ = worker
                        .events
                        .send(UiEvent::Status("Ação não concluída".into()));
                }
            }
            worker.active.store(false, Ordering::SeqCst);
        });
}
