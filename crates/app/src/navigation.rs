use crate::{
    Library, MainWindow, Photo, Video,
    browser::{self, Listing, Move},
    selection::Section,
    state::{State, places},
};
use slint::ComponentHandle;
use std::path::PathBuf;

struct Target {
    playlist: Option<Vec<browser::Entry>>,
    section: Section,
    folder: PathBuf,
    listing: Listing,
    file: Option<PathBuf>,
}
fn resolve(path: PathBuf, section: Section, shortcuts: Vec<PathBuf>) -> Result<Target, String> {
    if path.as_os_str().is_empty() {
        return Ok(Target {
            playlist: None,
            section,
            folder: path,
            listing: places(&shortcuts),
            file: None,
        });
    }
    let path = std::path::absolute(path).map_err(|_| "Invalid path.")?;
    let meta = path
        .metadata()
        .map_err(|_| format!("Cannot access {}.", browser::title(&path)))?;
    if meta.is_dir() {
        return Ok(Target {
            playlist: None,
            section,
            listing: browser::scan(&path, section)?,
            folder: path,
            file: None,
        });
    }
    let playlist = crate::audio::m3u::matches(&path)
        .then(|| crate::audio::m3u::read(&path))
        .transpose()?;
    let path = playlist
        .as_ref()
        .map(|tracks| tracks[0].path.clone())
        .unwrap_or(path);
    let section = Section::classify(&path).ok_or("Choose an audio, video or image file.")?;
    let folder = path.parent().ok_or("Missing parent folder.")?.to_owned();
    Ok(Target {
        playlist,
        section,
        listing: browser::scan(&folder, section)?,
        folder,
        file: Some(path),
    })
}

pub fn open(ui: &MainWindow, state: State, path: PathBuf, action: Move) {
    request(ui, state, path, action, None);
}
pub fn startup(ui: &MainWindow, state: State, path: PathBuf) {
    let fallback = {
        let s = state.borrow();
        s.prefs.behavior.homes[s.active as usize].clone()
    };
    request(ui, state, path, Move::Visit, Some(fallback));
}
fn request(ui: &MainWindow, state: State, path: PathBuf, action: Move, fallback: Option<PathBuf>) {
    let (section, serial, shortcuts) = {
        let mut s = state.borrow_mut();
        s.serial += 1;
        let serial = s.serial;
        let lib = ui.global::<Library>();
        lib.set_warning("".into());
        lib.set_busy(true);
        let b = s.current();
        b.request = serial;
        b.loading = true;
        b.offset = lib.get_offset();
        (s.active, serial, s.shortcuts.clone())
    };
    let weak = ui.as_weak();
    let (tx, rx) = futures_channel::oneshot::channel();
    std::thread::spawn(move || {
        let result = if let Some(home) = fallback {
            [path, home, PathBuf::new()]
                .into_iter()
                .find_map(|path| {
                    if !path.as_os_str().is_empty() && !path.is_dir() {
                        return None;
                    }
                    resolve(path, section, shortcuts.clone())
                        .ok()
                        .filter(|t| t.file.is_none())
                })
                .ok_or_else(|| "Unable to open viewer folder.".to_owned())
        } else {
            resolve(path, section, shortcuts)
        };
        let _ = tx.send(result);
    });
    let _task = slint::spawn_local(async move {
        let result = rx
            .await
            .unwrap_or_else(|_| Err("Reading the folder failed.".into()));
        let Some(ui) = weak.upgrade() else { return };
        let lib = ui.global::<Library>();
        let mut s = state.borrow_mut();
        let origin = &mut s.browsers[section as usize];
        if origin.request != serial {
            return;
        }
        origin.loading = false;
        if s.active != section {
            return;
        }
        lib.set_busy(false);
        let target = match result {
            Ok(t) => t,
            Err(e) => {
                lib.set_warning(e.into());
                return;
            }
        };
        if target.file.is_none() && s.active == Section::Home && s.prefs.panel == 0 {
            s.panel(&ui, 1);
        }
        if target.folder.as_os_str().is_empty() {
            s.drives = browser::drives();
        }
        if target.section == Section::Images {
            let p = ui.global::<Photo>();
            p.set_menu(false);
            if s.browsers[Section::Images as usize].path != target.folder {
                s.browsers[Section::Images as usize].images = s.prefs.images.get(&target.folder);
            }
            if target.file.is_none() {
                p.set_browsing(true);
            }
        }
        if target.section == Section::Audio
            && target.file.is_none()
            && ui.global::<crate::Audio>().get_loaded()
        {
            s.audio.panel(&ui, true, false);
        }
        let i = target.section as usize;
        s.started[i] = true;
        if i > 0
            && !target.folder.as_os_str().is_empty()
            && s.prefs.behavior.resume[i]
            && s.prefs.behavior.last[i] != target.folder
        {
            s.prefs.behavior.last[i] = target.folder.clone();
            s.save();
        }
        let b = &mut s.browsers[target.section as usize];
        b.request = serial;
        b.loading = false;
        b.install(target.folder, target.listing, action);
        let autoplay = match action {
            Move::Neighbor(playing) => playing,
            _ => true,
        };
        if target.section == Section::Video && target.file.is_none() {
            ui.global::<Video>().set_browsing(true);
        }
        let reveal = target.file.is_some();
        if let Some(file) = target.file {
            b.message = format!("{}   ·   Selected", browser::title(&file));
            b.selected = Some(file.clone());
            if target.section == Section::Audio {
                let session = &mut *s;
                let first = !ui.global::<crate::Audio>().get_loaded();
                session.audio.open(
                    &ui,
                    &file,
                    target
                        .playlist
                        .as_deref()
                        .unwrap_or(&session.browsers[Section::Audio as usize].listing.files),
                );
                if first && session.prefs.behavior.compact() {
                    session.audio.compact(&ui);
                }
            }
            if target.section == Section::Images {
                let session = &mut *s;
                session
                    .photos
                    .open(&ui, &file, &mut session.browsers[Section::Images as usize]);
            }
            if target.section == Section::Video {
                let session = &mut *s;
                session.player.load(
                    &ui,
                    &file,
                    &session.browsers[Section::Video as usize].listing.files,
                    autoplay,
                );
            }
            s.remember(&ui, file);
        }
        if s.active == target.section {
            s.show(&ui);
        } else {
            s.switch(&ui, target.section);
        }
        if reveal {
            lib.set_reveal_selection(lib.get_reveal_selection().wrapping_add(1));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn opening_a_file_routes_to_matching_viewer() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Branding/Play-Stacks/B.png")
            .canonicalize()
            .unwrap();
        let t = resolve(p.clone(), Section::Home, vec![]).unwrap();
        assert_eq!(t.section, Section::Images);
        assert_eq!(t.file, Some(p));
        assert!(t.listing.files.iter().all(|e| e.kind == Section::Images));
    }
    #[test]
    fn unsupported_and_missing_paths_return_errors() {
        assert!(resolve("Cargo.toml".into(), Section::Home, vec![]).is_err());
        assert!(resolve("missing-test-file.mp4".into(), Section::Home, vec![]).is_err());
    }
}
