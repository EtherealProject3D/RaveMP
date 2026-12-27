mod playlists;
use super::photos::pointer::click;
use crate::{Audio, Library, MainWindow};
use slint::{ComponentHandle, Model, Rgba8Pixel, SharedPixelBuffer, Timer, VecModel};
use std::{
    path::Path,
    rc::Rc,
    time::{Duration, Instant},
};

fn after(ui: &MainWindow, ms: u64, action: impl FnOnce(MainWindow) + 'static) {
    let weak = ui.as_weak();
    Timer::single_shot(Duration::from_millis(ms), move || action(weak.unwrap()));
}

// A cold plugin registry may take several seconds on a portable build.
pub(super) fn start(
    ui: &MainWindow,
    case: String,
    capture: impl FnOnce(&MainWindow, u64) + 'static,
) {
    ui.global::<Audio>().set_muted(true);
    wait_for_track(ui, case == "audioMixed", Instant::now(), move |ui| {
        if case == "audioPlaylistScale" {
            let a = ui.global::<Audio>();
            let generation = a.get_generation();
            let position = a.get_position();
            let tracks = a.get_tracks();
            assert_eq!(tracks.row_count(), 3);
            assert_eq!(tracks.row_data(0).unwrap(), "01.flac");
            assert_eq!(tracks.row_data(1).unwrap(), "05.wav");
            assert_eq!(tracks.row_data(2).unwrap(), "01.flac");
            let settings = ui.global::<crate::Settings>();
            settings.invoke_command("open".into(), 0);
            settings.set_page(0);
            settings.set_scale_index(4);
            settings.invoke_command("apply".into(), 0);
            after(ui, 650, move |ui| {
                assert_eq!(ui.window().scale_factor(), 1.5);
                let a = ui.global::<Audio>();
                assert!(a.get_position() > position && a.get_playing());
                assert_eq!(a.get_generation(), generation);
                a.invoke_command("compact".into(), 0.);
                after(&ui, 400, move |ui| {
                    let a = ui.global::<Audio>();
                    assert_eq!(a.get_generation(), generation);
                    assert!(a.get_compact() && a.get_playing());
                    assert_eq!(ui.window().size().width, 720);
                    capture(&ui, 150);
                });
            });
        } else if case == "audioDropdowns" {
            super::dropdowns::audio(ui, move |ui| capture(ui, 150));
        } else {
            capture(ui, prepare(ui, &case));
        }
    });
}

fn wait_for_track(
    ui: &MainWindow,
    mixed: bool,
    start: Instant,
    ready: impl FnOnce(&MainWindow) + 'static,
) {
    after(ui, 50, move |ui| {
        let a = ui.global::<Audio>();
        let lib = ui.global::<Library>();
        assert!(
            start.elapsed().as_secs() < 12 && !a.get_failed(),
            "Audio startup failed: {}",
            lib.get_warning()
        );
        if a.get_position() > 0. {
            eprintln!("Playback detected after {}ms", start.elapsed().as_millis());
            ready(&ui);
            return;
        }
        if mixed && !lib.get_busy() && lib.get_files().row_count() == 4 {
            lib.invoke_go("file".into(), 0);
            wait_for_track(&ui, false, start, ready);
        } else {
            wait_for_track(&ui, mixed, start, ready);
        }
    });
}

