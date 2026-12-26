pub(super) mod pointer;
use crate::{Library, MainWindow, Photo};
use slint::{ComponentHandle, Model, Timer};
use std::{
    cell::Cell,
    path::Path,
    time::{Duration, Instant},
};

thread_local! {
    static LAST_INPUT:Cell<Option<Instant>> = const { Cell::new(None) };
}

pub(super) struct Measurements {
    start: Instant,
    last: i32,
}
impl Measurements {
    pub(super) fn new(start: Instant) -> Self {
        Self { start, last: 0 }
    }
    pub(super) fn rendered(&mut self, ui: &MainWindow) {
        let p = ui.global::<Photo>();
        if ui.get_current() != 3
            || p.get_browsing()
            || p.get_loading()
            || p.get_generation() == self.last
            || p.get_frame().size().width == 0
        {
            return;
        }
        self.last = p.get_generation();
        eprintln!(
            "after render id={} file={} cached={} elapsed_ms={:.2}",
            self.last,
            p.get_title(),
            p.get_cached(),
            LAST_INPUT
                .take()
                .unwrap_or(self.start)
                .elapsed()
                .as_secs_f64()
                * 1000.
        );
    }
}

pub(super) fn report(ui: &MainWindow, path: &Path) {
    let p = ui.global::<Photo>();
    std::fs::write(
        path,
        format!(
            "{} {}/{} {:?} zoom={} pan={},{} turns={} cached={} filter={} notice={} files={}",
            p.get_title(),
            p.get_position(),
            p.get_count(),
            p.get_frame().size(),
            p.get_zoom(),
            p.get_pan_x(),
            p.get_pan_y(),
            p.get_turns(),
            p.get_cached(),
            p.get_filter_label(),
            p.get_notice(),
            ui.global::<Library>().get_files().row_count()
        ),
    )
    .unwrap();
}

fn after(ui: &MainWindow, ms: u64, action: impl FnOnce(MainWindow) + 'static) {
    let weak = ui.as_weak();
    Timer::single_shot(Duration::from_millis(ms), move || action(weak.unwrap()));
}

pub(super) fn prepare(ui: &MainWindow, case: &str) -> u64 {
    if case == "photoMatch" {
        ui.window().set_size(slint::PhysicalSize::new(770, 506));
    }
    if case == "photoNarrow" {
        ui.window().set_size(slint::LogicalSize::new(600., 360.));
    }
    let case = case.to_string();
    let delay = match case.as_str() {
        "photoClicks" => 4950,
        "photoStress" | "photoFull" => 4200,
        _ => 2150,
    };
    after(ui, 1050, move |ui| {
        let p = ui.global::<Photo>();
        let cmd = |s: &str, n| p.invoke_command(s.into(), n);
        match case.as_str() {
            "photoPrefsSave" => {
                cmd("clear", 0);
                cmd("edit", 0);
                cmd("check", 2);
                cmd("apply", 0);
                assert_eq!(p.get_count(), 14);
                ui.set_show_options(true);
                after(&ui, 180, |ui| pointer::click(&ui, 561., 190.));
                after(&ui, 360, |ui| pointer::click(&ui, 485., 343.));
                after(&ui, 540, |ui| {
                    assert_eq!(ui.global::<Photo>().get_persistence(), 1)
                });
            }
            "photoPrefsRestore" => {
                assert_eq!(p.get_count(), 14);
                assert_eq!(p.get_persistence(), 1);
            }
            "photoPrefsOverride" => {
                assert_eq!(p.get_count(), 18);
                assert_eq!(p.get_remembered(), 1);
            }
            "photoPrefsGlobal" => {
                assert_eq!(p.get_count(), 14);
                ui.set_show_options(true);
                cmd("persistence", 2);
                cmd("forget", 0);
                assert_eq!(p.get_remembered(), 0);
            }
            "photoPrefsOther" => {
                assert_eq!(p.get_persistence(), 2);
                cmd("files", 0);
                ui.global::<Library>().invoke_go("folder".into(), 0);
                after(&ui, 480, |ui| {
                    let p = ui.global::<Photo>();
                    assert_eq!(ui.global::<Library>().get_files().row_count(), 1);
                    assert_eq!(p.get_files_filter(), "JPEG only");
                    assert_eq!(p.get_count(), 14);
                    ui.set_show_options(true);
                    p.invoke_command("persistence".into(), 0);
                });
            }
            "photoPrefsReset" => {
                assert_eq!(p.get_count(), 18);
                assert_eq!(p.get_persistence(), 0);
            }
            "photoClicks" => pointer::exercise(&ui),
            "photoSettings" => {
                ui.set_show_options(true);
                after(&ui, 180, |ui| pointer::click(&ui, 561., 190.));
            }
            "photoInfo" => p.set_info(true),
            "photoFull" => cmd("fullscreen", 0),
            "photoOptions" => ui.set_show_options(true),
            "photoRotate" => p.invoke_rotate(),
            "photoMenu" => {
                cmd("edit", 0);
                cmd("check", 2);
            }
            "photoFilter" | "photoNarrow" | "photoFiles" | "photoEmpty" | "photoReturn" => {
                cmd("edit", 0);
                cmd("check", 2);
                assert_eq!(p.get_matching(), 14);
                if case == "photoEmpty" {
                    cmd("mode", 1);
                    for i in [0, 1, 3, 4] {
                        cmd("check", i);
                    }
                    assert_eq!(p.get_matching(), 0);
                }
                cmd("apply", 0);
                if case == "photoFiles" {
                    cmd("files", 0);
                    let lib = ui.global::<Library>();
                    assert_eq!(lib.get_files().row_count(), 14);
                    lib.invoke_search("03".into());
                    assert_eq!(lib.get_files().row_count(), 0);
                    lib.invoke_search("05".into());
                    assert_eq!(lib.get_files().row_count(), 1);
                    assert_eq!(p.get_count(), 14);
                }
                if case == "photoReturn" {
                    p.invoke_actual();
                    p.set_pan_x(54.);
                    ui.invoke_navigate(0);
                    ui.invoke_navigate(3);
                    assert_eq!(p.get_zoom(), 1.);
                    assert_eq!(p.get_pan_x(), 54.);
                    assert_eq!(p.get_count(), 14);
                }
            }
            "photoStress" => {
                for (i, n) in [1, -1, 1].into_iter().enumerate() {
                    after(&ui, 300 * i as u64, move |ui| {
                        LAST_INPUT.set(Some(Instant::now()));
                        ui.global::<Photo>().invoke_command("next".into(), n);
                    });
                }
                for i in 0..15 {
                    after(&ui, 950 + i * 18, move |ui| {
                        LAST_INPUT.set(Some(Instant::now()));
                        ui.global::<Photo>().invoke_command("next".into(), 1);
                    });
                }
                after(&ui, 2800, |ui| {
                    let p = ui.global::<Photo>();
                    assert_eq!(p.get_title(), "20.jpg");
                    assert_eq!(p.get_frame().size().width, 6000);
                    assert_eq!(p.get_position(), 18);
                });
            }
            _ => {}
        }
    });
    delay
}
