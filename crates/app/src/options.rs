use crate::bindings::editor;
use crate::{
    Audio, FolderChoice, MainWindow, Settings,
    preferences::{Preferences, shortcuts},
    state::{Session, State},
};
use serde::{Deserialize, Serialize};
use slint::{ComponentHandle, Model, VecModel, winit_030::WinitWindowAccessor};
use std::{path::PathBuf, rc::Rc};

const SCALES: [u16; 7] = [0, 100, 110, 125, 150, 175, 200];

fn scale_index(percent: u16) -> i32 {
    SCALES.iter().position(|&s| s == percent).unwrap_or(0) as i32
}

pub fn configure_scale(percent: u16) {
    // Slint caches this setting when the window backend is created. Never
    // change the system DPI or override a review run's explicit scale.
    if scale_index(percent) > 0
        && !(cfg!(feature = "review") && std::env::var_os("SLINT_SCALE_FACTOR").is_some())
    {
        // SAFETY: Windows permits setting the process environment. This runs
        // before constructing the backend or starting application workers.
        unsafe {
            std::env::set_var(
                "SLINT_SCALE_FACTOR",
                (f32::from(percent) / 100.).to_string(),
            )
        };
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Behavior {
    pub homes: [PathBuf; 4],
    pub last: [PathBuf; 4],
    pub resume: [bool; 4],
    pub wrap: bool,
    pub hold: bool,
    pub arrows: bool,
    pub neighbor: i32,
    pub layout: i32,
    pub software: bool,
    pub mini: bool,
}
impl Default for Behavior {
    fn default() -> Self {
        let f = shortcuts();
        Self {
            homes: [
                PathBuf::new(),
                f.get(2).cloned().unwrap_or_default(),
                f.get(1).cloned().unwrap_or_default(),
                f.first().cloned().unwrap_or_default(),
            ],
            last: Default::default(),
            resume: [false; 4],
            wrap: false,
            hold: true,
            arrows: false,
            neighbor: 0,
            layout: 0,
            software: false,
            mini: false,
        }
    }
}
impl Behavior {
    pub fn startup(&self, i: usize) -> PathBuf {
        if self.resume[i] && !self.last[i].as_os_str().is_empty() {
            self.last[i].clone()
        } else {
            self.homes[i].clone()
        }
    }
    pub fn compact(&self) -> bool {
        self.layout == 1 || (self.layout == 2 && self.mini)
    }
}

fn draft(ui: &MainWindow, p: &Preferences, page: i32) {
    let o = ui.global::<Settings>();
    let b = &p.behavior;
    if page < 0 || page == 3 {
        editor::load(
            ui,
            &p.bindings,
            if page < 0 { b.arrows } else { o.get_arrows() },
        );
    }
    if page == 2 {
        editor::arrows(ui, false);
    }
    if page <= 0 {
        o.set_scale_index(scale_index(p.scale_percent));
        o.set_software(b.software);
        o.set_pin(page < 0 && ui.get_pinned());
    }
    if page < 0 || page == 4 {
        o.set_automatic(p.updates.automatic);
        o.set_previews(p.updates.previews);
    }
    if page < 0 || page == 1 {
        o.set_recent(p.recent_enabled);
        o.set_clear(false);
        o.set_folders(
            Rc::new(VecModel::from(
                (1..4)
                    .map(|i| FolderChoice {
                        path: b.homes[i].to_string_lossy().as_ref().into(),
                        last: b.resume[i],
                        view: p.views[i],
                    })
                    .collect::<Vec<_>>(),
            ))
            .into(),
        );
    }
    if page < 0 || page == 2 {
        o.set_wrap(b.wrap);
        o.set_hold(b.hold);
        o.set_arrows(b.arrows);
        o.set_neighbor(b.neighbor);
        o.set_layout(b.layout);
        o.set_filter(p.images.mode);
        o.set_forget(false);
    }
    o.set_error("".into());
}
pub fn live(ui: &MainWindow, s: &Session) {
    let o = ui.global::<Settings>();
    let b = &s.prefs.behavior;
    o.set_force_software(b.software);
    o.set_wrapping(b.wrap);
    o.set_stepping(b.hold);
    o.set_switch_arrows(b.arrows);
    s.player.boundaries(ui);
    if ui.global::<Audio>().get_loaded() {
        s.audio.highlight(ui);
    }
}
fn apply(ui: &MainWindow, s: &mut Session) {
    let o = ui.global::<Settings>();
    let rows = o.get_folders();
    if rows
        .iter()
        .any(|r| !r.path.trim().is_empty() && !std::path::Path::new(r.path.trim()).is_absolute())
    {
        o.set_error("Use a full folder path or leave blank for This PC.".into());
        o.set_page(1);
        return;
    }
    for (i, r) in (1..4).zip(rows.iter()) {
        s.prefs.behavior.homes[i] = r.path.trim().into();
        if !r.last {
            s.prefs.behavior.last[i].clear();
        } else if s.started[i] && !s.browsers[i].loading {
            s.prefs.behavior.last[i] = s.browsers[i].path.clone();
        }
        s.prefs.behavior.resume[i] = r.last;
        s.prefs.views[i] = r.view;
        if s.browsers[i].view != r.view {
            s.browsers[i].view = r.view;
            s.browsers[i].offset = 0.;
        }
    }
    ui.set_pinned(o.get_pin());
    s.prefs.scale_percent = SCALES
        .get(o.get_scale_index() as usize)
        .copied()
        .unwrap_or(0);
    s.prefs.updates.automatic = o.get_automatic();
    s.prefs.updates.previews = o.get_previews();
    s.prefs.recent_enabled = o.get_recent();
    if o.get_clear() {
        s.prefs.recent.clear();
        s.resume.clear();
    }
    let b = &mut s.prefs.behavior;
    b.software = o.get_software();
    b.wrap = o.get_wrap();
    b.hold = o.get_hold();
    b.arrows = o.get_arrows();
    b.neighbor = o.get_neighbor();
    b.layout = o.get_layout();
    s.prefs.bindings = editor::save(ui);
    s.bindings = editor::rows(&s.prefs.bindings, b.arrows);
    if s.prefs.images.mode != o.get_filter() {
        s.persistence(ui, o.get_filter());
    }
    if o.get_forget() {
        s.prefs.images.folders.clear();
    }
    s.image_options(ui);
    s.dashboard(ui);
    s.show(ui);
    live(ui, s);
    s.save();
    ui.set_show_options(false);
}
fn browse(ui: &MainWindow, i: usize) {
    let picker = ui
        .window()
        .with_winit_window(|w| rfd::AsyncFileDialog::new().set_parent(w))
        .unwrap_or_default();
    let weak = ui.as_weak();
    let _task = slint::spawn_local(async move {
        if let Some(dir) = picker.set_title("Choose home folder").pick_folder().await
            && let Some(ui) = weak.upgrade()
            && ui.get_show_options()
        {
            let rows = ui.global::<Settings>().get_folders();
            if let Some(mut r) = rows.row_data(i) {
                r.path = dir.path().to_string_lossy().as_ref().into();
                rows.set_row_data(i, r);
            }
        }
    });
}
pub fn bind(ui: &MainWindow, state: State) {
    ui.global::<Settings>()
        .set_start_scale(scale_index(state.borrow().prefs.scale_percent));
    live(ui, &state.borrow());
    let weak = ui.as_weak();
    ui.global::<Settings>().on_command(move |cmd, n| {
        let Some(ui) = weak.upgrade() else { return };
        let o = ui.global::<Settings>();
        match cmd.as_str() {
            "open" => {
                draft(&ui, &state.borrow().prefs, -1);
                o.set_page(1);
                ui.set_show_options(true);
            }
            "reset" => draft(&ui, &Preferences::default(), o.get_page()),
            "cancel" => ui.set_show_options(false),
            "apply" => apply(&ui, &mut state.borrow_mut()),
            "browse" => browse(&ui, n as usize),
            _ => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_startup_choices() {
        let mut b = Behavior::default();
        b.last[1] = "X:/music".into();
        b.resume[1] = true;
        assert_eq!(b.startup(1), b.last[1]);
        assert_eq!(b.startup(2), b.homes[2]);
        b.layout = 2;
        b.mini = true;
        assert!(b.compact());
        let restored: Behavior = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
        assert_eq!(restored.startup(1), b.last[1]);
    }
}
