use super::Command;
use crate::{Audio, Equalizer, MainWindow, state::State};
use gst::prelude::*;
use serde::{Deserialize, Serialize};
use slint::{ComponentHandle, VecModel};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Tone {
    enabled: bool,
    gains: [i32; 10],
    #[serde(default)]
    custom: [i32; 10],
}
const PRESETS: [[i32; 10]; 5] = [
    [0; 10],
    [5, 4, 3, 1, 0, 0, 0, 0, 0, 0],
    [-5, -3, -1, 0, 2, 3, 3, 1, 0, -2],
    [0, 0, 0, 0, 0, 1, 2, 3, 4, 4],
    [4, 3, 1, 0, -2, -1, 0, 2, 3, 4],
];
impl Tone {
    fn show(&self, ui: &MainWindow) {
        let eq = ui.global::<Equalizer>();
        eq.set_active(self.enabled);
        eq.set_preset(
            PRESETS
                .iter()
                .position(|p| *p == self.gains)
                .unwrap_or(PRESETS.len()) as i32,
        );
        eq.set_levels(Rc::new(VecModel::from(self.gains.to_vec())).into());
    }
    pub fn apply(&self, eq: &gst::Element) {
        for (i, v) in self.gains.iter().enumerate() {
            let db = if self.enabled { (*v).clamp(-12, 12) } else { 0 };
            eq.set_property(&format!("band{i}"), f64::from(db));
        }
    }
}
pub fn bind(ui: &MainWindow, state: State) {
    let weak = ui.as_weak();
    let mut s = state.borrow_mut();
    let mut initial = s.prefs.tone;
    initial.gains = initial.gains.map(|v| v.clamp(-12, 12));
    initial.custom = initial.custom.map(|v| v.clamp(-12, 12));
    initial.show(ui);
    s.audio.tone = initial;
    drop(s);
    ui.global::<Equalizer>().on_change(move |band, value| {
        let Some(ui) = weak.upgrade() else { return };
        let mut s = state.borrow_mut();
        let mut tone = s.audio.tone;
        match band {
            -2 => tone.enabled = !tone.enabled,
            -1 if value == 5 => {
                tone.gains = tone.custom;
                tone.enabled = true;
            }
            -1 => {
                tone.gains = PRESETS[value.clamp(0, 4) as usize];
                tone.enabled = true;
            }
            0..=9 => {
                tone.gains[band as usize] = value.clamp(-12, 12);
                tone.custom = tone.gains;
                tone.enabled = true;
            }
            _ => return,
        }
        if tone.gains == s.audio.tone.gains && tone.enabled == s.audio.tone.enabled {
            return;
        }
        s.audio.tone = tone;
        s.prefs.tone = tone;
        tone.show(&ui);
        s.audio
            .worker
            .send(ui.global::<Audio>().get_generation(), Command::Tone(tone));
        s.save();
    });
}
pub fn chain(spectrum: &gst::Element) -> Result<(gst::Bin, gst::Element), String> {
    let eq = gst::ElementFactory::make("equalizer-10bands")
        .build()
        .map_err(|e| e.to_string())?;
    let bin = gst::Bin::new();
    bin.add_many([&eq, spectrum]).map_err(|e| e.to_string())?;
    eq.link(spectrum).map_err(|e| e.to_string())?;
    for (element, name) in [(&eq, "sink"), (spectrum, "src")] {
        let pad = element
            .static_pad(name)
            .ok_or("Audio filter pad unavailable")?;
        let ghost = gst::GhostPad::with_target(&pad).map_err(|e| e.to_string())?;
        bin.add_pad(&ghost).map_err(|e| e.to_string())?;
    }
    Ok((bin, eq))
}
#[cfg(test)]
#[test]
#[ignore = "requires GStreamer equalizer plugin"]
fn gains_and_bypass() {
    gst::init().unwrap();
    let (_bin, eq) = chain(&gst::ElementFactory::make("spectrum").build().unwrap()).unwrap();
    let mut t = Tone {
        enabled: true,
        gains: PRESETS[4],
        ..Default::default()
    };
    t.apply(&eq);
    for (i, v) in t.gains.iter().enumerate() {
        assert_eq!(eq.property::<f64>(&format!("band{i}")), f64::from(*v));
    }
    t.enabled = false;
    t.apply(&eq);
    assert_eq!(eq.property::<f64>("band0"), 0.);
}
