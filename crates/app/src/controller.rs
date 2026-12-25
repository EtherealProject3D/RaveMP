use crate::{
    MainWindow,
    selection::{self, Section, Session},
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
use std::{cell::RefCell, path::PathBuf, rc::Rc};

#[derive(Default)]
struct Controller {
    session: Session,
    request: u64,
}

impl Controller {
    fn show(&self, ui: &MainWindow) {
        let section = self.session.active;
        ui.set_current(section as i32);
        ui.set_summary(self.session.messages[section as usize].as_str().into());
    }

    fn navigate(&mut self, ui: &MainWindow, section: Section) {
        self.request += 1;
        self.session.visit(section);
        self.show(ui);
    }
}

type State = Rc<RefCell<Controller>>;

fn select(ui: &MainWindow, state: State, path: PathBuf) {
    let (section, request) = {
        let mut model = state.borrow_mut();
        model.request += 1;
        (model.session.active, model.request)
    };
    ui.set_summary("Reading selection…".into());
    let weak = ui.as_weak();
    let (sender, receiver) = futures_channel::oneshot::channel();
    std::thread::spawn(move || {
        let _ = sender.send(selection::inspect(&path, section));
    });
    // Wake the UI only when the worker finishes. Ignore stale results.
    let _task = slint::spawn_local(async move {
        let result = receiver
            .await
            .unwrap_or_else(|_| Err("Couldn't read this selection.".into()));
        let Some(ui) = weak.upgrade() else { return };
        let mut model = state.borrow_mut();
        if model.request != request {
            return;
        }
        model.session.accept(result);
        model.show(&ui);
    });
}

fn pick(ui: &MainWindow, state: State, folder: bool) {
    let section = state.borrow().session.active;
    let mut dialog = ui
        .window()
        .with_winit_window(|w| rfd::AsyncFileDialog::new().set_parent(w))
        .unwrap_or_default();
    let weak = ui.as_weak();
    let _task = slint::spawn_local(async move {
        let selected = if folder {
            dialog.set_title("Open folder").pick_folder().await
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
            dialog.add_filter("All files", &["*"]).pick_file().await
        };
        if let (Some(file), Some(ui)) = (selected, weak.upgrade()) {
            select(&ui, state, file.path().to_owned());
        }
    });
}

pub fn bind(ui: &MainWindow) {
    let state = State::default();
    let model = state.clone();
    let weak = ui.as_weak();
    ui.on_navigate(move |i| {
        if let (Some(ui), Some(section)) = (weak.upgrade(), Section::ALL.get(i as usize)) {
            model.borrow_mut().navigate(&ui, *section);
        }
    });
    let model = state.clone();
    let weak = ui.as_weak();
    ui.on_pick(move |folder| {
        if let Some(ui) = weak.upgrade() {
            pick(&ui, model.clone(), folder);
        }
    });
    if let Some(path) = std::env::args_os().nth(1) {
        select(ui, state.clone(), path.into());
    }
    let mut modifiers = ModifiersState::empty();
    let mut drop_pending = false;
    let weak = ui.as_weak();
    ui.window().on_winit_window_event(move |window, event| {
        let Some(ui) = weak.upgrade() else {
            return EventResult::Propagate;
        };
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
                    select(&ui, state.clone(), path.clone());
                }
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed && !event.repeat =>
            {
                match &event.logical_key {
                    Key::Named(NamedKey::Escape) if ui.get_show_options() => {
                        ui.set_show_options(false)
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
