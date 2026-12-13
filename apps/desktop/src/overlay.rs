use egui::{Color32, Context, Stroke, Vec2};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};
fn pixels() -> (i32, i32) {
    unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) }
}
pub fn screen(ctx: &Context) -> Vec2 {
    let (w, h) = pixels();
    egui::vec2(w as f32, h as f32) / ctx.pixels_per_point()
}
pub struct Grid {
    window: usize,
    title: String,
    size: (i32, i32),
    at: Instant,
}
fn center(n: u8, (w, h): (i32, i32)) -> Option<POINT> {
    if !(1..=9).contains(&n) {
        return None;
    }
    let i = i32::from(n) - 1;
    Some(POINT {
        x: (2 * (i % 3) + 1) * w / 6,
        y: (2 * (i / 3) + 1) * h / 6,
    })
}
impl Grid {
    pub fn capture() -> Option<Self> {
        Some(Self {
            window: unsafe { GetForegroundWindow() } as usize,
            title: avc_platform_windows::foreground_title()?,
            size: pixels(),
            at: Instant::now(),
        })
    }
    pub fn valid(&self) -> bool {
        self.at.elapsed() < Duration::from_secs(30)
            && pixels() == self.size
            && unsafe { GetForegroundWindow() } as usize == self.window
            && avc_platform_windows::foreground_title().as_ref() == Some(&self.title)
    }
    pub fn select(self, n: u8) -> String {
        let Some(p) = center(n, self.size) else {
            return "Escolhe um número de 1 a 9.".into();
        };
        let target = || unsafe { GetAncestor(WindowFromPoint(p), GA_ROOT) } as usize;
        if !self.valid() || target() != self.window {
            return "O alvo não pertence à janela inicial. Clique cancelado.".into();
        }
        unsafe {
            let mut actual = POINT::default();
            if SetCursorPos(p.x, p.y) == 0
                || GetCursorPos(&mut actual) == 0
                || actual.x != p.x
                || actual.y != p.y
                || !self.valid()
                || target() != self.window
            {
                return "Não foi possível confirmar a posição.".into();
            }
            mouse_event(MOUSEEVENTF_LEFTDOWN | MOUSEEVENTF_LEFTUP, 0, 0, 0, 0);
        }
        format!("Clique enviado para a célula {n}.")
    }
    pub fn draw(&self, ctx: &Context) {
        let size = screen(ctx);
        let view = egui::ViewportBuilder::default()
            .with_title("AVC · Grelha")
            .with_position([0., 0.])
            .with_inner_size(size)
            .with_decorations(false)
            .with_active(false)
            .with_mouse_passthrough(true)
            .with_transparent(true)
            .with_always_on_top();
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("grid"), view, |ui, _| {
            let paint = ui.painter();
            for n in 1..=9 {
                let p = center(n, self.size).unwrap();
                let c = egui::pos2(p.x as f32, p.y as f32) / ctx.pixels_per_point();
                paint.rect_stroke(
                    egui::Rect::from_center_size(c, size / 3.),
                    0.,
                    Stroke::new(1., Color32::LIGHT_BLUE),
                    egui::StrokeKind::Inside,
                );
                paint.circle_filled(c, 19., Color32::from_rgb(35, 91, 204));
                paint.text(
                    c,
                    egui::Align2::CENTER_CENTER,
                    n.to_string(),
                    egui::FontId::proportional(20.),
                    Color32::WHITE,
                );
            }
        });
    }
}
#[test]
fn grid_bounds() {
    let p = center(3, (1920, 1080)).unwrap();
    assert_eq!((p.x, p.y), (1600, 180));
    assert!(center(0, (1920, 1080)).is_none());
    assert!(center(10, (1920, 1080)).is_none());
}
