use crate::{Library, MainWindow};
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
    if let Some(panel) = match tag.as_str() {
        "fold" | "history" => Some(0),
        "split" => Some(1),
        "maxfiles" => Some(2),
        _ => None,
    } {
        ui.global::<Library>().invoke_resize_panel(panel);
    }
    if tag == "roundtrip" || tag == "pincheck" {
        let pin = tag == "pincheck";
        let weak = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(600), move || {
            let Some(ui) = weak.upgrade() else { return };
            let lib = ui.global::<Library>();
            if pin {
                assert!(!lib.get_at_pc());
                let was_pinned = lib.get_folder_pinned();
                lib.invoke_toggle_pin();
                assert_ne!(was_pinned, lib.get_folder_pinned());
                lib.invoke_toggle_pin();
                assert_eq!(was_pinned, lib.get_folder_pinned());
                lib.invoke_filter_files(2);
                lib.invoke_change_view(2);
                lib.invoke_change_view(1);
                lib.invoke_change_view(0);
                lib.invoke_filter_files(0);
                return;
            }
            lib.invoke_search("Motion".into());
            lib.invoke_choose(6);
            lib.set_offset(-95.);
            lib.invoke_resize_panel(0);
            ui.invoke_navigate(2);
            ui.invoke_navigate(0);
            lib.invoke_resize_panel(2);
            lib.invoke_resize_panel(1);
        });
    }
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(1350), move || {
        let ui = weak.unwrap();
        let lib = ui.global::<Library>();
        fs::write(
            dir.join(format!("{tag}.state")),
            format!(
                "panel={} section={} selection={} query={} offset={}",
                lib.get_panel(),
                lib.get_section(),
                lib.get_selected(),
                lib.get_query(),
                lib.get_offset()
            ),
        )
        .unwrap();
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
