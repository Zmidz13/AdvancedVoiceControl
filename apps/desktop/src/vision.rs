//! One-window, one-request screen context. No filesystem or clipboard access.
use crate::{i18n::tr, theme};
use avc_core::{ActionPlan, CancellationToken, ExecutionContext, IntentProvider};
use crossbeam_channel::{RecvTimeoutError, Sender, bounded};
use egui::{ColorImage, Context, TextureHandle};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::RECT, Graphics::Gdi::*, Storage::Xps::PrintWindow, UI::WindowsAndMessaging::*,
};

pub fn foreground() -> usize {
    unsafe { GetForegroundWindow() as usize }
}
fn capture(window: usize) -> Result<image::RgbaImage, String> {
    let error = "Não foi possível captar a janela ativa.";
    let hwnd = window as windows_sys::Win32::Foundation::HWND;
    let mut bounds = RECT::default();
    if window == 0 || foreground() != window || unsafe { GetWindowRect(hwnd, &mut bounds) } == 0 {
        return Err(error.into());
    }
    let (w, h) = (bounds.right - bounds.left, bounds.bottom - bounds.top);
    if w < 2 || h < 2 || i64::from(w) * i64::from(h) > 24_000_000 {
        return Err(error.into());
    }
    let mut info = BITMAPINFO::default();
    info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    info.bmiHeader.biWidth = w;
    info.bmiHeader.biHeight = -h;
    info.bmiHeader.biPlanes = 1;
    info.bmiHeader.biBitCount = 32;
    let mut data = std::ptr::null_mut();
    // The DIB is owned by this thread. Restore the old bitmap before deleting the DC.
    let mut pixels = unsafe {
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        if dc.is_null() {
            return Err(error.into());
        }
        let bitmap = CreateDIBSection(
            dc,
            &info,
            DIB_RGB_COLORS,
            &mut data,
            std::ptr::null_mut(),
            0,
        );
        if bitmap.is_null() {
            DeleteDC(dc);
            return Err(error.into());
        }
        let old = SelectObject(dc, bitmap);
        let ok = !old.is_null() && PrintWindow(hwnd, dc, 2) != 0;
        GdiFlush();
        let pixels = if ok && !data.is_null() {
            std::slice::from_raw_parts(data.cast::<u8>(), w as usize * h as usize * 4).to_vec()
        } else {
            vec![]
        };
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        pixels
    };
    if pixels.is_empty() || foreground() != window {
        return Err(error.into());
    }
    for p in pixels.as_chunks_mut::<4>().0 {
        p.swap(0, 2);
        p[3] = 255;
    }
    let img = image::RgbaImage::from_raw(w as u32, h as u32, pixels).ok_or(error)?;
    Ok(if w > 1600 || h > 1200 {
        image::DynamicImage::ImageRgba8(img)
            .thumbnail(1600, 1200)
            .into_rgba8()
    } else {
        img
    })
}
#[derive(Clone, Debug)]
pub struct Request {
    pub target: String,
    pub image: ColorImage,
    pub answer: Sender<bool>,
    pub start: Instant,
}
pub struct Preview {
    target: String,
    texture: TextureHandle,
    answer: Sender<bool>,
    start: Instant,
}
impl Preview {
    pub fn new(ctx: &Context, r: Request) -> Self {
        Self {
            target: r.target,
            texture: ctx.load_texture("window-preview", r.image, Default::default()),
            answer: r.answer,
            start: r.start,
        }
    }
    pub fn show(&self, ctx: &Context, settings: &crate::settings::AppSettings) -> bool {
        if self.start.elapsed() > Duration::from_secs(60) {
            return false;
        }
        let size = egui::vec2(426., 340.);
        let at = crate::feedback::position(settings.corner, crate::overlay::screen(ctx), size);
        let view = egui::ViewportBuilder::default()
            .with_title("AVC · Preview")
            .with_inner_size(size)
            .with_position(at)
            .with_always_on_top()
            .with_active(false)
            .with_resizable(false)
            .with_decorations(false);
        let mut decision = None;
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("preview"), view, |ui, _| {
            egui::CentralPanel::default()
                .frame(egui::Frame::new().fill(theme::surface()).inner_margin(12))
                .show(ui, |ui| {
                    let lang = &settings.locale;
                    ui.label(tr(lang, "Enviar esta imagem uma vez?"));
                    egui::ScrollArea::vertical().max_height(41.).show(ui, |ui| {
                        ui.small(&self.target);
                    });
                    ui.vertical_centered(|ui| {
                        ui.add(
                            egui::Image::new(&self.texture)
                                .max_size(egui::vec2(398., 202.))
                                .maintain_aspect_ratio(true),
                        );
                    });
                    ui.horizontal(|ui| {
                        if ui.button(tr(lang, "Fechar")).clicked()
                            || ui.input(|i| {
                                i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)
                            })
                        {
                            decision = Some(false)
                        }
                        if ui.button(tr(lang, "Enviar")).clicked() {
                            decision = Some(true)
                        }
                    });
                });
        });
        if let Some(ok) = decision {
            let _ = self.answer.try_send(ok);
            false
        } else {
            true
        }
    }
}
pub fn ask(
    window: usize,
    client: &dyn IntentProvider,
    text: &str,
    context: &ExecutionContext,
    cancel: &CancellationToken,
    events: &Sender<crate::runtime::UiEvent>,
) -> Result<ActionPlan, String> {
    let target = client.vision_target().ok_or("Visão desativada.")?;
    if cancel.is_cancelled()
        || avc_platform_windows::foreground_context()
            != (
                context.foreground_application.clone(),
                context.foreground_title.clone(),
            )
    {
        return Err("A janela mudou.".into());
    }
    let (send, recv) = bounded(1);
    std::thread::spawn(move || {
        let _ = send.send(capture(window));
    });
    let image = recv
        .recv_timeout(Duration::from_secs(4))
        .map_err(|_| "Captura indisponível.")??;
    if cancel.is_cancelled() {
        return Err("Cancelado".into());
    }
    let preview = ColorImage::from_rgba_unmultiplied(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    );
    let (tx, rx) = bounded(1);
    let start = Instant::now();
    events
        .send(crate::runtime::UiEvent::Preview(Request {
            target,
            image: preview,
            answer: tx,
            start,
        }))
        .map_err(|_| "Cancelado")?;
    while !cancel.is_cancelled() && start.elapsed() < Duration::from_secs(60) {
        match rx.recv_timeout(Duration::from_millis(40)) {
            Ok(true) => {
                let mut png = std::io::Cursor::new(Vec::new());
                image
                    .write_to(&mut png, image::ImageFormat::Png)
                    .map_err(|_| "PNG")?;
                if cancel.is_cancelled() {
                    break;
                }
                let plan = client.interpret_screen(text, context, png.get_ref())?;
                if plan.needs_screen || !plan.actions.is_empty() {
                    return Err(
                        "A análise visual só pode responder ou pedir esclarecimentos.".into(),
                    );
                }
                return Ok(plan);
            }
            Err(RecvTimeoutError::Timeout) => continue,
            _ => break,
        }
    }
    Err("Cancelado".into())
}
