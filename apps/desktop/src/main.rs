#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod runtime;
mod settings;
mod theme;

use anyhow::Result;
use std::{env, fs, path::PathBuf};
use tracing_subscriber::EnvFilter;

fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    let local_data = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or_else(|| anyhow::anyhow!("LOCALAPPDATA is not available on this Windows session"))?;
    let app_dir = local_data.join("AdvancedVoiceControl");
    let secrets_file = app_dir.join(".env");
    if secrets_file.is_file() {
        let _ = dotenvy::from_path(&secrets_file);
    }
    let settings_path = app_dir.join("config").join("settings.toml");
    let start_minimized = settings::AppSettings::load(&settings_path).start_minimized;
    let logs_dir = app_dir.join("logs");
    fs::create_dir_all(&logs_dir)?;
    let appender = tracing_appender::rolling::daily(&logs_dir, "advanced-voice-control.log");
    let (writer, log_guard) = tracing_appender::non_blocking(appender);
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(writer)
        .with_ansi(false)
        .init();

    tracing::info!("AdvancedVoiceControl starting");
    let _log_guard = log_guard;

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("AdvancedVoiceControl")
            .with_inner_size([1160.0, 780.0])
            .with_min_inner_size([960.0, 660.0])
            .with_icon(egui::IconData::default()),
        ..Default::default()
    };
    eframe::run_native(
        "AdvancedVoiceControl",
        options,
        Box::new(|creation| {
            theme::apply(&creation.egui_ctx);
            if start_minimized {
                creation
                    .egui_ctx
                    .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
            }
            Ok(Box::new(app::AdvancedVoiceControlApp::new()))
        }),
    )
    .map_err(|error| anyhow::anyhow!("Desktop application failed: {error}"))?;
    Ok(())
}
