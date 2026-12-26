use std::path::Path;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum Section {
    #[default]
    Home,
    Audio,
    Video,
    Images,
}

impl Section {
    pub const ALL: [Self; 4] = [Self::Home, Self::Audio, Self::Video, Self::Images];

    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Self::Home => &[],
            Self::Audio => &["mp3", "flac", "wav", "ogg", "m4a", "aac", "opus"],
            Self::Video => &["mp4", "mkv", "mov", "avi", "wmv", "webm", "m4v"],
            Self::Images => &[
                "jpg", "jpeg", "png", "gif", "webp", "bmp", "ico", "ppm", "pgm", "pbm", "pnm",
                "tga",
            ],
        }
    }

    pub fn classify(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        Self::ALL
            .into_iter()
            .find(|s| s.extensions().iter().any(|e| ext.eq_ignore_ascii_case(e)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classification_uses_the_last_extension_and_ignores_case() {
        for (path, want) in [
            ("a.mp3.JPG", Some(Section::Images)),
            ("a.FlAc", Some(Section::Audio)),
            ("b.MkV", Some(Section::Video)),
            ("a.png.txt", None),
            ("folder", None),
        ] {
            assert_eq!(Section::classify(Path::new(path)), want);
        }
    }
}