fn prepare(ui: &MainWindow, case: &str) -> u64 {
    if case == "audioSoak" {
        let generation = ui.global::<Audio>().get_generation();
        for n in 1..=18 {
            after(ui, n * 10000, move |ui| {
                let a = ui.global::<Audio>();
                assert!(a.get_playing() && !a.get_failed());
                assert_eq!(a.get_generation(), generation);
                let drift = (a.get_position() - (n * 10000) as f32).abs();
                eprintln!("sample {n} clock {} drift {drift}", a.get_elapsed());
                assert!(drift < 2000.);
                if n % 3 == 0 {
                    a.invoke_command("compact".into(), 0.);
                }
            });
        }
        return 181000;
    }
    if case == "audioMixed" {
        mixed(ui);
        return 6400;
    }
    if case.starts_with("audioEQ") {
        let a = ui.global::<Audio>();
        let eq = ui.global::<crate::Equalizer>();
        a.invoke_command("queue".into(), 0.);
        eq.set_visible(true);
        eq.invoke_change(-1, 4);
        assert_eq!(eq.get_levels().row_data(0), Some(4));
        eq.invoke_change(-2, 0);
        assert!(!eq.get_active());
        eq.invoke_change(0, 6);
        eq.invoke_change(-1, 0);
        eq.invoke_change(-1, 5);
        assert_eq!(eq.get_levels().row_data(0), Some(6));
        assert!(eq.get_active());
        let generation = a.get_generation();
        if case.contains("Mini") {
            a.invoke_command("compact".into(), 0.);
        }
        after(ui, 450, move |ui| {
            let a = ui.global::<Audio>();
            assert_eq!(a.get_generation(), generation);
            assert!(a.get_playing() && !a.get_failed());
        });
        return 1000;
    }
    if case == "audioMissing" {
        return playlists::missing(ui);
    }
    if case.contains("Wide") {
        ui.window().set_size(slint::LogicalSize::new(1336., 750.));
    }
    if case == "audioWideDrag" {
        return playlists::drag(ui);
    }
    if case.starts_with("audioSaved") {
        return playlists::exercise(ui, case);
    }
    let tag = case.to_string();
    if tag == "audioContinuity" {
        continuity(ui);
        return 5700;
    }
    if tag == "audioTransitions" {
        transitions(ui);
        return 5750;
    }
    if tag == "audioClicks" {
        clicks(ui);
        return 4850;
    }
    after(ui, 900, move |ui| {
        let a = ui.global::<Audio>();
        assert!(a.get_loaded());
        let cmd = |name: &str| a.invoke_command(name.into(), 0.);
        if tag.starts_with("audioReference") {
            cmd("toggle");
            a.set_generation(a.get_generation() + 1);
            a.set_playing(true);
            a.set_previous(true);
            a.set_elapsed("01:28".into());
            a.set_position(88000.);
            a.set_muted(false);
            a.set_volume(0.67);
            a.set_details("44.1 kHz   ·   Stereo".into());
            let art = reference().crop_imm(144, 203, 246, 233).to_rgba8();
            a.set_cover(slint::Image::from_rgba8(
                SharedPixelBuffer::clone_from_slice(art.as_raw(), 246, 233),
            ));
            let bars: Vec<_> = [
                2, 3, 5, 7, 9, 7, 6, 4, 3, 3, 5, 7, 10, 12, 10, 8, 6, 5, 3, 2, 2,
            ]
            .map(|n| n as f32 / 12.)
            .into();
            a.set_bands(Rc::new(VecModel::from(bars)).into());
        }
        if tag.contains("Compact") || (tag.starts_with("audioReference") && !tag.contains("Full")) {
            cmd("compact");
        }
        if tag.contains("List") {
            playlists::preview(&ui, &tag);
        } else if tag.contains("Queue") {
            cmd("queue");
        }
        if tag.contains("Files") {
            cmd("files");
        }
        if tag.contains("Menu") {
            a.set_menu(true);
        }
        if tag.contains("Long") {
            a.set_title("A deliberately long title with several sections, an alternate version and an extended ending".into());
            a.set_artist("A deliberately long list of performers and contributors".into());
            a.set_album(
                "This album name will take up more space than expected in either layout".into(),
            );
        }
        if tag.contains("Narrow") {
            ui.window().set_size(slint::LogicalSize::new(600., 360.));
        }
    });
    1750
}

fn reference() -> image::DynamicImage {
    image::open("Branding/Interface-Mockups/Screens/B-Motion-Compact-Audio.png").unwrap()
}

pub(super) fn report(
    ui: &MainWindow,
    dir: &Path,
    tag: &str,
    frame: &SharedPixelBuffer<Rgba8Pixel>,
) {
    let a = ui.global::<Audio>();
    let result = format!(
        "{}x{} {} · {} · {} playing={} gen={} at={}/{} queue={} index={} muted={} warning={}",
        frame.width(),
        frame.height(),
        a.get_title(),
        a.get_artist(),
        a.get_details(),
        a.get_playing(),
        a.get_generation(),
        a.get_position(),
        a.get_duration(),
        a.get_tracks().row_count(),
        a.get_index(),
        a.get_muted(),
        ui.global::<Library>().get_warning()
    );
    std::fs::write(dir.join(format!("{tag}.audio")), result).unwrap();
    if tag.starts_with("audioReference") && !tag.contains("Full") {
        let mut overlay = reference()
            .crop_imm(96, 82, 1850, 580)
            .resize_exact(
                frame.width(),
                frame.height(),
                image::imageops::FilterType::Lanczos3,
            )
            .to_rgba8();
        overlay
            .save(dir.join(format!("{tag}-expected.png")))
            .unwrap();
        for (x, y) in overlay.as_mut().iter_mut().zip(frame.as_bytes()) {
            *x = x.midpoint(*y);
        }
        overlay
            .save(dir.join(format!("{tag}-overlay.png")))
            .unwrap();
    }
}

