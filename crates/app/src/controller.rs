use crate::{
    Library, MainWindow, Photo, Video,
    browser::Move,
    navigation::open,
    selection::Section,
    state::{Session, State},
};
use slint::{
    ComponentHandle,
    winit_030::{
        EventResult, WinitWindowAccessor,
        winit::{
            event::{ElementState, WindowEvent},
            keyboard::{Key, ModifiersState, NamedKey},
        },
    },
};
use std::{cell::RefCell, rc::Rc};

fn pick(ui: &MainWindow, state: State, mode: i32) {
    let section = state.borrow().active;
    let mut dialog = ui
        .window()
        .with_winit_window(|w| rfd::AsyncFileDialog::new().set_parent(w))
        .unwrap_or_default();
    let weak = ui.as_weak();
    let _task = slint::spawn_local(async move {
        let selected = if mode != 0 {
            dialog
                .set_title(if mode == 2 {
                    "Pin a folder"
                } else {
                    "Open folder"
                })
                .pick_folder()
                .await
        } else {
            if section == Section::Home {
                let media: Vec<_> = Section::ALL
                    .into_iter()
                    .flat_map(Section::extensions)
                    .copied()
                    .collect();
                dialog = dialog.add_filter("Media files", &media);
            }
            for s in Section::ALL.into_iter().skip(1) {
                if section == Section::Home || s == section {
                    dialog = dialog.add_filter(format!("{s:?}"), s.extensions());
                }
            }
            if matches!(section, Section::Home | Section::Audio) {
                dialog = dialog.add_filter("Audio playlists", crate::formats::PLAYLISTS);
            }
            dialog.add_filter("All files", &["*"]).pick_file().await
        };
        if let (Some(file), Some(ui)) = (selected, weak.upgrade()) {
            let path = file.path().to_owned();
            if mode == 2 {
                let mut s = state.borrow_mut();
                if !s.prefs.pins.contains(&path) {
                    s.prefs.pins.insert(0, path);
                    s.dashboard(&ui);
                    s.save();
                }
            } else {
                open(&ui, state, path, Move::Visit);
            }
        }
    });
}

pub fn bind(ui: &MainWindow, prefs: crate::preferences::Preferences) -> State {
    let mut session = Session::new(ui, prefs);
    session.show(ui);
    session.dashboard(ui);
    session.image_options(ui);
    let state = Rc::new(RefCell::new(session));
    crate::bindings::bind(ui, state.clone());
    crate::options::bind(ui, state.clone());
    crate::updates::bind(ui, state.clone());
    crate::video_input::bind(ui, state.clone());
    crate::audio::bind(ui, state.clone());
    crate::photos::bind(ui, state.clone());
    let lib = ui.global::<Library>();
    // Every callback owns only a weak window reference.
    macro_rules! bind {
        ($target:ident.$event:ident, |$ui:ident,$state:ident $(,$arg:ident)*| $body:block) => {{
            let weak=ui.as_weak();
            let model=state.clone();
            $target.$event(move|$($arg),*| {
                if let Some($ui)=weak.upgrade(){
                    let $state=model.clone();
                    $body
                }
            });
        }};
    }
    bind!(ui.on_navigate, |ui, state, index| {
        if let Some(&section) = Section::ALL.get(index as usize) {
            state.borrow_mut().switch(&ui, section);
            let i = section as usize;
            if section != Section::Home
                && !state.borrow().started[i]
                && !state.borrow().browsers[i].loading
            {
                let dest = state.borrow().prefs.behavior.startup(i);
                crate::navigation::startup(&ui, state, dest);
            }
        }
    });
    bind!(ui.on_pick, |ui, state, folder| {
        pick(&ui, state, i32::from(folder));
    });
    bind!(lib.on_pick, |ui, state, mode| {
        pick(&ui, state, mode);
    });
    bind!(lib.on_resize_panel, |ui, state, panel| {
        state.borrow_mut().panel(&ui, panel);
    });
    bind!(lib.on_toggle_pin, |ui, state| {
        let mut s = state.borrow_mut();
        let path = s.current().path.clone();
        if path.as_os_str().is_empty() {
            return;
        }
        if s.prefs.pins.contains(&path) {
            s.prefs.pins.retain(|p| p != &path);
        } else {
            s.prefs.pins.insert(0, path);
        }
        s.dashboard(&ui);
        s.save();
    });
    bind!(lib.on_go, |ui, state, action, index| {
        if action == "home" {
            let path = {
                let s = state.borrow();
                s.prefs.behavior.homes[s.active as usize].clone()
            };
            open(&ui, state, path, Move::Visit);
            return;
        }
        let dest = state.borrow().destination(&action, index as usize);
        if let Some((path, movement)) = dest {
            if action == "resume" && state.borrow().audio.current() == Some(path.as_path()) {
                state.borrow_mut().switch(&ui, Section::Audio);
                ui.global::<crate::Audio>().set_files(false);
                return;
            }
            if action == "resume" && state.borrow().photos.current() == Some(path.as_path()) {
                ui.global::<Photo>().set_browsing(false);
                state.borrow_mut().switch(&ui, Section::Images);
                return;
            }
            // Continue can return to the resident video without reopening it.
            let video = ui.global::<Video>();
            if action == "resume"
                && video.get_loaded()
                && state.borrow().player.current_path() == Some(path.as_path())
            {
                video.set_browsing(false);
                state.borrow_mut().switch(&ui, Section::Video);
                return;
            }
            open(&ui, state, path, movement);
        }
    });
    bind!(lib.on_choose, |ui, state, index| {
        let mut s = state.borrow_mut();
        if let Some(item) = s.visible.get(index as usize) {
            let path = item.path.clone();
            s.current().selected = Some(path);
            s.current().message.clear();
            ui.global::<Library>().set_message("".into());
            ui.global::<Library>().set_selected(index);
        }
    });
    bind!(lib.on_search, |ui, state, q| {
        let mut s = state.borrow_mut();
        let b = s.current();
        b.query = q.to_string();
        b.offset = 0.;
        b.message.clear();
        s.show(&ui);
    });
    bind!(lib.on_change_view, |ui, state, view| {
        let mut s = state.borrow_mut();
        let section = s.active as usize;
        s.current().view = view;
        s.current().offset = 0.;
        s.prefs.views[section] = view;
        s.show(&ui);
        let lib = ui.global::<Library>();
        lib.set_reveal_selection(lib.get_reveal_selection().wrapping_add(1));
        s.save();
    });
    bind!(lib.on_filter_files, |ui, state, index| {
        let mut s = state.borrow_mut();
        s.current().filter = Section::ALL[index as usize];
        s.current().offset = 0.;
        s.show(&ui);
    });
    bind!(lib.on_unpin, |ui, state, index| {
        let mut s = state.borrow_mut();
        if (index as usize) < s.prefs.pins.len() {
            s.prefs.pins.remove(index as usize);
            s.dashboard(&ui);
            s.save();
        }
    });
    bind!(lib.on_history, |ui, state, enabled| {
        let mut s = state.borrow_mut();
        s.prefs.recent_enabled = enabled;
        s.dashboard(&ui);
        s.save();
    });
    bind!(lib.on_clear_history, |ui, state| {
        let mut s = state.borrow_mut();
        s.prefs.recent.clear();
        s.resume.clear();
        s.dashboard(&ui);
        s.save();
    });
    bind!(lib.on_recent_filter, |ui, state, filter| {
        let mut s = state.borrow_mut();
        s.recent_filter = Section::ALL[filter as usize];
        s.dashboard(&ui);
    });
    let weak = ui.as_weak();
    lib.on_dismiss(move || {
        if let Some(ui) = weak.upgrade() {
            ui.global::<Library>().set_warning("".into());
        }
    });
    if let Some(path) = std::env::args_os().nth(1) {
        open(ui, state.clone(), path.into(), Move::Visit);
    }
    inputs(ui, state.clone());
    state
}

