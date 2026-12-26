use super::{Collection, model};
use crate::{Library, Lists, MainWindow, selection::Section, state::State};
use slint::ComponentHandle;
use std::path::PathBuf;

pub(super) fn bind(ui: &MainWindow, state: State) {
    let weak = ui.as_weak();
    ui.global::<Lists>().on_mark(move |i, ctrl, shift| {
        let Some(ui) = weak.upgrade() else { return };
        let mut s = state.borrow_mut();
        let i = i as usize;
        let len = s.visible.len();
        if s.active != Section::Audio || s.visible.get(i).is_none_or(|e| e.kind != Section::Audio) {
            return;
        }
        let path = s.visible[i].path.clone();
        let c = &mut s.audio.lists;
        if shift {
            let start = c.anchor.unwrap_or(i);
            c.marks = (start.min(i)..=start.max(i)).collect();
        } else {
            if !ctrl {
                c.marks.clear();
            }
            if let Some(at) = c.marks.iter().position(|x| *x == i) {
                c.marks.remove(at);
            } else {
                c.marks.push(i);
            }
            c.anchor = Some(i);
        }
        c.update_marks(&ui, len);
        s.current().selected = Some(path);
        let lib = ui.global::<Library>();
        lib.set_selected(i as i32);
        lib.set_message("".into());
    });
}

impl Collection {
    fn update_marks(&self, ui: &MainWindow, len: usize) {
        let mut marks = vec![false; len];
        for &i in &self.marks {
            marks[i] = true;
        }
        let p = ui.global::<Lists>();
        p.set_marked(model(marks));
        p.set_selection_count(self.marks.len() as i32);
    }

    pub(crate) fn reset_marks(&mut self, ui: &MainWindow, at: Option<usize>, len: usize) {
        self.anchor = at;
        self.marks = at.into_iter().collect();
        self.update_marks(ui, len);
    }

    pub(crate) fn selected_files(&self, files: &[crate::browser::Entry]) -> Vec<PathBuf> {
        let mut indices = self.marks.clone();
        indices.sort_unstable();
        indices
            .into_iter()
            .filter_map(|i| files.get(i))
            .filter(|e| e.kind == Section::Audio)
            .map(|e| e.path.clone())
            .collect()
    }
}
