mod art;
use crate::formats;
use image::{
    ExtendedColorType,
    codecs::ico::{IcoEncoder, IcoFrame},
};
use resvg::{
    tiny_skia::{Pixmap, Transform},
    usvg,
};
use std::{error::Error, fs, path::Path};

pub fn build(
    out: &Path,
    resources: &mut winresource::WindowsResource,
) -> Result<(), Box<dyn Error>> {
    let mut options = usvg::Options::default();
    let fonts = std::env::var_os("WINDIR").ok_or("Windows fonts are required")?;
    options
        .fontdb_mut()
        .load_font_data(fs::read(Path::new(&fonts).join("Fonts/segoeuib.ttf"))?);
    let mut manifest = String::from("Extension,Resource\n");
    let mut previews = Vec::new();
    let mut small = Vec::new();
    for style in 0..formats::STYLES.len() {
        for (group, ext, id) in formats::resources(style) {
            let file = out.join(format!("file-{id}.ico"));
            let mut frames = Vec::new();
            for compact in [true, false] {
                let svg = art::svg(style, group, ext, compact);
                let tree = usvg::Tree::from_str(&svg, &options)?;
                for side in [16, 20, 24, 32, 40, 48, 64, 96, 128, 256] {
                    if compact != (side < 48) {
                        continue;
                    }
                    let mut pixmap = Pixmap::new(side, side).unwrap();
                    let k = side as f32 / 100.;
                    resvg::render(&tree, Transform::from_scale(k, k), &mut pixmap.as_mut());
                    let png = pixmap.encode_png()?;
                    if ext == formats::GROUPS[group][0] && (side == 128 || side == 40) {
                        let name = format!("preview-{id}-{side}.png");
                        fs::write(out.join(&name), &png)?;
                        let list = if compact { &mut small } else { &mut previews };
                        list.push(format!("@image-url(\"{name}\")"));
                    }
                    frames.push(IcoFrame::with_encoded(
                        png,
                        side,
                        side,
                        ExtendedColorType::Rgba8,
                    )?);
                }
            }
            IcoEncoder::new(fs::File::create(&file)?).encode_images(&frames)?;
            resources.set_icon_with_id(file.to_str().unwrap(), &id.to_string());
            if style == formats::MOTION {
                manifest.push_str(&format!("{ext},{id}\n"));
            }
        }
    }
    fs::write(out.join("file-icons.csv"), manifest)?;
    fs::write(
        out.join("file-icons.slint"),
        format!(
            "export global FileIcons {{ out property <[image]> large: [{}]; out property <[image]> small: [{}]; out property <[string]> names: {:?}; }}",
            previews.join(","),
            small.join(","),
            formats::STYLES
        ),
    )?;
    Ok(())
}
