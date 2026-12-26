# Milestone E · Local audio playlists

Use [Saved playlists](../README.md#saved-playlists) for the controls. This milestone builds on the [shared audio session](Milestone-D.md). The Windows toolchain and GStreamer runtime are unchanged. From the configured [Windows build shell](Milestone-B.md#build-on-windows), run `cargo build --release --locked`. Keep the preview's bin, lib and libexec folders together.

## What gets saved

A playlist is a name and an ordered list of audio paths. Names are trimmed, limited to 80 characters and compared without regard to case. Empty lists and repeated tracks are supported. Saving a queue copies its visible order, including shuffle. Playing a list builds an independent queue. Appending leaves the playing track alone. If the player was empty, append loads the first available track paused.

The [store](../crates/app/src/audio/playlists/store.rs) reads and writes `%LOCALAPPDATA%\RAVE MP\playlists.json` on a worker, separately from history and preferences. Changes are saved automatically. A short file lock protects the comparison and replacement of the last read revision. A second window with stale data cannot overwrite a newer save. If the file cannot be read, the editor stays disabled. If a save fails, the in-memory changes remain available and the panel provides Retry. A conflict with another window requires reopening the app to load the newer data. There is no automatic merge.

A [background check](../crates/app/src/audio/playlists/availability.rs) marks missing or unsupported paths when selecting a list and checks them again before playback. Missing rows stay in storage so a reconnected drive can restore them. Reopen the list to refresh. An existing but damaged file can still cause a playback error. Editing and deleting lists never modifies media.

## Interface

The [panel](../ui/audio-panel.slint), [editor](../ui/playlist-form.slint) and [track list](../ui/playlist-tracks.slint) use shared session state. A tab change, panel toggle or layout switch preserves the draft, current selection and active playback. Unsaved names last for the session only. The same editor works from Audio Files before opening a track. The playlist panel and Files share the window at widths of 1,140 logical pixels or more during playback. Before playback, 800 pixels is sufficient because no artwork area is needed.

Use **Add files** for the Windows multi-file picker. In the built-in browser use **+ Playlist** or drag audio across to the open list. In compact mode use the Files button and select a destination. The grip reorders within the visible rows. The available space determines how many rows are visible. Inactive tracks display the file stem and parent folder. The current track uses the playing file's metadata and duration. The equalizer and customizable bindings remain planned.

## Windows integration on the development PC

The desktop shortcut and the **Open with RAVE MP** menu use `%LOCALAPPDATA%\Programs\RAVE MP\bin\RAVE MP.exe`. A build in the repository does not install or update this copy automatically. The shortcut opens Home. The menu passes a single quoted file path to the normal launcher. Windows 11 may put the command under **Show more options**.

The current account has a dedicated `RaveMP.Open` verb under `HKCU\Software\Classes\SystemFileAssociations\.<extension>\shell` for each of the 20 [supported extensions](../crates/app/src/selection.rs). This leaves default apps intact. For removal, the shortcut and these RAVE MP verb keys are independent of other associations. Keep the separate user data folder if retaining playlists and settings. There is no automatic registration, installer or global change for other accounts.

## Local verification

The [playlist review](../crates/app/src/review/audio/playlists.rs) uses the existing muted fixtures under `target\audio-check`. Run the B and C fixture generators first, then run `crates\app\tests\make-audio-fixtures.ps1` to prepare the mixed folder and missing-file case. Use the [D review procedure](Milestone-D.md#reproduce) and run these cases with `01.flac`. The review build uses isolated data in `target\review`.

| Review | Coverage |
| --- | --- |
| `audioSavedCreate` then `audioSavedReload` | Create an empty list and a queue copy, switch layouts during naming, reject duplicates, rename, reorder, select from another folder, append, restart, play from idle, and confirm or cancel deletion. |
| `audioWideDrag` | Drag from Files to both docking positions, reorder using the grip and switch to compact and back without replacing the playing stream. |
| `audioMissing` | Keep a missing FLAC in a two-entry list and play the available MP3. |
| `audioReferenceFullList`, `audioReferenceListForm`, `audioReferenceFullListWideLeftFiles` | Compare the player with the approved artwork, five-item list, frozen spectrum and 01:28 timer. |

On the Windows x64 review PC with a Ryzen 9 9955HX and RTX 5070 Ti Laptop GPU, all four cases above passed in the release review build. The two-launch run restored two lists, one empty and one with ten entries. Editing and deleting the saved copy left a ten-entry playing queue. The wide drag run used about 185 MiB peak working set. The D playback, pointer and mixed-folder checks also passed. Formatting, Clippy with warnings denied, 17 standard tests and four media tests passed.

The desktop link opened the installed release on Home. Explorer exposed **Open with RAVE MP** on PNG, MP4 and FLAC samples. Invoking the verb for each started the installed executable, including with spaces in the path. The merged registry resolved all 20 commands. No default associations were changed.

The full playlist and compact creation form were reviewed with Slint scale overrides at 100%, 125%, 150% and 200%. The 600 × 360 full window and wide left and right docking positions were also checked. The full layout follows the shared navigation header. Typography, background glow, row details, specific icons and the taller compact editor differ from the mockups. Native DPI changes between monitors, the system multi-file picker, drag autoscrolling and complete keyboard focus traversal were not verified. The original playback checks used muted and silent fixtures.
