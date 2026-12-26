use super::filter::Filter;
use crate::{browser::Entry, selection::Section};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Sequence {
    pub folder: PathBuf,
    pub items: Vec<Entry>,
    pub filter: Filter,
    matches: Vec<usize>,
    pub index: usize,
    anchor: usize,
}

impl Sequence {
    pub fn open(path: &Path, items: &[Entry], mut filter: Filter) -> Self {
        let mut items: Vec<_> = items
            .iter()
            .filter(|e| e.kind == Section::Images)
            .cloned()
            .collect();
        let anchor = items
            .iter()
            .position(|e| e.path == path)
            .or_else(|| {
                items
                    .iter()
                    .position(|e| e.path.as_os_str().eq_ignore_ascii_case(path.as_os_str()))
            })
            .unwrap_or_else(|| {
                items.push(Entry::new(path.to_owned(), Section::Images));
                items.len() - 1
            });
        // Opening an excluded file explicitly only overrides this visit.
        if !filter.allows(path) {
            filter = Filter::default();
        }
        let mut seq = Self {
            folder: path.parent().unwrap_or(Path::new("")).to_owned(),
            items,
            anchor,
            ..Self::default()
        };
        seq.apply(filter);
        seq
    }

    pub fn apply(&mut self, filter: Filter) {
        self.matches = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, e)| filter.allows(&e.path).then_some(i))
            .collect();
        self.filter = filter;
        // Keep the anchor through an empty result, so clearing returns to it.
        self.index = self
            .matches
            .partition_point(|&i| i < self.anchor)
            .min(self.len().saturating_sub(1));
        if let Some(i) = self.matches.get(self.index) {
            self.anchor = *i;
        }
    }

    pub fn len(&self) -> usize {
        self.matches.len()
    }
    pub fn at(&self, delta: isize) -> Option<&Entry> {
        self.items
            .get(*self.matches.get(self.index.checked_add_signed(delta)?)?)
    }
    pub fn advance(&mut self, delta: isize) -> bool {
        if self.at(delta).is_none() {
            return false;
        }
        self.index = self.index.checked_add_signed(delta).unwrap();
        self.anchor = self.matches[self.index];
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Sequence {
        let files: Vec<_> = ["01.jpg", "02.mp4", "03.png", "04.mp3", "05.JPEG", "06.gif"]
            .iter()
            .map(|s| {
                let path = PathBuf::from(s);
                Entry::new(path.clone(), Section::classify(&path).unwrap())
            })
            .collect();
        Sequence::open(Path::new("03.png"), &files, Filter::default())
    }
    #[test]
    fn mixed_navigation_and_filtered_boundaries() {
        let mut seq = sample();
        assert_eq!(seq.len(), 4);
        assert_eq!(seq.at(-1).unwrap().name, "01.jpg");
        assert_eq!(seq.at(1).unwrap().name, "05.JPEG");
        assert_eq!(
            seq.filter.counts(&seq.items),
            [("GIF", 1), ("JPEG", 2), ("PNG", 1)]
        );
        let jpeg = Filter {
            exclude: false,
            selected: vec!["JPEG".into()],
        };
        seq.apply(jpeg.clone());
        assert_eq!(seq.at(0).unwrap().name, "05.JPEG");
        assert!(!seq.advance(1));
        assert!(seq.advance(-1));
        assert!(!seq.advance(-1));
        seq.apply(Filter {
            exclude: true,
            selected: vec!["JPEG".into(), "PNG".into()],
        });
        assert_eq!(seq.at(0).unwrap().name, "06.gif");
        assert!(seq.at(1).is_none() && seq.at(-1).is_none());
        seq.apply(jpeg.clone());
        assert_eq!(seq.at(0).unwrap().name, "05.JPEG");
        seq.apply(Filter {
            exclude: false,
            selected: vec!["BMP".into()],
        });
        assert_eq!(seq.len(), 0);
        seq.apply(Filter::default());
        assert_eq!(seq.at(0).unwrap().name, "05.JPEG");
        let explicit = Sequence::open(Path::new("03.png"), &seq.items, jpeg);
        assert_eq!(explicit.len(), 4);
        assert_eq!(explicit.index, 1);
    }
}
