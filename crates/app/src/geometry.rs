use crate::{Audio, MainWindow, state::State};
use serde::{Deserialize, Serialize};
use slint::{
    ComponentHandle, LogicalSize, PhysicalPosition, PhysicalSize, winit_030::WinitWindowAccessor,
};
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Bounds {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}
impl Bounds {
    fn fit(
        self,
        origin: (i32, i32),
        screen: (u32, u32),
        scale: f32,
    ) -> (PhysicalPosition, PhysicalSize) {
        let mut size = LogicalSize::new(
            self.width.clamp(600, 16384) as f32,
            self.height.clamp(360, 16384) as f32,
        )
        .to_physical(scale);
        size.width = size.width.min(screen.0);
        size.height = size.height.min(
            screen
                .1
                .saturating_sub((48. * scale) as u32)
                .max((360. * scale) as u32),
        );
        let x = self.x.clamp(
            origin.0,
            origin
                .0
                .saturating_add(screen.0.saturating_sub(size.width) as i32),
        );
        let y = self.y.clamp(
            origin.1,
            origin
                .1
                .saturating_add(screen.1.saturating_sub(size.height) as i32),
        );
        (PhysicalPosition::new(x, y), size)
    }
}
pub fn restore(ui: &MainWindow, bounds: Option<Bounds>) {
    let Some(b) = bounds else {
        return;
    };
    let window = ui.window();
    let Some(Some(m)) = window.with_winit_window(|w| {
        w.available_monitors()
            .find(|m| {
                let p = m.position();
                b.x >= p.x
                    && b.y >= p.y
                    && b.x < p.x + m.size().width as i32
                    && b.y < p.y + m.size().height as i32
            })
            .or_else(|| w.current_monitor())
            .or_else(|| w.primary_monitor())
    }) else {
        return;
    };
    let (pos, size) = b.fit(
        m.position().into(),
        m.size().into(),
        if std::env::var_os("SLINT_SCALE_FACTOR").is_some() {
            window.scale_factor()
        } else {
            m.scale_factor() as f32
        },
    );
    window.set_position(pos);
    window.set_size(size);
}
pub fn remember(ui: &MainWindow, state: &State) {
    let w = ui.window();
    if w.is_maximized()
        || w.is_fullscreen()
        || w.is_minimized()
        || ui.global::<Audio>().get_compact()
    {
        return;
    }
    let p = w.position();
    let size = w.size().to_logical(w.scale_factor());
    if size.width >= 599. && size.height >= 359. && p.x > -30000 && p.y > -30000 {
        state.borrow_mut().prefs.bounds = Some(Bounds {
            x: p.x,
            y: p.y,
            width: size.width.round() as u32,
            height: size.height.round() as u32,
        });
    }
}
#[test]
fn clamp_disconnected_screen() {
    let b = Bounds {
        x: 2480,
        y: -20,
        width: 1100,
        height: 550,
    };
    let (p, s) = b.fit((-1920, 0), (1920, 1080), 1.5);
    assert_eq!((p.x, p.y, s.width, s.height), (-1650, 0, 1650, 825));
}
