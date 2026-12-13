//! Bind a concrete target before requesting confirmation. Never dispatch Alt+F4 globally.
use avc_core::{ActionOutcome, ExecutionContext};
use std::{thread, time::Duration};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM},
    UI::WindowsAndMessaging::*,
};
type Target = (usize, u32);
pub fn identity(handle: usize) -> Option<Target> {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(handle as HWND, &mut pid);
    }
    (pid != 0).then_some((handle, pid))
}
fn eligible(hwnd: HWND) -> bool {
    unsafe {
        IsWindowVisible(hwnd) != 0
            && GetWindow(hwnd, GW_OWNER).is_null()
            && (GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW) == 0
            && hwnd != GetShellWindow()
            && hwnd != GetDesktopWindow()
    }
}
pub(crate) fn matches_app(app: &str, hwnd: HWND) -> bool {
    let Some(name) = crate::native::process_name(hwnd) else {
        return false;
    };
    let name = name.to_ascii_lowercase();
    match app.to_ascii_lowercase().trim_end_matches(".exe") {
        #[cfg(test)]
        "avc-test-window" => {
            identity(hwnd as usize).is_some_and(|(_, pid)| pid == std::process::id())
        }
        "word" => name == "winword.exe",
        "powerpoint" => name == "powerpnt.exe",
        "edge" => name == "msedge.exe",
        "vscode" => name == "code.exe",
        "calculator" => matches!(name.as_str(), "calculatorapp.exe" | "calculator.exe"),
        "teams" => matches!(name.as_str(), "teams.exe" | "ms-teams.exe"),
        "explorer" if name == "explorer.exe" => {
            let mut class = [0u16; 64];
            let n = unsafe { GetClassNameW(hwnd, class.as_mut_ptr(), 64) };
            String::from_utf16_lossy(&class[..n as usize]) == "CabinetWClass"
        }
        id @ ("excel" | "outlook" | "chrome" | "brave" | "firefox" | "discord" | "spotify"
        | "notepad" | "zoom" | "mspaint" | "taskmgr" | "snippingtool") => {
            name == format!("{id}.exe")
        }
        _ => false,
    }
}
unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> i32 {
    if eligible(hwnd)
        && let Some(id) = identity(hwnd as usize)
    {
        // EnumWindows calls synchronously, with exclusive access to this vector.
        unsafe {
            (*(data as *mut Vec<Target>)).push(id);
        }
    }
    1
}
fn select(
    app: &str,
    active: Option<Target>,
    mut targets: impl Iterator<Item = Target>,
) -> Result<Target, String> {
    let first = targets
        .next()
        .ok_or_else(|| format!("Não encontrei uma janela aberta de {app}."))?;
    if active == Some(first) {
        return Ok(first);
    }
    let Some(second) = targets.next() else {
        return Ok(first);
    };
    if active == Some(second) {
        return Ok(second);
    }
    targets.find(|t| Some(*t) == active).ok_or_else(|| {
        format!("Há várias janelas de {app}. Coloca a pretendida em primeiro plano e repete.")
    })
}
fn resolve(app: Option<&str>, ctx: &ExecutionContext) -> Result<Target, String> {
    let id = if let Some(name) = app {
        let mut list = Vec::<Target>::new();
        if unsafe { EnumWindows(Some(collect), &mut list as *mut _ as LPARAM) } == 0 {
            return Err("Não foi possível enumerar janelas.".into());
        }
        select(
            name,
            ctx.window,
            list.into_iter()
                .filter(|(h, _)| matches_app(name, *h as HWND)),
        )?
    } else {
        ctx.window.ok_or("Sem janela ativa.")?
    };
    if identity(id.0) != Some(id) || !eligible(id.0 as HWND) {
        return Err("A janela mudou. Repete o pedido.".into());
    }
    Ok(id)
}
pub fn bind_close(app: &str, ctx: &mut ExecutionContext) -> Result<(), String> {
    ctx.window = Some(resolve((app != "active").then_some(app), ctx)?);
    Ok(())
}
pub fn close(app: &str, ctx: &ExecutionContext) -> Result<ActionOutcome, String> {
    let id = resolve(None, ctx)?;
    let hwnd = id.0 as HWND;
    if app != "active" && !matches_app(app, hwnd) {
        return Err("A janela selecionada mudou.".into());
    }
    if unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) } == 0 {
        return Err("O Windows recusou o pedido de fecho.".into());
    }
    for _ in 0..15 {
        thread::sleep(Duration::from_millis(25));
        if identity(id.0) != Some(id) {
            return Ok(ActionOutcome {
                summary: format!("Janela fechada ({app})."),
                verified: true,
            });
        }
    }
    Ok(ActionOutcome {
        summary: "Fecho solicitado. Verifica se a aplicação pede confirmação.".into(),
        verified: false,
    })
}
pub fn state(
    app: Option<&str>,
    ctx: &ExecutionContext,
    mode: i32,
) -> Result<ActionOutcome, String> {
    let (h, pid) = resolve(app, ctx)?;
    let hwnd = h as HWND;
    unsafe {
        ShowWindowAsync(hwnd, mode);
    }
    for _ in 0..30 {
        thread::sleep(Duration::from_millis(25));
        if identity(h) != Some((h, pid)) {
            break;
        }
        if unsafe {
            match mode {
                SW_MINIMIZE => IsIconic(hwnd) != 0,
                SW_MAXIMIZE => IsZoomed(hwnd) != 0,
                _ => IsIconic(hwnd) == 0 && IsZoomed(hwnd) == 0,
            }
        } {
            return Ok(ActionOutcome {
                summary: match mode {
                    SW_MINIMIZE => "Janela minimizada.",
                    SW_MAXIMIZE => "Janela maximizada.",
                    _ => "Janela restaurada.",
                }
                .into(),
                verified: true,
            });
        }
    }
    Err("O Windows não confirmou a alteração da janela.".into())
}
#[test]
fn ambiguity_never_closes_an_arbitrary_window() {
    let a = (1, 3);
    let b = (2, 3);
    assert_eq!(select("brave", None, [a].into_iter()), Ok(a));
    assert_eq!(select("brave", Some(b), [a, b].into_iter()), Ok(b));
    assert!(select("brave", None, [a, b].into_iter()).is_err());
    assert!(select("brave", Some(a), [].into_iter()).is_err());
}

