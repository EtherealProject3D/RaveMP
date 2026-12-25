use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::{mem::size_of, path::Path, sync::mpsc};
use windows::{
    Win32::{
        Foundation::SIZE,
        Graphics::Gdi::*,
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize},
        UI::Shell::{IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_THUMBNAILONLY},
    },
    core::HSTRING,
};

type Pixels = SharedPixelBuffer<Rgba8Pixel>;
type Job = Box<dyn FnOnce() + Send>;
#[derive(Clone)]
pub struct Worker(mpsc::Sender<Job>);

impl Worker {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel::<Job>();
        std::thread::spawn(move || {
            // SAFETY: balance initialization on this one dedicated thread.
            let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
            for job in rx {
                job();
            }
            if initialized {
                unsafe { CoUninitialize() };
            }
        });
        Self(tx)
    }

    pub fn load(
        &self,
        path: std::path::PathBuf,
        lifetime: std::sync::Weak<()>,
        done: impl FnOnce(Option<slint::Image>) + 'static,
    ) {
        let (tx, rx) = futures_channel::oneshot::channel();
        let _ = self.0.send(Box::new(move || {
            if lifetime.strong_count() > 0 && !tx.is_canceled() {
                let _ = tx.send(fetch(&path));
            }
        }));
        let _task = slint::spawn_local(async move {
            if let Ok(pixels) = rx.await {
                done(pixels.map(slint::Image::from_rgba8_premultiplied));
            }
        });
    }
}

// Ask the Windows thumbnail provider for a scaled bitmap. A missing provider
// leaves the type icon in place. No player or full-resolution decoder is needed.
fn fetch(path: &Path) -> Option<Pixels> {
    let name = HSTRING::from(path.as_os_str());
    // SAFETY: COM is confined to this worker. We own the returned bitmap,
    // convert it into a bounded, top-down 32-bit buffer and release all handles.
    unsafe {
        let factory: IShellItemImageFactory = SHCreateItemFromParsingName(&name, None).ok()?;
        let bitmap = factory
            .GetImage(SIZE { cx: 384, cy: 384 }, SIIGBF_THUMBNAILONLY)
            .ok()?;
        let result = read_bitmap(bitmap);
        let _ = DeleteObject(bitmap.into());
        result
    }
}

unsafe fn read_bitmap(bitmap: HBITMAP) -> Option<Pixels> {
    let mut bm = BITMAP::default();
    // SAFETY: the caller owns bitmap until return. The DIB dimensions and
    // buffer length agree; 32 bits per pixel also satisfies DWORD alignment.
    unsafe {
        if GetObjectW(
            bitmap.into(),
            size_of::<BITMAP>() as i32,
            Some((&raw mut bm).cast()),
        ) == 0
        {
            return None;
        }
        let (w, h) = (bm.bmWidth, bm.bmHeight);
        if !(1..=1024).contains(&w) || !(1..=1024).contains(&h) {
            return None;
        }
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = Pixels::new(w as u32, h as u32);
        let bytes = pixels.make_mut_bytes();
        let dc = GetDC(None);
        if dc.is_invalid() {
            return None;
        }
        let rows = GetDIBits(
            dc,
            bitmap,
            0,
            h as u32,
            Some(bytes.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, dc);
        if rows != h {
            return None;
        }
        let pixels_bgra = bytes.as_chunks_mut::<4>().0;
        let opaque = pixels_bgra.iter().all(|p| p[3] == 0);
        for pixel in pixels_bgra {
            pixel.swap(0, 2);
            if opaque {
                pixel[3] = 255;
            }
        }
        Some(pixels)
    }
}