fn inputs(ui: &MainWindow, state: State) {
    let mut modifiers = ModifiersState::empty();
    let mut drop_pending = false;
    let weak = ui.as_weak();
    ui.window().on_winit_window_event(move |window, event| {
        let Some(ui) = weak.upgrade() else {
            return EventResult::Propagate;
        };
        if let WindowEvent::ScaleFactorChanged {
            inner_size_writer, ..
        } = event
            && state.borrow().prefs.scale_percent != 0
        {
            // A fixed interface size also keeps its physical bounds across monitors.
            let size = window.size();
            let _ = inner_size_writer
                .clone()
                .request_inner_size((size.width, size.height).into());
            return EventResult::PreventDefault;
        }
        if matches!(event, WindowEvent::Moved(_) | WindowEvent::Resized(_)) {
            crate::geometry::remember(&ui, &state);
        }
        if crate::bindings::handle(&ui, &state, event, modifiers)
            || crate::audio::handle(&ui, event, modifiers)
            || crate::video_input::handle(&ui, event, modifiers)
            || crate::photos::handle(&ui, event, modifiers)
        {
            return EventResult::PreventDefault;
        }
        match event {
            WindowEvent::ModifiersChanged(m) => modifiers = m.state(),
            WindowEvent::HoveredFile(_) if !ui.get_show_options() => {
                drop_pending = true;
                ui.set_dropping(true);
            }
            WindowEvent::HoveredFileCancelled => {
                drop_pending = false;
                ui.set_dropping(false);
            }
            WindowEvent::DroppedFile(path) => {
                ui.set_dropping(false);
                // Windows emits one event per path. Only inspect the first
                // path of a drag so a large drop cannot spawn a thread per item.
                if std::mem::take(&mut drop_pending) && !ui.get_show_options() {
                    open(&ui, state.clone(), path.clone(), Move::Visit);
                }
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                match &event.logical_key {
                    Key::Named(NamedKey::Escape) if ui.get_show_options() => ui
                        .global::<crate::Settings>()
                        .invoke_command("cancel".into(), 0),
                    Key::Named(NamedKey::F5) if !ui.get_show_options() => {
                        ui.global::<Library>().invoke_go("refresh".into(), 0)
                    }
                    Key::Named(NamedKey::Escape)
                        if !ui.global::<Library>().get_warning().is_empty() =>
                    {
                        ui.global::<Library>().invoke_dismiss()
                    }
                    Key::Named(NamedKey::Escape) if window.is_fullscreen() => {
                        window.set_fullscreen(false)
                    }
                    Key::Named(NamedKey::F11) if !ui.get_show_options() => {
                        window.set_fullscreen(!window.is_fullscreen())
                    }
                    Key::Character(c) if modifiers.control_key() && !ui.get_show_options() => {
                        match c.as_str() {
                            "o" | "O" => ui.invoke_pick(modifiers.shift_key()),
                            "1" | "2" | "3" | "4" => {
                                ui.invoke_navigate((c.as_bytes()[0] - b'1') as i32)
                            }
                            _ => return EventResult::Propagate,
                        }
                    }
                    _ => return EventResult::Propagate,
                }
                return EventResult::PreventDefault;
            }
            _ => {}
        }
        EventResult::Propagate
    });
}
