use crate::MainWindow;
use slint::{ComponentHandle, RenderingState};
use std::{
    fs,
    path::PathBuf,
    time::{Duration, Instant},
};

/// Opt-in visual checks. Outputs stay under target, outside the published sources.
pub fn prepare(ui: &MainWindow, start: Instant) -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from("target/review");
    fs::create_dir_all(&dir)?;
    let Some(tag) = std::env::var("RAVE_REVIEW").ok() else {
        return Ok(());
    };
    let tag: String = tag.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let timing = dir.join(format!("{tag}.txt"));
    let mut first = true;
    ui.window().set_rendering_notifier(move |state, api| {
        if first && matches!(state, RenderingState::AfterRendering) {
            first = false;
            let ms = start.elapsed().as_secs_f64() * 1000.;
            let renderer = match api {
                slint::GraphicsAPI::WGPU30 { device, .. } => {
                    let info = device.adapter_info();
                    format!("{} ({:?})", info.name, info.backend)
                }
                _ => format!("{api:?}"),
            };
            let _ = fs::write(
                &timing,
                format!("First frame rendered in {ms:.1} ms, {renderer}"),
            );
        }
    })?;
    match tag.as_str() {
        "options" => ui.set_show_options(true),
        "narrow" => ui.window().set_size(slint::LogicalSize::new(600., 360.)),
        "wide" => ui.window().set_size(slint::LogicalSize::new(1840., 1000.)),
        _ => (),
    }
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(850), move || {
        let ui = weak.unwrap();
        let frame = ui.window().take_snapshot().unwrap();
        image::save_buffer(
            dir.join(format!("{tag}.png")),
            frame.as_bytes(),
            frame.width(),
            frame.height(),
            image::ColorType::Rgba8,
        )
        .unwrap();
        slint::quit_event_loop().unwrap();
    });
    Ok(())
}
