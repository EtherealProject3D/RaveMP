use crate::{Library, MainWindow, Settings};
use slint::{ComponentHandle, Model, Timer};
use std::time::Duration;

pub fn run(ui: &MainWindow, tag: &str) {
    let o = ui.global::<Settings>();
    o.invoke_command("open".into(), 0);
    match tag {
        "settingsAbout" => o.set_page(4),
        "settingsGeneral" => o.set_page(0),
        "settingsGeneralSmall" => {
            o.set_page(0);
            ui.window().set_size(slint::LogicalSize::new(600., 360.));
        }
        "settingsAboutSmall" => {
            o.set_page(4);
            ui.window().set_size(slint::LogicalSize::new(600., 360.));
        }
        "settingsScaleReload" => {
            assert_eq!(o.get_scale_index(), 3);
            assert!(!o.get_automatic() && o.get_previews());
            o.set_page(0);
            o.invoke_command("reset".into(), 0);
            o.invoke_command("cancel".into(), 0);
            o.invoke_command("open".into(), 0);
            assert_eq!(o.get_scale_index(), 3);
        }
        "settingsRuntime" => {
            let weak = ui.as_weak();
            Timer::single_shot(Duration::from_millis(930), move || {
                let ui = weak.unwrap();
                let o = ui.global::<Settings>();
                let k = ui.global::<crate::Keys>();
                let p = ui.global::<crate::Photo>();
                let n = k
                    .get_rows()
                    .iter()
                    .position(|r| r.view == 3 && r.name == "File info")
                    .unwrap();
                k.set_capture(n as i32 * 2 + 1);
                k.invoke_assign("Right click".into(), false);
                let folders = o.get_folders();
                let mut images = folders.row_data(2).unwrap();
                images.last = true;
                folders.set_row_data(2, images);
                o.invoke_command("apply".into(), 0);
                assert!(p.get_loaded());
                let old = p.get_info();
                k.invoke_surface("Right click".into());
                assert_ne!(p.get_info(), old);
                k.invoke_surface("Right click".into());
                assert_eq!(p.get_info(), old);
            });
        }
        "settingsSave" => {
            let rows = o.get_folders();
            let mut row = rows.row_data(1).unwrap();
            row.path = std::path::absolute("target/video-check")
                .unwrap()
                .to_string_lossy()
                .as_ref()
                .into();
            row.view = 1;
            row.last = false;
            rows.set_row_data(1, row);
            o.set_page(3);
            o.invoke_command("reset".into(), 0);
            let k = ui.global::<crate::Keys>();
            k.set_capture(0);
            k.invoke_assign("Right".into(), false);
            assert!(!k.get_conflict().is_empty());
            k.invoke_assign("Right".into(), true);
            assert!(k.get_rows().row_data(1).unwrap().first.is_empty());
            o.set_hold(false);
            o.set_wrap(true);
            o.set_neighbor(2);
            o.invoke_command("apply".into(), 0);
            assert!(!ui.get_show_options() && o.get_wrapping() && !o.get_stepping());
        }
        "settingsReload" => {
            assert_eq!(
                ui.global::<crate::Keys>()
                    .get_rows()
                    .row_data(0)
                    .unwrap()
                    .first,
                "Right"
            );
            assert!(!o.get_hold() && o.get_wrap() && o.get_neighbor() == 2);
            o.set_page(2);
            o.invoke_command("reset".into(), 0);
            o.invoke_command("cancel".into(), 0);
            assert!(o.get_wrapping());
            ui.invoke_navigate(2);
            let weak = ui.as_weak();
            Timer::single_shot(Duration::from_millis(850), move || {
                let ui = weak.unwrap();
                let lib = ui.global::<Library>();
                assert_eq!(lib.get_view(), 1);
                assert!(lib.get_location().ends_with("video-check"));
                assert!(!ui.global::<crate::Video>().get_loaded());
            });
        }
        t if t.starts_with("settingsControls") => o.set_page(3),
        "settingsBehavior" => o.set_page(2),
        _ => {}
    }
}
