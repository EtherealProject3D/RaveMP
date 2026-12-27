//! Read an explicitly opened UTF-8 audio playlist into a temporary queue.
//! Never follow URL, UNC, device or nested playlist entries.
use crate::{browser::Entry, formats::PLAYLISTS, selection::Section};
use std::{
    fs::File,
    io::Read,
    path::{Component, Path, Prefix},
};

pub fn matches(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| PLAYLISTS.iter().any(|ext| e.eq_ignore_ascii_case(ext)))
}

pub fn read(path: &Path) -> Result<Vec<Entry>, String> {
    const LIMIT: u64 = 2 * 1024 * 1024;
    let mut text = String::new();
    let file = File::open(path).map_err(|_| "Unable to open playlist.")?;
    file.take(LIMIT + 1)
        .read_to_string(&mut text)
        .map_err(|_| "Choose a UTF-8 M3U or M3U8 playlist.")?;
    if text.len() as u64 > LIMIT {
        return Err("Playlist exceeds 2 MiB.".into());
    }
    let root = path.parent().ok_or("Missing playlist folder.")?;
    let mut items = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') || line.contains("://") {
            continue;
        }
        let track = Path::new(line);
        let local = match track.components().next() {
            Some(Component::Prefix(p)) => {
                matches!(p.kind(), Prefix::Disk(_)) && track.is_absolute()
            }
            _ => !track.has_root() && !line.contains(':'),
        };
        if !local || Section::classify(track) != Some(Section::Audio) {
            continue;
        }
        let file = root.join(track);
        if file.is_file() {
            if items.len() >= 10000 {
                return Err("Playlist exceeds 10,000 tracks.".into());
            }
            items.push(Entry::new(file, Section::Audio));
        }
    }
    if items.is_empty() {
        return Err("No available local audio tracks in this playlist.".into());
    }
    Ok(items)
}

#[test]
fn relative_tracks_preserve_duplicates_and_skip_unavailable_or_remote_entries() {
    let dir = tempfile::tempdir().unwrap();
    let audio = dir.path().join("Song 1.MP3");
    std::fs::write(&audio, []).unwrap();
    let list = dir.path().join("Demo.M3U8");
    assert!(matches(&list));
    std::fs::write(&list,"\u{feff}#EXTM3U\r\nSong 1.MP3\r\nhttps://example.invalid/x.mp3\nmissing.wav\nDemo.M3U8\nSong 1.MP3").unwrap();
    let items = read(&list).unwrap();
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|e| e.path == audio));
    std::fs::write(&list, "# empty\n").unwrap();
    assert!(read(&list).is_err());
}
