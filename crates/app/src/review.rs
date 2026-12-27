mod audio;
mod dropdowns;
mod options;
mod photos;
use crate::{Library, MainWindow, Video};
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
    let weak = ui.as_weak();
    let count = std::rc::Rc::new(std::cell::Cell::new(0));
    let drawn = count.clone();
    let mut last = None;
    let mut photos = photos::Measurements::new(start);
    ui.window().set_rendering_notifier(move |state, api| {
        if matches!(state, RenderingState::AfterRendering)
            && let Some(ui) = weak.upgrade()
        {
            let video = ui.global::<Video>();
            photos.rendered(&ui);
            let pos = video.get_fraction();
            if video.get_frame().size().width > 0 && !video.get_ended() && last != Some(pos) {
                last = Some(pos);
                drawn.set(drawn.get() + 1);
            }
        }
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
    if tag.starts_with("live") {
        dropdowns::live(ui, &tag.clone(), move |ui| {
            capture(ui, 250, dir, tag, count)
        });
        return Ok(());
    }
    if matches!(
        tag.as_str(),
        "settingsDropdowns" | "videoDropdowns" | "settingsScale"
    ) {
        let scale = tag == "settingsScale";
        let video = tag == "videoDropdowns";
        let finish = move |ui: &MainWindow| capture(ui, 150, dir, tag, count);
        if scale {
            dropdowns::scale(ui, finish);
        } else if video {
            dropdowns::video(ui, finish);
        } else {
            dropdowns::options(ui, finish);
        }
        return Ok(());
    }
    if tag.starts_with("settings") {
        options::run(ui, &tag);
    }
    match tag.as_str() {
        "geometrySave" => {
            let w = ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(510), move || {
                let ui = w.unwrap();
                ui.window().set_size(slint::LogicalSize::new(853., 512.));
                ui.window()
                    .set_position(slint::PhysicalPosition::new(65, 76));
            });
        }
        "geometryLoad" => {
            let w = ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(650), move || {
                let ui = w.unwrap();
                assert_eq!(ui.window().size().width, 853);
                assert_eq!(ui.window().position().x, 65);
            });
        }
        "options" => ui
            .global::<crate::Settings>()
            .invoke_command("open".into(), 0),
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
    if tag.starts_with("audio") {
        audio::start(ui, tag.clone(), move |ui, delay| {
            capture(ui, delay, dir, tag, count);
        });
        return Ok(());
    }
    if tag.starts_with("format") {
        let gif = tag == "formatGIF";
        let w = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(1050), move || {
            let ui = w.unwrap();
            let p = ui.global::<crate::Photo>();
            assert!(p.get_frame().size().width > 0);
            if gif {
                assert!(p.get_animation_index() > 0);
            }
        });
    }
    let delay = if tag.starts_with("photo") {
        photos::prepare(ui, &tag)
    } else if tag.starts_with("video") {
        let case = tag.clone();
        let weak = ui.as_weak();
        slint::Timer::single_shot(
            Duration::from_millis(if tag == "videoTracks" { 2600 } else { 900 }),
            move || {
                let Some(ui) = weak.upgrade() else { return };
                review_video(&ui, &case);
            },
        );
        if tag == "videoTracks" {
            4050
        } else if tag.starts_with("videoBench") {
            8500
        } else if tag == "videoClicks" {
            4600
        } else if tag == "videoFull" {
            3800
        } else {
            2000
        }
    } else {
        1350
    };
    capture(ui, delay, dir, tag, count);
    Ok(())
}

