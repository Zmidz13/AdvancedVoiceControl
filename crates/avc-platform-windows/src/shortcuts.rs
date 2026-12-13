use avc_core::{ActionOutcome, ExecutionContext, Scope, Shortcut};
use windows_sys::Win32::UI::{
    Input::KeyboardAndMouse::*, WindowsAndMessaging::GetForegroundWindow,
};

fn keys(key: Shortcut) -> &'static [u16] {
    match key {
        Shortcut::AlignLeft => &[VK_CONTROL, VK_L],
        Shortcut::AlignRight => &[VK_CONTROL, VK_R],
        Shortcut::Center => &[VK_CONTROL, VK_E],
        Shortcut::Justify => &[VK_CONTROL, VK_J],
        Shortcut::HeadingOne => &[VK_CONTROL, VK_MENU, VK_1],
        Shortcut::HeadingTwo => &[VK_CONTROL, VK_MENU, VK_2],
        Shortcut::HeadingThree => &[VK_CONTROL, VK_MENU, VK_3],
        Shortcut::BulletList => &[VK_CONTROL, VK_SHIFT, VK_L],
        Shortcut::SpellCheck => &[VK_F7],
        Shortcut::WordCount => &[VK_CONTROL, VK_SHIFT, VK_G],
        Shortcut::NewPage => &[VK_CONTROL, VK_RETURN],
        Shortcut::LargerFont => &[VK_CONTROL, VK_SHIFT, VK_OEM_PERIOD],
        Shortcut::SmallerFont => &[VK_CONTROL, VK_SHIFT, VK_OEM_COMMA],
        Shortcut::ReplaceDialog => &[VK_CONTROL, VK_H],
        Shortcut::NewSheet => &[VK_SHIFT, VK_F11],
        Shortcut::Filter => &[VK_CONTROL, VK_SHIFT, VK_L],
        Shortcut::AutoSum => &[VK_MENU, VK_OEM_PLUS],
        Shortcut::CreateChart => &[VK_MENU, VK_F1],
        Shortcut::GoToCell => &[VK_F5],
        Shortcut::CellFormat => &[VK_CONTROL, VK_1],
        Shortcut::NewSlide => &[VK_CONTROL, VK_M],
        Shortcut::DuplicateSlide => &[VK_CONTROL, VK_SHIFT, VK_D],
        Shortcut::StartSlides => &[VK_F5],
        Shortcut::PresentCurrent => &[VK_SHIFT, VK_F5],
        Shortcut::NextSlide => &[VK_NEXT],
        Shortcut::PreviousSlide => &[VK_PRIOR],
        Shortcut::EndSlides => &[VK_ESCAPE],
        Shortcut::ShowDesktop => &[VK_LWIN, VK_D],
        Shortcut::TaskManager => &[VK_CONTROL, VK_SHIFT, VK_ESCAPE],
        Shortcut::Settings => &[VK_LWIN, VK_I],
        Shortcut::ClipboardHistory => &[VK_LWIN, VK_V],
        Shortcut::NewDesktop => &[VK_LWIN, VK_CONTROL, VK_D],
        Shortcut::NextDesktop => &[VK_LWIN, VK_CONTROL, VK_RIGHT],
        Shortcut::PreviousDesktop => &[VK_LWIN, VK_CONTROL, VK_LEFT],
        Shortcut::NextWindow => &[VK_MENU, VK_TAB],
        Shortcut::PreviousWindow => &[VK_MENU, VK_SHIFT, VK_TAB],
        Shortcut::OpenExplorer => &[VK_LWIN, VK_E],
        Shortcut::SnippingTool => &[VK_LWIN, VK_SHIFT, VK_S],
        Shortcut::Screenshot => &[VK_SNAPSHOT],
        Shortcut::PlayPause => &[VK_MEDIA_PLAY_PAUSE],
        Shortcut::NextTrack => &[VK_MEDIA_NEXT_TRACK],
        Shortcut::PreviousTrack => &[VK_MEDIA_PREV_TRACK],
        Shortcut::StopMedia => &[VK_MEDIA_STOP],
        Shortcut::ReopenTab => &[VK_CONTROL, VK_SHIFT, VK_T],
        Shortcut::Back => &[VK_MENU, VK_LEFT],
        Shortcut::Forward => &[VK_MENU, VK_RIGHT],
        Shortcut::Refresh => &[VK_F5],
        Shortcut::PageTop => &[VK_CONTROL, VK_HOME],
        Shortcut::PageBottom => &[VK_CONTROL, VK_END],
        Shortcut::Bookmark => &[VK_CONTROL, VK_D],
        Shortcut::Downloads => &[VK_CONTROL, VK_J],
        Shortcut::History => &[VK_CONTROL, VK_H],
        Shortcut::Fullscreen => &[VK_F11],
        Shortcut::ZoomReset => &[VK_CONTROL, VK_0],
        Shortcut::PrivateWindow => &[VK_CONTROL, VK_SHIFT, VK_N],
        Shortcut::AddressBar => &[VK_CONTROL, VK_L],
        Shortcut::ZoomIn => &[VK_CONTROL, VK_OEM_PLUS],
        Shortcut::ZoomOut => &[VK_CONTROL, VK_OEM_MINUS],
        Shortcut::Copy => &[VK_CONTROL, VK_C],
        Shortcut::SelectAll => &[VK_CONTROL, VK_A],
        Shortcut::Find => &[VK_CONTROL, VK_F],
        Shortcut::Escape => &[VK_ESCAPE],
        Shortcut::Tab => &[VK_TAB],
        Shortcut::Save => &[VK_CONTROL, VK_S],
        Shortcut::NewDocument => &[VK_CONTROL, VK_N],
        Shortcut::Bold => &[VK_CONTROL, VK_B],
        Shortcut::Italic => &[VK_CONTROL, VK_I],
        Shortcut::Underline => &[VK_CONTROL, VK_U],
        Shortcut::PrintDialog => &[VK_CONTROL, VK_P],
        Shortcut::Properties => &[VK_MENU, VK_RETURN],
        Shortcut::Rename => &[VK_F2],
        Shortcut::NewFolder => &[VK_CONTROL, VK_SHIFT, VK_N],
        Shortcut::SearchFiles => &[VK_CONTROL, VK_F],
        Shortcut::Undo => &[VK_CONTROL, VK_Z],
        Shortcut::Redo => &[VK_CONTROL, VK_Y],
        Shortcut::Cut => &[VK_CONTROL, VK_X],
        Shortcut::Paste => &[VK_CONTROL, VK_V],
        Shortcut::Enter => &[VK_RETURN],
        Shortcut::Delete => &[VK_DELETE],
    }
}
fn input(key: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}
fn send(events: &[INPUT]) -> Result<ActionOutcome, String> {
    if unsafe {
        SendInput(
            events.len() as u32,
            events.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        )
    } != events.len() as u32
    {
        return Err("O Windows recusou a entrada de teclado.".into());
    }
    Ok(ActionOutcome {
        summary: "Entrada enviada ao Windows.".into(),
        verified: false,
    })
}
pub(crate) fn check_focus(ctx: &ExecutionContext) -> Result<(), String> {
    let hwnd = unsafe { GetForegroundWindow() };
    if ctx.window.is_none()
        || crate::identity(hwnd as usize) != ctx.window
        || ctx.window.is_some_and(|(_, pid)| pid == std::process::id())
    {
        return Err("Mantém a janela de destino ativa e usa o atalho de voz.".into());
    }
    if matches!(
        crate::native::process_name(hwnd)
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "windowsterminal.exe"
            | "cmd.exe"
            | "powershell.exe"
            | "pwsh.exe"
            | "conhost.exe"
            | "openconsole.exe"
    ) {
        return Err("Entrada bloqueada no terminal.".into());
    }
    Ok(())
}
fn check_modifiers() -> Result<(), String> {
    if [VK_CONTROL, VK_MENU, VK_SHIFT, VK_LWIN, VK_RWIN]
        .into_iter()
        .any(|key| unsafe { GetAsyncKeyState(key.into()) } < 0)
    {
        return Err("Larga as teclas modificadoras e repete.".into());
    }
    Ok(())
}
pub fn run(key: Shortcut, ctx: &ExecutionContext) -> Result<ActionOutcome, String> {
    if key.scope() != Scope::System {
        check_focus(ctx)?;
    }
    if let Some(app) = match key.scope() {
        Scope::Word => Some("word"),
        Scope::Excel => Some("excel"),
        Scope::PowerPoint => Some("powerpoint"),
        _ => None,
    } && !crate::windows::matches_app(app, unsafe { GetForegroundWindow() })
    {
        return Err(format!(
            "Ativa uma janela de {app} antes de usar este comando."
        ));
    }
    if key.scope() == Scope::Explorer
        && !crate::windows::matches_app("explorer", unsafe { GetForegroundWindow() })
    {
        return Err("Ativa uma janela do Explorador de Ficheiros.".into());
    }
    check_modifiers()?;
    let chord = keys(key);
    let events: Vec<_> = chord
        .iter()
        .map(|k| input(*k, 0))
        .chain(chord.iter().rev().map(|k| input(*k, KEYEVENTF_KEYUP)))
        .collect();
    send(&events)
}
#[test]
fn every_shortcut_has_a_chord() {
    for &key in Shortcut::ALL {
        assert!(!keys(key).is_empty());
    }
}

fn unicode_events(text: &str) -> Vec<INPUT> {
    text.encode_utf16()
        .flat_map(|code| {
            [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP].map(|flags| INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wScan: code,
                        dwFlags: flags,
                        ..Default::default()
                    },
                },
            })
        })
        .collect()
}
pub fn type_text(text: &str, ctx: &ExecutionContext) -> Result<ActionOutcome, String> {
    check_modifiers()?;
    check_focus(ctx)?;
    if ctx.foreground_title.is_none() || crate::foreground_title() != ctx.foreground_title {
        return Err("A janela mudou. Ditado cancelado.".into());
    }
    send(&unicode_events(text))
}
#[test]
fn unicode_preserves_accents_and_surrogates() {
    let text = "Olá, ação 🎙";
    let events = unicode_events(text);
    let units: Vec<_> = events
        .as_chunks::<2>()
        .0
        .iter()
        .map(|p| unsafe {
            assert_eq!(
                p[1].Anonymous.ki.dwFlags,
                KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
            );
            p[0].Anonymous.ki.wScan
        })
        .collect();
    assert_eq!(String::from_utf16(&units).unwrap(), text);
}
