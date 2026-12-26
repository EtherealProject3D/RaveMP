use super::{Command, playback::Playback, present::Pixels};
use crate::{Library, MainWindow, Video, selection::Section};
use slint::ComponentHandle;
use std::sync::{Arc, Mutex, mpsc};

struct Update {
    generation: i32,
    image: Option<Pixels>,
    position: u64,
    duration: u64,
    rate: f64,
    playing: bool,
    ended: bool,
    decoder: String,
}

pub(super) fn clock(ns: u64, precise: bool) -> String {
    let sec = ns / 1_000_000_000;
    let mut text = if sec >= 3600 {
        format!("{}:{:02}:{:02}", sec / 3600, sec / 60 % 60, sec % 60)
    } else {
        format!("{:02}:{:02}", sec / 60, sec % 60)
    };
    if precise {
        text.push_str(&format!(".{:03}", ns / 1_000_000 % 1000));
    }
    text
}

// Keep one pending presentation. If Slint is busy drawing a frame, replace
// its pending successor rather than growing an unbounded queue of bitmaps.
type Slot = Arc<Mutex<Option<Update>>>;
fn post(weak: &slint::Weak<MainWindow>, slot: &Slot, mut update: Update) {
    {
        let mut pending = slot.lock().unwrap();
        if let Some(old) = pending.as_mut() {
            if update.image.is_none() && old.generation == update.generation {
                update.image = old.image.take();
            }
            *old = update;
            return;
        }
        *pending = Some(update);
    }
    let slot = slot.clone();
    let _ = weak.upgrade_in_event_loop(move |ui| {
        let Some(u) = slot.lock().unwrap().take() else {
            return;
        };
        let v = ui.global::<Video>();
        if v.get_generation() != u.generation || !v.get_loaded() {
            return;
        }
        if let Some(image) = u.image {
            v.set_frame(slint::Image::from_rgba8(image));
        }
        v.set_notice("".into());
        v.set_decoder(u.decoder.into());
        v.set_playing(u.playing && ui.get_current() == Section::Video as i32);
        v.set_rate(u.rate as f32);
        v.set_ended(u.ended);
        v.set_fraction(if u.ended {
            1.
        } else {
            u.position as f32 / u.duration.max(1) as f32
        });
        v.set_clock(
            format!(
                "{} / {}",
                clock(if u.ended { u.duration } else { u.position }, !u.playing),
                clock(u.duration, false)
            )
            .into(),
        );
    });
}

pub(super) fn run(weak: slint::Weak<MainWindow>, rx: mpsc::Receiver<(i32, Command)>) {
    let mut player: Option<Playback> = None;
    let mut generation = 0;
    let mut decoder = String::new();
    let (mut volume, mut muted) = (0.7, false);
    let slot = Slot::default();
    loop {
        let playing = player.as_ref().is_some_and(|p| p.running);
        let cmd = if playing {
            match rx.try_recv() {
                Ok(c) => Some(c),
                Err(mpsc::TryRecvError::Disconnected) => break,
                _ => None,
            }
        } else {
            match rx.recv() {
                Ok(c) => Some(c),
                Err(_) => break,
            }
        };
        let polling = cmd.is_none();
        let result = (|| -> Result<bool, String> {
            if let Some((id, command)) = cmd {
                match command {
                    Command::Open(path, autoplay, software) => {
                        generation = id;
                        player = None;
                        let mut p = if software {
                            Playback::open(path, volume, muted, true)
                        } else {
                            Playback::load(path, volume, muted)
                        }?;
                        super::tracks::publish(&weak, id, &p);
                        decoder = p.pipeline.decoder();
                        p.play(autoplay)?;
                        player = Some(p);
                    }
                    Command::Close => {
                        player = None;
                        return Ok(false);
                    }
                    Command::Volume(value, mute) => {
                        volume = value;
                        muted = mute;
                        if let Some(p) = &player {
                            use gst::prelude::*;
                            p.pipeline.play.set_property("volume", volume);
                            p.pipeline.play.set_property("mute", muted);
                        }
                        return Ok(false);
                    }
                    _ if id != generation => return Ok(false),
                    _ => {
                        let Some(p) = &mut player else {
                            return Ok(false);
                        };
                        match command {
                            Command::Play(on) => p.play(on)?,
                            Command::Track(sub, index) => {
                                p.select(sub, index)?;
                                super::tracks::publish(&weak, generation, p);
                            }
                            Command::Seek(value) => {
                                p.seek((p.duration as f64 * value) as u64, p.rate)?
                            }
                            Command::Skip(delta) => p.seek(
                                p.position.saturating_add_signed(delta * 1_000_000_000),
                                p.rate,
                            )?,
                            Command::Rate(rate) => p.seek(p.position, rate)?,
                            Command::Step(forward) => p.step(forward)?,
                            _ => unreachable!(),
                        }
                    }
                }
                Ok(true)
            } else if let Some(p) = &mut player {
                p.tick()
            } else {
                Ok(false)
            }
        })();
        match result {
            Ok(true) => {
                if let Some(p) = &mut player {
                    post(
                        &weak,
                        &slot,
                        Update {
                            generation,
                            image: p.image.take(),
                            position: p.position,
                            duration: p.duration,
                            rate: p.rate,
                            playing: p.running,
                            ended: p.ended,
                            decoder: decoder.clone(),
                        },
                    );
                }
            }
            Err(error) => {
                let fatal = player.is_none() || polling;
                if fatal {
                    player = None;
                }
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    let v = ui.global::<Video>();
                    if v.get_generation() == generation {
                        if fatal {
                            v.set_loaded(false);
                            v.set_playing(false);
                        }
                        ui.global::<Library>()
                            .set_warning(format!("Video · {error}").into());
                    }
                });
            }
            _ => {}
        }
    }
}
