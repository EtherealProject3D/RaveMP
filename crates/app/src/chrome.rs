use crate::MainWindow;
use slint::{
    ComponentHandle,
    winit_030::{
        WinitWindowAccessor,
        winit::{
            platform::windows::{CornerPreference, WindowExtWindows},
            raw_window_handle::{HasWindowHandle, RawWindowHandle},
        },
    },
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
    Graphics::Gdi::ScreenToClient,
    UI::{
        Input::KeyboardAndMouse::{TME_LEAVE, TME_NONCLIENT, TRACKMOUSEEVENT, TrackMouseEvent},
        Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass},
        WindowsAndMessaging::*,
    },
};

// The OS owns resize, title dragging, double-click and Snap Layouts. Interactive
// Slint children stay in the client area. All geometry is in logical pixels.
struct Frame {
    width: f32,
    height: f32,
    title: f32,
    button: f32,
    nav: std::ops::Range<f32>,
    maximized: bool,
}

impl Frame {
    fn hit(&self, x: f32, y: f32) -> u32 {
        if self.title == 0.0 {
            return HTCLIENT;
        }
        if !self.maximized {
            let (left, right, top, bottom) =
                (x < 6., x >= self.width - 6., y < 5., y >= self.height - 6.);
            match (left, right, top, bottom) {
                (true, _, true, _) => return HTTOPLEFT,
                (_, true, true, _) => return HTTOPRIGHT,
                (true, _, _, true) => return HTBOTTOMLEFT,
                (_, true, _, true) => return HTBOTTOMRIGHT,
                (true, _, _, _) => return HTLEFT,
                (_, true, _, _) => return HTRIGHT,
                (_, _, true, _) => return HTTOP,
                (_, _, _, true) => return HTBOTTOM,
                _ => {}
            }
        }
        let from_right = self.width - x;
        if y >= self.title || self.nav.contains(&x) {
            HTCLIENT
        } else if from_right > self.button && from_right <= 2.0 * self.button {
            HTMAXBUTTON
        } else if from_right <= 4.0 * self.button + 10.0 {
            HTCLIENT
        } else {
            HTCAPTION
        }
    }
}

pub async fn install(ui: &MainWindow) -> Result<(), Box<dyn std::error::Error>> {
    let win = ui.window().winit_window().await?;
    let RawWindowHandle::Win32(handle) = win.window_handle()?.as_raw() else {
        return Err("Expected a Win32 window".into());
    };
    win.set_undecorated_shadow(true);
    win.set_corner_preference(CornerPreference::Round);
    let state = Box::into_raw(Box::new(ui.as_weak()));
    // SAFETY: registered on the HWND's UI thread. On success WM_NCDESTROY
    // owns the allocation. Only a weak reference is held across messages.
    unsafe {
        if SetWindowSubclass(
            handle.hwnd.get() as HWND,
            Some(frame_proc),
            1,
            state as usize,
        ) == 0
        {
            drop(Box::from_raw(state));
            return Err("Unable to install window frame".into());
        }
    }
    Ok(())
}

unsafe extern "system" fn frame_proc(
    hwnd: HWND,
    msg: u32,
    w: WPARAM,
    l: LPARAM,
    id: usize,
    data: usize,
) -> LRESULT {
    let ptr = data as *mut slint::Weak<MainWindow>;
    // SAFETY: Windows dispatches these messages synchronously to the HWND owner.
    // The registered pointer stays valid until the final message removes it.
    unsafe {
        // HTMAXBUTTON enables Windows Snap Layouts on hover. A frameless
        // window also needs to dispatch the button's system command itself.
        if w == HTMAXBUTTON as usize {
            if matches!(msg, WM_NCLBUTTONDOWN | WM_NCLBUTTONDBLCLK) {
                let command = if IsZoomed(hwnd) != 0 {
                    SC_RESTORE
                } else {
                    SC_MAXIMIZE
                };
                PostMessageW(hwnd, WM_SYSCOMMAND, command as usize, 0);
                return 0;
            }
            if msg == WM_NCLBUTTONUP {
                return 0;
            }
        }
        if msg == WM_NCLBUTTONDBLCLK
            && (*ptr)
                .upgrade()
                .is_some_and(|ui| ui.global::<crate::Audio>().get_compact())
        {
            return 0;
        }
        if msg == WM_NCDESTROY {
            RemoveWindowSubclass(hwnd, Some(frame_proc), id);
            drop(Box::from_raw(ptr));
        } else if matches!(msg, WM_NCHITTEST | WM_NCMOUSEMOVE | WM_NCMOUSELEAVE)
            && let Some(ui) = (*ptr).upgrade()
        {
            if msg == WM_NCHITTEST && !ui.get_show_options() {
                let mut p = POINT {
                    x: l as i16 as i32,
                    y: (l >> 16) as i16 as i32,
                };
                if ScreenToClient(hwnd, &mut p) != 0 {
                    let scale = ui.window().scale_factor();
                    let size = ui.window().size().to_logical(scale);
                    if ui.global::<crate::Audio>().get_compact() {
                        let (x, y) = (p.x as f32 / scale, p.y as f32 / scale);
                        return if y < 23. && x > 112. && x < size.width - 120. {
                            HTCAPTION as LRESULT
                        } else {
                            HTCLIENT as LRESULT
                        };
                    }
                    let frame = Frame {
                        width: size.width,
                        height: size.height,
                        title: ui.get_header_height(),
                        button: ui.get_caption_width(),
                        nav: ui.get_nav_start()..ui.get_nav_end(),
                        maximized: IsZoomed(hwnd) != 0,
                    };
                    return frame.hit(p.x as f32 / scale, p.y as f32 / scale) as LRESULT;
                }
            } else if msg != WM_NCHITTEST {
                let hover = msg == WM_NCMOUSEMOVE && w == HTMAXBUTTON as usize;
                if hover && !ui.get_max_hover() {
                    let mut track = TRACKMOUSEEVENT {
                        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE | TME_NONCLIENT,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut track);
                }
                ui.set_max_hover(hover);
            }
        }
        DefSubclassProc(hwnd, msg, w, l)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn caption_respects_navigation_buttons_and_resize_edges() {
        let mut f = Frame {
            width: 960.,
            height: 575.,
            title: 44.,
            button: 39.,
            nav: 248.0..712.0,
            maximized: false,
        };
        for (x, y, hit) in [
            (12., 24., HTCAPTION),
            (410., 25., HTCLIENT),
            (901., 22., HTMAXBUTTON),
            (940., 22., HTCLIENT),
            (958., 573., HTBOTTOMRIGHT),
            (1., 3., HTTOPLEFT),
            (540., 500., HTCLIENT),
        ] {
            assert_eq!(f.hit(x, y), hit);
        }
        f.maximized = true;
        assert_eq!(f.hit(0., 1.), HTCAPTION);
        f.title = 0.;
        assert_eq!(f.hit(901., 22.), HTCLIENT);
    }
}
