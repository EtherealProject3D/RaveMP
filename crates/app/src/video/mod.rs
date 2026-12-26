mod frames;
mod pipeline;
mod playback;
mod present;
#[cfg(test)]
mod tests;
mod tracks;
mod worker;

use crate::{
    MainWindow, Video,
    browser::{self, Entry},
    selection::Section,
};
use slint::ComponentHandle;
use std::{
    path::{Path, PathBuf},
    sync::mpsc,
};

#[derive(Debug)]
pub enum Command {
    Open(PathBuf, bool, bool),
    Track(bool, i32),
    Play(bool),
    Rate(f64),
    Seek(f64),
    Skip(i64),
    Step(bool),
    Volume(f64, bool),
    Close,
}

pub struct Player {
    sender: mpsc::Sender<(i32, Command)>,
    queue: Vec<PathBuf>,
    current: usize,
    generation: i32,
}

impl Player {
    pub fn new(ui: &MainWindow) -> Self {
        let weak = ui.as_weak();
        let (sender, rx) = mpsc::channel();
        std::thread::spawn(move || worker::run(weak, rx));
        Self {
            sender,
            queue: vec![],
            current: 0,
            generation: 0,
        }
    }

    pub fn send(&self, cmd: Command) {
        let _ = self.sender.send((self.generation, cmd));
    }

    pub fn load(&mut self, ui: &MainWindow, path: &Path, entries: &[Entry], autoplay: bool) {
        self.queue = entries
            .iter()
            .filter(|item| item.kind == Section::Video)
            .map(|e| e.path.clone())
            .collect();
        // Windows may supply a different case for a filename on the command line.
        self.current = self
            .queue
            .iter()
            .position(|item| item == path)
            .or_else(|| {
                self.queue
                    .iter()
                    .position(|item| item.as_os_str().eq_ignore_ascii_case(path.as_os_str()))
            })
            .unwrap_or_else(|| {
                self.queue = vec![path.to_owned()];
                0
            });
        self.generation = self.generation.wrapping_add(1);
        let v = ui.global::<Video>();
        v.set_generation(self.generation);
        v.set_hold(0);
        v.set_decoder("".into());
        v.set_loaded(true);
        v.set_browsing(false);
        v.set_menu(false);
        v.set_playing(autoplay);
        v.set_title(browser::title(path).into());
        self.boundaries(ui);
        v.set_frame(Default::default());
        v.set_fraction(0.);
        v.set_rate(1.);
        v.set_ended(false);
        v.set_clock("00:00 / --:--".into());
        v.set_notice("Opening video…".into());
        v.set_subtitles(Default::default());
        v.set_audio_tracks(Default::default());
        self.send(Command::Open(
            path.to_owned(),
            autoplay,
            ui.global::<crate::Settings>().get_force_software(),
        ));
    }

    pub fn current_path(&self) -> Option<&Path> {
        self.queue.get(self.current).map(PathBuf::as_path)
    }

    pub fn boundaries(&self, ui: &MainWindow) {
        let v = ui.global::<Video>();
        let wrap = ui.global::<crate::Settings>().get_wrapping();
        v.set_can_previous(self.adjacent(-1, wrap).is_some());
        v.set_can_next(self.adjacent(1, wrap).is_some());
    }
    pub fn adjacent(&self, delta: i32, wrap: bool) -> Option<PathBuf> {
        if wrap && self.queue.len() > 1 {
            return self
                .queue
                .get(
                    (self.current as i64 + i64::from(delta)).rem_euclid(self.queue.len() as i64)
                        as usize,
                )
                .cloned();
        }
        self.queue
            .get(self.current.checked_add_signed(delta as isize)?)
            .cloned()
    }

    pub fn pause(&self, ui: &MainWindow) {
        let v = ui.global::<Video>();
        if v.get_loaded() {
            v.set_hold(0);
            v.set_playing(false);
            v.set_menu(false);
            self.send(Command::Play(false));
        }
    }
}
