pub mod editor;
use crate::{Audio, Keys, Lists, MainWindow, Photo, Sheet, Video, state::State};
use slint::{
    ComponentHandle,
    winit_030::winit::{
        event::{ElementState, MouseButton, WindowEvent},
        keyboard::{Key, ModifiersState, NamedKey},
    },
};
pub type Map = std::collections::BTreeMap<String, [String; 2]>;

pub fn bind(ui: &MainWindow, state: State) {
    let k = ui.global::<Keys>();
    let w = ui.as_weak();
    k.on_assign(move |key, force| {
        if let Some(ui) = w.upgrade() {
            editor::assign(&ui, &key, force)
        }
    });
    let w = ui.as_weak();
    k.on_arrows(move |swap| {
        if let Some(ui) = w.upgrade() {
            editor::arrows(&ui, swap)
        }
    });
    let w = ui.as_weak();
    k.on_surface(move |key| {
        if let Some(ui) = w.upgrade() {
            dispatch(&ui, &state, &key, false, false);
        }
    });
}

fn chord(key: &Key, m: ModifiersState) -> Option<String> {
    let s = match key {
        Key::Character(c) if c == " " => "Space".to_owned(),
        Key::Character(c) => c.to_uppercase(),
        Key::Named(
            NamedKey::Shift
            | NamedKey::Control
            | NamedKey::Alt
            | NamedKey::Super
            | NamedKey::Escape
            | NamedKey::Tab
            | NamedKey::F5
            | NamedKey::F11,
        ) => return None,
        Key::Named(n) => format!("{n:?}").trim_start_matches("Arrow").to_owned(),
        _ => return None,
    };
    if m.super_key()
        || (m.control_key() && ["1", "2", "3", "4", "O", "P", "M"].contains(&s.as_str()))
        || (m.alt_key() && s == "F4")
    {
        return None;
    }
    let mut key = String::new();
    if m.control_key() {
        key.push_str("Ctrl+");
    }
    if m.alt_key() {
        key.push_str("Alt+");
    }
    if m.shift_key() && s != "+" {
        key.push_str("Shift+");
    }
    key.push_str(&s);
    Some(key)
}
pub fn handle(ui: &MainWindow, state: &State, event: &WindowEvent, m: ModifiersState) -> bool {
    let k = ui.global::<Keys>();
    let capture = ui.get_show_options() && k.get_capture() >= 0;
    if !capture && (ui.get_current() == 0 || ui.get_show_options()) {
        return false;
    }
    let (key, repeat, keyboard) = match event {
        WindowEvent::KeyboardInput { event: e, .. } if e.state == ElementState::Pressed => {
            if capture && e.logical_key == Key::Named(NamedKey::Escape) {
                k.set_capture(-1);
                return true;
            }
            let Some(key) = chord(&e.logical_key, m) else {
                return capture;
            };
            (key, e.repeat, true)
        }
        WindowEvent::MouseInput {
            button,
            state: ElementState::Pressed,
            ..
        } => (
            match button {
                MouseButton::Back => "Mouse back",
                MouseButton::Forward => "Mouse forward",
                _ => return false,
            }
            .to_owned(),
            false,
            false,
        ),
        _ => return false,
    };
    if capture {
        if !repeat && k.get_conflict().is_empty() {
            editor::assign(ui, &key, false);
        }
        true
    } else {
        dispatch(ui, state, &key, repeat, keyboard)
    }
}
fn dispatch(ui: &MainWindow, state: &State, key: &str, repeat: bool, keyboard: bool) -> bool {
    let (a, v, p, l) = (
        ui.global::<Audio>(),
        ui.global::<Video>(),
        ui.global::<Photo>(),
        ui.global::<Lists>(),
    );
    let view = ui.get_current();
    if ui.get_show_options()
        || match view {
            1 => {
                !a.get_loaded()
                    || a.get_menu()
                    || (a.get_files() && (!a.get_queue() || l.get_dual()))
                    || (a.get_queue()
                        && l.get_playlists()
                        && matches!(
                            l.get_page(),
                            Sheet::Rename | Sheet::Create | Sheet::Delete | Sheet::Picker
                        ))
            }
            2 => !v.get_loaded() || v.get_browsing() || v.get_menu(),
            3 => !p.get_loaded() || p.get_browsing() || p.get_menu(),
            _ => true,
        }
    {
        return false;
    }
    let Some(name) = state
        .borrow()
        .bindings
        .iter()
        .find(|r| r.view == view && (r.first == key || r.second == key))
        .map(|r| r.name.clone())
    else {
        return false;
    };
    let name = name.as_str();
    if repeat
        && !matches!(
            name,
            "Volume up" | "Volume down" | "Seek back" | "Seek forward" | "Zoom in" | "Zoom out"
        )
    {
        return true;
    }
    let d = if matches!(
        name,
        "Previous" | "Previous frame" | "Volume down" | "Seek back" | "Zoom out"
    ) {
        -1
    } else {
        1
    };
    if view == 3 {
        p.invoke_wake();
        match name {
            "Previous" | "Next" => p.invoke_command("next".into(), d),
            "Fit" => p.invoke_fit(),
            "Actual pixels" => p.invoke_actual(),
            "Rotate" => p.invoke_rotate(),
            "Zoom in" | "Zoom out" => p.invoke_magnify(d),
            "File info" => p.set_info(!p.get_info()),
            "Format filter" => p.invoke_command("edit".into(), 0),
            "Files" => p.invoke_command("files".into(), 0),
            _ => return false,
        }
    } else {
        if view == 2 {
            v.invoke_wake();
        }
        let delta = d as f32;
        let (action, value) = match name {
            "Previous" | "Next" => (if view == 2 { "neighbor" } else { "next" }, delta),
            "Play / pause" => ("toggle", 0.),
            "Mute" => ("mute", 0.),
            "Volume up" | "Volume down" => (
                "volume",
                if view == 2 {
                    v.get_volume()
                } else {
                    a.get_volume()
                } + delta * 0.05,
            ),
            "Seek back" | "Seek forward" => ("skip", delta * 10.),
            "Previous frame" | "Next frame" if !v.get_playing() => {
                if keyboard {
                    v.set_hold(d);
                }
                ("step", delta)
            }
            "File info" => {
                v.set_info(!v.get_info());
                return true;
            }
            "Close media" => ("close", 0.),
            "Files" => ("files", 0.),
            "Queue" => ("queue", 0.),
            "Repeat" => ("repeat", 0.),
            "Shuffle" => ("shuffle", 0.),
            "Spectrum" => ("spectrum", 0.),
            _ => return false,
        };
        if view == 2 {
            v.invoke_command(action.into(), value);
        } else {
            a.invoke_command(action.into(), value);
        }
    }
    true
}
