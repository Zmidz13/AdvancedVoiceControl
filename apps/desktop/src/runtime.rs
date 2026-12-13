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
    HandsFree(bool),
    ReloadKey,
    VoicePreferences(Box<crate::settings::AppSettings>),
    ChooseButton(usize, String),
    Confirm,
    Dismiss,
    Stop,
}

#[derive(Debug, Clone)]
pub enum UiEvent {
    Preview(crate::vision::Request),
    Grid,
    Numbers(usize, Vec<avc_platform_windows::Button>),
    Cell(u8),
    Refine(u8),
    Status(String),
    Recording(bool),
    Level(f32),
    Completed(bool),
    Listening(bool),
    Transcript(String),
    Activity(String),
    Response(String),
    ConfirmationRequired(String),
    Question(String),
    ModelReady(bool),
    ProviderReady(bool),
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
    ai_first: bool,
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

    let mut inesc = None;
    let recognizer = if model_name == avc_speech::inesc::MODEL {
        match avc_speech::inesc::Portuguese::new(threads) {
            Ok(model) => {
                inesc = Some(model);
                let _ = events.send(UiEvent::ModelReady(true));
                let _ = events.send(UiEvent::Activity("INESC-ID · Português (Portugal)".into()));
            }
            Err(error) => {
                let _ = events.send(UiEvent::Error(error.to_string()));
            }
        }
        None
    } else {
        match WhisperRecognizer::load(&model_path, language, threads) {
            Ok(model) => {
                let _ = events.send(UiEvent::ModelReady(true));
                let _ = events.send(UiEvent::Activity("Modelo Whisper local carregado.".into()));
                Some(Arc::new(model))
            }
            Err(error) => {
                let _ = events.send(UiEvent::ModelReady(false));
                let _ = events.send(UiEvent::Activity("Sem modelo de voz".into()));
                tracing::warn!("Whisper: {error}");
                None
            }
        }
    };

