use super::engine::Stream;
use std::{
    path::PathBuf,
    thread::sleep,
    time::{Duration, Instant},
};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/audio-check")
        .join(name)
}

fn wait_for(s: &mut Stream, check: impl Fn(&Stream) -> bool) {
    let limit = Instant::now() + Duration::from_secs(6);
    while !check(s) {
        s.poll().unwrap();
        assert!(
            Instant::now() < limit,
            "Timed out {} / {} {}",
            s.position,
            s.duration,
            s.meta.format
        );
        sleep(Duration::from_millis(15));
    }
}

#[test]
#[ignore = "requires the generated audio fixtures and Windows audio device"]
fn formats_and_continuity() {
    for name in [
        "01.flac", "03.mp3", "05.wav", "06.ogg", "07.m4a", "08.aac", "09.opus", "10.flac",
    ] {
        let mut s = Stream::open(&fixture(name), 0.5, true).unwrap();
        s.set_playing(true).unwrap();
        wait_for(&mut s, |s| s.position >= 320);
        println!(
            "{name} {}ms {} {} {} {} {:?} cover={} peak={:?}",
            s.duration,
            s.meta.title,
            s.meta.artist,
            s.meta.album,
            s.meta.format,
            s.meta.year,
            s.meta.cover.is_some(),
            s.levels.iter().copied().fold(0., f32::max)
        );
        if name == "10.flac" {
            wait_for(&mut s, |s| s.levels.iter().any(|v| *v > 0.));
        }
        if name != "01.flac" {
            continue;
        }
        assert_eq!(s.meta.title, "Afterglow");
        assert_eq!(s.meta.artist, "Mira Vale");
        assert!(s.meta.cover.is_some());
        assert_eq!(s.duration, 272000);
        s.set_playing(false).unwrap();
        s.seek(88000).unwrap();
        wait_for(&mut s, |s| s.position.abs_diff(88000) < 10);
        sleep(Duration::from_millis(350));
        s.poll().unwrap();
        assert!(s.position.abs_diff(88000) < 10);
        s.set_playing(true).unwrap();
        wait_for(&mut s, |s| s.position >= 88400);
        s.seek(271800).unwrap();
        wait_for(&mut s, |s| s.ended);
        assert!(!s.playing);
        s.set_playing(true).unwrap();
        wait_for(&mut s, |s| s.position >= 100 && s.position < 1000);
    }
}
