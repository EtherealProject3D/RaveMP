//! Click real popup rows at the default 960 × 575 logical size. Calling the
//! models directly misses callbacks lost when a popup closes.
use super::photos::pointer::click;
use crate::{Audio, Equalizer, MainWindow, Settings, Video};
use slint::{ComponentHandle, Model, Timer};
use std::time::{Duration, Instant};

fn after(ui: &MainWindow, ms: u64, action: impl FnOnce(&MainWindow) + 'static) {
    let weak = ui.as_weak();
    Timer::single_shot(Duration::from_millis(ms), move || action(&weak.unwrap()));
}

// Schedule each input relative to the preceding one so a slow initial render
// cannot run the assertions before the popup has received its second click.
fn choose(ui: &MainWindow, x: f32, y: f32, index: u32, next: impl FnOnce(&MainWindow) + 'static) {
    after(ui, 250, move |ui| {
        click(ui, x, y);
        after(ui, 130, move |ui| {
            click(ui, x, y + 35. + index as f32 * 31.);
            after(ui, 300, next);
        });
    });
}

pub fn options(ui: &MainWindow, finish: impl FnOnce(&MainWindow) + 'static) {
    let o = ui.global::<Settings>();
    o.invoke_command("open".into(), 0);
    o.set_page(1);
    o.invoke_command("reset".into(), 0);
    choose(ui, 690., 313., 1, move |ui| {
        assert!(
            ui.global::<Settings>()
                .get_folders()
                .row_data(2)
                .unwrap()
                .last
        );
        choose(ui, 845., 313., 2, move |ui| {
            let o = ui.global::<Settings>();
            assert_eq!(o.get_folders().row_data(2).unwrap().view, 2);
            o.set_page(2);
            o.invoke_command("reset".into(), 0);
            choose(ui, 830., 273., 1, move |ui| {
                assert!(ui.global::<Settings>().get_wrap());
                finish(ui);
            });
        });
    });
}

pub fn scale(ui: &MainWindow, finish: impl FnOnce(&MainWindow) + 'static) {
    let o = ui.global::<Settings>();
    o.invoke_command("open".into(), 0);
    o.set_page(0);
    o.invoke_command("reset".into(), 0);
    choose(ui, 550., 120., 3, move |ui| {
        let o = ui.global::<Settings>();
        assert_eq!(o.get_scale_index(), 3);
        click(ui, 95., 252.);
        assert_eq!(o.get_page(), 4);
        o.invoke_command("reset".into(), 0);
        after(ui, 250, move |ui| {
            let o = ui.global::<Settings>();
            assert!(o.get_automatic() && !o.get_previews());
            click(ui, 910., 383.);
            click(ui, 910., 425.);
            assert!(!o.get_automatic() && o.get_previews());
            o.invoke_command("apply".into(), 0);
            o.invoke_command("open".into(), 0);
            assert_eq!(o.get_scale_index(), 3);
            assert!(!o.get_automatic() && o.get_previews());
            o.set_page(4);
            assert_eq!(
                ui.global::<crate::Updates>().get_version(),
                env!("CARGO_PKG_VERSION")
            );
            finish(ui);
        });
    });
}

pub fn audio(ui: &MainWindow, finish: impl FnOnce(&MainWindow) + 'static) {
    let a = ui.global::<Audio>();
    let generation = a.get_generation();
    a.invoke_command("queue".into(), 0.);
    let eq = ui.global::<Equalizer>();
    eq.set_visible(true);
    eq.invoke_change(-1, 0);
    choose(ui, 690., 118., 1, move |ui| {
        let eq = ui.global::<Equalizer>();
        assert_eq!(eq.get_preset(), 1);
        assert_eq!(eq.get_levels().row_data(0), Some(5));
        ui.global::<Audio>().invoke_command("compact".into(), 0.);
        choose(ui, 86., 223., 2, move |ui| {
            let eq = ui.global::<Equalizer>();
            assert_eq!(eq.get_preset(), 2);
            assert_eq!(eq.get_levels().row_data(0), Some(-5));
            let a = ui.global::<Audio>();
            assert!(a.get_compact() && a.get_playing() && !a.get_failed());
            assert_eq!(a.get_generation(), generation);
            finish(ui);
        });
    });
}

pub fn video(ui: &MainWindow, finish: impl FnOnce(&MainWindow) + 'static) {
    wait_for_tracks(ui, Instant::now(), finish);
}

fn wait_for_tracks(ui: &MainWindow, start: Instant, finish: impl FnOnce(&MainWindow) + 'static) {
    let v = ui.global::<Video>();
    if v.get_audio_tracks().row_count() != 2 || v.get_subtitles().row_count() != 2 {
        assert!(
            start.elapsed().as_secs() < 12,
            "Expected two audio tracks and one subtitle stream"
        );
        after(ui, 100, move |ui| wait_for_tracks(ui, start, finish));
        return;
    }
    assert_eq!(v.get_audio_index(), 0);
    assert_eq!(v.get_sub_index(), 1);
    if v.get_playing() {
        v.invoke_command("toggle".into(), 0.);
    }
    v.set_info(true);
    track(ui, 100., 1, move |ui| {
        track(ui, 320., 0, move |ui| {
            track(ui, 320., 1, finish);
        });
    });
}

// Stream changes complete on the video worker. Require each transition to
// arrive before sending the next click, including under concurrent GPU load.
fn track(ui: &MainWindow, x: f32, index: u32, next: impl FnOnce(&MainWindow) + 'static) {
    choose(ui, x, 137., index, move |ui| {
        wait_for_selection(ui, index as i32, Instant::now(), next);
    });
}

fn wait_for_selection(
    ui: &MainWindow,
    sub: i32,
    start: Instant,
    next: impl FnOnce(&MainWindow) + 'static,
) {
    let v = ui.global::<Video>();
    let warning = ui.global::<crate::Library>().get_warning();
    assert!(warning.is_empty(), "{warning}");
    if (v.get_audio_index(), v.get_sub_index()) == (1, sub) {
        assert!(!v.get_playing());
        next(ui);
    } else {
        assert!(start.elapsed().as_secs() < 4, "Track switch did not finish");
        after(ui, 50, move |ui| wait_for_selection(ui, sub, start, next));
    }
}