    let ai_settings = config.get("ai");
    let mut settings = crate::settings::AppSettings::load(&config_path);
    let ai_max_tokens = ai_settings
        .and_then(|value| value.get("max_tokens"))
        .and_then(toml::Value::as_integer)
        .unwrap_or(220)
        .clamp(1, 512) as u32;
    let cancel = CancellationToken::new();
    let provider = load_provider(&settings, ai_max_tokens, &cancel, &events);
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
    let mut context = WorkerContext {
        events: events.clone(),
        engine,
        executor,
        provider,
        ai_first: settings.ai_first,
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

    let epoch = Arc::new(AtomicU64::new(0));
    let (ptt_tx, ptt_rx) = unbounded();
    let model_loaded = recognizer.is_some() || inesc.is_some();
    let enabled = settings.ptt_enabled && model_loaded;
    let mut wake_supported = model_loaded && crate::activation::valid(&settings.phrase);
    let hands_free = Arc::new(AtomicBool::new(settings.wake && wake_supported));
    let sensitivity = Arc::new(std::sync::atomic::AtomicU8::new(settings.sensitivity));
    listen(
        input_device,
        enabled.then_some(settings.ptt.clone()),
        settings.emergency.clone(),
        epoch.clone(),
        ptt_tx,
        hands_free.clone(),
        sensitivity.clone(),
    );
    let mut origin = None;
    let (tx, rx) = crossbeam_channel::bounded::<(Vec<f32>, u64, bool, ExecutionContext)>(1);
    let (result_tx, result_rx) = unbounded();
    let counter = epoch.clone();
    thread::spawn(move || {
        while let Ok((samples, id, ambient, source)) = rx.recv() {
            let stale = || counter.load(Ordering::Acquire) != id;
            if stale() {
                continue;
            }
            if let Some(model) = &mut inesc {
                let result = model.transcribe(&samples, &stale);
                let _ = result_tx.send((result, id, ambient, source));
            } else if let Some(model) = &recognizer {
                let result = model.interruptible(&samples, &stale);
                let _ = result_tx.send((result, id, ambient, source));
            }
        }
    });
    let _ = events.send(UiEvent::Status(if enabled {
        format!("Paragem de emergência · {}", settings.emergency)
    } else {
        "Comandos por texto disponíveis".into()
    }));
    let stop = || {
        hands_free.store(false, Ordering::Release);
        let _ = events.send(UiEvent::Listening(false));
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
                Ok(UserCommand::ReloadKey)=>{
                    epoch.fetch_add(1,Ordering::AcqRel);
                    context.engine.cancel.cancel();
                    context.pending_question.lock().take();
                    context.pending.lock().take();
                    let _=events.send(UiEvent::ClearPending);
                    context.provider=load_provider(&settings,ai_max_tokens,&context.engine.cancel,&events);
                }
                Ok(UserCommand::VoicePreferences(next))=>{
                    if next.ai_enabled!=settings.ai_enabled || next.ai_base_url!=settings.ai_base_url || next.ai_model!=settings.ai_model || next.vision!=settings.vision || next.ai_first!=settings.ai_first {
                        epoch.fetch_add(1,Ordering::AcqRel);
                        context.engine.cancel.cancel();
                        context.pending_question.lock().take();
                        context.pending.lock().take();
                        let _=events.send(UiEvent::ClearPending);
                        context.provider=load_provider(&next,ai_max_tokens,&context.engine.cancel,&events);
                    }
                    context.ai_first=next.ai_first;
                    context.speak=next.speak;
                    context.clarify=next.clarify;
                    if next.wake!=settings.wake||next.phrase!=settings.phrase{
                        stop();
                        wake_supported=model_loaded&&crate::activation::valid(&next.phrase);
                        hands_free.store(next.wake&&wake_supported,Ordering::Release);
                        let _=events.send(UiEvent::Status("Pronto".into()));
                    }
                    sensitivity.store(next.sensitivity,Ordering::Release);
                    settings = *next;
                }
                Ok(UserCommand::HandsFree(on))=>{
                    if !on{stop()}else if wake_supported{hands_free.store(true,Ordering::Release);let _=events.send(UiEvent::Status("Pronto".into()));}
                }
                Ok(UserCommand::Text(text)) => if is_stop(&text){stop()}else{route(text,&settings,&context,None)},
                Ok(UserCommand::ChooseButton(h,label))=>{
                    let ctx=capture_context(&settings.locale);
                    if !context.active.load(Ordering::Acquire) && !context.engine.cancel.is_cancelled() && ctx.window.map(|v|v.0)==Some(h){
                        let question=format!("Clicar em «{label}» em {}?",ctx.foreground_application.as_deref().unwrap_or("?"));
                        let plan=ActionPlan::single(avc_core::Action::InvokeButton{label});
                        *context.pending.lock()=Some(PendingPlan{since:std::time::Instant::now(),context:ctx,plan});
                        let _=events.send(UiEvent::ConfirmationRequired(question));
                    }else{
                        let _=events.send(UiEvent::Error("A janela mudou. Repete o pedido.".into()));
                    }
                }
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
            recv(result_rx)->message=>if let Ok((result,id,ambient,source))=message&&epoch.load(Ordering::Acquire)==id{
                if ambient{
                    if hands_free.load(Ordering::Acquire)&&let Ok(raw)=result{
                        if is_stop(&raw){stop()}
                        else if let Some(text)=crate::activation::extract(&settings.phrase,&raw){
                            if is_stop(text){stop()}else{route(text.to_owned(),&settings,&context,Some(source))}
                        }
                    }
                    continue;
                }
                match result{
                    Ok(text) if is_stop(&text)=>stop(),
                    Ok(text)=>route(text,&settings,&context,Some(source)),
                    Err(e)=>{let _=events.send(UiEvent::Error(e.to_string()));}
                }
            },
            recv(ptt_rx) -> message => match message {
                Ok(PttEvent::Level(level))=>{let _=events.send(UiEvent::Level(level));}
                Ok(PttEvent::RecordingStarted) => {
                    origin=Some(capture_context(&settings.locale));
                    let _ = events.send(UiEvent::Recording(true));
                    let _ = events.send(UiEvent::Status("A ouvir… larga o atalho para enviar".into()));
                }
                Ok(PttEvent::Listening(on))=>{let _=events.send(UiEvent::Listening(on));}
                Ok(PttEvent::Ambient(samples,id))=>{if hands_free.load(Ordering::Acquire)&&id==epoch.load(Ordering::Acquire){let _=tx.try_send((samples,id,true,capture_context(&settings.locale)));}}
                Ok(PttEvent::Emergency)=>stop(),
                Ok(PttEvent::RecordingStopped(samples,id))=>{
                    let _=events.send(UiEvent::Status("A transcrever…".into()));
                    let _=events.send(UiEvent::Recording(false));
                    if tx.try_send((samples,id,false,origin.take().unwrap_or_else(||capture_context(&settings.locale)))).is_err(){let _=events.send(UiEvent::Error("Transcrição ocupada. Usa a tecla de emergência para interromper.".into()));}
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

fn load_provider(
    settings: &crate::settings::AppSettings,
    max_tokens: u32,
    cancel: &CancellationToken,
    events: &Sender<UiEvent>,
) -> Option<Arc<dyn IntentProvider>> {
    let provider = if settings.ai_enabled {
        match crate::vault::client(&settings.ai_base_url, &settings.ai_model, max_tokens) {
            Ok(mut client) => {
                client.cancel = cancel.clone();
                client.vision = settings.vision;
                let _ = events.send(UiEvent::Activity(format!(
                    "IA ativa · {}",
                    settings.ai_model
                )));
                Some(Arc::new(client) as Arc<dyn IntentProvider>)
            }
            Err(reason) => {
                let _ = events.send(UiEvent::Error(reason));
                None
            }
        }
    } else {
        None
    };
    let _ = events.send(UiEvent::ProviderReady(provider.is_some()));
    provider
}
fn is_stop(text: &str) -> bool {
    avc_core::parse_local(crate::i18n::canonical(text))
        .is_some_and(|p| p.actions == [avc_core::Action::Stop])
}
fn answer(text: &str) -> Option<bool> {
    match avc_core::normalize_command(text).trim_end_matches('.') {
        "sim" | "confirmo" | "yes" | "si" | "oui" | "ja" => Some(true),
        "nao" | "no" | "non" | "nein" => Some(false),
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
fn spoken_number(s: &str) -> u8 {
    if let Ok(n) = s.parse::<u8>() {
        return n;
    }
    if let Some((tens, unit)) = s.split_once(" e ") {
        let t = match tens {
            "vinte" => 20,
            "trinta" => 30,
            "quarenta" => 40,
            "cinquenta" => 50,
            "sessenta" => 60,
            "setenta" => 70,
            "oitenta" => 80,
            "noventa" => 90,
            _ => return 0,
        };
        if unit.contains(' ') {
            return 0;
        }
        let n = spoken_number(unit);
        return if (1..=9).contains(&n) { t + n } else { 0 };
    }
    match s {
        "um" | "one" | "uno" => 1,
        "dois" | "two" | "dos" => 2,
        "tres" | "three" => 3,
        "quatro" | "four" | "cuatro" => 4,
        "cinco" | "five" => 5,
        "seis" | "six" => 6,
        "sete" | "seven" | "siete" => 7,
        "oito" | "eight" | "ocho" => 8,
        "nove" | "nine" | "nueve" => 9,
        "dez" => 10,
        "onze" => 11,
        "doze" => 12,
        "treze" => 13,
        "catorze" | "quatorze" => 14,
        "quinze" => 15,
        "dezasseis" => 16,
        "dezassete" => 17,
        "dezoito" => 18,
        "dezanove" => 19,
        "vinte" => 20,
        "trinta" => 30,
        "quarenta" => 40,
        "cinquenta" => 50,
        "sessenta" => 60,
        "setenta" => 70,
        "oitenta" => 80,
        "noventa" => 90,
        _ => 0,
    }
}
#[test]
fn spoken_numbers() {
    assert_eq!(spoken_number("vinte e quatro"), 24);
    assert_eq!(spoken_number("noventa e nove"), 99);
    assert_eq!(spoken_number("tres e dois"), 0);
}
fn number_controls(worker: &WorkerContext, ctx: &ExecutionContext) {
    let Some((h, _)) = ctx.window else {
        let _ = worker
            .events
            .send(UiEvent::Error("Sem janela ativa.".into()));
        return;
    };
    if worker.active.swap(true, Ordering::SeqCst) {
        let _ = worker
            .events
            .send(UiEvent::Error("Já existe uma tarefa em execução.".into()));
        return;
    }
    worker.engine.cancel.reset();
    worker.pending.lock().take();
    let _ = worker.events.send(UiEvent::ClearPending);
    let worker = worker.clone();
    thread::spawn(move || {
        let (send, recv) = crossbeam_channel::bounded(1);
        thread::spawn(move || {
            let _ = send.send(avc_platform_windows::buttons(h).unwrap_or_default());
        });
        let start = std::time::Instant::now();
        while !worker.engine.cancel.is_cancelled() {
            let event = match recv.recv_timeout(std::time::Duration::from_millis(50)) {
                Ok(buttons) if !buttons.is_empty() && crate::vision::foreground() == h => {
                    UiEvent::Numbers(h, buttons)
                }
                Err(crossbeam_channel::RecvTimeoutError::Timeout)
                    if start.elapsed().as_secs() < 5 =>
                {
                    continue;
                }
                _ => UiEvent::Error(
                    "Não encontrei botões únicos. Experimenta «mostra a grelha».".into(),
                ),
            };
            if !worker.engine.cancel.is_cancelled() {
                let _ = worker.events.send(event);
            }
            break;
        }
        worker.active.store(false, Ordering::SeqCst);
    });
}
fn capture_context(locale: &str) -> ExecutionContext {
    let hwnd = crate::vision::foreground();
    let (app, title) = foreground_context();
    let window =
        avc_platform_windows::identity(hwnd).filter(|_| crate::vision::foreground() == hwnd);
    ExecutionContext {
        window,
        locale: locale.into(),
        foreground_application: app,
        foreground_title: title,
    }
}
fn route(
    text: String,
    settings: &crate::settings::AppSettings,
    worker: &WorkerContext,
    source: Option<ExecutionContext>,
) {
    let normalized = avc_core::normalize_command(&text);
    let alias = settings
        .aliases
        .iter()
        .find(|(_, a)| {
            !a.trim().is_empty()
                && avc_core::normalize_command(a).trim_end_matches('.')
                    == normalized.trim_end_matches('.')
        })
        .map(|(source, _)| source.as_str())
        .filter(|source| crate::i18n::examples("pt-PT").any(|(_, s)| s == *source));
    if alias.is_some_and(is_stop) {
        worker.engine.cancel.cancel();
        worker.pending.lock().take();
        worker.pending_question.lock().take();
        let _ = worker.events.send(UiEvent::ClearPending);
        let _ = worker.events.send(UiEvent::Status("Cancelado".into()));
        return;
    }
    let corrected =
        if source.is_some() && alias.is_none() && worker.pending_question.lock().is_none() {
            crate::activation::spoken_app(&normalized)
        } else {
            None
        };
    if let Some(value) = &corrected {
        let _ = worker
            .events
            .send(UiEvent::Activity(format!("Reconhecido como «{value}»")));
    }
    process_text(
        text,
        alias.or(corrected.as_deref()),
        worker,
        source.unwrap_or_else(|| capture_context(&settings.locale)),
    )
}
fn process_text(
    text: String,
    alias: Option<&str>,
    worker: &WorkerContext,
    mut execution_context: ExecutionContext,
) {
    let transcript = text.trim().to_owned();
    if transcript.is_empty() {
        let _ = worker
            .events
            .send(UiEvent::Error("Não detetei fala. Repete o comando.".into()));
        return;
    }
    let _ = worker.events.send(UiEvent::Transcript(transcript.clone()));
    let _ = worker
        .events
        .send(UiEvent::Activity(format!("Comando: {transcript}")));

    let transcript = if worker.pending_question.lock().is_some() {
        transcript
    } else {
        alias
            .unwrap_or_else(|| crate::i18n::canonical(&transcript))
            .to_owned()
    };
    let normalized = avc_core::normalize_command(&transcript);
    let command = normalized.trim_end_matches('.');
    if matches!(
        command,
        "mostra os numeros"
            | "mostra numeros"
            | "mostrar numeros"
            | "numerar botoes"
            | "show numbers"
            | "mostrar numeros en pantalla"
    ) && worker.pending_question.lock().is_none()
    {
        number_controls(worker, &execution_context);
        return;
    }
    if worker.pending_question.lock().is_none()
        && let Some(event) = match command {
            "mostra a grelha" | "mostrar grelha" | "show grid" | "mostrar cuadricula" => {
                Some(UiEvent::Grid)
            }
            _ => [
                "amplia o numero ",
                "ampliar ",
                "amplia ",
                "zoom cell ",
                "ampliar celda ",
            ]
            .iter()
            .find_map(|prefix| command.strip_prefix(prefix))
            .map(|n| UiEvent::Refine(spoken_number(n)))
            .or_else(|| {
                [
                    "clica no numero ",
                    "clicar no numero ",
                    "numero ",
                    "click number ",
                    "haz clic en el numero ",
                ]
                .iter()
                .find_map(|prefix| command.strip_prefix(prefix))
                .map(|n| UiEvent::Cell(spoken_number(n)))
            }),
        }
    {
        if !worker.active.load(Ordering::SeqCst) {
            worker.pending.lock().take();
            worker.pending_question.lock().take();
            let _ = worker.events.send(event);
        }
        return;
    }
    if worker.active.swap(true, Ordering::SeqCst) {
        let _ = worker.events.send(UiEvent::Error(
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
    let follow_up = worker.pending_question.lock().take();
    let original_request = follow_up
        .as_ref()
        .map(|(request, _)| request.clone())
        .unwrap_or_else(|| transcript.clone());

    let _worker = thread::Builder::new()
        .name("avc-command-plan".into())
        .spawn(move || {
            let window=execution_context.window.map_or(0,|(h,_)|h);
            let provider_ref = worker
                .provider
                .as_deref()
                .map(|value| value as &dyn IntentProvider);

            let local=avc_core::parse_local(&transcript);
            let prefer=worker.ai_first && provider_ref.is_some() && !matches!(local.as_ref().map(|plan|plan.actions.as_slice()),Some([avc_core::Action::TypeText{..}]));
            let via_ai=follow_up.is_some()||prefer||local.is_none();
            if !via_ai||provider_ref.is_some(){
                let _=worker.events.send(UiEvent::Activity(if via_ai{"Interpretação por IA".into()}else{"Comando local".into()}));
            }
            let mut visual_text=transcript.clone();
            let plan_result = if let Some((previous_request, previous_question)) = follow_up {
                visual_text=format!("{previous_request}\n{previous_question}\n{transcript}");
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
                let result = worker.engine.plan_with_preference(&transcript,&execution_context,provider_ref,prefer);
                result.map(|(plan,fallback)|{
                    if fallback {let _=worker.events.send(UiEvent::Activity("IA indisponível. Comando interpretado localmente.".into()));}
                    plan
                }).map_err(|error| error.to_string())
            };

            if worker.engine.cancel.is_cancelled(){worker.active.store(false,Ordering::SeqCst);return}
            let plan_result=plan_result.and_then(|plan|{
                if !plan.needs_screen{return Ok(plan)}
                crate::vision::ask(window,provider_ref.ok_or("Visão indisponível.")?,&visual_text,&execution_context,&worker.engine.cancel,&worker.events)
            });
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
                if let [avc_core::Action::CloseApp{app}]=plan.actions.as_slice()
                    && let Err(reason)=avc_platform_windows::bind_close(app,&mut execution_context){
                    let _=worker.events.send(UiEvent::Error(reason));
                    worker.active.store(false,Ordering::SeqCst);
                    return;
                }
                let preview = actions.iter()
                    .filter_map(|index| plan.actions.get(*index))
                    .map(|action| match action{
                        avc_core::Action::NamedTab{site,..}=>format!("Fechar o separador de {} na janela ativa?",site.to_uppercase()),
                        avc_core::Action::BrowserCloseTab=>"Fechar o separador selecionado na janela ativa?".into(),
                        avc_core::Action::CloseApp{app} if app=="active"=>format!("Fechar a janela ativa de {}?",execution_context.foreground_application.as_deref().unwrap_or("?")),
                        avc_core::Action::CloseApp{app}=>format!("Fechar a janela de {app}?"),
                        avc_core::Action::InvokeButton{label}=>format!("Clicar em «{label}» em {}?",execution_context.foreground_application.as_deref().unwrap_or("?")),
                        avc_core::Action::TypeText{text}=>format!("Escrever em {}? «{}»",execution_context.foreground_application.as_deref().unwrap_or("?"),text),
                        avc_core::Action::Shortcut{key}=>format!("Executar {} em {}?",key.name(),execution_context.foreground_application.as_deref().unwrap_or("?")),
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
                    if !report.cancelled {let _=worker.events.send(UiEvent::Completed(!report.unverified));}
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
                    let _ = worker.events.send(UiEvent::Completed(!report.unverified));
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

#[cfg(test)]
mod conversation {
    use super::*;
    struct Followup;
    impl IntentProvider for Followup {
        fn interpret(&self, text: &str, _: &ExecutionContext) -> Result<ActionPlan, String> {
            assert!(text.contains("Original request: organise"));
            assert!(text.contains("Which action?"));
            assert!(text.contains("User answer: abre a calculadora"));
            Ok(ActionPlan {
                response: Some("associated".into()),
                ..Default::default()
            })
        }
    }
    #[test]
    fn pending_question_owns_the_next_reply_even_if_it_looks_local() {
        let (events, rx) = unbounded();
        let worker = WorkerContext {
            events,
            engine: Default::default(),
            executor: Default::default(),
            provider: Some(Arc::new(Followup)),
            ai_first: false,
            speak: false,
            clarify: true,
            active: Default::default(),
            pending: Default::default(),
            pending_question: Arc::new(Mutex::new(Some((
                "organise".into(),
                "Which action?".into(),
            )))),
        };
        process_text(
            "abre a calculadora".into(),
            None,
            &worker,
            capture_context("pt-PT"),
        );
        loop {
            if let UiEvent::Response(value) =
                rx.recv_timeout(std::time::Duration::from_secs(3)).unwrap()
            {
                assert_eq!(value, "associated");
                break;
            }
        }
        assert!(worker.pending_question.lock().is_none());
    }
}
