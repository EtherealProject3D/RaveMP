//! Shared by the player, the resource compiler and the MSI manifest.
pub const AUDIO: &[&str] = &["mp3", "flac", "wav", "ogg", "m4a", "aac", "opus"];
pub const VIDEO: &[&str] = &["mp4", "mkv", "mov", "avi", "wmv", "webm", "m4v"];
pub const IMAGES: &[&str] = &[
    "jpg", "jpeg", "png", "gif", "webp", "bmp", "ico", "ppm", "pgm", "pbm", "pnm", "tga",
];
pub const PLAYLISTS: &[&str] = &["m3u", "m3u8"];
pub const GROUPS: [&[&str]; 4] = [IMAGES, VIDEO, AUDIO, PLAYLISTS];

pub const STYLES: [&str; 4] = ["Documents", "Glass tiles", "Motion", "Outline"];
pub const MOTION: usize = 2;

// Leave room for more formats in each category. Resource 1 stays the app icon.
pub fn resources(style: usize) -> impl Iterator<Item = (usize, &'static str, usize)> {
    GROUPS
        .into_iter()
        .enumerate()
        .flat_map(move |(group, list)| {
            list.iter()
                .enumerate()
                .map(move |(index, &ext)| (group, ext, 1000 + 400 * style + 100 * group + index))
        })
}
