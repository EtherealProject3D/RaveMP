use super::{
    frames::Index,
    pipeline::{Pipeline, timestamp},
    present::{self, Pixels},
};
use gst::{ClockTime as Time, SeekFlags, State, prelude::*};
use std::path::PathBuf;

pub struct Playback {
    pub pipeline: Pipeline,
    pub path: PathBuf,
    index: Option<Index>,
    pub duration: u64,
    pub position: u64,
    pub rate: f64,
    pub captions: bool,
    pub running: bool,
    pub ended: bool,
    pub image: Option<Pixels>,
    pub frames: u64,
    pub gaps: u64,
    last_end: Option<u64>,
}

impl Playback {
    pub fn load(path: PathBuf, volume: f64, muted: bool) -> Result<Self, String> {
        Self::open(path.clone(), volume, muted, false).or_else(|primary| {
            Self::open(path, volume, muted, true).map_err(|second| {
                if primary == second {
                    primary
                } else {
                    format!("{primary} · Software fallback failed ({second})")
                }
            })
        })
    }
    pub fn open(path: PathBuf, volume: f64, muted: bool, software: bool) -> Result<Self, String> {
        let pipeline = Pipeline::build(&path, false, software)?;
        pipeline.play.set_property("volume", volume);
        pipeline.play.set_property("mute", muted);
        pipeline.set(State::Paused)?;
        let sample = pipeline.preroll()?;
        let image = Some(present::pixels(&sample)?);
        let duration = pipeline
            .play
            .query_duration::<Time>()
            .map_or(0, |t| t.nseconds());
        Ok(Self {
            pipeline,
            path,
            index: None,
            duration,
            position: timestamp(&sample).unwrap_or(0),
            rate: 1.,
            captions: true,
            running: false,
            ended: false,
            image,
            frames: 0,
            gaps: 0,
            last_end: None,
        })
    }
    pub fn play(&mut self, running: bool) -> Result<(), String> {
        if self.running == running {
            return Ok(());
        }
        if self.ended && running {
            self.seek(0, self.rate)?;
        }
        self.pipeline.set(if running {
            State::Playing
        } else {
            State::Paused
        })?;
        self.running = running;
        Ok(())
    }

    pub fn seek(&mut self, pos: u64, rate: f64) -> Result<(), String> {
        let pos = pos.min(self.duration.saturating_sub(1));
        self.pipeline.seek(pos, rate, SeekFlags::ACCURATE)?;
        self.rate = rate;
        self.ended = false;
        self.last_end = None;
        self.position = pos;
        if !self.running {
            let sample = self.pipeline.preroll()?;
            self.position = timestamp(&sample).unwrap_or(pos);
            self.image = Some(present::pixels(&sample)?);
        }
        Ok(())
    }

    pub fn step(&mut self, forward: bool) -> Result<(), String> {
        if self.running {
            return Ok(());
        }
        if self.index.is_none() {
            self.index = Some(Index::new(&self.path)?);
        }
        let index = self.index.as_mut().unwrap();
        if let Some(ns) = index.adjacent(self.position, forward)? {
            self.seek(ns, self.rate)?;
            self.position = ns;
        }
        Ok(())
    }

    pub fn tick(&mut self) -> Result<bool, String> {
        let mut changed = false;
        while let Some(message) = self.pipeline.bus.pop() {
            match message.view() {
                gst::MessageView::Error(err) => return Err(err.error().to_string()),
                gst::MessageView::Eos(..) => {
                    self.ended = true;
                    self.play(false)?;
                    changed = true;
                }
                gst::MessageView::DurationChanged(..) => {
                    if let Some(t) = self.pipeline.play.query_duration::<Time>() {
                        self.duration = t.nseconds();
                    }
                }
                _ => {}
            }
        }
        if self.running
            && let Some(sample) = self.pipeline.sink.try_pull_sample(Time::from_mseconds(5))
        {
            if let Some(ns) = timestamp(&sample) {
                if self.last_end.is_some_and(|end| ns > end + 1_000_000) {
                    self.gaps += 1;
                }
                self.position = ns;
                self.last_end = sample
                    .buffer()
                    .and_then(|b| b.duration())
                    .map(|t| ns + t.nseconds());
            }
            self.image = Some(present::pixels(&sample)?);
            self.frames += 1;
            changed = true;
        }
        Ok(changed)
    }
}
