use image::{DynamicImage, ImageDecoder, ImageReader, Limits};
use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
    time::SystemTime,
};

pub type Pixels = SharedPixelBuffer<Rgba8Pixel>;
pub const CACHE_BYTES: usize = 192 * 1024 * 1024;
const MAX_BYTES: usize = 256 * 1024 * 1024;

#[derive(PartialEq)]
struct Key {
    path: PathBuf,
    modified: Option<SystemTime>,
    size: u64,
}

#[derive(Default)]
pub struct Cache {
    recent: VecDeque<(Key, Pixels)>,
    bytes: usize,
}

fn size(w: u32, h: u32) -> Result<usize, &'static str> {
    let bytes = u64::from(w) * u64::from(h);
    if w == 0 || h == 0 || w > 16384 || h > 16384 || bytes > MAX_BYTES as u64 / 4 {
        return Err("Image exceeds the viewer’s size limit.");
    }
    Ok(bytes as usize * 4)
}

impl Cache {
    pub fn load(&mut self, path: &Path, budget: usize) -> Result<(Pixels, bool), &'static str> {
        let meta = path
            .metadata()
            .map_err(|_| "The file is no longer accessible.")?;
        let key = Key {
            path: path.to_owned(),
            modified: meta.modified().ok(),
            size: meta.len(),
        };
        if key.modified.is_some()
            && let Some(pos) = self.recent.iter().position(|(k, _)| *k == key)
        {
            let hit = self.recent.remove(pos).unwrap();
            let pixels = hit.1.clone();
            self.recent.push_front(hit);
            return Ok((pixels, true));
        }

        let mut reader = ImageReader::open(path)
            .map_err(|_| "Unable to read this file.")?
            .with_guessed_format()
            .map_err(|_| "Unknown image format.")?;
        let mut limits = Limits::default();
        limits.max_image_width = Some(16384);
        limits.max_image_height = Some(16384);
        limits.max_alloc = Some(MAX_BYTES as u64);
        reader.limits(limits);
        let mut decoder = reader
            .into_decoder()
            .map_err(|_| "Invalid, unsupported or oversized image.")?;
        let (w, h) = decoder.dimensions();
        let cost = size(w, h)?;
        if cost > budget || decoder.total_bytes() > MAX_BYTES as u64 {
            return Err("Image exceeds the decode budget.");
        }
        while self.bytes + cost > CACHE_BYTES || self.recent.len() >= 12 {
            let Some((_, old)) = self.recent.pop_back() else {
                break;
            };
            self.bytes -= old.as_bytes().len();
        }
        let orientation = decoder
            .orientation()
            .unwrap_or(image::metadata::Orientation::NoTransforms);
        let mut image =
            DynamicImage::from_decoder(decoder).map_err(|_| "This image could not be decoded.")?;
        image.apply_orientation(orientation);
        // Convert ordinary JPEGs directly into Slint's storage. Avoid another
        // full-size intermediate RGBA allocation on large RGB photos.
        let pixels = if let Some(rgb) = image.as_rgb8() {
            let mut pixels = Pixels::new(rgb.width(), rgb.height());
            for (dest, src) in pixels
                .make_mut_bytes()
                .as_chunks_mut::<4>()
                .0
                .iter_mut()
                .zip(rgb.as_raw().as_chunks::<3>().0)
            {
                *dest = [src[0], src[1], src[2], 255];
            }
            pixels
        } else {
            let rgba = image.into_rgba8();
            Pixels::clone_from_slice(rgba.as_raw(), rgba.width(), rgba.height())
        };
        if cost <= CACHE_BYTES {
            self.bytes += cost;
            self.recent.push_front((key, pixels.clone()));
        }
        Ok((pixels, false))
    }
    pub fn current(&mut self, path: &Path) -> Result<(Pixels, bool), &'static str> {
        self.load(path, MAX_BYTES)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guard_large_and_empty_dimensions() {
        assert!(size(0, 5).is_err());
        assert!(size(u32::MAX, u32::MAX).is_err());
        assert!(size(12000, 9000).is_err());
        assert_eq!(size(6000, 4000), Ok(96_000_000));
    }

    #[test]
    fn decode_supported_formats_and_reuse_cached_pixels() {
        let dir = std::env::temp_dir().join(format!("rave-images-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let img = image::RgbImage::from_pixel(16, 12, image::Rgb([0, 180, 240]));
        let mut cache = Cache::default();
        for ext in ["jpg", "jpeg", "png", "webp", "bmp", "gif"] {
            let path = dir.join(format!("test.{ext}"));
            img.save(&path).unwrap();
            assert!(cache.load(&path, 10).is_err());
            let (pixels, hit) = cache.current(&path).unwrap();
            assert!(!hit);
            assert_eq!((pixels.width(), pixels.height()), (16, 12));
            assert!(cache.current(&path).unwrap().1);
            std::fs::write(&path, b"broken").unwrap();
            assert!(cache.current(&path).is_err());
            std::fs::remove_file(path).unwrap();
        }
        std::fs::remove_dir(dir).unwrap();
    }
}
