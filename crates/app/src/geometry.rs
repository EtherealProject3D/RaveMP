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
        // Truncation at fractional DPI can lose a logical pixel on each relaunch.
        let mut size = PhysicalSize::new(
            (self.width.clamp(600, 16384) as f32 * scale).round() as u32,
            (self.height.clamp(360, 16384) as f32 * scale).round() as u32,
        );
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
pub fn apply_scale(ui: &MainWindow, percent: u16) {
    let window = ui.window();
    let scale_factor = if percent == 0 {
        window
            .with_winit_window(|w| w.scale_factor() as f32)
            .unwrap_or(window.scale_factor())
    } else {
        f32::from(percent) / 100.
    };
    if window.scale_factor() == scale_factor {
        return;
    }
    let old = window.size();
    let logical = old.to_logical(window.scale_factor());
    let pos = window.position();
    use slint::platform::WindowEvent;
    window.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor });
    // The OS need not emit a resize when maximized or capped by this display.
    // Recompute the logical surface even when physical dimensions stay fixed.
    window.dispatch_event(WindowEvent::Resized {
        size: old.to_logical(scale_factor),
    });
    if !window.is_maximized() && !window.is_fullscreen() && !window.is_minimized() {
        let compact = ui.global::<Audio>().get_compact();
        let min = if compact {
            LogicalSize::new(480., 150.)
        } else {
            LogicalSize::new(600., 360.)
        };
        let minimum = min.to_physical(scale_factor);
        window.with_winit_window(|w| {
            w.set_min_inner_size(Some(slint::winit_030::winit::dpi::PhysicalSize::new(
                minimum.width,
                minimum.height,
            )));
        });
        if compact {
            window.set_size(logical.to_physical(scale_factor));
        } else {
            place(
                ui,
                Some(Bounds {
                    x: pos.x,
                    y: pos.y,
                    width: logical.width.round() as u32,
                    height: logical.height.round() as u32,
                }),
                Some(scale_factor),
            );
        }
    }
    window.request_redraw();
}

pub fn restore(ui: &MainWindow, bounds: Option<Bounds>, percent: u16) {
    if cfg!(feature = "review") && std::env::var_os("SLINT_SCALE_FACTOR").is_some() {
        place(ui, bounds, Some(ui.window().scale_factor()));
        return;
    }
    if percent != 0 {
        apply_scale(ui, percent);
    }
    place(
        ui,
        bounds,
        (percent != 0).then(|| ui.window().scale_factor()),
    );
}

fn place(ui: &MainWindow, bounds: Option<Bounds>, fixed: Option<f32>) {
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
        fixed.unwrap_or_else(|| m.scale_factor() as f32),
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
    // The winit event filter runs before Slint updates its cached dimensions.
    let size = w
        .with_winit_window(|native| {
            let current = native.inner_size();
            PhysicalSize::new(current.width, current.height)
        })
        .unwrap_or_else(|| w.size())
        .to_logical(w.scale_factor());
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
fn fixed_scale_round_trips_without_shrinking() {
    let b = Bounds {
        x: 50,
        y: 50,
        width: 961,
        height: 575,
    };
    for scale in [1., 1.1, 1.25, 1.5, 1.75, 2.] {
        let (_, size) = b.fit((0, 0), (3840, 2160), scale);
        let logical = size.to_logical(scale);
        assert_eq!(logical.width.round() as u32, b.width);
        assert_eq!(logical.height.round() as u32, b.height);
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
