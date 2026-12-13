use crate::{i18n::tr, settings::AppSettings};
use egui::{Color32, Context, Pos2, Stroke, Vec2};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum State {
    Listening,
    Busy,
    Done,
    Sent,
    Failed,
    Cancelled,
}
pub struct Indicator {
    state: State,
    since: Instant,
}
impl Indicator {
    pub fn busy(&self) -> bool {
        self.state == State::Busy
    }
    pub fn new(state: State) -> Self {
        Self {
            state,
            since: Instant::now(),
        }
    }
    pub fn active(&self, seconds: u8) -> bool {
        match self.state {
            State::Listening => true,
            State::Busy => self.since.elapsed() < Duration::from_secs(125),
            _ => self.since.elapsed() < Duration::from_secs(seconds.into()),
        }
    }
    pub fn draw(&self, ctx: &Context, settings: &AppSettings, level: f32) {
        let size = egui::vec2(188., 58.);
        let at = position(settings.corner, crate::overlay::screen(ctx), size);
        let view = egui::ViewportBuilder::default()
            .with_title("AVC · Voice")
            .with_position(at)
            .with_inner_size(size)
            .with_active(false)
            .with_decorations(false)
            .with_resizable(false)
            .with_transparent(true)
            .with_mouse_passthrough(true)
            .with_always_on_top();
        ctx.show_viewport_immediate(
            egui::ViewportId::from_hash_of("voice-feedback"),
            view,
            |ui, _| {
                let (label, color) = match self.state {
                    State::Listening => ("A ouvir…", Color32::from_rgb(125, 201, 255)),
                    State::Busy => ("A processar…", Color32::from_rgb(171, 183, 255)),
                    State::Done => ("Concluído", Color32::from_rgb(76, 231, 165)),
                    State::Sent => ("Enviado", Color32::from_rgb(76, 231, 165)),
                    State::Failed => ("Erro", Color32::from_rgb(255, 113, 123)),
                    State::Cancelled => ("Cancelado", Color32::from_rgb(195, 204, 226)),
                };
                let painter = ui.painter();
                let rect = ui.max_rect().shrink(2.);
                painter.rect_filled(rect, 27., Color32::from_rgb(21, 27, 42));
                painter.rect_stroke(
                    rect,
                    27.,
                    Stroke::new(1., Color32::from_rgb(70, 80, 103)),
                    egui::StrokeKind::Inside,
                );
                let start = rect.left_center() + egui::vec2(29., 0.);
                let time = self.since.elapsed().as_secs_f32();
                let scale = if settings.motion {
                    (time * 8.).clamp(0., 1.)
                } else {
                    1.
                };
                let pos = |x, y| start + egui::vec2(x, y) * scale;
                painter.circle_filled(start, 18., color.gamma_multiply(0.15));
                let stroke = Stroke::new(2.6, color);
                match self.state {
                    State::Done | State::Sent => {
                        painter.line_segment([pos(-7., 0.), pos(-2., 5.)], stroke);
                        painter.line_segment([pos(-2., 5.), pos(8., -6.)], stroke);
                    }
                    State::Failed | State::Cancelled => {
                        for x in [-6., 6.] {
                            painter.line_segment([pos(x, -6.), pos(-x, 6.)], stroke);
                        }
                    }
                    State::Busy => {
                        for i in 0..3 {
                            let f = i as f32;
                            let y = if settings.motion {
                                (time * 9. - f).sin() * 3.
                            } else {
                                0.
                            };
                            painter.circle_filled(pos(f * 7. - 7., y), 2., color);
                        }
                    }
                    State::Listening => {
                        for i in -2i32..=2 {
                            let f = i as f32;
                            let h = (10. - f.abs() * 3.) * (0.45 + level.sqrt().min(0.7))
                                + if settings.motion {
                                    (time * 9. + f).sin()
                                } else {
                                    0.
                                };
                            painter.line_segment([pos(f * 4., -h), pos(f * 4., h)], stroke);
                        }
                    }
                }
                painter.text(
                    start + egui::vec2(25., 0.),
                    egui::Align2::LEFT_CENTER,
                    tr(&settings.locale, label),
                    egui::FontId::proportional(14.),
                    Color32::WHITE,
                );
                if settings.motion
                    && (scale < 1. || matches!(self.state, State::Listening | State::Busy))
                {
                    ui.ctx().request_repaint_after(Duration::from_millis(32));
                }
            },
        );
    }
}
pub fn position(corner: u8, screen: Vec2, size: Vec2) -> Pos2 {
    egui::pos2(
        if corner % 2 == 1 {
            20.
        } else {
            (screen.x - size.x - 20.).max(0.)
        },
        if corner > 1 {
            20.
        } else {
            (screen.y - size.y - 68.).max(0.)
        },
    )
}
#[test]
fn positions_stay_on_screen() {
    let screen = egui::vec2(1024., 720.);
    for corner in 0..4 {
        let p = position(corner, screen, egui::vec2(380., 165.));
        assert_eq!(p.x > 512., corner % 2 == 0);
        assert_eq!(p.y > 360., corner < 2);
    }
}
