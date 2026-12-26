use crate::selection::Section;
use std::{
    fs,
    path::{Path, PathBuf},
};
use windows::Win32::Storage::FileSystem::GetLogicalDrives;

#[derive(Clone, Debug)]
pub struct Entry {
    pub path: PathBuf,
    pub name: String,
    pub kind: Section, // Home denotes a directory.
    pub bytes: Option<u64>,
}

pub fn title(path: &Path) -> String {
    path.file_name()
        .unwrap_or(path.as_os_str())
        .to_string_lossy()
        .into_owned()
}

impl Entry {
    pub fn new(path: PathBuf, kind: Section) -> Self {
        Self {
            name: title(&path),
            path,
            kind,
            bytes: None,
        }
    }
    pub fn size(&self) -> String {
        match self.bytes {
            Some(b) if b >= 1048576 => format!("{:.1} MB", b as f64 / 1048576.),
            Some(b) => format!("{} KB", b.div_ceil(1024)),
            None => String::new(),
        }
    }
}

#[derive(Default)]
pub struct Listing {
    pub folders: Vec<Entry>,
    pub files: Vec<Entry>,
}

pub fn drives() -> Vec<PathBuf> {
    // SAFETY: no input or pointers, one bit for each mounted drive letter.
    let mask = unsafe { GetLogicalDrives() };
    (0..26)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| PathBuf::from(format!("{}:\\", (b'A' + i) as char)))
        .collect()
}

// Inspect a single directory off-thread. Never recurse through junctions or links.
pub fn scan(path: &Path, section: Section) -> Result<Listing, String> {
    let mut listing = Listing::default();
    let dir = fs::read_dir(path)
        .map_err(|_| format!("Can't read {}. Choose another folder.", title(path)))?;
    for item in dir.flatten() {
        let path = item.path();
        let Ok(meta) = item.metadata() else { continue };
        if meta.is_dir() {
            listing.folders.push(Entry::new(path, Section::Home));
        } else if meta.is_file()
            && let Some(kind) = Section::classify(&path)
            && (section == Section::Home || kind == section)
        {
            let mut file = Entry::new(path, kind);
            file.bytes = Some(meta.len());
            listing.files.push(file);
        }
    }
    for list in [&mut listing.folders, &mut listing.files] {
        list.sort_by(|a, b| natord::compare_ignore_case(&a.name, &b.name));
    }
    Ok(listing)
}

#[derive(Default)]
pub struct Browser {
    pub path: PathBuf,
    pub listing: Listing,
    pub back: Vec<PathBuf>,
    pub forward: Vec<PathBuf>,
    pub query: String,
    pub filter: Section,
    pub images: crate::photos::filter::Filter,
    pub selected: Option<PathBuf>,
    pub offset: f32,
    pub view: i32,
    pub request: u64,
    pub message: String,
    pub loading: bool,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Move {
    Visit,
    Neighbor(bool),
    Back,
    Forward,
    Refresh,
}

impl Browser {
    pub fn install(&mut self, path: PathBuf, listing: Listing, action: Move) {
        if path != self.path {
            match action {
                Move::Back => {
                    self.back.pop();
                    self.forward.push(self.path.clone());
                }
                Move::Forward => {
                    self.forward.pop();
                    self.back.push(self.path.clone());
                }
                _ => {
                    self.back.push(self.path.clone());
                    self.forward.clear();
                }
            }
        }
        if action != Move::Refresh {
            self.query.clear();
            self.selected = None;
            self.filter = Section::Home;
            self.offset = 0.;
        }
        self.path = path;
        self.listing = listing;
        self.message.clear();
    }

    pub fn filtered(&self) -> Vec<Entry> {
        let q = self.query.trim().to_lowercase();
        self.listing
            .files
            .iter()
            .filter(|f| {
                (f.kind == Section::Home || self.filter == Section::Home || self.filter == f.kind)
                    && (f.kind != Section::Images || self.images.allows(&f.path))
                    && (q.is_empty() || f.name.to_lowercase().contains(&q))
            })
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixed_folder_filters_naturally_without_recursing() {
        let root = std::env::temp_dir().join(format!("rave-a1-{}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let sub = root.join("folder.png");
        fs::create_dir(&sub).unwrap();
        let names = [
            "10.jpg",
            "2.JPG",
            "a.flac",
            "clip.MP4",
            "notes.txt",
            "folder.png/hidden.png",
        ];
        for name in names {
            fs::File::create_new(root.join(name)).unwrap();
        }
        let listing = scan(&root, Section::Home).unwrap();
        for (kind, count) in [
            (Section::Images, 2),
            (Section::Video, 1),
            (Section::Audio, 1),
        ] {
            let l = scan(&root, kind).unwrap();
            assert_eq!(l.files.len(), count);
            assert!(l.files.iter().all(|f| f.kind == kind));
            assert_eq!(l.folders.len(), 1);
        }
        for name in names {
            fs::remove_file(root.join(name)).unwrap();
        }
        fs::remove_dir(sub).unwrap();
        fs::remove_dir(root).unwrap();
        assert_eq!(listing.files.len(), 4);
        assert_eq!(listing.files[0].name, "2.JPG");
        let mut b = Browser {
            listing,
            query: "Jpg".into(),
            ..Default::default()
        };
        assert_eq!(b.filtered().len(), 2);
        b.filter = Section::Video;
        assert!(b.filtered().is_empty());
        assert_eq!(b.listing.folders.len(), 1);
    }
    #[test]
    fn history_branches_and_refresh_keeps_context() {
        let mut b = Browser::default();
        for p in ["one", "two"] {
            b.install(p.into(), Listing::default(), Move::Visit);
        }
        b.install("one".into(), Listing::default(), Move::Back);
        assert_eq!(b.forward.last().unwrap(), Path::new("two"));
        b.offset = 100.;
        b.query = "photo".into();
        b.selected = Some("photo.jpg".into());
        b.install("one".into(), Listing::default(), Move::Refresh);
        assert_eq!((b.offset, b.query.as_str()), (100., "photo"));
        assert!(b.selected.is_some());
        b.install("three".into(), Listing::default(), Move::Visit);
        assert!(b.forward.is_empty());
        assert_eq!(b.offset, 0.);
        assert!(b.selected.is_none());
    }
}
