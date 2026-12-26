use super::Map;
use crate::{Binding, Keys, MainWindow, Settings};
use slint::{ComponentHandle, Model, VecModel};
use std::rc::Rc;

const PLAY: &[(&str, &str, &str)] = &[
    ("Play / pause", "Space", ""),
    ("Volume up", "Up", ""),
    ("Volume down", "Down", ""),
    ("Mute", "M", ""),
    ("Seek back", "J", ""),
    ("Seek forward", "L", ""),
    ("Close media", "Ctrl+W", ""),
];

fn defaults(view: i32, swap: bool) -> Vec<Binding> {
    let mut items = Vec::new();
    let mut add = |name: &str, k: &str, m: &str| {
        items.push(Binding {
            name: name.into(),
            first: k.into(),
            second: m.into(),
            view,
        })
    };
    let video = view == 2;
    let ctrl = video && !swap;
    add(
        "Previous",
        if ctrl { "Ctrl+Left" } else { "Left" },
        "Mouse back",
    );
    add(
        "Next",
        if ctrl { "Ctrl+Right" } else { "Right" },
        "Mouse forward",
    );
    if view != 3 {
        for &(name, k, m) in PLAY {
            match (name, video) {
                ("Play / pause", true) => add(name, k, "Left click"),
                ("Seek back", true) => add(name, if swap { "Ctrl+Left" } else { "Left" }, "J"),
                ("Seek forward", true) => add(name, if swap { "Ctrl+Right" } else { "Right" }, "L"),
                _ => add(name, k, m),
            }
        }
    }
    if video {
        add("Previous frame", ",", "");
        add("Next frame", ".", "");
        add("File info", "I", "");
    } else if view == 3 {
        add("Fit", "0", "");
        add("Actual pixels", "1", "");
        add("Zoom in", "=", "+");
        add("Zoom out", "-", "");
        add("Rotate", "R", "");
        add("File info", "I", "");
        add("Format filter", "F", "");
    } else {
        add("Queue", "Q", "");
        add("Shuffle", "", "");
        add("Repeat", "", "");
        add("Spectrum", "", "");
    }
    add("Files", if view == 1 { "F" } else { "" }, "");
    items
}
pub fn rows(map: &Map, swap: bool) -> Vec<Binding> {
    (1..=3)
        .flat_map(|v| defaults(v, swap))
        .map(|mut b| {
            if let Some([a, c]) = map.get(&id(&b)) {
                b.first = a.as_str().into();
                b.second = c.as_str().into();
            }
            b
        })
        .collect()
}
fn id(b: &Binding) -> String {
    format!("{}:{}", b.view, b.name)
}

pub fn load(ui: &MainWindow, map: &Map, swap: bool) {
    let k = ui.global::<Keys>();
    k.set_rows(Rc::new(VecModel::from(rows(map, swap))).into());
    k.set_capture(-1);
    k.set_conflict("".into());
    k.set_pending("".into());
}
pub fn save(ui: &MainWindow) -> Map {
    let swap = ui.global::<Settings>().get_arrows();
    let defaults = rows(&Map::new(), swap);
    ui.global::<Keys>()
        .get_rows()
        .iter()
        .zip(defaults)
        .filter(|(r, d)| r != d)
        .map(|(r, _)| (id(&r), [r.first.to_string(), r.second.to_string()]))
        .collect()
}
pub fn assign(ui: &MainWindow, key: &str, force: bool) {
    let k = ui.global::<Keys>();
    let i = k.get_capture();
    if i < 0 {
        return;
    }
    let rows = k.get_rows();
    let Some(mut row) = rows.row_data(i as usize / 2) else {
        return;
    };
    for (n, mut b) in rows.iter().enumerate() {
        if key.is_empty() || b.view != row.view || (b.first != key && b.second != key) {
            continue;
        }
        if n == i as usize / 2 {
            if row.first == key {
                row.first = "".into();
            }
            if row.second == key {
                row.second = "".into();
            }
        } else if force {
            if b.first == key {
                b.first = "".into();
            }
            if b.second == key {
                b.second = "".into();
            }
            rows.set_row_data(n, b);
        } else {
            k.set_conflict(format!("{key} is assigned to {}", b.name).into());
            k.set_pending(key.into());
            return;
        }
    }
    if i % 2 == 0 {
        row.first = key.into();
    } else {
        row.second = key.into();
    }
    rows.set_row_data(i as usize / 2, row);
    k.set_capture(-1);
    k.set_conflict("".into());
    k.set_pending("".into());
}

pub fn arrows(ui: &MainWindow, swap: bool) {
    let mut next = save(ui);
    for (id, keys) in &mut next {
        if !id.starts_with("2:") {
            continue;
        }
        for k in keys {
            if [
                "Left",
                "Right",
                "Ctrl+Left",
                "Ctrl+Right",
                "J",
                "L",
                "Mouse forward",
                "Mouse back",
            ]
            .contains(&k.as_str())
            {
                k.clear();
            }
        }
    }
    for b in defaults(2, swap) {
        if ["Previous", "Next", "Seek back", "Seek forward"].contains(&b.name.as_str()) {
            next.remove(&id(&b));
        }
    }
    ui.global::<Settings>().set_arrows(swap);
    load(ui, &next, swap);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unique_defaults() {
        for swap in [true, false] {
            for view in 1..=3 {
                let mut seen = std::collections::HashSet::new();
                for row in defaults(view, swap) {
                    for key in [row.first, row.second] {
                        assert!(key.is_empty() || seen.insert(key.to_string()));
                    }
                }
            }
        }
    }
}
