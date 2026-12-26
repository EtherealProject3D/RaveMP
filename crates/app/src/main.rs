#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod audio;
mod bindings;
mod browser;
mod chrome;
mod controller;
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
    #[cfg(feature = "review")]
    let start = std::time::Instant::now();
    slint::BackendSelector::new()
        .backend_name("winit".into())
        .renderer_name("skia".into())
        .select()?;
    let ui = MainWindow::new()?;
    controller::bind(&ui);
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
    })?;
    ui.run()?;
    Ok(())
}
