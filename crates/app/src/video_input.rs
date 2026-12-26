use crate::{
    Library, MainWindow, Video, browser::Move, navigation, selection::Section, state::State,
    video::Command,
};
use slint::{
    ComponentHandle,
    winit_030::winit::{
        event::{ElementState, WindowEvent},
        keyboard::{Key, ModifiersState, NamedKey},
    },
};

pub fn bind(ui: &MainWindow, state: State) {
    let weak = ui.as_weak();
    ui.global::<Video>().on_command(move |name, value| {
        let Some(ui) = weak.upgrade() else { return };
        let v = ui.global::<Video>();
        if ui.get_current() != Section::Video as i32 || !v.get_loaded() || ui.get_show_options() {
            return;
        }
        let command = match name.as_str() {
            "toggle" => {
                let playing = !v.get_playing();
                v.set_playing(playing);
                if playing {
                    v.set_hold(0);
                }
                Command::Play(playing)
            }
            "audio" | "subtitles" => Command::Track(name == "subtitles", value as i32),
            "seek" => Command::Seek(value.clamp(0., 1.) as f64),
            "skip" => Command::Skip(value as i64),
            "rate" => {
                v.set_menu(false);
                Command::Rate(value.clamp(0.25, 2.) as f64)
            }
            "step" if !v.get_playing() => Command::Step(value > 0.),
            "volume" => {
                v.set_volume(value.clamp(0., 1.));
                v.set_muted(false);
                Command::Volume(v.get_volume() as f64, false)
            }
            "mute" => {
                v.set_muted(!v.get_muted());
                Command::Volume(v.get_volume() as f64, v.get_muted())
            }
            "fullscreen" => {
                ui.window().set_fullscreen(!ui.window().is_fullscreen());
                return;
            }
            "files" => {
                v.set_menu(false);
                v.set_hold(0);
                v.set_browsing(!v.get_browsing());
                return;
            }
            "close" => {
                v.set_loaded(false);
                v.set_playing(false);
                v.set_frame(Default::default());
                Command::Close
            }
            "neighbor" => {
                let dest = state
                    .borrow()
                    .player
                    .adjacent(value as i32, ui.global::<crate::Settings>().get_wrapping());
                let play = match state.borrow().prefs.behavior.neighbor {
                    1 => true,
                    2 => false,
                    _ => v.get_playing(),
                };
                if let Some(path) = dest {
                    v.set_hold(0);
                    navigation::open(&ui, state.clone(), path, Move::Neighbor(play));
                }
                return;
            }
            _ => return,
        };
        state.borrow().player.send(command);
    });
}

pub fn handle(ui: &MainWindow, event: &WindowEvent, mods: ModifiersState) -> bool {
    let v = ui.global::<Video>();
    if !v.get_loaded() || ui.get_current() != Section::Video as i32 {
        return false;
    }
    if matches!(event, WindowEvent::Focused(false)) || ui.get_show_options() {
        v.set_hold(0);
        return false;
    }
    match event {
        WindowEvent::CursorMoved { position, .. } => {
            let window = ui.window();
            let from_bottom = window.size().height as f64 - position.y;
            v.set_over_controls(from_bottom <= 72. * window.scale_factor() as f64);
            v.set_keyboard_focus(false);
            v.invoke_wake();
        }
        WindowEvent::CursorLeft { .. } => v.set_over_controls(false),
        _ => {}
    }
    let WindowEvent::KeyboardInput { event: key, .. } = event else {
        return false;
    };
    if key.state == ElementState::Released {
        v.set_hold(0);
        return false;
    }
    if key.logical_key == Key::Named(NamedKey::Escape) {
        if !ui.global::<Library>().get_warning().is_empty() {
            return false;
        }
        if v.get_menu() {
            v.set_menu(false);
            return true;
        }
        if v.get_browsing() {
            v.set_browsing(false);
            return true;
        }
    }
    if v.get_browsing() || mods.alt_key() || mods.super_key() {
        return false;
    }
    v.invoke_wake();
    if key.logical_key == Key::Named(NamedKey::Tab) {
        v.set_keyboard_focus(true);
    }
    key.logical_key == Key::Named(NamedKey::F5)
}
