use super::{
    decode::{CACHE_BYTES, Cache},
    sequence::Sequence,
};
use crate::{MainWindow, Photo};
use slint::ComponentHandle;
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicI32, Ordering},
        mpsc,
    },
};

struct Request {
    id: i32,
    path: PathBuf,
    neighbors: Vec<PathBuf>,
}

pub struct Worker {
    latest: Arc<AtomicI32>,
    tx: mpsc::Sender<Request>,
}

impl Worker {
    pub fn new(ui: &MainWindow) -> Self {
        let (tx, rx) = mpsc::channel::<Request>();
        let latest = Arc::new(AtomicI32::new(0));
        let pending = latest.clone();
        let weak = ui.as_weak();
        std::thread::spawn(move || {
            let mut cache = Cache::default();
            while let Ok(mut req) = rx.recv() {
                // Coalesce rapid direction changes. A completed superseded
                // decode may populate the cache but must never reach the view.
                while let Ok(next) = rx.try_recv() {
                    req = next;
                }
                let id = req.id;
                let current = || pending.load(Ordering::Acquire) == id;
                if !current() {
                    continue;
                }
                let result = cache.current(&req.path);
                if !current() {
                    continue;
                }
                let mut budget = CACHE_BYTES
                    .saturating_sub(result.as_ref().map_or(0, |(p, _)| p.as_bytes().len()));
                let _ = weak.upgrade_in_event_loop(move |ui| {
                    let photo = ui.global::<Photo>();
                    if photo.get_generation() != id {
                        return;
                    }
                    match result {
                        Ok((buffer, hit)) => {
                            photo.set_cached(hit);
                            photo.set_frame(slint::Image::from_rgba8(buffer));
                            photo.set_notice("".into());
                        }
                        Err(reason) => {
                            photo.set_frame(Default::default());
                            photo.set_notice(reason.into());
                        }
                    }
                    photo.set_loading(false);
                });
                if let Some(frames) = super::animation::read(&req.path, current) {
                    let _ = weak.upgrade_in_event_loop(move |ui| {
                        if ui.global::<Photo>().get_generation() == id {
                            super::animation::play(&ui, id, std::rc::Rc::new(frames), 0);
                        }
                    });
                }
                for path in req.neighbors {
                    if !current() || budget == 0 {
                        break;
                    }
                    if let Ok((buffer, _)) = cache.load(&path, budget) {
                        budget = budget.saturating_sub(buffer.as_bytes().len());
                    }
                }
            }
        });
        Self { latest, tx }
    }

    pub fn request(&self, ui: &MainWindow, list: &Sequence, direction: isize) {
        let photo = ui.global::<Photo>();
        let id = photo.get_generation().wrapping_add(1);
        self.latest.store(id, Ordering::Release);
        photo.set_generation(id);
        photo.set_loading(list.len() != 0);
        photo.set_cached(false);
        photo.set_animation_index(0);
        photo.set_notice("".into());
        if let Some(item) = list.at(0) {
            let neighbors = [direction, -direction]
                .into_iter()
                .filter_map(|d| list.at(d).map(|e| e.path.clone()))
                .collect();
            let _ = self.tx.send(Request {
                id,
                path: item.path.clone(),
                neighbors,
            });
        }
    }
}
