use super::metadata::Metadata;
use gst::{ClockTime, MessageView, State, prelude::*};
use std::path::Path;

pub const BANDS: usize = 21;
pub struct Stream {
    pub eq: gst::Element,
    pub play: gst::Element,
    bus: gst::Bus,
    filter: gst::Element,
    pub meta: Metadata,
    pub levels: [f32; BANDS],
    pub duration: u64,
    pub position: u64,
    pub playing: bool,
    pub ended: bool,
}

impl Drop for Stream {
    fn drop(&mut self) {
        let _ = self.play.set_state(State::Null);
    }
}

impl Stream {
    pub fn open(path: &Path, volume: f64, muted: bool) -> Result<Self, String> {
        gst::init().map_err(|e| e.to_string())?;
        let uri = gst::glib::filename_to_uri(path, None).map_err(|e| e.to_string())?;
        let filter = gst::ElementFactory::make("spectrum")
            .property("bands", 64u32)
            .property("threshold", -85i32)
            .property("interval", 50_000_000u64)
            .build()
            .map_err(|e| e.to_string())?;
        let (chain, eq) = super::tone::chain(&filter)?;
        let play = gst::ElementFactory::make("playbin3")
            .property("uri", uri.as_str())
            .property("audio-filter", &chain)
            .property_from_str("flags", "audio+soft-volume")
            .build()
            .map_err(|e| e.to_string())?;
        let bus = play.bus().ok_or("Missing audio bus")?;
        let stream = Self {
            play,
            eq,
            bus,
            filter,
            meta: Metadata::new(path),
            levels: [0.; BANDS],
            duration: 0,
            position: 0,
            playing: false,
            ended: false,
        };
        stream.volume(volume, muted);
        stream
            .play
            .set_state(State::Paused)
            .map_err(|_| "Could not open audio.")?;
        Ok(stream)
    }

    pub fn volume(&self, level: f64, muted: bool) {
        self.play.set_property("mute", muted);
        self.play.set_property("volume", level);
    }

    pub fn set_playing(&mut self, on: bool) -> Result<(), String> {
        if on && self.ended {
            self.seek(0)?;
        }
        self.play
            .set_state(if on { State::Playing } else { State::Paused })
            .map_err(|_| "Could not change playback state.")?;
        self.playing = on;
        if !on {
            self.levels.fill(0.);
        }
        Ok(())
    }

    pub fn seek(&mut self, ms: u64) -> Result<(), String> {
        let target = ms.min(self.duration.saturating_sub(1));
        self.play
            .seek_simple(
                gst::SeekFlags::FLUSH | gst::SeekFlags::ACCURATE,
                ClockTime::from_mseconds(target),
            )
            .map_err(|_| "Track does not support seeking.")?;
        self.position = target;
        self.ended = false;
        Ok(())
    }

    pub fn poll(&mut self) -> Result<bool, String> {
        let mut changed = false;
        while let Some(msg) = self.bus.pop() {
            match msg.view() {
                MessageView::Error(err) => return Err(err.error().to_string()),
                MessageView::Eos(_) => {
                    self.ended = true;
                    self.set_playing(false)?;
                    self.position = self.duration;
                }
                MessageView::Tag(tag) => {
                    self.meta.read(&tag.tags());
                    changed = true;
                }
                MessageView::AsyncDone(_) | MessageView::DurationChanged(_) => {
                    if let Some(time) = self.play.query_duration::<ClockTime>() {
                        self.duration = time.mseconds();
                    }
                    self.meta.describe(&self.filter);
                    changed = true;
                }
                MessageView::Element(_) if self.playing => {
                    if let Some(data) = msg.structure()
                        && data.name() == "spectrum"
                        && let Ok(values) = data.get::<gst::List>("magnitude")
                    {
                        self.levels = bars(&values);
                    }
                }
                _ => {}
            }
        }
        if !self.ended
            && let Some(pos) = self.play.query_position::<ClockTime>()
        {
            self.position = pos.mseconds();
        }
        Ok(changed)
    }
}

// Wider bands at higher frequencies. The display uses the strongest bin per bar.
fn bars(values: &gst::List) -> [f32; BANDS] {
    let mut out = [0.; BANDS];
    let mut start = 0;
    for (i, bar) in out.iter_mut().enumerate() {
        let end = ((i + 1) + (i + 1).pow(2) * (64 - BANDS) / BANDS.pow(2)).min(values.len());
        for bin in &values[start..end] {
            if let Ok(db) = bin.get::<f32>() {
                *bar = f32::max(*bar, ((db + 85.) / 78.).clamp(0., 1.));
            }
        }
        start = end;
    }
    out
}
