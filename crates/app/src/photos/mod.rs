mod animation;
mod decode;
pub mod filter;
mod input;
mod sequence;
mod worker;

use crate::{Library, MainWindow, Photo, browser::Browser, selection::Section, state::Session};
use filter::Filter;
pub use input::{bind, handle};
use sequence::Sequence;
use slint::{ComponentHandle, VecModel};
use std::{path::Path, rc::Rc};

pub struct Viewer {
    list: Sequence,
    worker: worker::Worker,
    draft: Filter,
    counts: Vec<(&'static str, i32)>,
}

impl Viewer {
    pub fn new(ui: &MainWindow) -> Self {
        Self {
            list: Sequence::default(),
            worker: worker::Worker::new(ui),
            draft: Filter::default(),
            counts: vec![],
        }
    }

    pub fn current(&self) -> Option<&Path> {
        self.list.at(0).map(|item| item.path.as_path())
    }

    pub fn open(&mut self, ui: &MainWindow, path: &Path, b: &mut Browser) {
        self.list = Sequence::open(path, &b.listing.files, b.images.clone());
        b.images = self.list.filter.clone();
        let p = ui.global::<Photo>();
        p.set_loaded(true);
        p.set_frame(Default::default());
        p.set_browsing(false);
        p.set_menu(false);
        p.set_info(false);
        self.display(ui, 1, true);
    }

    fn display(&self, ui: &MainWindow, direction: isize, changed: bool) {
        let p = ui.global::<Photo>();
        let list = &self.list;
        p.set_count(list.len() as i32);
        p.set_position(if list.len() == 0 {
            0
        } else {
            list.index as i32 + 1
        });
        p.set_filter_label(list.filter.label().into());
        p.set_filtered(!list.filter.selected.is_empty());
        if !changed {
            // The current picture may be unchanged while both neighbors
            // have changed. Refresh the prefetch list without resetting zoom.
            self.worker.request(ui, list, direction);
            return;
        }
        if p.get_zoom() != 0. || p.get_turns() != 0 || list.len() == 0 {
            p.set_frame(Default::default());
        }
        p.invoke_reset();
        if let Some(item) = list.at(0) {
            p.set_title(item.name.as_str().into());
            p.set_location(item.path.to_string_lossy().as_ref().into());
            p.set_size_text(item.size().into());
        } else {
            p.set_info(false);
            p.set_title("".into());
        }
        self.worker.request(ui, list, direction);
    }

    fn preview(&self, ui: &MainWindow) {
        let p = ui.global::<Photo>();
        let mut matches = 0;
        let rows = self
            .counts
            .iter()
            .map(|&(name, count)| {
                let checked = self.draft.selected.iter().any(|s| s == name);
                if self.draft.selected.is_empty() || checked != self.draft.exclude {
                    matches += count;
                }
                crate::FormatRow {
                    title: name.into(),
                    count,
                    checked,
                }
            })
            .collect::<Vec<_>>();
        p.set_rows(Rc::new(VecModel::from(rows)).into());
        p.set_exclude(self.draft.exclude);
        p.set_matching(matches);
    }
}

impl Session {
    pub fn image_options(&self, ui: &MainWindow) {
        let p = ui.global::<Photo>();
        p.set_persistence(self.prefs.images.mode);
        p.set_remembered(self.prefs.images.folders.len() as i32);
    }

    fn select_image(&mut self, ui: &MainWindow, direction: isize) {
        let list = &mut self.photos.list;
        let step = if self.prefs.behavior.wrap && list.len() > 1 && list.at(direction).is_none() {
            -direction * (list.len() as isize - 1)
        } else {
            direction
        };
        if !list.advance(step) {
            return;
        }
        self.photos.display(ui, direction, true);
        self.follow_image(ui);
    }

    fn follow_image(&mut self, ui: &MainWindow) {
        let b = &mut self.browsers[Section::Images as usize];
        let current = self.photos.current().map(Path::to_owned);
        if b.path == self.photos.list.folder {
            b.selected = current.clone();
            b.message.clear();
        }
        if let Some(path) = current {
            self.remember(ui, path);
        }
    }

    fn files(&mut self, ui: &MainWindow) {
        let p = ui.global::<Photo>();
        if !p.get_loaded() {
            return;
        }
        p.set_menu(false);
        p.set_browsing(!p.get_browsing());
        if p.get_browsing() {
            self.show(ui);
            let lib = ui.global::<Library>();
            lib.set_reveal_selection(lib.get_reveal_selection().wrapping_add(1));
        }
    }

    fn edit_filter(&mut self, ui: &MainWindow) {
        let p = ui.global::<Photo>();
        let b = &self.browsers[Section::Images as usize];
        let photos = &mut self.photos;
        let (filter, items) = if p.get_browsing() || !p.get_loaded() {
            (&b.images, &b.listing.files)
        } else {
            (&photos.list.filter, &photos.list.items)
        };
        photos.draft = filter.clone();
        photos.counts = filter.counts(items);
        photos.preview(ui);
        p.set_menu(true);
    }

    fn apply_filter(&mut self, ui: &MainWindow, filter: Filter) {
        let p = ui.global::<Photo>();
        p.set_menu(false);
        let b = &mut self.browsers[Section::Images as usize];
        let folder = if p.get_browsing() || !p.get_loaded() {
            b.path.clone()
        } else {
            self.photos.list.folder.clone()
        };
        if folder.as_os_str().is_empty() {
            return;
        }
        self.prefs.images.save(&folder, &filter);
        let global = self.prefs.images.mode == 2;
        if b.path == folder || global {
            b.images = filter.clone();
            b.offset = 0.;
            b.message.clear();
        }
        if p.get_loaded() && (self.photos.list.folder == folder || global) {
            let old = self.photos.current().map(Path::to_owned);
            self.photos.list.apply(filter);
            let changed = old.as_deref() != self.photos.current();
            self.photos.display(ui, 1, changed);
            if changed {
                self.follow_image(ui);
            }
        }
        self.show(ui);
        self.image_options(ui);
        if self.prefs.images.mode != 0 {
            self.save();
        }
    }

    pub(crate) fn persistence(&mut self, ui: &MainWindow, mode: i32) {
        let p = ui.global::<Photo>();
        let b = &self.browsers[Section::Images as usize];
        let (path, filter) = if p.get_loaded() && !p.get_browsing() {
            (&self.photos.list.folder, &self.photos.list.filter)
        } else {
            (&b.path, &b.images)
        };
        self.prefs.images.mode = mode.clamp(0, 2);
        if !path.as_os_str().is_empty() {
            self.prefs.images.save(path, filter);
        }
        self.image_options(ui);
        self.save();
    }
}
