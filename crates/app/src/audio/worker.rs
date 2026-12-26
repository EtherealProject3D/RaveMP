use super::engine::Stream;
use crate::{Audio, MainWindow};
use slint::{ComponentHandle, VecModel};
use std::{
    path::PathBuf,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    time::Duration,
};

pub enum Command {
    Tone(super::tone::Tone),
    Open(PathBuf, f64, bool),
    Play(bool),
    Seek(f32),
    Skip(i32),
    Volume(f64, bool),
    Stop,
}

pub struct Worker {
    tx: mpsc::Sender<(i32, Command)>,
    wanted: Arc<AtomicBool>,
}

impl Worker {
    pub fn new(ui: &MainWindow) -> Self {
        let (tx, rx) = mpsc::channel();
        let wanted = Arc::new(AtomicBool::new(false));
        let active = wanted.clone();
        let weak = ui.as_weak();
        std::thread::spawn(move || run(weak, rx, active));
        Self { tx, wanted }
    }

    pub fn send(&self, id: i32, cmd: Command) {
        match &cmd {
            Command::Play(on) => self.wanted.store(*on, Ordering::Release),
            Command::Stop => self.wanted.store(false, Ordering::Release),
            _ => {}
        }
        let _ = self.tx.send((id, cmd));
    }
}

fn run(weak: slint::Weak<MainWindow>, rx: mpsc::Receiver<(i32, Command)>, wanted: Arc<AtomicBool>) {
    let mut current: Option<Stream> = None;
    let mut id = 0;
    let mut quiet = 0;
    loop {
        let cmd = if current
            .as_ref()
            .is_some_and(|s| s.playing || s.meta.format.is_empty() || quiet < 12)
        {
            match rx.recv_timeout(Duration::from_millis(45)) {
                Ok(c) => Some(c),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(_) => break,
            }
        } else {
            let Ok(cmd) = rx.recv() else { break };
            Some(cmd)
        };
        let mut fatal = true;
        let result = (|| -> Result<(), String> {
            if let Some((generation, cmd)) = cmd {
                quiet = 0;
                match cmd {
                    Command::Open(path, level, mute) => {
                        current = None;
                        id = generation;
                        current = Some(Stream::open(&path, level, mute)?);
                    }
                    Command::Stop => {
                        current = None;
                        return Ok(());
                    }
                    _ if generation != id => return Ok(()),
                    _ => {
                        let Some(s) = current.as_mut() else {
                            return Ok(());
                        };
                        match cmd {
                            Command::Play(on) => {
                                s.set_playing(on && wanted.load(Ordering::Acquire))?
                            }
                            Command::Tone(t) => t.apply(&s.eq),
                            Command::Volume(level, mute) => s.volume(level, mute),
                            Command::Seek(fraction) => {
                                fatal = false;
                                s.seek((s.duration as f64 * fraction as f64) as u64)?;
                            }
                            Command::Skip(sec) => {
                                fatal = false;
                                s.seek(s.position.saturating_add_signed(i64::from(sec) * 1000))?;
                            }
                            _ => unreachable!(),
                        }
                    }
                }
            }
            let Some(s) = current.as_mut() else {
                return Ok(());
            };
            fatal = true;
            let was_ended = s.ended;
            let changed = s.poll()?;
            quiet = if changed || s.playing { 0 } else { quiet + 1 };
            if changed {
                publish_tags(&weak, id, s);
            }
            publish_time(&weak, id, s, !was_ended && s.ended);
            Ok(())
        })();
        if let Err(message) = result {
            if fatal {
                current = None;
            }
            let _ = weak.upgrade_in_event_loop(move |ui| {
                let a = ui.global::<Audio>();
                if a.get_generation() != id {
                    return;
                }
                if fatal {
                    a.set_playing(false);
                    a.set_failed(true);
                    a.set_status("Unable to play this track".into());
                }
                if ui.get_current() == 1 {
                    ui.global::<crate::Library>()
                        .set_warning(format!("Audio · {message}").into());
                }
            });
        }
    }
}

fn publish_tags(weak: &slint::Weak<MainWindow>, id: i32, s: &mut Stream) {
    let m = &mut s.meta;
    let title = m.title.clone();
    let artist = m.artist.clone();
    let album = match m.year {
        Some(year) if !m.album.is_empty() => format!("{}  ·  {year}", m.album),
        _ => m.album.clone(),
    };
    let format = if m.bitrate > 0 {
        format!("{}   ·   {} kbps", m.format, m.bitrate / 1000)
    } else {
        m.format.clone()
    };
    let cover = m.cover.clone().or_else(|| m.fallback.clone());
    let _ = weak.upgrade_in_event_loop(move |ui| {
        let a = ui.global::<Audio>();
        if a.get_generation() != id {
            return;
        }
        if !title.is_empty() {
            a.set_title(title.into());
        }
        if !artist.is_empty() {
            a.set_artist(artist.into());
        }
        a.set_album(album.into());
        a.set_details(format.into());
        if let Some(img) = cover {
            a.set_cover(slint::Image::from_rgba8(img));
        }
    });
}

fn publish_time(weak: &slint::Weak<MainWindow>, id: i32, s: &Stream, finished: bool) {
    let (ms, duration, levels) = (s.position, s.duration, s.levels);
    let _ = weak.upgrade_in_event_loop(move |ui| {
        let a = ui.global::<Audio>();
        if a.get_generation() != id {
            return;
        }
        if duration > 0 || ms > 0 {
            a.set_status("".into());
        }
        a.set_position(ms as f32);
        a.set_duration(duration as f32);
        a.set_elapsed(clock(ms).into());
        a.set_total(if duration > 0 {
            clock(duration).into()
        } else {
            "--:--".into()
        });
        if a.get_spectrum() {
            a.set_bands(Rc::new(VecModel::from(levels.to_vec())).into());
        }
        if finished {
            a.set_ended(true);
            if a.get_playing() && ui.get_current() == 1 {
                a.invoke_command("end".into(), 0.);
            }
        }
    });
}

fn clock(ms: u64) -> String {
    let t = ms / 1000;
    if t >= 3600 {
        format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
    } else {
        format!("{:02}:{:02}", t / 60, t % 60)
    }
}
