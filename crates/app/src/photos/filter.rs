use crate::browser::Entry;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

fn format(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "jpg" | "jpeg" => "JPEG",
        "png" => "PNG",
        "webp" => "WebP",
        "gif" => "GIF",
        "bmp" => "BMP",
        "ico" => "ICO",
        "ppm" | "pgm" | "pbm" | "pnm" => "PNM",
        "tga" => "TGA",
        _ => "",
    }
}

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    pub exclude: bool,
    pub selected: Vec<String>,
}

impl Filter {
    pub fn allows(&self, path: &Path) -> bool {
        let name = format(path);
        !name.is_empty()
            && (self.selected.is_empty() || self.selected.iter().any(|s| s == name) != self.exclude)
    }

    pub fn label(&self) -> String {
        match self.selected.as_slice() {
            [] => "Filter".into(),
            [name] if self.exclude => format!("No {name}"),
            [name] => format!("{name} only"),
            many => format!(
                "{} {}",
                if self.exclude { "Exclude" } else { "Only" },
                many.len()
            ),
        }
    }

    pub fn counts(&self, items: &[Entry]) -> Vec<(&'static str, i32)> {
        let mut counts = BTreeMap::new();
        for item in items {
            let name = format(&item.path);
            if !name.is_empty() {
                *counts.entry(name).or_insert(0) += 1;
            }
        }
        // A global filter may refer to a format absent from this directory.
        for name in ["JPEG", "PNG", "WebP", "GIF", "BMP", "ICO", "PNM", "TGA"] {
            if self.selected.iter().any(|s| s == name) {
                counts.entry(name).or_insert(0);
            }
        }
        counts.into_iter().collect()
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub mode: i32,
    pub folders: BTreeMap<PathBuf, Filter>,
    global: Filter,
}

impl Preferences {
    pub fn get(&self, path: &Path) -> Filter {
        match self.mode {
            1 => self.folders.get(path).cloned().unwrap_or_default(),
            2 => self.global.clone(),
            _ => Filter::default(),
        }
    }
    pub fn save(&mut self, path: &Path, filter: &Filter) {
        match self.mode {
            1 if filter.selected.is_empty() => {
                self.folders.remove(path);
            }
            1 => {
                self.folders.insert(path.to_owned(), filter.clone());
            }
            2 => self.global = filter.clone(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_saved_filters() {
        let mut prefs = Preferences::default();
        let a = Path::new("A");
        let b = Path::new("B");
        let filter = Filter {
            exclude: false,
            selected: vec!["JPEG".into()],
        };
        prefs.save(a, &filter);
        assert_eq!(prefs.get(a), Filter::default());
        prefs.mode = 1;
        prefs.save(a, &filter);
        let mut prefs: Preferences =
            serde_json::from_str(&serde_json::to_string(&prefs).unwrap()).unwrap();
        assert_eq!(prefs.get(a), filter);
        assert_eq!(prefs.get(b), Filter::default());
        prefs.mode = 2;
        prefs.save(b, &filter);
        prefs.folders.clear();
        assert_eq!(prefs.get(a), filter);
        prefs.mode = 1;
        assert_eq!(prefs.get(a), Filter::default());
    }
}
