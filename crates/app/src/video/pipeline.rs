use gst::{ClockTime as Time, SeekFlags, SeekType, State, prelude::*};
use std::path::Path;

pub struct Pipeline {
    pub play: gst::Element,
    pub sink: gst_app::AppSink,
    pub bus: gst::Bus,
}

impl Drop for Pipeline {
    fn drop(&mut self) {
        let _ = self.play.set_state(State::Null);
    }
}

impl Pipeline {
    pub fn new(path: &Path, inspect: bool) -> Result<Self, String> {
        gst::init().map_err(|e| e.to_string())?;
        let uri = gst::glib::filename_to_uri(path, None).map_err(|e| e.to_string())?;
        let caps;
        let mut builder = gst_app::AppSink::builder()
            .max_buffers(2)
            .drop(!inspect)
            .sync(!inspect)
            .enable_last_sample(false)
            .wait_on_eos(false);
        if !inspect {
            caps = gst::Caps::builder("video/x-raw")
                .field("format", "RGBA")
                .field("pixel-aspect-ratio", gst::Fraction::new(1, 1))
                .build();
            builder = builder.caps(&caps);
        }
        let sink = builder.build();
        let mut factory = gst::ElementFactory::make("playbin3")
            .property("uri", uri.as_str())
            .property("video-sink", &sink)
            .property_from_str(
                "flags",
                if inspect {
                    "video"
                } else {
                    "video+audio+soft-volume+deinterlace"
                },
            );
        if !inspect && let Ok(tempo) = gst::ElementFactory::make("scaletempo").build() {
            factory = factory.property("audio-filter", tempo);
        }
        let play = factory.build().map_err(|e| e.to_string())?;
        let bus = play.bus().ok_or("Missing playback bus")?;
        Ok(Self { play, sink, bus })
    }

    pub fn set(&self, state: State) -> Result<(), String> {
        self.play
            .set_state(state)
            .map_err(|_| self.problem("Could not change playback state"))?;
        Ok(())
    }

    pub fn problem(&self, fallback: &str) -> String {
        match self
            .bus
            .pop_filtered(&[gst::MessageType::Error])
            .as_deref()
            .map(|m| m.view())
        {
            Some(gst::MessageView::Error(e)) => e.error().to_string(),
            _ => fallback.to_owned(),
        }
    }

    pub fn preroll(&self) -> Result<gst::Sample, String> {
        // playbin installs its sink asynchronously. Pulling before the sink
        // has started returns None immediately even for a valid video.
        let (state, _, _) = self.play.state(Time::from_seconds(5));
        if state.is_err() {
            return Err(self.problem("Could not open video."));
        }
        self.sink
            .try_pull_preroll(Time::from_mseconds(500))
            .ok_or_else(|| self.problem("No video frame available. Check the file or codec."))
    }

    pub fn seek(&self, ns: u64, rate: f64, mode: SeekFlags) -> Result<(), String> {
        self.play
            .seek(
                rate,
                SeekFlags::FLUSH | mode,
                SeekType::Set,
                Time::from_nseconds(ns),
                SeekType::None,
                Time::NONE,
            )
            .map_err(|_| "This video could not seek to the requested frame.".to_owned())
    }

    pub fn decoder(&self) -> String {
        let Some(bin) = self.play.downcast_ref::<gst::Bin>() else {
            return "unknown".into();
        };
        bin.iterate_recurse()
            .into_iter()
            .flatten()
            .filter_map(|e| e.factory())
            .find(|f| f.klass().contains("Decoder/Video"))
            .map_or_else(|| "unknown".into(), |f| f.name().to_string())
    }
}

// Timestamps from different segments must be compared in stream time, not
// pipeline running time. This also handles non-zero container start offsets.
pub fn timestamp(sample: &gst::Sample) -> Option<u64> {
    let pts = sample.buffer()?.pts()?;
    let segment = sample.segment()?.downcast_ref::<Time>()?;
    segment.to_stream_time(pts).map(|t| t.nseconds())
}
