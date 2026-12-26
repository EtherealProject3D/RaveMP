use super::{after, click};
use crate::{Audio, Library, Lists, MainWindow, Sheet};
use slint::{ComponentHandle, Model};

pub(super) fn preview(ui: &MainWindow, tag: &str) {
    let a = ui.global::<Audio>();
    let p = ui.global::<Lists>();
    if tag.contains("Left") {
        a.set_left(true);
    }
    while a.get_tracks().row_count() > 5 {
        a.invoke_command("remove".into(), 5.);
    }
    p.invoke_command("show".into(), 0);
    if tag.contains("Form") || p.get_names().row_count() == 0 {
        p.invoke_command("new".into(), 0);
        p.set_draft("Night Drive".into());
        if !tag.contains("Form") {
            p.invoke_command("submit".into(), 0);
        }
    } else {
        p.invoke_command("select".into(), 0);
    }
    if tag.contains("Menu") {
        p.set_menu(true);
    }
}

pub(super) fn exercise(ui: &MainWindow, case: &str) -> u64 {
    let reload = case.contains("Reload");
    let a = ui.global::<Audio>();
    let original = a.get_generation();
    if reload {
        a.invoke_command("close".into(), 0.);
        ui.global::<Lists>().invoke_command("show".into(), 0);
        after(ui, 400, |ui| {
            let p = ui.global::<Lists>();
            assert_eq!(p.get_names().row_count(), 2);
            assert_eq!(p.get_counts().row_data(0), Some(0));
            assert_eq!(p.get_counts().row_data(1), Some(10));
            p.invoke_command("select".into(), 1);
            assert_eq!(p.get_songs().row_data(0).unwrap().title, "03");
            p.invoke_command("play".into(), 0);
        });
        after(ui, 1250, |ui| {
            let a = ui.global::<Audio>();
            let p = ui.global::<Lists>();
            assert!(a.get_playing() && a.get_position() > 0.);
            assert_eq!(a.get_tracks().row_count(), 10);
            p.invoke_command("remove".into(), 0);
            assert_eq!(p.get_songs().row_count(), 9);
            assert_eq!(a.get_tracks().row_count(), 10);
            a.invoke_command("shuffle".into(), 0.);
            p.invoke_command("delete".into(), 0);
            p.invoke_command("cancel".into(), 0);
            assert_eq!(p.get_names().row_count(), 2);
            p.invoke_command("delete".into(), 0);
            p.invoke_command("confirm".into(), 0);
            assert_eq!(p.get_names().row_count(), 1);
            p.invoke_command("select".into(), 0);
            p.invoke_command("delete".into(), 0);
            p.invoke_command("confirm".into(), 0);
            assert_eq!(p.get_names().row_count(), 0);
            assert!(a.get_playing());
        });
        return 2000;
    }
    for step in 0..17 {
        after(ui, 300 + step * 220, move |ui| {
            let a = ui.global::<Audio>();
            let p = ui.global::<Lists>();
            let cmd = |s: &str, n| p.invoke_command(s.into(), n);
            let press = |x, y| click(&ui, x, y);
            assert_eq!(original, a.get_generation());
            assert!(a.get_playing() && !p.get_unsaved());
            eprintln!(
                "step {step} page {:?} size {:?}",
                p.get_page(),
                ui.window().size()
            );
            match step {
                0 => {
                    while p.get_names().row_count() > 0 {
                        cmd("select", 0);
                        cmd("delete", 0);
                        cmd("confirm", 0);
                    }
                    press(882., 542.);
                }
                1 => {
                    assert!(a.get_queue());
                    press(731., 69.);
                }
                2 => {
                    assert!(p.get_playlists());
                    press(665., 110.);
                }
                3 => {
                    assert_eq!(p.get_page(), Sheet::Create);
                    p.set_draft("Empty".into());
                    a.invoke_command("compact".into(), 0.);
                }
                4 => {
                    assert_eq!(p.get_draft(), "Empty");
                    press(28., 295.);
                }
                5 => {
                    assert!(!p.get_include());
                    press(380., 402.);
                }
                6 => {
                    assert_eq!(p.get_names().row_count(), 1);
                    assert_eq!(p.get_songs().row_count(), 0);
                    press(41., 174.);
                }
                7 => {
                    assert!(!p.get_playlists());
                    press(390., 426.);
                }
                8 => {
                    assert_eq!(p.get_page(), Sheet::Create);
                    p.set_draft("Night".into());
                    cmd("submit", 0);
                    assert_eq!(p.get_songs().row_count(), 9);
                }
                9 => {
                    cmd("rename", 0);
                    p.set_draft("Empty".into());
                    cmd("submit", 0);
                    assert!(!p.get_error().is_empty());
                    p.set_draft("Night Drive".into());
                    cmd("submit", 0);
                    p.invoke_reorder(1, 0);
                }
                10 => {
                    assert_eq!(p.get_songs().row_data(0).unwrap().title, "03");
                    a.invoke_command("files".into(), 0.);
                }
                11 => {
                    let lib = ui.global::<Library>();
                    lib.invoke_go("folder".into(), 0);
                }
                12 => {
                    assert_eq!(ui.global::<Library>().get_files().row_count(), 2);
                    p.invoke_mark(0, false, false);
                    p.invoke_mark(1, true, false);
                    assert_eq!(p.get_selection_count(), 2);
                    cmd("from-files", 0);
                }
                13 => {
                    assert_eq!(p.get_page(), Sheet::Picker);
                    cmd("select", 1);
                    assert_eq!(p.get_songs().row_count(), 11);
                    cmd("remove", 10);
                }
                14 => {
                    assert_eq!(p.get_songs().row_count(), 10);
                    cmd("append", 0);
                }
                15 => {
                    assert_eq!(a.get_tracks().row_count(), 19);
                    a.invoke_command("remove".into(), 1.);
                    cmd("show", 0);
                }
                _ => {
                    assert_eq!(p.get_songs().row_count(), 10);
                    assert_eq!(p.get_names().row_count(), 2);
                }
            }
        });
    }
    4400
}
pub(super) fn drag(ui: &MainWindow) -> u64 {
    use slint::{
        LogicalPosition,
        platform::{PointerEventButton, WindowEvent},
    };
    let original = ui.global::<Audio>().get_generation();
    for i in 0..10 {
        after(ui, 300 + i * 220, move |ui| {
            let a = ui.global::<Audio>();
            let p = ui.global::<Lists>();
            let drag = |x, y, tx, ty| {
                let button = PointerEventButton::Left;
                let position = LogicalPosition::new(x, y);
                ui.window()
                    .dispatch_event(WindowEvent::PointerMoved { position });
                ui.window()
                    .dispatch_event(WindowEvent::PointerPressed { position, button });
                let position = LogicalPosition::new(tx, ty);
                ui.window()
                    .dispatch_event(WindowEvent::PointerMoved { position });
                ui.window()
                    .dispatch_event(WindowEvent::PointerReleased { position, button });
            };
            let cmd = |s: &str, n| p.invoke_command(s.into(), n);
            assert!(a.get_playing() && a.get_generation() == original);
            eprintln!(
                "step {i}: {} list items. dual={} files={} panel={} bounds {}..{}",
                p.get_songs().row_count(),
                p.get_dual(),
                a.get_files(),
                a.get_queue(),
                p.get_panel_start(),
                p.get_panel_end()
            );
            match i {
                0 => {
                    while p.get_names().row_count() > 0 {
                        cmd("select", 0);
                        cmd("delete", 0);
                        cmd("confirm", 0);
                    }
                    if !a.get_left() {
                        a.invoke_command("dock".into(), 0.);
                    }
                    cmd("show", 0);
                    cmd("new", 0);
                    p.set_draft("Drag test".into());
                    p.set_include(false);
                    cmd("submit", 0);
                }
                1 => a.invoke_command("files".into(), 0.),
                2 => {
                    assert!(a.get_files() && a.get_queue());
                    drag(1080., 180., 182., 304.);
                }
                3 => {
                    assert_eq!(p.get_songs().row_count(), 1);
                    drag(1080., 212., 182., 304.);
                }
                4 => {
                    assert_eq!(p.get_songs().row_count(), 2);
                    drag(22., 253., 22., 301.);
                }
                5 => {
                    assert_eq!(p.get_songs().row_data(0).unwrap().title, "05");
                    a.invoke_command("dock".into(), 0.);
                }
                6 => {
                    assert!(!a.get_left());
                    drag(238., 244., 1080., 300.);
                }
                7 => {
                    assert_eq!(p.get_songs().row_count(), 3);
                    a.invoke_command("compact".into(), 0.);
                }
                8 => {
                    assert!(a.get_compact() && a.get_queue());
                    a.invoke_command("compact".into(), 0.);
                }
                _ => {
                    assert!(a.get_queue() && a.get_files());
                }
            }
        });
    }
    2750
}

pub(super) fn missing(ui: &MainWindow) -> u64 {
    let p = ui.global::<Lists>();
    p.invoke_command("show".into(), 0);
    p.invoke_command("select".into(), 0);
    after(ui, 450, |ui| {
        let p = ui.global::<Lists>();
        assert_eq!(p.get_missing().row_data(0), Some(true));
        assert_eq!(p.get_missing().row_data(1), Some(false));
        p.invoke_command("play".into(), 0);
    });
    after(ui, 1200, |ui| {
        let a = ui.global::<Audio>();
        assert!(a.get_playing() && a.get_position() > 0.);
        assert_eq!(a.get_tracks().row_count(), 1);
        assert_eq!(a.get_tracks().row_data(0).unwrap(), "03.mp3");
        assert_eq!(ui.global::<Lists>().get_songs().row_count(), 2);
    });
    1650
}
