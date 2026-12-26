use super::after;
use crate::{MainWindow, Photo};
use slint::{
    ComponentHandle, LogicalPosition,
    platform::{PointerEventButton, WindowEvent},
};

pub(in crate::review) fn click(ui: &MainWindow, x: f32, y: f32) {
    let position = LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    ui.window()
        .dispatch_event(WindowEvent::PointerPressed { position, button });
    ui.window()
        .dispatch_event(WindowEvent::PointerReleased { position, button });
}

pub(super) fn exercise(ui: &MainWindow) {
    for i in 0..15 {
        after(ui, i * 225, move |ui| {
            let p = ui.global::<Photo>();
            let press = |x, y| click(&ui, x, y);
            match i {
                0 => press(930., 280.),
                1 => {
                    assert_eq!(p.get_title(), "05.jpeg");
                    press(30., 280.);
                }
                2 => {
                    assert_eq!(p.get_title(), "03.png");
                    press(428., 547.);
                }
                3 => {
                    assert_eq!(p.get_zoom(), 1.);
                    let button = PointerEventButton::Left;
                    let point = LogicalPosition::new;
                    ui.window().dispatch_event(WindowEvent::PointerPressed {
                        position: point(480., 270.),
                        button,
                    });
                    ui.window().dispatch_event(WindowEvent::PointerMoved {
                        position: point(546., 299.),
                    });
                    ui.window().dispatch_event(WindowEvent::PointerReleased {
                        position: point(546., 299.),
                        button,
                    });
                    assert_eq!((p.get_pan_x(), p.get_pan_y()), (66., 29.));
                    ui.window().dispatch_event(WindowEvent::PointerScrolled {
                        position: point(646., 299.),
                        delta_x: 0.,
                        delta_y: 1.,
                    });
                    assert_eq!(p.get_zoom(), 1.25);
                    assert!((p.get_pan_x() - 41.).abs() < 1.);
                    press(351., 547.);
                }
                4 => {
                    assert_eq!(p.get_zoom(), 1.);
                    press(507., 547.);
                }
                5 => {
                    assert_eq!(p.get_zoom(), 1.25);
                    press(607., 547.);
                }
                6 => {
                    assert_eq!(p.get_turns(), 1);
                    assert_eq!(p.get_zoom(), 0.);
                    press(147., 547.);
                }
                7 => {
                    assert!(p.get_menu());
                    press(356., 318.);
                }
                8 => {
                    assert_eq!(p.get_matching(), 14);
                    press(582., 430.);
                }
                9 => {
                    assert_eq!(p.get_count(), 14);
                    assert_eq!(p.get_title(), "05.jpeg");
                    press(223., 547.);
                }
                10 => {
                    assert_eq!(p.get_count(), 18);
                    press(830., 547.);
                }
                11 => {
                    assert!(p.get_browsing());
                    press(251., 108.);
                }
                12 => {
                    assert!(!p.get_browsing());
                    press(877., 547.);
                }
                13 => {
                    assert!(p.get_info());
                    press(923., 547.);
                }
                _ => {
                    assert!(ui.window().is_fullscreen());
                    p.invoke_command("fullscreen".into(), 0);
                }
            }
        });
    }
}