fn continuity(ui: &MainWindow) {
    after(ui, 900, |ui| {
        let a = ui.global::<Audio>();
        assert!(a.get_playing() && a.get_position() > 0.);
        a.invoke_command("shuffle".into(), 0.);
        a.invoke_command("repeat".into(), 0.);
        a.invoke_command("volume".into(), 0.42);
        let start = Instant::now();
        let pos = a.get_position();
        let size = ui.window().size();
        let id = a.get_generation();
        let tracks = a.get_tracks().iter().collect::<Vec<_>>();
        let last = Rc::new(std::cell::Cell::new(pos));
        let paused = Rc::new(std::cell::Cell::new(0.));
        for i in 1..=44 {
            let last = last.clone();
            let paused = paused.clone();
            let tracks = tracks.clone();
            after(&ui, i * 100, move |ui| {
                let a = ui.global::<Audio>();
                let cmd = |name: &str| a.invoke_command(name.into(), 0.);
                assert_eq!(id, a.get_generation());
                assert!(
                    a.get_shuffle()
                        && a.get_repeat() == 1
                        && a.get_muted()
                        && a.get_volume() == 0.42
                );
                assert_eq!(tracks, a.get_tracks().iter().collect::<Vec<_>>());
                let now = a.get_position();
                if i <= 24 {
                    assert!(a.get_playing() && now >= last.get());
                    let drift = now - pos - start.elapsed().as_millis() as f32;
                    eprintln!(
                        "sample {i} delta={}ms drift={drift}ms",
                        now - last.replace(now)
                    );
                    assert!(drift.abs() < 200.);
                    if i % 3 == 0 {
                        cmd("compact");
                    }
                }
                match i {
                    26 => {
                        assert_eq!(size, ui.window().size());
                        cmd("toggle");
                    }
                    29 => {
                        paused.set(now);
                        cmd("compact");
                    }
                    31 => {
                        assert_eq!(paused.get(), now);
                        cmd("compact");
                    }
                    33 => {
                        assert_eq!(paused.get(), now);
                        cmd("toggle");
                    }
                    35 => cmd("compact"),
                    37 => ui.invoke_navigate(0),
                    40 => {
                        assert!(!a.get_playing() && !a.get_compact());
                        paused.set(now);
                        ui.invoke_navigate(1);
                    }
                    44 => {
                        assert_eq!(paused.get(), now);
                        assert!(!a.get_playing());
                        assert_eq!(size, ui.window().size());
                        eprintln!("Returned paused at {now}ms");
                    }
                    _ => {}
                }
            });
        }
    });
}

