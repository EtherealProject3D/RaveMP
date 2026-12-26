use super::decode::Pixels;
use crate::{MainWindow, Photo};
use image::{AnimationDecoder, ImageDecoder, codecs::gif::GifDecoder};
use slint::{ComponentHandle, Timer};
use std::{fs::File, io::BufReader, path::Path, rc::Rc, time::Duration};
type Frames = Vec<(Pixels, Duration)>;
pub fn read(path: &Path, current: impl Fn() -> bool) -> Option<Frames> {
    if !path.extension()?.eq_ignore_ascii_case("gif") {
        return None;
    }
    let mut decoder = GifDecoder::new(BufReader::new(File::open(path).ok()?)).ok()?;
    let (w, h) = decoder.dimensions();
    let limit = 96 * 1024 * 1024;
    let bytes = (w as usize).checked_mul(h as usize)?.checked_mul(4)?;
    if bytes == 0 || bytes > limit / 2 {
        return None;
    }
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(limit as u64);
    decoder.set_limits(limits).ok()?;
    let mut frames = vec![];
    for frame in decoder.into_frames() {
        if !current() || frames.len() >= 500 || frames.len() >= limit / bytes {
            return None;
        }
        let frame = frame.ok()?;
        let (n, d) = frame.delay().numer_denom_ms();
        let delay = Duration::from_millis(u64::from((n / d.max(1)).clamp(20, 60000)));
        frames.push((
            Pixels::clone_from_slice(frame.buffer().as_raw(), w, h),
            delay,
        ));
    }
    (frames.len() > 1).then_some(frames)
}
pub fn play(ui: &MainWindow, id: i32, frames: Rc<Frames>, i: usize) {
    schedule(ui, id, frames.clone(), i, frames[i].1);
}
fn schedule(ui: &MainWindow, id: i32, frames: Rc<Frames>, i: usize, left: Duration) {
    let weak = ui.as_weak();
    let interval = left.min(Duration::from_millis(250));
    Timer::single_shot(interval, move || {
        let Some(ui) = weak.upgrade() else { return };
        let p = ui.global::<Photo>();
        if p.get_generation() != id || !p.get_loaded() {
            return;
        }
        if ui.get_current() != 3 || p.get_browsing() {
            schedule(&ui, id, frames, i, left);
            return;
        }
        if left > interval {
            schedule(&ui, id, frames, i, left - interval);
            return;
        }
        let next = (i + 1) % frames.len();
        p.set_frame(slint::Image::from_rgba8(frames[next].0.clone()));
        p.set_animation_index(next as i32);
        play(&ui, id, frames, next);
    });
}
