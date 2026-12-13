//! Discover uniquely named, visible buttons on a worker thread. Nothing leaves the machine.
use windows::Win32::{
    Foundation::HWND,
    System::{
        Com::{
            CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
            CoUninitialize,
        },
        Variant::VARIANT,
    },
    UI::Accessibility::{
        CUIAutomation, IUIAutomation, TreeScope_Descendants, UIA_ButtonControlTypeId,
        UIA_ControlTypePropertyId,
    },
};
#[derive(Clone, Debug)]
pub struct Button {
    pub x: i32,
    pub y: i32,
    pub label: String,
}
struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe { CoUninitialize() }
    }
}

pub fn buttons(handle: usize) -> windows::core::Result<Vec<Button>> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let _apartment = Apartment;
        let client: IUIAutomation = CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER)?;
        let root = client.ElementFromHandle(HWND(handle as _))?;
        let condition = client.CreatePropertyCondition(
            UIA_ControlTypePropertyId,
            &VARIANT::from(UIA_ButtonControlTypeId.0),
        )?;
        let list = root.FindAll(TreeScope_Descendants, &condition)?;
        let mut found = Vec::new();
        for index in 0..list.Length()?.min(500) {
            let Ok(item) = list.GetElement(index) else {
                continue;
            };
            if !item.CurrentIsEnabled().is_ok_and(|v| v.as_bool())
                || !item.CurrentIsOffscreen().is_ok_and(|v| !v.as_bool())
            {
                continue;
            }
            let (Ok(r), Ok(name)) = (item.CurrentBoundingRectangle(), item.CurrentName()) else {
                continue;
            };
            if r.left >= r.right || r.top >= r.bottom {
                continue;
            }
            found.push(Button {
                x: r.left.midpoint(r.right),
                y: r.top.midpoint(r.bottom),
                label: name.to_string(),
            });
        }
        Ok(distinct(found))
    }
}
fn distinct(mut found: Vec<Button>) -> Vec<Button> {
    let mut names = std::collections::HashMap::new();
    for b in &found {
        *names.entry(b.label.to_lowercase()).or_insert(0) += 1;
    }
    found.sort_by_key(|b| (b.y, b.x));
    let mut out: Vec<Button> = Vec::new();
    for button in found {
        if button.label.trim().is_empty()
            || button.label.len() > 160
            || button.label.chars().any(char::is_control)
            || names[&button.label.to_lowercase()] != 1
            || out
                .iter()
                .any(|other| other.x.abs_diff(button.x) < 32 && other.y.abs_diff(button.y) < 32)
        {
            continue;
        }
        out.push(button);
        if out.len() == 99 {
            break;
        }
    }
    out
}
#[test]
fn labels_require_unique_targets() {
    let items = ["Save", "Close", "close", "", "Choose"]
        .into_iter()
        .enumerate()
        .map(|(i, name)| Button {
            x: i as i32 * 50,
            y: 15,
            label: name.into(),
        })
        .collect();
    let result = distinct(items);
    assert_eq!(
        result.iter().map(|b| b.label.as_str()).collect::<Vec<_>>(),
        ["Save", "Choose"]
    );
}
