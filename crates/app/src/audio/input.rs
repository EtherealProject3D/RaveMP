use super::{Command, playlists};
use crate::{
    Audio, Library, MainWindow,
    selection::Section,
    state::{Session, State},
};
use crate::{Lists, Sheet};
use slint::{
    ComponentHandle,
    winit_030::winit::{
        event::{ElementState, MouseButton, WindowEvent},
        keyboard::{Key, ModifiersState, NamedKey},
    },
};

pub fn bind(ui: &MainWindow, state: State) {
    playlists::bind(ui, state.clone());
    let weak = ui.as_weak();
    let a = ui.global::<Audio>();
    a.set_left(state.borrow().prefs.audio_left);
    a.on_command(move |name, value| {
        let Some(ui) = weak.upgrade() else { return };
        let mut s = state.borrow_mut();
        let a = ui.global::<Audio>();
        if s.active != Section::Audio
            || (ui.get_show_options() && name != "end")
            || (!a.get_loaded() && !matches!(name.as_str(), "queue" | "files" | "dock"))
        {
            return;
        }
        a.set_menu(false);
        let id = a.get_generation();
        let i = value as usize;
        match name.as_str() {
            "toggle" => s.audio.play(&ui, !a.get_playing()),
            "seek" | "skip" if a.get_duration() > 0. => {
                a.set_ended(false);
                s.audio.worker.send(
                    id,
                    if name == "seek" {
                        Command::Seek(value.clamp(0., 1.))
                    } else {
                        Command::Skip(value as i32)
                    },
                );
            }
            "volume" | "mute" => {
                if name == "volume" {
                    a.set_volume(value.clamp(0., 1.));
                } else {
                    a.set_muted(!a.get_muted());
                }
                s.audio
                    .worker
                    .send(id, Command::Volume(a.get_volume().into(), a.get_muted()));
            }
            "compact" => {
                s.audio.compact(&ui);
                s.prefs.behavior.mini = a.get_compact();
                s.save();
            }
            "fullscreen" if !a.get_compact() => {
                ui.window().set_fullscreen(!ui.window().is_fullscreen())
            }
            "spectrum" => {
                a.set_spectrum(!a.get_spectrum());
                a.set_bands(Default::default());
            }
            "files" => s.audio.panel(
                &ui,
                (!a.get_files() || (a.get_queue() && !ui.global::<Lists>().get_dual()))
                    && a.get_loaded(),
                a.get_queue() && ui.global::<Lists>().get_dual(),
            ),
            "queue" => s.audio.panel(
                &ui,
                a.get_files() && ui.global::<Lists>().get_dual(),
                !a.get_queue(),
            ),
            "dock" => {
                s.prefs.audio_left = !s.prefs.audio_left;
                a.set_left(s.prefs.audio_left);
                s.save();
            }
            "shuffle" => {
                a.set_shuffle(!a.get_shuffle());
                s.audio.queue.shuffle(a.get_shuffle());
                s.audio.refresh(&ui);
            }
            "repeat" => {
                a.set_repeat((a.get_repeat() + 1) % 3);
                s.audio.highlight(&ui);
            }
            "end"
                if a.get_repeat() == 2
                    || (a.get_repeat() == 1 && s.audio.queue.order.len() == 1) =>
            {
                s.audio.play(&ui, true)
            }
            "next" | "end" => {
                let automatic = name == "end";
                let step = if value < 0. { -1 } else { 1 };
                if let Some(index) = s.audio.queue.adjacent(
                    step,
                    a.get_repeat() == 1 || (!automatic && s.prefs.behavior.wrap),
                ) {
                    s.track(&ui, index, a.get_playing() || a.get_failed());
                } else if automatic {
                    a.set_playing(false);
                }
            }
            "choose" if i < s.audio.queue.order.len() => {
                if s.audio.queue.cursor == i {
                    s.audio.play(&ui, true);
                } else {
                    s.track(&ui, i, true);
                }
            }
            "append" => {
                let lib = ui.global::<Library>();
                let paths = s.audio.lists.selected_files(&s.visible);
                if !paths.is_empty() {
                    lib.set_message(format!("Added {} to queue", paths.len()).into());
                    for path in paths {
                        s.audio.queue.append(path);
                    }
                    s.audio.refresh(&ui);
                }
            }
            "remove" => {
                s.audio.queue.remove(i);
                s.audio.refresh(&ui);
            }
            "up" | "down" if !a.get_shuffle() => {
                s.audio.queue.move_by(i, if name == "up" { -1 } else { 1 });
                s.audio.refresh(&ui);
            }
            "close" => {
                s.audio.pause(&ui);
                s.audio.worker.send(id, Command::Stop);
                a.set_generation(id.wrapping_add(1));
                a.set_loaded(false);
                ui.global::<Lists>().set_current_path("".into());
                a.set_cover(Default::default());
                s.audio.queue = Default::default();
                s.audio.panel(&ui, false, false);
                s.audio.refresh(&ui);
            }
            _ => {}
        }
    });
}

