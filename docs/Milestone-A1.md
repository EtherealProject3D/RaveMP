# Milestone A.1 · Hybrid Home and Files

The [approved Home design](../PRODUCT-PLAN.md#hybrid-home) uses a smaller window and one browser that can change size. [Build instructions and shortcuts](../README.md#try-the-prototype) apply to this local Windows preview.

## Using the preview

- Start on **This PC** with the 960 × 575 window and Files expanded. Choose **Open folder**, a pin or a drive. Double-click a tile to enter a folder. Use the sidebar for subfolders, the path for ancestors, the arrows for Back, Forward and Up, and F5 to refresh.
- **Open folder** browses within the current section. Home shows mixed media together. Audio, Video and Images apply their own extension lists. This keeps browsing separate from opening a file.
- **Open file**, double-click or press Enter on a selected file to switch to the matching viewer and highlight it. **Continue** reopens those choices. Windows thumbnail providers supply previews. Missing artwork falls back to an icon. A.1 does not play media, track playback positions or display a full-resolution photo.
- Use the **Files** chevron to collapse or reopen the panel. The diagonal arrows toggle between the split view and the full Home content area. Maximizing Files leaves the outer window unchanged. The maximized view adds media-type filters and Thumbnails, List and Details controls. The bottom slider changes thumbnail size.
- Use **+** to pin another folder. The pushpin toggles the current location. The small **×** removes a shortcut. Files are never deleted.
- On first use the drop area takes the place of Continue. With recent history off, Continue uses only the current session. The gear menu enables local history. Collapse Files to see recent entries and filter them by type. Turning history off hides saved entries and stops additions. **Clear recent files** also clears the session's Continue cards.

## Local state and privacy

The normal build stores the panel state, pins, per-section display modes, history switch and optional recent paths in `%LOCALAPPDATA%\RAVE MP\settings.json`. History defaults to off. The current session can show up to three Continue items. Opting in retains up to 30 unique recent paths. No library scan runs at startup. Windows manages its own thumbnail cache.

Folder navigation, search, selection, scroll position, thumbnail size and always-on-top are session state. The last Home panel layout survives a restart independently of history. Each section starts at This PC on a fresh launch unless a path is supplied. Per-viewer startup folders, persistent image-format filters and configurable shortcuts remain planned.

## Architecture

| Source | Responsibility |
| --- | --- |
| [Dashboard](../ui/dashboard.slint) and [Files](../ui/files.slint) | Compose the three states around a shared browser. [Places](../ui/places.slint), [file grid](../ui/file-grid.slint) and [tiles](../ui/tiles.slint) handle the sidebar, visible rows and previews. |
| [Controller](../crates/app/src/controller.rs) and [session](../crates/app/src/state.rs) | Bind native input and Slint callbacks, retain one browser per section and supply view models. |
| [Navigation](../crates/app/src/navigation.rs) and [browser](../crates/app/src/browser.rs) | Resolve paths and read one folder on a worker. Discard stale completions. Maintain Back and Forward, use natural sorting and keep subfolders available while filtering. |
| [Thumbnail worker](../crates/app/src/thumbnails.rs) and [tile model](../crates/app/src/tiles.rs) | Request Windows thumbnails on a dedicated COM thread, skip queued work for discarded models and bound each cache to 128 previews. List and Details skip thumbnail requests. |
| [Preferences](../crates/app/src/preferences.rs) | Resolve Windows known folders, serialize settings on a worker and replace the settings file after writing a temporary copy. |
| [Review build](../crates/app/src/review.rs) | Use isolated settings under `target/review` when a review tag is supplied and record the first frame, screenshot and panel state. |

## Local verification

Eight Rust tests passed, including mixed folders, natural order, navigation history, path routing, missing files, settings persistence, history bounds and window geometry. Formatting and Clippy passed. Run the [local checks](Milestone-A.md#repeat-the-checks) from the earlier prototype.

On the Windows desktop, searched a 26-file project folder, changed to Details, opened the single match with Enter, returned to Home, collapsed and reopened Files and clicked a parent folder. The search, choice and view survived the round trip. A separate review run preserved selection index 6, the query `Motion` and a 95-pixel scroll offset. Checked pin toggling and all three layouts across relaunches. The populated screenshots used project images and isolated sample history.

Compared Home with the three design references. The implementation uses real titles and thumbnails, a first-use drop area and a status strip. The sidebar lists immediate subfolders and drives. It does not yet show a fully expandable directory tree. The simulated Slint scale checks produced 960 × 575, 1200 × 719, 1440 × 863 and 1920 × 1150 renders. Also reviewed 600 × 360. Physical monitor transitions, disconnected network drives and video thumbnail coverage across codecs remain unverified.

Three successive review launches with history off took 419.4, 387.6 and 359.2 ms to the first rendered frame using the RTX 5070 Ti Laptop GPU and Direct3D 12. This excludes process creation and display presentation. The normal 24.38 MiB release executable used a 146.6 MiB working set and 0.019% total CPU during a five-second idle sample after a three-second settling period. Startup and memory remain above the provisional 250 ms and 100 MB targets.
