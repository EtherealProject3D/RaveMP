use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};
use windows::Win32::{System::Com::CoTaskMemFree, UI::Shell::*};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub scale_percent: u16,
    pub icon_style: usize,
    pub updates: crate::updates::Preferences,
    pub bindings: crate::bindings::Map,
    pub behavior: crate::options::Behavior,
    pub bounds: Option<crate::geometry::Bounds>,
    pub tone: crate::audio::tone::Tone,
    pub audio_left: bool,
    pub panel: i32,
    pub pins: Vec<PathBuf>,
    pub views: [i32; 4],
    pub recent_enabled: bool,
    pub recent: Vec<PathBuf>,
    pub images: crate::photos::filter::Preferences,
}

pub fn shortcuts() -> Vec<PathBuf> {
    [
        FOLDERID_Pictures,
        FOLDERID_Videos,
        FOLDERID_Music,
        FOLDERID_Downloads,
        FOLDERID_Desktop,
        FOLDERID_Documents,
    ]
    .into_iter()
    .filter_map(|id| {
        // SAFETY: the shell allocates a terminated path. Copy it before freeing it.
        unsafe {
            let raw = SHGetKnownFolderPath(&id, KF_FLAG_DONT_VERIFY, None).ok()?;
            let path = raw.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(raw.0.cast()));
            path
        }
    })
    .collect()
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            scale_percent: 0,
            icon_style: crate::formats::MOTION,
            updates: Default::default(),
            bindings: Default::default(),
            behavior: Default::default(),
            bounds: None,
            tone: Default::default(),
            audio_left: false,
            panel: 1,
            pins: shortcuts().into_iter().take(4).collect(),
            views: [0, 1, 2, 0],
            recent_enabled: false,
            recent: vec![],
            images: Default::default(),
        }
    }
}

pub fn promote(items: &mut Vec<PathBuf>, path: PathBuf, limit: usize) {
    items.retain(|p| p != &path);
    items.insert(0, path);
    items.truncate(limit);
}

impl Preferences {
    pub fn load(path: &Path) -> Self {
        let mut prefs: Self = fs::read(path)
            .ok()
            .and_then(|s| serde_json::from_slice(&s).ok())
            .unwrap_or_default();
        prefs.scale_percent = crate::options::valid_scale(prefs.scale_percent);
        if prefs.icon_style >= crate::formats::STYLES.len() {
            prefs.icon_style = crate::formats::MOTION;
        }
        if !(0..=2).contains(&prefs.panel) {
            prefs.panel = 1;
        }
        for view in &mut prefs.views {
            *view = (*view).clamp(0, 2);
        }
        prefs.recent.truncate(30);
        prefs.behavior.layout = prefs.behavior.layout.clamp(0, 2);
        prefs.behavior.neighbor = prefs.behavior.neighbor.clamp(0, 2);
        prefs.images.mode = prefs.images.mode.clamp(0, 2);
        prefs
    }

    fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, serde_json::to_vec_pretty(self)?)?;
        fs::rename(tmp, path)
    }
}

pub fn location() -> PathBuf {
    #[cfg(feature = "review")]
    if let Some(tag) = std::env::var_os("RAVE_REVIEW") {
        if tag == "audioPlaylistScale" {
            return PathBuf::from("target/review/audio-scale.json");
        }
        if tag.to_string_lossy().starts_with("live") {
            return PathBuf::from("target/review/live-test.json");
        }
        if tag.to_string_lossy().starts_with("geometry") {
            return PathBuf::from("target/review/window.json");
        }
        if tag.to_string_lossy().starts_with("settings") {
            return PathBuf::from("target/review/options-test.json");
        }
        if tag.to_string_lossy().starts_with("photoPrefs") {
            return PathBuf::from("target/review/photo-settings.json");
        }
        return PathBuf::from("target/review/settings.json");
    }
    if let Ok(exe) = std::env::current_exe()
        && let Some(root) = exe.parent().and_then(Path::parent)
        && root.join("portable.txt").is_file()
    {
        return root.join("Data").join("settings.json");
    }
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("RAVE MP")
        .join("settings.json")
}

