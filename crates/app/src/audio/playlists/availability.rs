use super::model;
use crate::{Audio, Library, Lists, MainWindow, selection::Section, state::State};
use slint::ComponentHandle;
use std::path::PathBuf;

fn check(
    ui: &MainWindow,
    paths: Vec<PathBuf>,
    done: impl FnOnce(MainWindow, Vec<PathBuf>, Vec<bool>) + 'static,
) {
    let weak = ui.as_weak();
    let p = ui.global::<Lists>();
    let revision = p.get_revision().wrapping_add(1);
    p.set_revision(revision);
    let (tx, rx) = futures_channel::oneshot::channel();
    std::thread::spawn(move || {
        let missing = paths
            .iter()
            .map(|path| Section::classify(path) != Some(Section::Audio) || !path.is_file())
            .collect::<Vec<_>>();
        let _ = tx.send((paths, missing));
    });
    let _task = slint::spawn_local(async move {
        if let Ok((paths, missing)) = rx.await
            && let Some(ui) = weak.upgrade()
            && ui.global::<Lists>().get_revision() == revision
        {
            ui.global::<Lists>().set_missing(model(missing.clone()));
            done(ui, paths, missing);
        }
    });
}

pub(super) fn scan(ui: &MainWindow, paths: Vec<PathBuf>) {
    check(ui, paths, |_, _, _| {});
}

pub(super) fn play(ui: &MainWindow, state: State, append: bool, from: Option<usize>) {
    let Some(paths) = state
        .borrow()
        .audio
        .lists
        .current()
        .map(|l| l.paths.clone())
    else {
        return;
    };
    let generation = ui.global::<Audio>().get_generation();
    check(ui, paths, move |ui, paths, missing| {
        let a = ui.global::<Audio>();
        if a.get_generation() != generation || ui.get_current() != Section::Audio as i32 {
            return;
        }
        let lib = ui.global::<Library>();
        let mut s = state.borrow_mut();
        if from.is_some_and(|i| missing.get(i) != Some(&false)) {
            lib.set_warning("Track unavailable. Check the file or drive.".into());
            return;
        }
        let start = missing[..from.unwrap_or(0)].iter().filter(|m| !**m).count();
        let available: Vec<_> = paths
            .into_iter()
            .zip(missing)
            .filter_map(|(p, m)| (!m).then_some(p))
            .collect();
        if available.is_empty() {
            lib.set_warning("No tracks available. Check the files or drive.".into());
            return;
        }
        lib.set_warning("".into());
        if append && a.get_loaded() {
            for path in available {
                s.audio.queue.append(path);
            }
            s.audio.refresh(&ui);
            ui.global::<Lists>().set_playlists(false);
            return;
        }
        let q = &mut s.audio.queue;
        q.order = (0..available.len()).collect();
        q.paths = available;
        q.cursor = start;
        if a.get_shuffle() {
            q.shuffle(true);
        }
        let index = q.cursor;
        s.audio.refresh(&ui);
        let mini = !a.get_loaded() && s.prefs.behavior.compact();
        s.track(&ui, index, !append);
        if mini && !a.get_compact() {
            s.audio.compact(&ui);
        }
        if append {
            ui.global::<Lists>().set_playlists(false);
        }
    });
}
