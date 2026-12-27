use super::playback::Playback;
use crate::{MainWindow, Video};
use gst::prelude::*;
use slint::{ComponentHandle, SharedString, VecModel};
use std::rc::Rc;

pub const NORMAL: &str = "video+audio+soft-volume+deinterlace";
pub const TEXT: &str = "video+audio+soft-volume+deinterlace+text";
pub fn flags(software: bool, text: bool) -> String {
    let mut f = if text { TEXT } else { NORMAL }.to_string();
    if software {
        f.push_str("+force-sw-decoders");
    }
    f
}
fn names(play: &gst::Element, kind: &str) -> Vec<String> {
    let mut result = vec![];
    if kind == "text" {
        result.push("Subtitles off".into());
    }
    let count = play.property::<i32>(&format!("n-{kind}"));
    for i in 0..count {
        let tags = play.emit_by_name::<Option<gst::TagList>>(&format!("get-{kind}-tags"), &[&i]);
        let label = tags
            .as_ref()
            .and_then(|t| {
                t.get::<gst::tags::LanguageCode>()
                    .map(|v| v.get().to_uppercase())
                    .or_else(|| t.get::<gst::tags::Title>().map(|v| v.get().to_owned()))
            })
            .unwrap_or_default();
        let title = if kind == "audio" {
            "Audio"
        } else {
            "Subtitles"
        };
        result.push(format!("{title} {}  {label}", i + 1));
    }
    result
}
pub fn publish(weak: &slint::Weak<MainWindow>, generation: i32, p: &Playback) {
    let play = &p.pipeline.play;
    let audio = names(play, "audio");
    let subs = names(play, "text");
    let a = play.property::<i32>("current-audio").max(0);
    let t = if p.captions {
        play.property::<i32>("current-text") + 1
    } else {
        0
    };
    let _ = weak.upgrade_in_event_loop(move |ui| {
        let v = ui.global::<Video>();
        if v.get_generation() != generation {
            return;
        }
        let model = |list: Vec<String>| {
            Rc::new(VecModel::from(
                list.into_iter().map(SharedString::from).collect::<Vec<_>>(),
            ))
            .into()
        };
        v.set_audio_tracks(model(audio));
        v.set_subtitles(model(subs));
        v.set_audio_index(a);
        v.set_sub_index(t.max(0));
    });
}
impl Playback {
    pub fn select(&mut self, sub: bool, index: i32) -> Result<(), String> {
        let play = &self.pipeline.play;
        let valid = if sub {
            (0..=play.property::<i32>("n-text")).contains(&index)
        } else {
            (0..play.property::<i32>("n-audio")).contains(&index)
        };
        if !valid {
            return Err("Track unavailable.".into());
        }
        // Serialize stream changes through a paused seek. Otherwise a second
        // change can interrupt format negotiation for the preceding seek.
        let resume = self.running;
        self.play(false)?;
        let play = &self.pipeline.play;
        // Release the held preroll buffer before playbin switches streams.
        play.send_event(gst::event::FlushStart::new());
        if sub {
            self.captions = index > 0;
            play.set_property_from_str("flags", &flags(self.pipeline.software, self.captions));
            if self.captions {
                play.set_property("current-text", index - 1);
            }
        } else {
            play.set_property("current-audio", index);
        }
        play.send_event(gst::event::FlushStop::new(false));
        let result = self.seek(self.position, self.rate);
        let restored = self.play(resume);
        result.and(restored)
    }
}