fn clicks(ui: &MainWindow) {
    for i in 0..19 {
        after(ui, 900 + i * 195, move |ui| {
            let a = ui.global::<Audio>();
            let press = |x, y| click(&ui, x, y);
            match i {
                0 => press(932., 66.),
                1 => {
                    assert!(a.get_compact());
                    press(85., 126.);
                }
                2 => {
                    assert!(!a.get_playing());
                    press(240., 103.);
                }
                3 => {
                    assert!((a.get_position() - 136000.).abs() < 100.);
                    press(266., 126.);
                }
                4 => {
                    assert!((a.get_volume() - 0.51).abs() < 0.02);
                    press(364., 126.);
                }
                5 => {
                    assert!(a.get_shuffle());
                    press(364., 126.);
                    press(407., 126.);
                }
                6 => {
                    assert_eq!(a.get_repeat(), 1);
                    press(452., 126.);
                }
                7 => {
                    assert!(a.get_queue());
                    press(56., 427.);
                }
                8 => {
                    assert!(a.get_files());
                    press(186., 215.);
                }
                9 => {
                    assert_eq!(a.get_tracks().row_count(), 10);
                    press(452., 126.);
                }
                10 => {
                    assert!(a.get_queue());
                    press(100., 271.);
                }
                11 => {
                    assert_eq!(a.get_index(), 1);
                    assert!(a.get_playing());
                    press(452., 126.);
                }
                12 => {
                    assert!(!a.get_queue());
                    press(35., 126.);
                }
                13 => {
                    assert_eq!(a.get_index(), 0);
                    press(136., 126.);
                }
                14 => {
                    assert_eq!(a.get_index(), 1);
                    press(50., 12.);
                }
                15 => {
                    assert!(a.get_menu());
                    press(416., 60.);
                }
                16 => {
                    assert!(!a.get_spectrum());
                    press(405., 12.);
                }
                17 => {
                    assert!(!a.get_compact());
                    press(480., 542.);
                }
                _ => assert!(!a.get_playing()),
            }
        });
    }
}
fn transitions(ui: &MainWindow) {
    for i in 0..12 {
        after(ui, 900 + i * 395, move |ui| {
            let a = ui.global::<Audio>();
            let cmd = |name: &str, x| a.invoke_command(name.into(), x);
            match i {
                0 => cmd("seek", 0.9998),
                1 => {
                    assert_eq!(a.get_index(), 1);
                    cmd("repeat", 0.);
                    cmd("repeat", 0.);
                }
                2 => cmd("seek", 0.99),
                3 => {
                    assert!(a.get_playing() && a.get_index() == 1 && a.get_position() < 800.);
                    cmd("repeat", 0.);
                    cmd("choose", 8.);
                }
                4 => {
                    assert!(a.get_failed());
                    cmd("choose", 0.);
                }
                5 => {
                    assert!(!a.get_failed() && a.get_playing());
                    cmd("queue", 0.);
                    cmd("dock", 0.);
                    cmd("down", 0.);
                }
                6 => {
                    assert_eq!(a.get_index(), 1);
                    cmd("remove", 0.);
                    cmd("dock", 0.);
                    cmd("compact", 0.);
                }
                7 => {
                    assert_eq!(a.get_index(), 0);
                    assert!(a.get_queue() && a.get_compact());
                    click(&ui, 376., 12.);
                }
                8 => {
                    assert!(ui.get_pinned());
                    click(&ui, 376., 12.);
                    click(&ui, 50., 12.);
                }
                9 => {
                    assert!(!ui.get_pinned());
                    click(&ui, 40., 60.);
                }
                10 => {
                    assert_eq!(ui.get_current(), 0);
                    assert!(!a.get_playing());
                    ui.global::<Library>().invoke_go("resume".into(), 0);
                }
                _ => {
                    assert!(ui.get_current() == 1 && !a.get_playing() && !a.get_compact());
                    cmd("close", 0.);
                    assert!(!a.get_loaded());
                }
            }
        });
    }
}
fn mixed(ui: &MainWindow) {
    use crate::{Photo, Video};
    let size = ui.window().size();
    after(ui, 1650, |ui| {
        let a = ui.global::<Audio>();
        assert!(a.get_playing() && a.get_position() > 0.);
        assert_eq!(a.get_tracks().row_count(), 2);
        a.invoke_command("compact".into(), 0.);
    });
    after(ui, 2000, |ui| {
        ui.invoke_navigate(0);
        ui.global::<Library>().invoke_go("file".into(), 1);
    });
    after(ui, 3250, move |ui| {
        let v = ui.global::<Video>();
        let a = ui.global::<Audio>();
        assert!(!a.get_playing() && !a.get_compact());
        assert!(v.get_playing() && v.get_fraction() > 0.);
        let pos = a.get_position();
        assert_eq!(size, ui.window().size());
        ui.invoke_navigate(0);
        ui.global::<Library>().invoke_go("file".into(), 2);
        after(&ui, 850, move |ui| {
            let p = ui.global::<Photo>();
            let v = ui.global::<Video>();
            assert!(p.get_frame().size().width > 0 && !v.get_playing());
            let video = v.get_fraction();
            p.set_zoom(2.);
            ui.invoke_navigate(0);
            ui.invoke_navigate(1);
            after(&ui, 800, move |ui| {
                let a = ui.global::<Audio>();
                assert_eq!(pos, a.get_position());
                assert!(!a.get_playing());
                assert_eq!(a.get_tracks().row_count(), 2);
                ui.invoke_navigate(2);
                let v = ui.global::<Video>();
                assert_eq!(v.get_fraction(), video);
                assert!(!v.get_playing());
                ui.invoke_navigate(3);
                assert_eq!(ui.global::<Photo>().get_zoom(), 2.);
                assert_eq!(size, ui.window().size());
                eprintln!("Audio {pos}ms, video {video}, image zoom 2x, size {size:?}");
                ui.invoke_navigate(1);
            });
        });
    });
}
