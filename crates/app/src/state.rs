use crate::{
    Library, MainWindow, Photo,
    browser::{self, Browser, Entry, Listing, Move, title},
    preferences::{self, Preferences, Writer, promote},
    selection::Section,
    thumbnails::Worker,
    tiles,
};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
};

pub type State = Rc<RefCell<Session>>;

fn labels(names: impl Iterator<Item = String>) -> ModelRc<SharedString> {
    Rc::new(VecModel::from(
        names.map(SharedString::from).collect::<Vec<_>>(),
    ))
    .into()
}

pub struct Session {
    pub audio: crate::audio::Player,
    pub photos: crate::photos::Viewer,
    pub player: crate::video::Player,
    pub started: [bool; 4],
    pub active: Section,
    pub browsers: [Browser; 4],
    pub bindings: Vec<crate::Binding>,
    pub prefs: Preferences,
    pub visible: Rc<[Entry]>,
    pub resume: Vec<PathBuf>,
    pub recent: Vec<PathBuf>,
    pub recent_filter: Section,
    pub drives: Vec<PathBuf>,
    pub shortcuts: Vec<PathBuf>,
    pub serial: u64,
    worker: Worker,
    writer: Writer,
}

impl Session {
    pub fn new(ui: &MainWindow, prefs: Preferences) -> Self {
        let path = preferences::location();
        let shortcuts = preferences::shortcuts();
        let browsers = std::array::from_fn(|i| Browser {
            view: prefs.views[i],
            listing: places(&shortcuts),
            ..Default::default()
        });
        let weak = ui.as_weak();
        let installed = crate::explorer::installed();
        ui.global::<crate::Settings>()
            .set_explorer(installed.is_some());
        let writer = Writer::start(path, installed, prefs.icon_style, move |error| {
            let _ = weak.upgrade_in_event_loop(move |ui| {
                let message = error.unwrap_or_default();
                ui.global::<crate::Settings>()
                    .set_save_error(message.clone().into());
                let lib = ui.global::<Library>();
                if !message.is_empty()
                    || lib.get_warning().starts_with("Settings could not be saved")
                    || lib.get_warning().starts_with("Windows icons")
                {
                    lib.set_warning(message.into());
                }
            });
        });
        Self {
            audio: crate::audio::Player::new(ui),
            photos: crate::photos::Viewer::new(ui),
            player: crate::video::Player::new(ui),
            started: [false; 4],
            active: Section::Home,
            browsers,
            visible: Rc::default(),
            resume: vec![],
            recent: vec![],
            recent_filter: Section::Home,
            drives: browser::drives(),
            shortcuts,
            worker: Worker::new(),
            writer,
            bindings: crate::bindings::editor::rows(&prefs.bindings, prefs.behavior.arrows),
            prefs,
            serial: 0,
        }
    }
    pub fn save(&self) {
        self.writer.store(&self.prefs);
    }
    pub fn current(&mut self) -> &mut Browser {
        &mut self.browsers[self.active as usize]
    }

    pub fn switch(&mut self, ui: &MainWindow, section: Section) {
        ui.global::<Photo>().set_menu(false);
        let lib = ui.global::<Library>();
        self.current().offset = lib.get_offset();
        if section != self.active {
            if self.active == Section::Audio {
                self.audio.pause(ui);
            }
            if self.active == Section::Video {
                self.player.pause(ui);
            }
            self.current().request = 0;
            self.current().loading = false;
        }
        self.active = section;
        ui.set_current(section as i32);
        lib.set_section(section as i32);
        lib.set_warning("".into());
        self.show(ui);
    }

