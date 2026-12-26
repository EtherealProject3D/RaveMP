mod actions;
mod availability;
mod selection;
mod store;
use crate::{Audio, Lists, MainWindow, Sheet, Song, browser, preferences, state::State};
use serde::{Deserialize, Serialize};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::{path::PathBuf, rc::Rc};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct Playlist {
    name: String,
    paths: Vec<PathBuf>,
}

#[derive(Default)]
pub(crate) struct Collection {
    lists: Vec<Playlist>,
    selected: Option<usize>,
    pending: Vec<PathBuf>,
    store: store::Store,
    marks: Vec<usize>,
    anchor: Option<usize>,
}

pub(super) fn bind(ui: &MainWindow, state: State) {
    let mut path = preferences::location().with_file_name("playlists.json");
    if cfg!(feature = "review")
        && let Ok(tag) = std::env::var("RAVE_REVIEW")
    {
        let name = if tag.starts_with("audioSaved") {
            "saved".to_owned()
        } else {
            tag.chars().filter(char::is_ascii_alphanumeric).collect()
        };
        path.set_file_name(format!("playlists-{name}.json"));
    }
    let load = state.borrow_mut().audio.lists.store.start(ui, path);
    let weak = ui.as_weak();
    let model = state.clone();
    let _task = slint::spawn_local(async move {
        let result = load.await;
        let Some(ui) = weak.upgrade() else { return };
        let p = ui.global::<Lists>();
        if let Ok(lists) = result {
            let mut s = model.borrow_mut();
            let c = &mut s.audio.lists;
            c.lists = lists;
            p.set_ready(true);
            c.publish(&ui);
            if !c.lists.is_empty() && p.get_page() == Sheet::Tracks {
                p.set_page(Sheet::Library);
            }
        } else {
            p.set_unreadable(true);
        }
    });
    selection::bind(ui, state.clone());
    actions::bind(ui, state);
}

fn model<T: 'static + Clone>(items: Vec<T>) -> ModelRc<T> {
    Rc::new(VecModel::from(items)).into()
}

impl Collection {
    fn current(&self) -> Option<&Playlist> {
        self.lists.get(self.selected?)
    }
    fn current_mut(&mut self) -> Option<&mut Playlist> {
        self.lists.get_mut(self.selected?)
    }

    fn publish(&self, ui: &MainWindow) {
        let p = ui.global::<Lists>();
        p.set_revision(p.get_revision().wrapping_add(1));
        p.set_names(model(
            self.lists
                .iter()
                .map(|l| SharedString::from(&*l.name))
                .collect(),
        ));
        p.set_counts(model(
            self.lists.iter().map(|l| l.paths.len() as i32).collect(),
        ));
        p.set_selected(self.selected.map_or(-1, |i| i as i32));
        p.set_pending(self.pending.len() as i32);
        let paths = self.current().map_or(&[][..], |l| l.paths.as_slice());
        p.set_songs(model(
            paths
                .iter()
                .map(|path| Song {
                    title: path
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .as_ref()
                        .into(),
                    folder: path.parent().map(browser::title).unwrap_or_default().into(),
                    path: path.to_string_lossy().as_ref().into(),
                })
                .collect(),
        ));
        p.set_missing(Default::default());
        if !paths.is_empty() {
            availability::scan(ui, paths.to_vec());
        }
    }

    fn changed(&self, ui: &MainWindow) {
        self.store.save(&self.lists);
        self.publish(ui);
    }

    fn select(&mut self, ui: &MainWindow, index: usize) {
        self.selected = Some(index);
        let p = ui.global::<Lists>();
        p.set_page(Sheet::Tracks);
        p.set_scroll(0.);
        self.publish(ui);
    }

    fn validate(&self, name: &str, rename: bool) -> Result<(), &'static str> {
        if name.is_empty() {
            return Err("Enter a playlist name.");
        }
        if name.chars().count() > 80 {
            return Err("Use up to 80 characters.");
        }
        if self.lists.iter().enumerate().any(|(i, l)| {
            (!rename || Some(i) != self.selected) && l.name.to_lowercase() == name.to_lowercase()
        }) {
            return Err("That name is already in use.");
        }
        Ok(())
    }

    fn cancel(&mut self, ui: &MainWindow) {
        let p = ui.global::<Lists>();
        self.pending.clear();
        p.set_pending(0);
        p.set_error("".into());
        p.set_page(if self.selected.is_some() || self.lists.is_empty() {
            Sheet::Tracks
        } else {
            Sheet::Library
        });
    }
}

pub(super) fn show(ui: &MainWindow, player: &super::Player) {
    let a = ui.global::<Audio>();
    ui.global::<Lists>().set_playlists(true);
    player.panel(ui, a.get_files() && ui.global::<Lists>().get_dual(), true);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn check_names() {
        let mut c = Collection::default();
        c.lists.push(Playlist {
            name: "Música".into(),
            paths: vec![],
        });
        c.selected = Some(0);
        assert!(c.validate("MÚSICA", false).is_err());
        assert!(c.validate("música", true).is_ok());
        assert!(c.validate("", false).is_err());
        assert!(c.validate(&"a".repeat(81), false).is_err());
    }
}
