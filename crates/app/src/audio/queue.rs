use crate::{browser::Entry, selection::Section};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub struct Queue {
    pub paths: Vec<PathBuf>,
    pub order: Vec<usize>,
    pub cursor: usize,
}

impl Queue {
    pub fn folder(path: &Path, files: &[Entry], shuffle: bool) -> Self {
        let mut paths: Vec<_> = files
            .iter()
            .filter(|e| e.kind == Section::Audio)
            .map(|e| e.path.clone())
            .collect();
        let cursor = paths
            .iter()
            .position(|p| p == path)
            .or_else(|| {
                paths
                    .iter()
                    .position(|p| p.as_os_str().eq_ignore_ascii_case(path.as_os_str()))
            })
            .unwrap_or_else(|| {
                paths.push(path.to_owned());
                paths.len() - 1
            });
        let mut q = Self {
            order: (0..paths.len()).collect(),
            paths,
            cursor,
        };
        if shuffle {
            q.shuffle(true);
        }
        q
    }

    pub fn current(&self) -> Option<&Path> {
        self.paths
            .get(*self.order.get(self.cursor)?)
            .map(PathBuf::as_path)
    }

    pub fn adjacent(&self, step: isize, wrap: bool) -> Option<usize> {
        if self.order.len() < 2 {
            return None;
        }
        let next = self.cursor as isize + step;
        if wrap {
            return Some(next.rem_euclid(self.order.len() as isize) as usize);
        }
        ((0..self.order.len() as isize).contains(&next)).then_some(next as usize)
    }

    pub fn shuffle(&mut self, on: bool) {
        let Some(&id) = self.order.get(self.cursor) else {
            return;
        };
        if on {
            self.order.swap(0, self.cursor);
            fastrand::shuffle(&mut self.order[1..]);
            self.cursor = 0;
        } else {
            self.order.sort_unstable();
            self.cursor = id;
        }
    }

    pub fn append(&mut self, path: PathBuf) {
        self.order.push(self.paths.len());
        self.paths.push(path);
    }

    pub fn remove(&mut self, at: usize) {
        if at >= self.order.len() || at == self.cursor {
            return;
        }
        let id = self.order.remove(at);
        self.paths.remove(id);
        for index in &mut self.order {
            if *index > id {
                *index -= 1;
            }
        }
        if at < self.cursor {
            self.cursor -= 1;
        }
    }

    pub fn move_by(&mut self, at: usize, delta: isize) {
        let Some(to) = at.checked_add_signed(delta) else {
            return;
        };
        if at >= self.order.len() || to >= self.order.len() {
            return;
        }
        self.paths.swap(at, to);
        if self.cursor == at {
            self.cursor = to;
        } else if self.cursor == to {
            self.cursor = at;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn category_order_shuffle_and_boundaries() {
        let files: Vec<_> = ["1.mp3", "2.jpg", "3.flac", "4.mp4", "5.wav"]
            .into_iter()
            .map(|s| Entry::new(s.into(), Section::classify(Path::new(s)).unwrap()))
            .collect();
        let mut q = Queue::folder(Path::new("3.flac"), &files, false);
        assert_eq!(q.paths.len(), 3);
        assert_eq!(q.adjacent(1, false), Some(2));
        q.shuffle(true);
        assert_eq!(q.current(), Some(Path::new("3.flac")));
        assert_eq!(q.adjacent(-1, false), None);
        assert_eq!(q.adjacent(-1, true), Some(2));
        q.append("other/5.wav".into());
        q.shuffle(false);
        assert_eq!(q.cursor, 1);
        q.move_by(0, 1);
        q.remove(2);
        assert_eq!(q.current(), Some(Path::new("3.flac")));
        q.remove(0);
        assert_eq!(q.paths.len(), 3);
        q.remove(2);
        q.remove(1);
        assert_eq!(q.adjacent(1, true), None);
    }
}