    pub fn show(&mut self, ui: &MainWindow) {
        let lib = ui.global::<Library>();
        let b = &self.browsers[self.active as usize];
        if self.active == Section::Images {
            let p = ui.global::<Photo>();
            p.set_files_filter(b.images.label().into());
            p.set_files_filtered(!b.images.selected.is_empty());
        }
        let pc = b.path.as_os_str().is_empty();
        lib.set_at_pc(pc);
        lib.set_folder_pinned(self.prefs.pins.contains(&b.path));
        let ancestors = b.path.ancestors().take(3).map(title);
        lib.set_crumbs(if pc {
            labels(std::iter::once("This PC".into()))
        } else {
            labels(ancestors)
        });
        lib.set_location(if pc {
            "This PC".into()
        } else {
            b.path.to_string_lossy().as_ref().into()
        });
        lib.set_can_back(!b.back.is_empty());
        lib.set_can_forward(!b.forward.is_empty());
        lib.set_busy(b.loading);
        lib.set_view(b.view);
        lib.set_filter(b.filter as i32);
        lib.set_query(b.query.as_str().into());
        lib.set_folders(labels(b.listing.folders.iter().map(|i| i.name.clone())));
        lib.set_drives(labels(self.drives.iter().map(|p| title(p))));
        lib.set_message(b.message.as_str().into());
        self.visible = b.filtered().into();
        let selected = self
            .visible
            .iter()
            .position(|item| Some(&item.path) == b.selected.as_ref());
        if self.active == Section::Audio {
            self.audio
                .lists
                .reset_marks(ui, selected, self.visible.len());
        }
        lib.set_selected(-1);
        lib.set_files(tiles::model(
            self.visible.clone(),
            (b.view == 0).then_some(&self.worker),
        ));
        lib.set_selected(selected.map_or(-1, |i| i as i32));
        lib.set_offset(b.offset);
    }

    pub fn dashboard(&mut self, ui: &MainWindow) {
        let lib = ui.global::<Library>();
        lib.set_panel(self.prefs.panel);
        lib.set_folder_pinned(
            self.prefs
                .pins
                .contains(&self.browsers[self.active as usize].path),
        );
        lib.set_pins(labels(self.prefs.pins.iter().map(|p| title(p))));
        lib.set_recent_enabled(self.prefs.recent_enabled);
        lib.set_recent_kind(self.recent_filter as i32);
        let files = |paths: &[PathBuf]| {
            paths
                .iter()
                .filter_map(|p| Section::classify(p).map(|kind| Entry::new(p.clone(), kind)))
                .collect()
        };
        self.recent = self
            .prefs
            .recent
            .iter()
            .filter(|p| {
                self.prefs.recent_enabled
                    && (self.recent_filter == Section::Home
                        || Section::classify(p) == Some(self.recent_filter))
            })
            .cloned()
            .collect();
        let resume = if self.resume.is_empty() && self.prefs.recent_enabled {
            &self.prefs.recent[..self.prefs.recent.len().min(3)]
        } else {
            &self.resume
        };
        lib.set_resume(tiles::model(files(resume), Some(&self.worker)));
        lib.set_recent(tiles::model(files(&self.recent), Some(&self.worker)));
    }

    pub fn panel(&mut self, ui: &MainWindow, panel: i32) {
        if self.active != Section::Home || !(0..=2).contains(&panel) {
            return;
        }
        let lib = ui.global::<Library>();
        if self.prefs.panel != 0 {
            self.current().offset = lib.get_offset();
        }
        self.prefs.panel = panel;
        lib.set_panel(panel);
        lib.set_offset(self.current().offset);
        self.save();
    }

    pub fn remember(&mut self, ui: &MainWindow, path: PathBuf) {
        promote(&mut self.resume, path.clone(), 3);
        if self.prefs.recent_enabled {
            promote(&mut self.prefs.recent, path, 30);
            self.save();
        }
        self.dashboard(ui);
    }
    pub fn destination(&self, action: &str, index: usize) -> Option<(PathBuf, Move)> {
        let b = &self.browsers[self.active as usize];
        let visit = match action {
            "pc" => PathBuf::new(),
            "crumb" if index == 0 => return Some((b.path.clone(), Move::Refresh)),
            "crumb" => b.path.ancestors().nth(index)?.to_owned(),
            "drive" => self.drives.get(index)?.clone(),
            "folder" => b.listing.folders.get(index)?.path.clone(),
            "pin" => self.prefs.pins.get(index)?.clone(),
            "resume" => self
                .resume
                .get(index)
                .or_else(|| self.prefs.recent.get(index))?
                .clone(),
            "recent" => self.recent.get(index)?.clone(),
            "file" => self.visible.get(index)?.path.clone(),
            "up" => b.path.parent().unwrap_or(Path::new("")).to_path_buf(),
            "back" => return Some((b.back.last()?.clone(), Move::Back)),
            "forward" => return Some((b.forward.last()?.clone(), Move::Forward)),
            "refresh" => return Some((b.path.clone(), Move::Refresh)),
            _ => return None,
        };
        Some((visit, Move::Visit))
    }
}

pub fn places(paths: &[PathBuf]) -> Listing {
    Listing {
        folders: vec![],
        files: paths
            .iter()
            .map(|p| Entry::new(p.clone(), Section::Home))
            .collect(),
    }
}
