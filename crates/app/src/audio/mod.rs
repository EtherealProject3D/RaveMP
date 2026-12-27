mod engine;
mod input;
mod layout;
pub mod m3u;
mod metadata;
mod playlists;
mod queue;
#[cfg(test)]
mod tests;
pub mod tone;
mod worker;
use crate::{
    Audio, Library, MainWindow,
    browser::{self, Entry},
};
pub use input::{bind, handle};
use queue::Queue;
use slint::{ComponentHandle, SharedString, VecModel};
use std::{path::Path, rc::Rc};
use worker::{Command, Worker};

pub struct Player {
    pub(crate) lists: playlists::Collection,
    queue: Queue,
    worker: Worker,
    tone: tone::Tone,
    layout: layout::Layout,
}

impl Player {
    pub fn new(ui: &MainWindow) -> Self {
        Self {
            lists: Default::default(),
            queue: Queue::default(),
            tone: Default::default(),
            worker: Worker::new(ui),
            layout: layout::Layout::default(),
        }
    }

    pub fn current(&self) -> Option<&Path> {
        self.queue.current()
    }

    pub fn open(&mut self, ui: &MainWindow, path: &Path, files: &[Entry]) {
        let a = ui.global::<Audio>();
        self.queue = Queue::folder(path, files, a.get_shuffle());
        if a.get_files() {
            self.panel(ui, false, a.get_queue());
        }
        self.refresh(ui);
        self.load(ui, true);
    }

    fn refresh(&self, ui: &MainWindow) {
        let a = ui.global::<Audio>();
        let names: Vec<SharedString> = self
            .queue
            .order
            .iter()
            .map(|&i| browser::title(&self.queue.paths[i]).into())
            .collect();
        a.set_tracks(Rc::new(VecModel::from(names)).into());
        self.highlight(ui);
    }

    pub(crate) fn compact(&mut self, ui: &MainWindow) {
        self.layout.toggle(ui);
    }
    pub(crate) fn highlight(&self, ui: &MainWindow) {
        let a = ui.global::<Audio>();
        let wrap = a.get_repeat() == 1 || ui.global::<crate::Settings>().get_wrapping();
        a.set_index(self.queue.cursor as i32);
        a.set_previous(self.queue.adjacent(-1, wrap).is_some());
        a.set_next(self.queue.adjacent(1, wrap).is_some());
    }

    fn load(&self, ui: &MainWindow, autoplay: bool) {
        let Some(path) = self.current() else { return };
        let a = ui.global::<Audio>();
        let id = a.get_generation().wrapping_add(1);
        a.set_generation(id);
        a.set_loaded(true);
        ui.global::<crate::Lists>()
            .set_current_path(path.to_string_lossy().as_ref().into());
        a.set_failed(false);
        a.set_ended(false);
        a.set_playing(autoplay);
        a.set_title(
            path.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .as_ref()
                .into(),
        );
        a.set_codec(
            path.extension()
                .unwrap_or_default()
                .to_string_lossy()
                .to_ascii_uppercase()
                .into(),
        );
        a.set_artist("Unknown artist".into());
        a.set_album("".into());
        a.set_details("".into());
        a.set_status("Opening…".into());
        a.set_cover(Default::default());
        a.set_bands(Default::default());
        a.set_position(0.);
        a.set_duration(0.);
        a.set_elapsed("00:00".into());
        a.set_total("--:--".into());
        ui.global::<Library>().set_warning("".into());
        self.highlight(ui);
        self.worker.send(
            id,
            Command::Open(path.to_owned(), a.get_volume().into(), a.get_muted()),
        );
        self.worker.send(id, Command::Tone(self.tone));
        self.worker.send(id, Command::Play(autoplay));
    }

    fn play(&self, ui: &MainWindow, on: bool) {
        let a = ui.global::<Audio>();
        if on && a.get_failed() {
            self.load(ui, true);
            return;
        }
        if on {
            a.set_ended(false);
        }
        a.set_playing(on);
        self.worker.send(a.get_generation(), Command::Play(on));
    }

    pub fn panel(&self, ui: &MainWindow, files: bool, queue: bool) {
        let a = ui.global::<Audio>();
        a.set_menu(false);
        a.set_files(files);
        a.set_queue(queue);
        if a.get_compact() {
            layout::resize(ui);
        }
    }

    pub fn pause(&mut self, ui: &MainWindow) {
        let a = ui.global::<Audio>();
        if a.get_playing() {
            self.play(ui, false);
        }
        if a.get_compact() {
            self.layout.toggle(ui);
        }
    }
}