impl Session {
    pub(crate) fn track(&mut self, ui: &MainWindow, index: usize, play: bool) {
        self.audio.queue.cursor = index;
        self.audio.load(ui, play);
        if let Some(path) = self.audio.current().map(ToOwned::to_owned) {
            if !ui.global::<Audio>().get_files()
                && path.parent() == Some(self.current().path.as_path())
            {
                self.current().selected = Some(path.clone());
                self.current().message.clear();
                self.show(ui);
            }
            self.remember(ui, path);
        }
    }
}

pub fn handle(ui: &MainWindow, event: &WindowEvent, mods: ModifiersState) -> bool {
    let a = ui.global::<Audio>();
    if ui.get_current() != Section::Audio as i32 || ui.get_show_options() {
        return false;
    }
    let p = ui.global::<Lists>();
    let editing = a.get_queue()
        && p.get_playlists()
        && matches!(
            p.get_page(),
            Sheet::Rename | Sheet::Create | Sheet::Delete | Sheet::Picker
        );
    if let WindowEvent::KeyboardInput { event, .. } = event
        && event.state == ElementState::Pressed
        && !event.repeat
    {
        if event.logical_key == Key::Named(NamedKey::Escape) && editing {
            p.invoke_command("cancel".into(), 0);
            return true;
        }
        if matches!(&event.logical_key,Key::Character(c) if c.eq_ignore_ascii_case("p"))
            && mods.control_key()
        {
            p.invoke_command("show".into(), 0);
            return true;
        }
        if !a.get_loaded() && a.get_queue() && event.logical_key == Key::Named(NamedKey::Escape) {
            a.invoke_command("queue".into(), 0.);
            return true;
        }
    }
    if !a.get_loaded() {
        return false;
    }
    let (name, value) = match event {
        WindowEvent::MouseInput {
            state: ElementState::Pressed,
            button,
            ..
        } if !a.get_files() => match button {
            MouseButton::Back => ("next", -1.),
            MouseButton::Forward => ("next", 1.),
            _ => return false,
        },
        WindowEvent::KeyboardInput { event, .. }
            if event.state == ElementState::Pressed && !mods.alt_key() =>
        {
            match &event.logical_key {
                Key::Named(NamedKey::F11) if a.get_compact() => return true,
                Key::Named(NamedKey::Escape) if a.get_menu() => {
                    a.set_menu(false);
                    return true;
                }
                Key::Named(NamedKey::Escape)
                    if a.get_files() && (!a.get_queue() || p.get_dual()) =>
                {
                    ("files", 0.)
                }
                Key::Named(NamedKey::Escape) if a.get_queue() => ("queue", 0.),
                Key::Character(c) if mods.control_key() && !event.repeat => {
                    match c.to_ascii_lowercase().as_str() {
                        "m" => ("compact", 0.),
                        "w" => ("close", 0.),
                        _ => return false,
                    }
                }
                _ if editing
                    || (a.get_files() && (!a.get_queue() || p.get_dual()))
                    || mods.control_key() =>
                {
                    return false;
                }
                Key::Named(NamedKey::ArrowUp) => ("volume", a.get_volume() + 0.05),
                Key::Named(NamedKey::ArrowDown) => ("volume", a.get_volume() - 0.05),
                _ if event.repeat => return false,
                Key::Named(NamedKey::Space) => ("toggle", 0.),
                Key::Named(NamedKey::ArrowLeft) => ("next", -1.),
                Key::Named(NamedKey::ArrowRight) => ("next", 1.),
                Key::Character(c) => match c.to_ascii_lowercase().as_str() {
                    "m" => ("mute", 0.),
                    "j" => ("skip", -10.),
                    "l" => ("skip", 10.),
                    "q" => ("queue", 0.),
                    "f" => ("files", 0.),
                    _ => return false,
                },
                _ => return false,
            }
        }
        _ => return false,
    };
    a.invoke_command(name.into(), value);
    true
}
