use crate::{Library, MainWindow, Photo, selection::Section, state::State};
use slint::{
    ComponentHandle,
    winit_030::winit::{
        event::{ElementState, MouseButton, WindowEvent},
        keyboard::{Key, ModifiersState, NamedKey},
    },
};

pub fn bind(ui: &MainWindow, state: State) {
    let weak = ui.as_weak();
    ui.global::<Photo>().on_command(move |name, value| {
        let Some(ui) = weak.upgrade() else { return };
        let mut s = state.borrow_mut();

        if ui.get_show_options() {
            match name.as_str() {
                "persistence" => s.persistence(&ui, value),
                "forget" => {
                    s.prefs.images.folders.clear();
                    s.image_options(&ui);
                    s.save();
                }
                _ => {}
            }
            return;
        }
        if s.active != Section::Images {
            return;
        }
        let p = ui.global::<Photo>();
        p.invoke_wake();
        match name.as_str() {
            "edit" => s.edit_filter(&ui),
            "clear" => s.apply_filter(&ui, Default::default()),
            "mode" if p.get_menu() => {
                s.photos.draft.exclude = value != 0;
                s.photos.preview(&ui);
            }
            "check" if p.get_menu() => {
                if let Some(&(item, _)) = s.photos.counts.get(value as usize) {
                    let names = &mut s.photos.draft.selected;
                    if let Some(i) = names.iter().position(|n| n == item) {
                        names.remove(i);
                    } else {
                        names.push(item.into());
                    }
                    s.photos.preview(&ui);
                }
            }
            "apply" if p.get_menu() => {
                let filter = s.photos.draft.clone();
                s.apply_filter(&ui, filter);
            }
            "files" => s.files(&ui),
            "next" if !p.get_browsing() && p.get_loaded() && matches!(value, -1 | 1) => {
                s.select_image(&ui, value as isize)
            }
            "fullscreen" => ui.window().set_fullscreen(!ui.window().is_fullscreen()),
            _ => {}
        }
    });
}

pub fn handle(ui: &MainWindow, event: &WindowEvent, mods: ModifiersState) -> bool {
    if ui.get_current() != Section::Images as i32 || ui.get_show_options() {
        return false;
    }
    let p = ui.global::<Photo>();
    let viewing = p.get_loaded() && !p.get_browsing();
    if viewing && let WindowEvent::CursorMoved { position, .. } = event {
        let scale = ui.window().scale_factor() as f64;
        let size = ui.window().size();
        let dx = position.x.min(size.width as f64 - position.x);
        let dy = (position.y - size.height as f64 / 2.).abs();
        p.set_keep_awake(
            size.height as f64 - position.y <= 56. * scale
                || (dx < 54. * scale && dy < 29. * scale),
        );
        p.invoke_wake();
    }
    if matches!(event, WindowEvent::CursorLeft { .. }) {
        p.set_keep_awake(false);
    }
    if let WindowEvent::MouseInput {
        state: ElementState::Pressed,
        button,
        ..
    } = event
        && viewing
        && !p.get_menu()
    {
        let direction = match button {
            MouseButton::Back => -1,
            MouseButton::Forward => 1,
            _ => return false,
        };
        p.invoke_command("next".into(), direction);
        return true;
    }
    let WindowEvent::KeyboardInput { event: key, .. } = event else {
        return false;
    };
    if key.state != ElementState::Pressed {
        return false;
    }
    if key.logical_key == Key::Named(NamedKey::Escape) {
        if !ui.global::<Library>().get_warning().is_empty() {
            return false;
        }
        if p.get_menu() {
            p.set_menu(false);
            return true;
        }
        if p.get_loaded() && p.get_browsing() {
            p.invoke_command("files".into(), 0);
            return true;
        }
        if p.get_info() {
            p.set_info(false);
            return true;
        }
    }
    if p.get_menu() {
        return matches!(
            key.logical_key,
            Key::Named(
                NamedKey::ArrowLeft
                    | NamedKey::ArrowRight
                    | NamedKey::ArrowUp
                    | NamedKey::ArrowDown
                    | NamedKey::F5
            )
        );
    }
    if !viewing || mods.control_key() || mods.alt_key() || mods.super_key() {
        return false;
    }
    p.invoke_wake();
    match &key.logical_key {
        Key::Named(NamedKey::Tab) => {
            p.set_keep_awake(true);
            return false;
        }
        Key::Named(NamedKey::ArrowLeft) => p.invoke_command("next".into(), -1),
        Key::Named(NamedKey::ArrowRight) => p.invoke_command("next".into(), 1),
        Key::Named(NamedKey::F5) => return true,
        Key::Character(c) => match c.as_str() {
            "0" => p.invoke_fit(),
            "1" => p.invoke_actual(),
            "+" | "=" => p.invoke_magnify(1),
            "-" => p.invoke_magnify(-1),
            "i" | "I" if !key.repeat && p.get_count() > 0 => p.set_info(!p.get_info()),
            "r" | "R" if !key.repeat => p.invoke_rotate(),
            "f" | "F" if !key.repeat => p.invoke_command("edit".into(), 0),
            _ => return false,
        },
        _ => return false,
    }
    true
}
