use super::{playback::Playback, present::Pixels, worker::clock};
use gst::prelude::*;
use std::{
    collections::HashMap,
    path::PathBuf,
    time::{Duration, Instant},
};

#[test]
fn paused_clock_has_millisecond_precision() {
    assert_eq!(clock(3_725_009_000_000, true), "1:02:05.009");
    assert_eq!(clock(61_800_000_000, false), "01:01");
}

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/video-check")
        .join(name)
}

// Read pixels from the number printed in the middle of each fixture. Comparing
// with sequential decoding also catches a timestamp that points to wrong pixels.
fn digits(frame: &Pixels) -> Vec<u8> {
    let w = frame.width() as usize;
    let h = frame.height() as usize;
    let mut mask = vec![];
    for y in (h / 2 - 90..h / 2 + 90).step_by(4) {
        for x in (w / 2 - 220..w / 2 + 220).step_by(4) {
            mask.push(u8::from(frame.as_bytes()[(y * w + x) * 4] > 128));
        }
    }
    mask
}

#[test]
#[ignore = "requires the silent numbered 1080p and Variable fixtures"]
fn numbered_steps() {
    for (name, vfr) in [("1080p.mp4", false), ("Variable.mp4", true)] {
        let mut player = Playback::load(fixture(name), 0., true).unwrap();
        let pts = |n: u64| (if vfr { n + n / 3 + 2 * (n / 7) } else { n }) * 1_000_000_000 / 30;
        let mut frames = HashMap::new();
        player.play(true).unwrap();
        let timeout = Instant::now() + Duration::from_secs(18);
        while player.position < pts(94) && Instant::now() < timeout {
            if player.tick().unwrap()
                && let Some(frame) = player.image.take()
            {
                for n in [0, 1, 15, 16, 17, 88, 89, 90, 91, 92] {
                    if player.position.abs_diff(pts(n)) < 500_000 {
                        frames.insert(n, digits(&frame));
                    }
                }
            }
        }
        player.play(false).unwrap();
        assert_eq!(frames.len(), 10, "linear reference frames missing");
        assert_ne!(frames[&89], frames[&90]);
        for (n, rate) in [(16, 0.25), (89, 1.), (90, 1.5), (91, 2.)] {
            player.seek(pts(n) + 3_000_000, rate).unwrap();
            for (forward, expected) in [(false, n - 1), (true, n), (true, n + 1), (false, n)] {
                let start = Instant::now();
                player.step(forward).unwrap();
                let frame = player.image.take().unwrap();
                println!(
                    "{name} {n} -> {expected} forward={forward} {:?} pts={}",
                    start.elapsed(),
                    player.position
                );
                assert!(player.position.abs_diff(pts(expected)) < 500_000);
                assert!(
                    digits(&frame) == frames[&expected],
                    "Displayed pixels do not match frame {expected}"
                );
                assert!(!player.running);
                assert_eq!(player.rate, rate);
            }
        }
        player.seek(0, 1.).unwrap();
        player.step(false).unwrap();
        assert_eq!(player.position, 0);
        player.step(true).unwrap();
        assert!(digits(&player.image.take().unwrap()) == frames[&1]);
        player.seek(pts(209) + 1_000_000, 1.).unwrap();
        let last = player.position;
        player.step(true).unwrap();
        assert_eq!(player.position, last);
    }
}

#[test]
#[ignore = "requires the silent numbered 1080p fixture"]
fn seek_rate_pause_and_boundaries() {
    let mut p = Playback::load(fixture("1080p.mp4"), 0.3, false).unwrap();
    assert_eq!(p.duration, 7_000_000_000);
    p.play(true).unwrap();
    p.seek(3_000_000_000, 1.75).unwrap();
    let limit = Instant::now() + Duration::from_secs(3);
    while p.position < 3_500_000_000 && Instant::now() < limit {
        p.tick().unwrap();
    }
    assert!(p.running && p.position >= 3_500_000_000);
    p.play(false).unwrap();
    let paused = p.position;
    p.seek(paused, 0.5).unwrap();
    assert!(p.position.abs_diff(paused) < 500_000);
    assert!(!p.running);
    p.seek(u64::MAX, 1.).unwrap();
    let last = p.position;
    assert!(last >= 6_966_666_666);
    p.step(true).unwrap();
    assert_eq!(p.position, last);
    p.step(false).unwrap();
    assert!(p.position.abs_diff(6_933_333_333) < 500_000);
}

#[test]
#[ignore = "requires the silent numbered 1080p and 4K fixtures"]
fn playback_benchmark() {
    for name in ["1080p.mp4", "4K.mp4"] {
        let mut player = Playback::load(fixture(name), 0., true).unwrap();
        player.play(true).unwrap();
        let start = Instant::now();
        while !player.ended && start.elapsed() < Duration::from_secs(12) {
            player.tick().unwrap();
            player.image.take();
        }
        let stats = player.pipeline.sink.property::<gst::Structure>("stats");
        println!(
            "{name} {} frames={} gaps={} elapsed={:?} stats={stats}",
            player.pipeline.decoder(),
            player.frames,
            player.gaps,
            start.elapsed()
        );
        assert!(player.ended);
        assert!(!player.running);
        player.play(true).unwrap();
        assert_eq!(player.position, 0);
        assert!(player.running);
    }
}

#[test]
#[ignore = "requires the silent two-track MKV with embedded subtitles"]
fn paused_track_changes_preserve_frame_and_resume() {
    let mut p = Playback::load(fixture("../format-check/tracks.mkv"), 0., true).unwrap();
    p.play(true).unwrap();
    p.seek(3_100_000_000, 0.5).unwrap();
    p.play(false).unwrap();
    let paused = p.position;
    for (sub, index) in [(false, 1), (true, 0), (true, 1), (false, 0)] {
        p.select(sub, index).unwrap();
        assert!(!p.running && p.rate == 0.5);
        assert!(p.position.abs_diff(paused) < 500_000);
        let play = &p.pipeline.play;
        assert!(play.property::<bool>("mute"));
        if sub {
            assert_eq!(p.captions, index != 0);
        } else {
            assert_eq!(play.property::<i32>("current-audio"), index);
        }
    }
    p.play(true).unwrap();
    let limit = Instant::now() + Duration::from_secs(3);
    while p.position <= paused && Instant::now() < limit {
        p.tick().unwrap();
    }
    assert!(p.running && p.position > paused);
}

#[test]
#[ignore = "requires the format fixtures"]
fn sidecar_and_software_decoder() {
    let p = Playback::open(fixture("../format-check/sidecar.mp4"), 0., true, true).unwrap();
    assert!(p.pipeline.play.property::<i32>("n-text") >= 1);
    let decoder = p.pipeline.decoder();
    assert!(
        !decoder.starts_with("d3d") && !decoder.starts_with("nv") && decoder != "unknown",
        "{decoder}"
    );
}
