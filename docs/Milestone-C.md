# Milestone C · Still-image viewer

Use the [Windows build setup](Milestone-B.md#build-on-windows) and [image controls](../README.md#viewing-images). This build still needs GStreamer for video. The local preview is `target\Milestone-C\bin\RAVE MP.exe`. Keep its bin, lib and libexec directories together. Build outputs and test images stay out of Git.

## Behavior and decisions

- Open a JPEG, PNG, WebP, BMP or GIF through Home, Files, the picker, a drop or a command-line path. Supported pictures open in the existing window. Animated files display a still frame. The viewer applies orientation metadata when the decoder provides it. Rotating, zooming or filtering never writes to the source.
- Fit centers the entire image and leaves smaller pictures at native size. The center button switches between Fit and actual pixels. At other zoom levels it shows the percentage and returns to Fit. Wheel zoom preserves the point under the pointer where image bounds allow. Zoom reaches 16×. Rotating left resets to Fit. Switching sections or returning via the current Continue card retains the view. Opening another picture resets it.
- The [sequence](../crates/app/src/photos/sequence.rs) takes a snapshot of the folder’s natural order when an image opens. The arrows, keyboard, mouse navigation, counter and prefetch use the same eligible indices. There is no wrapping. Browsing a different folder or searching Files leaves the active sequence alone. Open a file again to rebuild the sequence after external changes.
- The [format filter](../crates/app/src/photos/filter.rs) treats JPG and JPEG as one type. The menu previews counts before Apply. No selections means all images. A matching current image keeps its view. Otherwise the next match opens, falling back to the preceding match. A zero-result filter preserves the last position for Clear. The viewer still offers Files and filter editing. Damaged images leave the filename, an explanation, navigation and Open file available.
- Filters reset on folder changes and restart by default. Per-folder and global modes store preferences in `%LOCALAPPDATA%\RAVE MP\settings.json`. Choosing either memory mode saves the active filter if a folder is open. Per-folder mode saves paths separately from recent-file history. Clear saved folder filters removes those stored paths without affecting the current view, global rule or history. An explicit open of an excluded file temporarily shows all formats in that folder without overwriting the saved rule.

## Rendering and memory

The [worker](../crates/app/src/photos/worker.rs) reads and decodes off the UI thread. It coalesces pending requests and checks the generation both after decoding and on the UI thread. A decode already underway can finish, but its result cannot overwrite a newer selection. A fitted picture can remain visible during a quick transition. After 120 ms a pending request gets a loading screen.

The [decoder](../crates/app/src/photos/decode.rs) uses the Rust image crate and shares RGBA buffers with Slint. Adjacent prefetch favors the last direction of travel. A least-recently-used cache holds up to 12 images or 192 MiB of pixel data, whichever comes first. Its keys include the path, length and modification time. Two 24-megapixel images use about 183 MiB, so both neighbors cannot always fit. The current frame, transient conversions, decoder allocations, thumbnail cache and GPU resources can raise total usage above the cache limit.

The prototype caps each side at 16,384 pixels and checks decoded bytes and RGBA output against a 256 MiB limit. A codec can require more working memory or reject a smaller file. Images exceeding the limits display an error. Tiled decoding, animation playback, RAW, HEIC, HDR and color-managed display remain outside this trial.

[Window input](../crates/app/src/photos/input.rs), [canvas transforms](../ui/photo-canvas.slint), [toolbar](../ui/photo-bar.slint) and [filter menu](../ui/photo-filter.slint) are separate from decoder and navigation code. The image itself never moves to make space for fading fullscreen controls.

## Local results

Windows x64, Ryzen 9 9955HX, RTX 5070 Ti Laptop GPU, Slint 1.19.1 with Skia on Direct3D 12. The review folder held 18 numbered images, including fourteen 6000 × 4000 JPEGs, a 4096 × 2048 PNG, WebP, GIF and BMP, plus a subfolder, video and audio placeholders and text. These are synthetic patterns. Camera photos, removable drives and network folders may behave differently.

| Local release review | Observation |
| --- | --- |
| First displayed PNG, 960 × 575 at 100% | 525 ms from application entry to the Slint render callback |
| First displayed 24 MP JPEG in two filter-restore launches | 600 and 601 ms |
| Cached navigation during the stress run | 50.6 ms to a 24 MP JPEG, 11.6 ms back to the PNG, 5.4–6.1 ms for smaller files |
| 15 Next requests scheduled 18 ms apart | Final picture was 20.jpg, 18 of 18, rendered 104 ms after the last command |
| Peak process working set in that run | 418.3 MiB, sampled using Windows PeakWorkingSet64 |
| Search and navigation | JPEG only left 14 matches. Searching for 05 left one Files result and a 14-image sequence. |
| Persistence | Per-folder restore, explicit PNG override, second restore, global filter in a different folder, independent clearing and reset passed across launches. |

Timings include rendering work through the Slint callback. They exclude process creation and physical display presentation. The review build also records screenshots. These short runs show functional behavior and leave room to reduce startup time and memory.

Compared the running viewer at 770 × 506 with the [Images reference](../Branding/Interface-Mockups/B-Motion-Shared-Navigation.png). The compact header, side arrows and bottom tool positions follow the shared layout. Filter, file info and Files are additional controls from the product plan. The narrow layout omits the decorative image glyph and shortens inactive Filter to an icon. Inspected 600 × 360, fullscreen after fade, and simulated Slint scales of 100%, 125%, 150% and 200%. Physical monitor changes, hardware mouse side buttons and every keyboard layout remain unverified.

## Reproduce the checks

Use the development shell from Milestone B. The optional [fixture generator](../crates/app/tests/make-image-fixtures.ps1) uses FFmpeg with drawtext and Consolas Bold. It skips existing files. The review feature uses isolated settings under target/review. The preference sequence uses its own photo-settings.json.

```powershell
cargo fmt --all -- --check
cargo clippy --release --workspace --all-features --all-targets --locked -- -D warnings
cargo test --release --workspace --locked
.\crates\app\tests\make-image-fixtures.ps1
cargo build --release --locked --features review
$env:SLINT_SCALE_FACTOR = '1'
$env:RAVE_REVIEW = 'photoStress'
Start-Process -FilePath '.\target\release\rave-mp.exe' -ArgumentList 'target\image-check\03.png' -Wait -RedirectStandardError 'target\photo-stress.log'
```

The [review cases](../crates/app/src/review/photos.rs) also support photoClicks, photoMenu, photoFilter, photoEmpty, photoFiles, photoReturn, photoNarrow, photoSettings and photoFull with the same PNG. The [pointer test](../crates/app/src/review/photos/pointer.rs) dispatches clicks, a drag and a wheel event to actual UI targets. For persistence, run photoPrefsSave with 03.png, photoPrefsRestore with 05.jpeg, photoPrefsOverride with 03.png, then photoPrefsRestore, photoPrefsGlobal, photoPrefsOther and photoPrefsReset with 05.jpeg. Each launch exits after taking a screenshot. Use a normal release build without the review feature for everyday testing.
