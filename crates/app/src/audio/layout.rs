use crate::{Audio, MainWindow};
use slint::{
    ComponentHandle, LogicalSize, PhysicalPosition, PhysicalSize, winit_030::WinitWindowAccessor,
};

#[derive(Default)]
pub(super) struct Layout {
    full: Option<(PhysicalPosition, PhysicalSize, bool, bool)>,
    mini: Option<PhysicalPosition>,
}

impl Layout {
    pub fn toggle(&mut self, ui: &MainWindow) {
        let a = ui.global::<Audio>();
        a.set_menu(false);
        let w = ui.window();
        if a.get_compact() {
            self.mini = Some(w.position());
            a.set_compact(false);
            if let Some((pos, size, max, screen)) = self.full.take() {
                if !max && !screen {
                    place(ui, pos, size);
                }
                w.set_maximized(max);
                w.set_fullscreen(screen);
            }
        } else {
            let pos = w.position();
            self.full = Some((pos, w.size(), w.is_maximized(), w.is_fullscreen()));
            w.set_fullscreen(false);
            w.set_maximized(false);
            a.set_compact(true);
            place(ui, self.mini.unwrap_or(pos), mini_size(ui));
        }
    }
}

fn mini_size(ui: &MainWindow) -> PhysicalSize {
    let a = ui.global::<Audio>();
    LogicalSize::new(
        480.,
        if a.get_queue() || a.get_files() {
            450.
        } else {
            150.
        },
    )
    .to_physical(ui.window().scale_factor())
}

pub(super) fn resize(ui: &MainWindow) {
    place(ui, ui.window().position(), mini_size(ui));
}

fn place(ui: &MainWindow, pos: PhysicalPosition, size: PhysicalSize) {
    let w = ui.window();
    let mut dest = pos;
    w.with_winit_window(|window| {
        let monitor = window
            .available_monitors()
            .find(|m| {
                let p = m.position();
                let s = m.size();
                pos.x >= p.x
                    && pos.y >= p.y
                    && pos.x < p.x + s.width as i32
                    && pos.y < p.y + s.height as i32
            })
            .or_else(|| window.current_monitor());
        if let Some(m) = monitor {
            let p = m.position();
            let s = m.size();
            dest.x = pos
                .x
                .clamp(p.x, p.x + s.width.saturating_sub(size.width) as i32);
            dest.y = pos
                .y
                .clamp(p.y, p.y + s.height.saturating_sub(size.height) as i32);
        }
        // The native minimum from the previous layout can outlive this event.
        window.set_min_inner_size(None::<slint::winit_030::winit::dpi::PhysicalSize<u32>>);
    });
    w.set_size(size);
    w.set_position(dest);
}