// Serialize writes in order and flush the final state when the controller is dropped.
pub struct Writer {
    sender: Option<mpsc::Sender<Preferences>>,
    worker: Option<thread::JoinHandle<()>>,
}
impl Writer {
    pub fn start(
        path: PathBuf,
        installed: Option<String>,
        initial: usize,
        report: impl Fn(Option<String>) + Send + 'static,
    ) -> Self {
        let (tx, rx) = mpsc::channel::<Preferences>();
        let worker = thread::spawn(move || {
            // An MSI upgrade may have restored Motion in the registry.
            let mut applied = None;
            let mut icons = |style| {
                if let Some(exe) = &installed
                    && applied != Some(style)
                {
                    crate::explorer::sync(exe, style)
                        .map_err(|e| format!("Windows icons could not be updated ({e})."))?;
                    applied = Some(style);
                }
                Ok::<(), String>(())
            };
            let mut failed = false;
            if let Err(message) = icons(initial) {
                report(Some(message));
                failed = true;
            }
            while let Ok(mut prefs) = rx.recv() {
                for next in rx.try_iter() {
                    prefs = next;
                }
                match prefs
                    .save(&path)
                    .map_err(|e| {
                        format!("Settings could not be saved to {} ({e}).", path.display())
                    })
                    .and_then(|_| icons(prefs.icon_style))
                {
                    Err(message) => {
                        failed = true;
                        report(Some(message));
                    }
                    Ok(()) if failed => {
                        failed = false;
                        report(None);
                    }
                    Ok(()) => {}
                }
            }
        });
        Self {
            sender: Some(tx),
            worker: Some(worker),
        }
    }
    pub fn store(&self, prefs: &Preferences) {
        if let Some(sender) = &self.sender {
            let _ = sender.send(prefs.clone());
        }
    }
}
impl Drop for Writer {
    fn drop(&mut self) {
        self.sender.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_writer_reports_path_and_recovers() {
        let tmp = tempfile::tempdir().unwrap();
        let path = tmp.path().join("settings.json");
        fs::create_dir(&path).unwrap();
        let (tx, rx) = mpsc::channel();
        let writer = Writer::start(path.clone(), None, 2, move |e| tx.send(e).unwrap());
        let wait = std::time::Duration::from_secs(5);
        writer.store(&Preferences::default());
        assert!(
            rx.recv_timeout(wait)
                .unwrap()
                .unwrap()
                .contains("settings.json")
        );
        fs::remove_dir(&path).unwrap();
        writer.store(&Preferences::default());
        assert!(rx.recv_timeout(wait).unwrap().is_none());
    }
    #[test]
    fn previous_version_keeps_settings() {
        let old: Preferences =
            serde_json::from_str(r#"{"views":[0,2,1,0],"behavior":{"wrap":true}}"#).unwrap();
        assert!(old.behavior.wrap && old.updates.automatic && !old.updates.previews);
        assert_eq!(old.scale_percent, 0);
        assert_eq!(old.icon_style, crate::formats::MOTION);
        assert_eq!(old.views, [0, 2, 1, 0]);
    }
    #[test]
    fn settings_survive_close_without_history() {
        let root = std::env::temp_dir().join(format!("rave-settings-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("settings.json");
        assert_eq!(Preferences::load(&path).panel, 1);
        for panel in [2, 0, 1] {
            let writer = Writer::start(path.clone(), None, 2, |_| panic!("save failed"));
            let prefs = Preferences {
                panel,
                icon_style: panel as usize,
                pins: vec!["C:\\Photos".into()],
                views: [1, 0, 2, 1],
                ..Default::default()
            };
            writer.store(&prefs);
            drop(writer);
            let loaded = Preferences::load(&path);
            assert_eq!(loaded.panel, panel);
            assert_eq!(loaded.icon_style, prefs.icon_style);
            assert_eq!(loaded.pins, prefs.pins);
            assert_eq!(loaded.views, prefs.views);
            assert!(!loaded.recent_enabled);
            assert!(loaded.recent.is_empty());
        }
        fs::write(&path, b"{").unwrap();
        assert_eq!(Preferences::load(&path).panel, 1);
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }
    #[test]
    fn history_is_unique_and_bounded() {
        let mut items = vec![];
        for name in ["a", "b", "c", "b"] {
            promote(&mut items, name.into(), 2);
        }
        assert_eq!(items, vec![PathBuf::from("b"), PathBuf::from("c")]);
    }
}
