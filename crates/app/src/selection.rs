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
            Self::Images => &["jpg", "jpeg", "png", "gif", "webp", "bmp"],
        }
    }

    fn classify(path: &Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?;
        Self::ALL
            .into_iter()
            .find(|s| s.extensions().iter().any(|e| ext.eq_ignore_ascii_case(e)))
    }
}

#[derive(Default)]
pub struct Session {
    pub active: Section,
    pub messages: [String; 4],
}

impl Session {
    pub fn visit(&mut self, section: Section) {
        self.active = section;
    }

    pub fn accept(&mut self, result: Result<(Section, String), String>) {
        let message = match result {
            Ok((section, message)) => {
                self.visit(section);
                message
            }
            Err(message) => message,
        };
        self.messages[self.active as usize] = message;
    }
}

// Run on a worker. Milestone A identifies local selections without decoding media.
pub fn inspect(path: &Path, section: Section) -> Result<(Section, String), String> {
    let name = path
        .file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy();
    let metadata = path.metadata().map_err(|_| "Can't access this location.")?;
    if metadata.is_dir() {
        let mut counts = [0usize; 4];
        for entry in path
            .read_dir()
            .map_err(|_| "Can't read this folder.")?
            .flatten()
        {
            if let Some(kind) = Section::classify(&entry.path())
                && entry.file_type().is_ok_and(|t| t.is_file())
            {
                counts[kind as usize] += 1;
            }
        }
        return folder_result(&name, section, counts);
    }
    let kind = Section::classify(path).ok_or("Choose an audio, video or image file.")?;
    Ok((
        kind,
        format!("Selected {name}   ·   File preview unavailable in Milestone A"),
    ))
}

fn folder_result(
    name: &str,
    section: Section,
    counts: [usize; 4],
) -> Result<(Section, String), String> {
    let matches: Vec<_> = Section::ALL
        .into_iter()
        .filter(|&s| counts[s as usize] > 0 && (section == Section::Home || section == s))
        .collect();
    match matches.as_slice() {
        [] => Err(format!("No matching media in {name}")),
        [one] => {
            let count = counts[*one as usize];
            let noun = if count == 1 { "file" } else { "files" };
            Ok((
                *one,
                format!("{name}   ·   {count} matching {noun}   ·   Preview build"),
            ))
        }
        _ => Ok((
            Section::Home,
            format!(
                "{name}   ·   {} audio   ·   {} videos   ·   {} images",
                counts[1], counts[2], counts[3]
            ),
        )),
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
    #[test]
    fn folder_counts_follow_the_selected_viewer() {
        let counts = [0, 4, 0, 2];
        assert_eq!(
            folder_result("Mix", Section::Home, counts).unwrap().0,
            Section::Home
        );
        assert_eq!(
            folder_result("Mix", Section::Images, counts).unwrap().0,
            Section::Images
        );
        assert!(folder_result("Mix", Section::Video, counts).is_err());
        assert_eq!(
            folder_result("Songs", Section::Home, [0, 3, 0, 0])
                .unwrap()
                .0,
            Section::Audio
        );
    }
    #[test]
    fn folder_inspection_counts_only_immediate_files() {
        use std::fs;

        let dir = std::env::temp_dir().join(format!("rave-mp-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let nested = dir.join("folder.png");
        fs::create_dir(&nested).unwrap();
        let files = [
            dir.join("photo.PNG"),
            dir.join("song.mp3"),
            dir.join("notes.txt"),
            nested.join("hidden.jpg"),
        ];
        for file in &files {
            fs::File::create_new(file).unwrap();
        }
        let home = inspect(&dir, Section::Home);
        let images = inspect(&dir, Section::Images);
        let videos = inspect(&dir, Section::Video);
        for file in &files {
            fs::remove_file(file).unwrap();
        }
        fs::remove_dir(nested).unwrap();
        fs::remove_dir(dir).unwrap();

        assert_eq!(home.unwrap().0, Section::Home);
        let (section, status) = images.unwrap();
        assert_eq!(section, Section::Images);
        assert!(status.contains("1 matching file   ·"));
        assert!(videos.is_err());
    }

    #[test]
    fn changing_sections_preserves_selection() {
        let mut state = Session::default();
        state.accept(Ok((Section::Video, "Demo".into())));
        state.visit(Section::Images);
        state.accept(Err("unavailable".into()));
        state.visit(Section::Video);
        assert_eq!(state.messages[state.active as usize], "Demo");
    }
}
