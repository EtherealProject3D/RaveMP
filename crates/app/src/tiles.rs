use crate::{Tile, browser::Entry, selection::Section, thumbnails::Worker};
use slint::{Image, Model, ModelNotify, ModelRc, ModelTracker};
use std::{
    cell::RefCell,
    collections::VecDeque,
    rc::{Rc, Weak},
    sync::Arc,
};

// Slint requests only visible cells. Bound the decoded cache even when
// browsing very large folders and never hold the model alive for a thumbnail.
struct Tiles {
    entries: Rc<[Entry]>,
    lifetime: Arc<()>,
    cache: RefCell<VecDeque<(usize, Image)>>,
    worker: Option<Worker>,
    notify: ModelNotify,
    weak: Weak<Self>,
}
pub fn model(entries: Rc<[Entry]>, worker: Option<&Worker>) -> ModelRc<Tile> {
    ModelRc::from(Rc::new_cyclic(|weak| Tiles {
        entries,
        worker: worker.cloned(),
        lifetime: Arc::new(()),
        cache: RefCell::default(),
        notify: ModelNotify::default(),
        weak: weak.clone(),
    }))
}

impl Tiles {
    fn image(&self, row: usize, item: &Entry) -> Image {
        let Some(worker) = &self.worker else {
            return Image::default();
        };
        if item.kind == Section::Home {
            return Image::default();
        }
        let mut cache = self.cache.borrow_mut();
        if let Some(slot) = cache.iter().position(|(i, _)| *i == row) {
            let pair = cache.remove(slot).unwrap();
            let art = pair.1.clone();
            cache.push_front(pair);
            return art;
        }
        if cache.len() >= 128 {
            cache.pop_back();
        }
        cache.push_front((row, Image::default()));
        let weak = self.weak.clone();
        worker.load(
            item.path.clone(),
            Arc::downgrade(&self.lifetime),
            move |art| {
                if let (Some(model), Some(art)) = (weak.upgrade(), art) {
                    if let Some((_, image)) =
                        model.cache.borrow_mut().iter_mut().find(|(i, _)| *i == row)
                    {
                        *image = art;
                    } else {
                        return;
                    }
                    model.notify.row_changed(row);
                }
            },
        );
        Image::default()
    }
}
impl Model for Tiles {
    type Data = Tile;
    fn row_count(&self) -> usize {
        self.entries.len()
    }
    fn row_data(&self, row: usize) -> Option<Tile> {
        let item = self.entries.get(row)?;
        Some(Tile {
            label: item.name.as_str().into(),
            kind: item.kind as i32,
            detail: item.size().into(),
            art: self.image(row, item),
        })
    }
    fn model_tracker(&self) -> &dyn ModelTracker {
        &self.notify
    }
}