#[test]
#[ignore = "Creates an isolated native Windows test window"]
fn exercise_window_actions() {
    use avc_core::{Action, ActionPlan, CommandEngine, parse_local};
    use std::ptr::null_mut;
    let (tx, rx) = std::sync::mpsc::channel();
    let ui = thread::spawn(move || unsafe {
        let class: Vec<_> = "STATIC\0".encode_utf16().collect();
        let title: Vec<_> = "AVC isolated test\0".encode_utf16().collect();
        let h = CreateWindowExW(
            WS_EX_NOACTIVATE,
            class.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_VISIBLE,
            100,
            100,
            350,
            200,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
        );
        assert!(!h.is_null());
        tx.send(h as usize).unwrap();
        let mut msg = MSG::default();
        for _ in 0..800 {
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
            if IsWindow(h) == 0 {
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        DestroyWindow(h);
        panic!("close timed out");
    });
    let h = rx.recv_timeout(Duration::from_secs(3)).unwrap();
    let mut ctx = ExecutionContext {
        window: identity(h),
        ..Default::default()
    };
    let engine = CommandEngine::default();
    let executor = crate::WindowsExecutor::default();
    for phrase in [
        "minimizar janela",
        "restaurar janela",
        "maximizar janela",
        "restaurar janela",
    ] {
        let report = engine
            .execute(&parse_local(phrase).unwrap(), &ctx, &executor, false)
            .unwrap();
        assert!(!report.unverified);
    }
    ctx.window = None;
    bind_close("avc-test-window", &mut ctx).unwrap();
    assert_eq!(ctx.window, identity(h));
    let plan = ActionPlan::single(Action::CloseApp {
        app: "avc-test-window".into(),
    });
    assert_eq!(
        engine
            .execute(&plan, &ctx, &executor, false)
            .unwrap()
            .needs_confirmation,
        [0]
    );
    assert!(identity(h).is_some());
    assert!(
        !engine
            .execute(&plan, &ctx, &executor, true)
            .unwrap()
            .unverified
    );
    ui.join().unwrap();
    assert!(close("avc-test-window", &ctx).is_err());
}

pub fn focus(app: &str, ctx: &ExecutionContext) -> Result<ActionOutcome, String> {
    let id = resolve(Some(app), ctx)?;
    let hwnd = id.0 as HWND;
    unsafe {
        if IsIconic(hwnd) != 0 {
            ShowWindowAsync(hwnd, SW_RESTORE);
        }
        SetForegroundWindow(hwnd);
    }
    for _ in 0..15 {
        if identity(unsafe { GetForegroundWindow() } as usize) == Some(id)
            && unsafe { IsIconic(hwnd) } == 0
        {
            return Ok(ActionOutcome {
                summary: format!("{app} em primeiro plano."),
                verified: true,
            });
        }
        thread::sleep(Duration::from_millis(25));
    }
    Err(format!("O Windows não permitiu ativar {app}."))
}

#[test]
#[ignore = "Requires a separate blank Brave fixture launched with a disposable user-data directory"]
fn isolated_brave() {
    use avc_core::{CommandEngine, parse_local};
    let pid: u32 = std::env::var("AVC_FIXTURE_BRAVE_PID")
        .unwrap()
        .parse()
        .unwrap();
    let hwnd = unsafe { GetForegroundWindow() };
    let target = identity(hwnd as usize).unwrap();
    assert_eq!(target.1, pid);
    assert!(matches_app("brave", hwnd));
    let mut ctx = ExecutionContext {
        window: Some(target),
        foreground_application: crate::foreground_process_name(),
        foreground_title: crate::foreground_title(),
        ..Default::default()
    };
    assert!(
        ctx.foreground_title
            .as_ref()
            .unwrap()
            .starts_with("AVC isolated QA 4719")
    );
    let engine = CommandEngine::default();
    let executor = crate::WindowsExecutor::default();
    let buttons = crate::buttons(target.0).unwrap();
    assert!(buttons.iter().any(|b| b.label == "Example"));
    let button = parse_local("clica no botão Example").unwrap();
    assert_eq!(
        engine
            .execute(&button, &ctx, &executor, false)
            .unwrap()
            .needs_confirmation,
        [0]
    );
    engine.execute(&button, &ctx, &executor, true).unwrap();
    thread::sleep(Duration::from_millis(300));
    assert!(
        crate::buttons(target.0)
            .unwrap()
            .iter()
            .any(|b| b.label == "Success")
    );
    for phrase in ["minimizar janela", "restaurar janela"] {
        assert!(
            !engine
                .execute(&parse_local(phrase).unwrap(), &ctx, &executor, false)
                .unwrap()
                .unverified
        );
    }
    let plan = parse_local("fechar brave").unwrap();
    bind_close("brave", &mut ctx).unwrap();
    assert_eq!(ctx.window, Some(target));
    assert_eq!(identity(hwnd as usize), Some(target));
    assert_eq!(
        engine
            .execute(&plan, &ctx, &executor, false)
            .unwrap()
            .needs_confirmation,
        [0]
    );
    assert!(
        crate::native::process_name(hwnd)
            .unwrap()
            .eq_ignore_ascii_case("brave.exe")
    );
    engine.execute(&plan, &ctx, &executor, true).unwrap();
    for _ in 0..50 {
        if identity(target.0).is_none() {
            return;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("Brave did not close the isolated window");
}
