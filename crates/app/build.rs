use image::imageops::FilterType;
mod file_icons;
#[path = "src/formats.rs"]
mod formats;
use std::{env, error::Error, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    let build = chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now());
    println!(
        "cargo:rustc-env=RAVE_BUILD_ID={}",
        build.format("%Y.%m.%d.%H%M%S")
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let brand = PathBuf::from("../../Branding/Play-Stacks");
    let logo = brand.join("B.png");
    let icon = brand.join("Icons/B-Motion.png");
    println!("cargo:rerun-if-changed={}", logo.display());
    println!("cargo:rerun-if-changed={}", icon.display());

    // Prepare UI textures at build time. The published artwork stays untouched.
    let mut wordmark = image::open(logo)?.to_rgba8();
    let matte = *wordmark.get_pixel(0, 0);
    for pixel in wordmark.pixels_mut() {
        // The mark's bright blue channel separates it from the solid preview matte.
        let a = (pixel[2].saturating_sub(matte[2]) as f32 / 223.0).min(1.0);
        if a < 1.0 {
            for i in 0..3 {
                pixel[i] = ((pixel[i] as f32 - (1.0 - a) * matte[i] as f32) / a.max(0.01)) as u8;
            }
            pixel[3] = (255.0 * a) as u8;
        }
    }
    let bounds = wordmark
        .enumerate_pixels()
        .filter(|(_, _, p)| p[3] > 0)
        .fold((u32::MAX, u32::MAX, 0, 0), |(l, t, r, b), (x, y, _)| {
            (l.min(x), t.min(y), r.max(x), b.max(y))
        });
    let (l, t, r, b) = bounds;
    image::imageops::crop_imm(&wordmark, l, t, r - l + 1, b - t + 1)
        .to_image()
        .save(out.join("wordmark.png"))?;
    let app_icon = image::open(icon)?.resize_exact(256, 256, FilterType::Lanczos3);
    app_icon.save(out.join("app-icon.png"))?;
    if env::var("CARGO_CFG_TARGET_OS")? == "windows" {
        let ico = out.join("rave.ico");
        app_icon.save(&ico)?;
        let mut resources = winresource::WindowsResource::new();
        resources
            .set("ProductName", "RAVE MP")
            .set("FileDescription", "RAVE MP")
            .set_icon(ico.to_str().unwrap());
        println!("cargo:rerun-if-changed=src/formats.rs");
        println!("cargo:rerun-if-changed=file_icons");
        file_icons::build(&out, &mut resources)?;
        resources.compile()?;
    }
    let config = slint_build::CompilerConfiguration::new()
        .with_include_paths(vec![out])
        .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles);
    slint_build::compile_with_config("../../ui/app.slint", config)?;
    Ok(())
}
