use super::Playlist;
use crate::{Lists, MainWindow};
use futures_channel::oneshot;
use slint::ComponentHandle;
use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};

// Keep this file separate from settings and history. A stale instance must
// never replace edits saved by a second open window.
fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn write(path: &Path, last: &mut Option<Vec<u8>>, lists: &[Playlist]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path.with_extension("lock"))?;
    lock.try_lock()?;
    if read(path)? != *last {
        return Err(io::Error::other(
            "Playlists changed on disk. Reopen the app.",
        ));
    }
    let data = serde_json::to_vec_pretty(lists)?;
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, &data)?;
    fs::rename(tmp, path)?;
    *last = Some(data);
    Ok(())
}

#[derive(Default)]
pub(super) struct Store {
    tx: Option<mpsc::Sender<Vec<Playlist>>>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Store {
    pub fn start(&mut self, ui: &MainWindow, path: PathBuf) -> oneshot::Receiver<Vec<Playlist>> {
        let (send, recv) = oneshot::channel();
        let (tx, rx) = mpsc::channel::<Vec<Playlist>>();
        let weak = ui.as_weak();
        self.tx = Some(tx);
        self.thread = Some(thread::spawn(move || {
            let Ok(mut last) = read(&path) else { return };
            let Ok(lists) = serde_json::from_slice(last.as_deref().unwrap_or(b"[]")) else {
                return;
            };
            if send.send(lists).is_err() {
                return;
            }
            while let Ok(mut snapshot) = rx.recv() {
                for newer in rx.try_iter() {
                    snapshot = newer;
                }
                let failed = write(&path, &mut last, &snapshot).is_err();
                let _ =
                    weak.upgrade_in_event_loop(move |ui| ui.global::<Lists>().set_unsaved(failed));
            }
        }));
        recv
    }

    pub fn save(&self, lists: &[Playlist]) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(lists.to_vec());
        }
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_window_cannot_overwrite_saved_lists() {
        let root = std::env::temp_dir().join(format!("rave-playlists-{}", fastrand::u64(..)));
        let path = root.join("playlists.json");
        let mut revision = None;
        let lists = vec![Playlist {
            name: "Night Drive".into(),
            paths: vec!["one.flac".into(), "two.wav".into()],
        }];
        write(&path, &mut revision, &lists).unwrap();
        assert!(write(&path, &mut None, &[]).is_err());
        let loaded: Vec<Playlist> = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(loaded, lists);
        write(&path, &mut revision, &[]).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"[]");
        fs::remove_file(path.with_extension("lock")).unwrap();
        fs::remove_file(path).unwrap();
        fs::remove_dir(root).unwrap();
    }
}
