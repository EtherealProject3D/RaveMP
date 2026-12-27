#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod audio;
mod bindings;
mod browser;
mod chrome;
mod controller;
mod explorer;
mod formats;
mod geometry;
mod navigation;
mod options;
mod photos;
mod preferences;
#[cfg(feature = "review")]
mod review;
mod selection;
mod state;
mod thumbnails;
mod tiles;
mod updates;
mod video;
mod video_input;

slint::include_modules!();
use slint::ComponentHandle;

fn main() {
    if let Err(error) = run() {
        #[cfg(feature = "review")]
        if std::env::var_os("RAVE_REVIEW").is_some() {
            eprintln!("Launch failed: {error}");
            std::process::exit(1);
        }
        rfd::MessageDialog::new()
            .set_title("RAVE MP")
            .set_level(rfd::MessageLevel::Error)
            .set_description(error.to_string())
            .show();
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let prefs = preferences::Preferences::load(&preferences::location());
    let scale = prefs.scale_percent;
    #[cfg(feature = "review")]
    let start = std::time::Instant::now();
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("skia".into())
        .select()?;
    let ui = MainWindow::new()?;
    let state = controller::bind(&ui, prefs);
    let bounds = state.borrow().prefs.bounds;
    #[cfg(feature = "review")]
    review::prepare(&ui, start)?;
    let weak = ui.as_weak();
    slint::spawn_local(async move {
        if let Some(ui) = weak.upgrade()
            && let Err(error) = chrome::install(&ui).await
        {
            ui.global::<Library>()
                .set_warning(format!("Window controls unavailable · {error}").into());
        }
        if let Some(ui) = weak.upgrade() {
            let restore_bounds = !cfg!(feature = "review")
                || std::env::var("RAVE_REVIEW")
                    .is_ok_and(|v| v.starts_with("geometry") || v == "liveReload");
            geometry::restore(&ui, bounds.filter(|_| restore_bounds), scale);
        }
    })?;
    ui.run()?;
    state.borrow().save();
    Ok(())
}
