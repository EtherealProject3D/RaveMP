# Milestone A · Windows interface prototype

The first build tests whether the [approved Home design](../Branding/Interface-Mockups/B-Motion-Shared-Navigation.png) works as a resizable Windows application. The [README](../README.md#try-the-prototype) covers building and keyboard shortcuts. The [product plan](../PRODUCT-PLAN.md#technical-prototype) covers later playback and image trials.

## What to try

1. Resize the window, double-click an empty part of the header, then restore it. Navigation switches to icons below 850 logical pixels. The minimum window is 600 × 360.
2. Choose **Open file** on Home. A recognized extension takes you to the matching section and displays the filename. Switch to another section and back to see the selection message again.
3. Open a mixed folder on Home to see counts. A folder with one recognized category opens that section. In a viewer, only files for that viewer count. The scan skips subfolders and unreadable entries. This temporary behavior leaves the final mixed-folder policy open.
4. Drop one local item or pass its path on launch. Only the first item of a multiple-file drop is used.
5. Use the gear menu to toggle **Always on top**. Esc dismisses the panel. F11 hides the header in fullscreen.

The application reads names and metadata. It does not modify media, decode content, remember paths on disk or register Windows file associations. A recognized extension does not establish codec support.

## Architecture and decisions

| Location | Responsibility |
| --- | --- |
| [Slint layout](../ui/app.slint), [header](../ui/header.slint) and [controls](../ui/controls.slint) | One window, shared colors, navigation, keyboard focus and button states. The same header works at each size. |
| [Application entry](../crates/app/src/main.rs) | Select winit and Skia, create the window and connect handlers. A pinned Slint version isolates changes to the experimental winit and review APIs. |
| [Controller](../crates/app/src/controller.rs) | Route shortcuts, drops and native dialogs. Dispatch file inspection to a worker and ignore results superseded by navigation or another selection. |
| [Selection](../crates/app/src/selection.rs) | Classify extensions, count files and keep a separate in-memory message for each section. No UI dependencies. |
| [Windows frame](../crates/app/src/chrome.rs) | Convert Windows coordinates to logical pixels and report native resize, caption and maximize regions. This keeps window management separate from the visual design. |
| [Build resources](../crates/app/build.rs) | Prepare the wordmark, application icon and static background during compilation. Original art stays intact. |
| [Review feature](../crates/app/src/review.rs) | Sample the first rendered frame and save a later screenshot locally. Omitted from regular builds. |

Keep playback, frame presentation and image decoding separate from these modules. The first GStreamer integration belongs to Milestone B. GPU rendering of the interface alone says nothing about video decoding performance.

## Local review

Windows build 26300, AMD Ryzen 9 9955HX, NVIDIA GeForce RTX 5070 Ti Laptop GPU, Rust 1.99.0 MSVC and Slint 1.19.1. The review renderer reported Direct3D 12.

| Measurement | Result |
| --- | --- |
| Normal optimized executable | 22.46 MiB |
| Idle working set / private bytes | 121.7 MiB / 221.3 MiB |
| Idle CPU across logical processors | 0.01% |
| Three successive 100% launches to first rendered frame | 365.1, 398.0 and 393.0 ms |

For the normal build, sampling started three seconds after launch and ran for five seconds on Home. Memory is a single reading at the end. Earlier runs ranged up to 171.1 MiB working set. The review timer runs from application startup inside Rust to Slint's first after-render callback. It excludes process creation and display presentation. These short samples exceed the provisional 100 MB working-set and 250 ms warm-start goals. Profile renderer initialization and memory before setting a release budget.

### Visual and input checks

| Slint scale override | Captured Home size | First render, one sample |
| --- | --- | --- |
| 100% | 1120 × 670 | 402.3 ms |
| 125% | 1400 × 838 | 407.5 ms |
| 150% | 1680 × 1005 | 380.3 ms |
| 200% | 2240 × 1340 | 359.2 ms |

Home stayed legible at all four simulated scales, at 600 × 360 and at 1840 × 1000. Compared a 772 × 462 render with the Home quadrant of the reference. The header, wordmark and actions align closely. Segoe UI lettering, custom SVG outlines, the original logo artwork and the generated background glow differ from the composite mockup. This is a visual comparison without a pixel-perfect claim.

On the live Windows desktop, checked navigation, both native pickers, the pin toggle, fullscreen and Esc, title double-click, corner resizing, minimize, maximize, restore, close and Win+Left followed by Win+Right. Corrected the maximize command and capped the Home button sizes during review. Launching with `Branding\Play-Stacks\B.png` selected Images. Physical monitor changes at 125%, 150% and 200%, the Snap Layouts hover flyout and a drag from Explorer still need separate checks.

## Repeat the checks

Run from the repository root in PowerShell. GitHub Actions stays disabled. A first build requires access to Cargo dependencies and Skia binaries.

```powershell
cargo fmt --all -- --check
cargo test --workspace --release --locked
cargo clippy --workspace --release --all-features --all-targets --locked -- -D warnings
```

Five tests cover caption geometry, extension classification, section state, folder routing and a temporary mixed folder with a subdirectory. All passed, along with formatting and Clippy.

Use a fresh PowerShell session for optional screenshots. Each review run exits automatically and writes a PNG and timing file in the ignored `target/review` folder.

```powershell
cargo build --release --locked --features review
$env:SLINT_SCALE_FACTOR = '1.25'
$env:RAVE_REVIEW = 'home125'
Start-Process -Wait -FilePath .\target\release\rave-mp.exe
```

Change the scale and tag together for comparison. At scale 1, the tags `narrow`, `wide` and `options` select extra layouts. Use `0.6887` with `comparison` to check the reference bounds. Return to a regular PowerShell session and run `cargo build --release --locked` to restore the normal build.
