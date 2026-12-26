use super::{Playlist, availability, show};
use crate::{Audio, Library, Lists, MainWindow, Sheet, selection::Section, state::State};
use slint::{ComponentHandle, winit_030::WinitWindowAccessor};

pub(super) fn bind(ui: &MainWindow, state: State) {
    let weak = ui.as_weak();
    let model = state.clone();
    let p = ui.global::<Lists>();
    p.on_reorder(move |from, to| {
        let Some(ui) = weak.upgrade() else { return };
        let mut s = model.borrow_mut();
        let c = &mut s.audio.lists;
        if let Some(l) = c.current_mut()
            && from != to
            && (to as usize) < l.paths.len()
            && (from as usize) < l.paths.len()
        {
            let path = l.paths.remove(from as usize);
            l.paths.insert(to as usize, path);
            c.changed(&ui);
        }
    });
    let weak = ui.as_weak();
    p.on_command(move |name, value| {
        let Some(ui) = weak.upgrade() else { return };
        if ui.get_current() != Section::Audio as i32 || ui.get_show_options() {
            return;
        }
        let a = ui.global::<Audio>();
        let p = ui.global::<Lists>();
        let lib = ui.global::<Library>();
        if !p.get_ready() && name != "show" {
            return;
        }
        let i = value as usize;
        p.set_menu(false);
        p.set_error("".into());
        match name.as_str() {
            "play" | "append" | "track" => {
                availability::play(
                    &ui,
                    state.clone(),
                    name == "append",
                    (name == "track").then_some(i),
                );
                return;
            }
            "add" => {
                pick(&ui, state.clone());
                return;
            }
            _ => {}
        }
        let mut s = state.borrow_mut();
        match name.as_str() {
            "show" => show(&ui, &s.audio),
            "cancel" => s.audio.lists.cancel(&ui),
            "library" => p.set_page(Sheet::Library),
            "browse" => s.audio.lists.cancel(&ui),
            "retry" => s.audio.lists.changed(&ui),
            "new" | "save-queue" => {
                if name == "save-queue" {
                    show(&ui, &s.audio);
                    if matches!(
                        p.get_page(),
                        Sheet::Create | Sheet::Rename | Sheet::Delete | Sheet::Picker
                    ) {
                        lib.set_warning("Finish the open playlist edit first.".into());
                        return;
                    }
                }
                if p.get_page() != Sheet::Picker {
                    s.audio.lists.pending.clear();
                    p.set_pending(0);
                }
                p.set_draft("".into());
                p.set_include(a.get_loaded() && p.get_pending() == 0);
                p.set_page(Sheet::Create);
            }
            "rename" => {
                if let Some(l) = s.audio.lists.current() {
                    p.set_draft(l.name.as_str().into());
                    p.set_page(Sheet::Rename);
                }
            }
            "delete" => p.set_page(Sheet::Delete),
            "confirm" if p.get_page() == Sheet::Delete => {
                let c = &mut s.audio.lists;
                if let Some(index) = c.selected.take() {
                    c.lists.remove(index);
                    c.cancel(&ui);
                    c.changed(&ui);
                }
            }
            "submit" if matches!(p.get_page(), Sheet::Rename | Sheet::Create) => {
                let rename = p.get_page() == Sheet::Rename;
                let name = p.get_draft().trim().to_owned();
                if let Err(e) = s.audio.lists.validate(&name, rename) {
                    p.set_error(e.into());
                    return;
                }
                if rename {
                    if let Some(l) = s.audio.lists.current_mut() {
                        l.name = name;
                    }
                } else {
                    let q = &s.audio.queue;
                    let mut paths = if p.get_include() {
                        q.order
                            .iter()
                            .map(|&i| q.paths[i].clone())
                            .collect::<Vec<_>>()
                    } else {
                        vec![]
                    };
                    let c = &mut s.audio.lists;
                    paths.append(&mut c.pending);
                    c.selected = Some(c.lists.len());
                    c.lists.push(Playlist { name, paths });
                    p.set_scroll(0.);
                }
                s.audio.lists.cancel(&ui);
                s.audio.lists.changed(&ui);
            }
            "select" if i < s.audio.lists.lists.len() => {
                let c = &mut s.audio.lists;
                if p.get_page() == Sheet::Picker {
                    c.lists[i].paths.append(&mut c.pending);
                    c.selected = Some(i);
                    p.set_scroll(0.);
                    p.set_page(Sheet::Tracks);
                    c.changed(&ui);
                } else {
                    c.select(&ui, i);
                }
            }
            "from-queue" | "from-files" | "drop" => {
                if matches!(p.get_page(), Sheet::Create | Sheet::Rename | Sheet::Delete) {
                    show(&ui, &s.audio);
                    lib.set_warning("Finish the open playlist edit first.".into());
                    return;
                }
                let q = &s.audio.queue;
                let mut paths = if name == "from-queue" {
                    q.order
                        .get(i)
                        .map(|&id| q.paths[id].clone())
                        .into_iter()
                        .collect()
                } else {
                    s.audio.lists.selected_files(&s.visible)
                };
                if paths.is_empty() {
                    return;
                }
                if name == "drop" && !p.get_playlists() && a.get_loaded() {
                    for path in paths {
                        s.audio.queue.append(path);
                    }
                    s.audio.refresh(&ui);
                    return;
                }
                show(&ui, &s.audio);
                let c = &mut s.audio.lists;
                if name == "drop"
                    && p.get_page() == Sheet::Tracks
                    && let Some(l) = c.current_mut()
                {
                    l.paths.append(&mut paths);
                    c.changed(&ui);
                } else {
                    p.set_pending(paths.len() as i32);
                    c.pending = paths;
                    p.set_page(Sheet::Picker);
                }
            }
            "remove" => {
                let c = &mut s.audio.lists;
                if let Some(l) = c.current_mut()
                    && i < l.paths.len()
                {
                    l.paths.remove(i);
                    c.changed(&ui);
                }
            }
            _ => {}
        }
    });
}

fn pick(ui: &MainWindow, state: State) {
    let Some(name) = state.borrow().audio.lists.current().map(|l| l.name.clone()) else {
        return;
    };
    let dialog = ui
        .window()
        .with_winit_window(|w| rfd::AsyncFileDialog::new().set_parent(w))
        .unwrap_or_default();
    let weak = ui.as_weak();
    let _task = slint::spawn_local(async move {
        let files = dialog
            .set_title(format!("Add audio to {name}"))
            .add_filter("Audio", Section::Audio.extensions())
            .pick_files()
            .await;
        if let (Some(ui), Some(files)) = (weak.upgrade(), files) {
            let mut s = state.borrow_mut();
            let c = &mut s.audio.lists;
            if let Some(l) = c.current_mut()
                && l.name == name
            {
                l.paths.extend(
                    files
                        .iter()
                        .map(|f| f.path().to_owned())
                        .filter(|p| Section::classify(p) == Some(Section::Audio)),
                );
                c.changed(&ui);
            }
        }
    });
}