fn capture(
    ui: &MainWindow,
    delay: u64,
    dir: PathBuf,
    tag: String,
    count: std::rc::Rc<std::cell::Cell<i32>>,
) {
    let weak = ui.as_weak();
    slint::Timer::single_shot(Duration::from_millis(delay), move || {
        let ui = weak.unwrap();
        let lib = ui.global::<Library>();
        let v = ui.global::<Video>();
        if tag.starts_with("photo") {
            photos::report(&ui, &dir.join(format!("{tag}.photo")));
        }
        fs::write(
            dir.join(format!("{tag}.state")),
            format!(
                "panel={} section={} selection={} query={} offset={} video={} playing={} clock={} rate={} decoder={} drawn={} warning={}",
                lib.get_panel(),
                lib.get_section(),
                lib.get_selected(),
                lib.get_query(),
                lib.get_offset(),
                v.get_title(),
                v.get_playing(),
                v.get_clock(),
                v.get_rate(),
                v.get_decoder(),
                count.get(),
                lib.get_warning()
            ),
        )
        .unwrap();
        let frame = ui.window().take_snapshot().unwrap();
        if tag.starts_with("audio") {
            audio::report(&ui, &dir, &tag, &frame);
        }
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
}

fn review_video(ui: &MainWindow, case: &str) {
    let v = ui.global::<Video>();
    let command = |name: &str, value| v.invoke_command(name.into(), value);
    match case {
        "videoTracks" => {
            use slint::Model;
            assert_eq!(v.get_audio_tracks().row_count(), 2);
            assert_eq!(v.get_subtitles().row_count(), 2);
            let before = v.get_fraction();
            command("audio", 1.);
            command("subtitles", 0.);
            command("subtitles", 1.);
            v.set_info(true);
            let w = ui.as_weak();
            slint::Timer::single_shot(Duration::from_millis(850), move || {
                let ui = w.unwrap();
                let v = ui.global::<Video>();
                let warning = ui.global::<Library>().get_warning();
                assert!(warning.is_empty(), "{warning}");
                assert!(v.get_playing() && v.get_fraction() > before);
                assert_eq!(v.get_audio_index(), 1);
                assert_eq!(v.get_sub_index(), 1);
            });
        }
        "videoClicks" => check_clicks(ui),
        "videoContinue" => {
            ui.invoke_navigate(0);
            ui.global::<Library>().invoke_go("resume".into(), 0);
        }
        "videoFull" => command("fullscreen", 0.),
        "videoHome" => {
            ui.invoke_navigate(0);
            ui.invoke_navigate(2);
        }
        "videoFiles" => command("files", 0.),
        "videoNext" => {
            command("toggle", 0.);
            command("neighbor", 1.);
        }
        "videoResize" => ui.window().set_size(slint::LogicalSize::new(600., 360.)),
        s if s.starts_with("videoPause") => {
            command("toggle", 0.);
            command("seek", 0.45);
            command("rate", 0.5);
            command("step", -1.);
            command("step", 1.);
            command("volume", 0.4);
            command("mute", 0.);
            v.set_info(true);
            v.set_menu(true);
        }
        _ => (),
    }
}

// Exercise the actual hit targets on the default 960 × 575 window.
fn check_clicks(ui: &MainWindow) {
    use slint::platform::{PointerEventButton, WindowEvent};
    for stage in 0..7 {
        let weak = ui.as_weak();
        slint::Timer::single_shot(Duration::from_millis(stage * 500), move || {
            let ui = weak.unwrap();
            let v = ui.global::<Video>();
            let click = |x, y| {
                let position = slint::LogicalPosition::new(x, y);
                let button = PointerEventButton::Left;
                ui.window()
                    .dispatch_event(WindowEvent::PointerPressed { position, button });
                ui.window()
                    .dispatch_event(WindowEvent::PointerReleased { position, button });
            };
            match stage {
                0 => click(480., 225.),
                1 => {
                    assert!(!v.get_playing());
                    click(28., 548.);
                    assert!(v.get_muted());
                    click(90., 548.);
                    assert!(!v.get_muted());
                    click(480., 517.);
                }
                2 => {
                    assert!((v.get_fraction() - 0.5).abs() < 0.01);
                    click(805., 548.);
                    assert!(v.get_menu());
                }
                3 => click(891., 371.),
                4 => {
                    assert_eq!(v.get_rate(), 0.5);
                    click(757., 548.);
                    click(438., 548.);
                }
                5 => {
                    assert_eq!(v.get_rate(), 1.);
                    assert!(v.get_fraction() < 0.5);
                    click(522., 548.);
                    click(892., 548.);
                    assert!(v.get_info());
                }
                _ => {
                    assert!((v.get_fraction() - 0.5).abs() < 0.01);
                    click(480., 548.);
                    assert!(v.get_playing());
                }
            }
        });
    }
}
