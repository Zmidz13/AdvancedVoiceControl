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
    pub window: usize,
    pub buttons: Option<Vec<avc_platform_windows::Button>>,
    title: String,
    size: (i32, i32),
    area: Area,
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
#[derive(Clone, Copy)]
struct Area {
    origin: (i32, i32),
    size: (i32, i32),
}
impl Area {
    fn point(self, n: u8) -> Option<POINT> {
        let mut p = center(n, self.size)?;
        p.x += self.origin.0;
        p.y += self.origin.1;
        Some(p)
    }
    fn smaller(self, n: u8) -> Option<Area> {
        let p = self.point(n)?;
        let size = (self.size.0 / 3, self.size.1 / 3);
        if size.0 < 140 || size.1 < 120 {
            return None;
        }
        Some(Area {
            size,
            origin: (p.x - size.0 / 2, p.y - size.1 / 2),
        })
    }
}
impl Grid {
    pub fn refine(&mut self, n: u8) -> bool {
        if self.buttons.is_none()
            && self.valid()
            && let Some(area) = self.area.smaller(n)
        {
            self.area = area;
            self.at = Instant::now();
            return true;
        }
        false
    }
    pub fn capture() -> Option<Self> {
        Some(Self {
            buttons: None,
            window: unsafe { GetForegroundWindow() } as usize,
            title: avc_platform_windows::foreground_title()?,
            size: pixels(),
            area: Area {
                origin: (0, 0),
                size: pixels(),
            },
            at: Instant::now(),
        })
    }
    pub fn numbered(h: usize, mut markers: Vec<avc_platform_windows::Button>) -> Option<Self> {
        let mut grid = Self::capture()?;
        markers.retain(|b| b.x > 0 && b.y > 0 && b.x < grid.size.0 && b.y < grid.size.1);
        if grid.window != h || markers.is_empty() {
            return None;
        }
        grid.buttons = Some(markers);
        Some(grid)
    }
    pub fn valid(&self) -> bool {
        self.at.elapsed() < Duration::from_secs(30)
            && pixels() == self.size
            && unsafe { GetForegroundWindow() } as usize == self.window
            && avc_platform_windows::foreground_title().as_ref() == Some(&self.title)
    }
    pub fn select(self, n: u8) -> String {
        let Some(p) = self.area.point(n) else {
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
            if let Some(buttons) = &self.buttons {
                for (i, b) in buttons.iter().enumerate() {
                    let p = egui::pos2(b.x as f32, b.y as f32) / ctx.pixels_per_point();
                    paint.circle_filled(p, 13., Color32::from_rgb(27, 65, 194));
                    paint.circle_stroke(p, 13., Stroke::new(1.5, Color32::WHITE));
                    paint.text(
                        p,
                        egui::Align2::CENTER_CENTER,
                        (i + 1).to_string(),
                        egui::FontId::proportional(14.),
                        Color32::WHITE,
                    );
                }
                return;
            }
            for n in 1..=9 {
                let p = self.area.point(n).unwrap();
                let c = egui::pos2(p.x as f32, p.y as f32) / ctx.pixels_per_point();
                paint.rect_stroke(
                    egui::Rect::from_center_size(
                        c,
                        egui::vec2(self.area.size.0 as f32, self.area.size.1 as f32)
                            / ctx.pixels_per_point()
                            / 3.,
                    ),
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

#[test]
fn zoom_is_relative_to_previous_area() {
    let area = Area {
        origin: (0, 0),
        size: (1920, 1080),
    }
    .smaller(3)
    .unwrap();
    let p = area.point(5).unwrap();
    assert_eq!((p.x, p.y), (1600, 180));
    assert!(area.smaller(0).is_none());
    assert!(area.smaller(5).unwrap().smaller(2).is_none());
}
