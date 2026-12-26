use gst::{prelude::*, tags};
use slint::{Rgba8Pixel, SharedPixelBuffer};

type Artwork = SharedPixelBuffer<Rgba8Pixel>;

#[derive(Default)]
pub struct Metadata {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub year: Option<i32>,
    pub bitrate: u32,
    pub fallback: Option<Artwork>,
    pub cover: Option<Artwork>,
    pub format: String,
}

impl Metadata {
    pub fn new(path: &std::path::Path) -> Self {
        let fallback = path.parent().and_then(|folder| {
            ["cover.jpg", "folder.jpg", "cover.png"]
                .iter()
                .find_map(|name| {
                    let f = folder.join(name);
                    let meta = f.symlink_metadata().ok()?;
                    if !meta.is_file() || meta.len() > 12 * 1024 * 1024 {
                        return None;
                    }
                    decode(&std::fs::read(f).ok()?)
                })
        });
        Self {
            fallback,
            ..Self::default()
        }
    }
    pub fn read(&mut self, t: &gst::TagListRef) {
        if let Some(tag) = t
            .get::<tags::Bitrate>()
            .or_else(|| t.get::<tags::NominalBitrate>())
        {
            self.bitrate = tag.get();
        }
        if let Some(tag) = t.get::<tags::Title>() {
            self.title = tag.get().to_owned();
        }
        if let Some(tag) = t
            .get::<tags::Artist>()
            .or_else(|| t.get::<tags::AlbumArtist>())
        {
            self.artist = tag.get().to_owned();
        }
        if let Some(tag) = t.get::<tags::Album>() {
            self.album = tag.get().to_owned();
        }
        if let Some(date) = t.get::<tags::DateTime>() {
            self.year = Some(date.get().year());
        }
        if self.cover.is_none() {
            self.cover = t
                .get::<tags::Image>()
                .map(|tag| tag.get())
                .or_else(|| t.get::<tags::PreviewImage>().map(|tag| tag.get()))
                .and_then(artwork);
        }
    }

    pub fn describe(&mut self, filter: &gst::Element) {
        let Some(caps) = filter.static_pad("sink").and_then(|pad| pad.current_caps()) else {
            return;
        };
        let Some(raw) = caps.structure(0) else { return };
        let (Ok(rate), Ok(channels)) = (raw.get::<i32>("rate"), raw.get::<i32>("channels")) else {
            return;
        };
        let layout = match channels {
            1 => "Mono".to_owned(),
            2 => "Stereo".to_owned(),
            n => format!("{n} ch"),
        };
        self.format = format!("{} kHz   ·   {layout}", rate as f32 / 1000.);
    }
}

// Only decode bounded embedded art. Never access external tag URLs.
fn artwork(sample: gst::Sample) -> Option<Artwork> {
    let buffer = sample.buffer()?;
    if buffer.size() > 12 * 1024 * 1024 {
        return None;
    }
    let map = buffer.map_readable().ok()?;
    decode(map.as_slice())
}
fn decode(data: &[u8]) -> Option<Artwork> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(data))
        .with_guessed_format()
        .ok()?;
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(6000);
    limits.max_image_height = Some(6000);
    limits.max_alloc = Some(96 * 1024 * 1024);
    reader.limits(limits);
    let img = reader.decode().ok()?;
    let thumb = img.thumbnail(768, 768).into_rgba8();
    Some(Artwork::clone_from_slice(
        thumb.as_raw(),
        thumb.width(),
        thumb.height(),
    ))
}
