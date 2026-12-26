use crate::{Library, MainWindow, Settings};
use slint::{ComponentHandle, Model, Timer};
use std::time::Duration;

pub fn run(ui: &MainWindow, tag: &str) {
    let o = ui.global::<Settings>();
    o.invoke_command("open".into(), 0);
    match tag {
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
            o.set_hold(false);
            o.set_wrap(true);
            o.set_neighbor(2);
            o.invoke_command("apply".into(), 0);
            assert!(!ui.get_show_options() && o.get_wrapping() && !o.get_stepping());
        }
        "settingsReload" => {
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
        "settingsBehavior" => o.set_page(2),
        _ => {}
    }
}
