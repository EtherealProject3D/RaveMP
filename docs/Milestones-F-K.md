# RAVE MP 0.11.2 · Windows x64

## 0.11.2 · Live scaling and file icons

Apply dispatches scale and logical resize events to the existing Slint window. Normal windows retain logical dimensions within the monitor bounds. Maximized and fullscreen surfaces keep their physical dimensions. Automatic uses the native window scale again. The winit filter ignores monitor scale changes for a fixed override. Read native inner dimensions when recording bounds because the event filter runs before Slint updates its cache.

The resource compiler in `crates/app/file_icons` renders ten sizes from 16 through 256 pixels with resvg and the build machine's Segoe UI Bold. Each style and extension gets its own icon group in the executable. Small sizes omit extension text. The same artwork supplies General previews and Files symbols. The shared format catalog generates the MSI manifest.

The optional Explorer feature registers per-user RaveMP ProgIDs and capabilities. The settings worker checks the executable path and existing open commands before updating the corresponding DefaultIcon values and notifying Explorer. Portable and review builds skip registry writes. An MSI upgrade can reset the registered style, so the worker reconciles it on startup. RAVE MP leaves Windows UserChoice untouched.

Explicitly opening a UTF-8 M3U or M3U8 resolves local tracks on the navigation worker and sends them to the existing audio queue. Playlist files stay out of automatic folder queues.

Run the review cases `live100`, `live110`, `live125`, `liveReload`, `live150`, `live175`, `live200` and `liveAuto` in order with the image fixture and no SLINT_SCALE_FACTOR override. They share a separate test profile. For `audioPlaylistScale`, open a UTF-8 M3U8 containing the audio fixtures 01.flac, 05.wav and 01.flac in that order. The packaging script reads the compiled MSI and exercises Windows icon extraction for every style, size and extension without installing. The earlier results below describe previous builds.

## 0.11.1 · First published build

The MSI and portable ZIP are unsigned. See [manual testing](../MANUAL-TESTING.md) for the outstanding listening and clean-machine checks, and [source archives and notices](../SOURCES.md) for the first release's packaged dependencies. Builds and tests ran locally.

## 0.11.1 · Preferences and updates

Version 0.11.1 read the profile before initializing Slint and required reopening the player to apply a fixed scale. Old profiles default to Automatic. The settings writer reports failure and recovery to Options.

The desktop shortcut for two registered 0.11.0 packages could still target the original binary. MSI upgrades now remove related products of the same or an older version inside the install transaction. Keep the UpgradeCode stable and increment the package version for each public release.

The update manager checks up to 100 public GitHub releases, ignores drafts and selects the newest eligible semantic version. Use tags like `v0.11.2` and asset names `RAVE-MP-0.11.2-win64.msi` and `RAVE-MP-0.11.2-win64-portable.zip`. Preview tags and assets must use matching version suffixes. Checks and downloads run on workers. Automated checks never download files or install updates.

Packages must have a GitHub-provided SHA-256 digest and a matching size up to 512 MiB. The download and installation handoff each check the bytes. Verification relies on GitHub and the repository publisher. The packages remain unsigned. Portable updates extract to a new sibling folder and copy only saved settings.json and playlists.json. The ZIP cannot supply a Data profile. A manual install remains possible when the API is offline or the repository is private.

## Changes since Milestone E

| Area | Design decision and limits |
| --- | --- |
| F · Options | The Settings model holds a draft across pages. Apply updates the session and existing background writer. Cancel drops the draft. Restore defaults targets the visible page. Viewer startup resolves a folder asynchronously on first entry. Explicit file opens take precedence. Turning off last-folder mode clears that stored path. Recent files, folder filters and saved playlists have independent persistence. |
| G · Controls | A per-viewer map stores only deviations from built-in bindings. The editor offers two slots and explicit conflict reassignment. Runtime dispatch uses the applied map and keeps media commands out of search and playlist input. Escape and navigation shortcuts stay reserved. The video arrow preset replaces seek and neighbor overrides. |
| H · Audio | Both layouts share the same queue, processing and playback generation. A GStreamer bin sends ten EQ bands into spectrum analysis. Bypass zeros the effective gains while retaining the curve. The worker reads tags and bounded local artwork. Inactive rows use filenames to avoid scanning whole directories. |
| I · Video | The main pipeline uses playbin to expose track controls and the software-decoder flag. The separate frame index uses playbin3 and stores timestamps. Startup retries with software decoding on failure. Info offers track menus when available. Captioned video reserves space above the controls in windowed mode. GStreamer handles embedded captions and matching local SRTs. External file picking, styling and manual sync adjustment are outside this preview. |
| I · Images | GIF animation uses a bounded background decode with a generation check, a 20 ms minimum frame duration and a paused timer while hidden. Playback loops, including finite-loop files. GIFs over 96 MiB decoded or 500 frames show frame one. ICO, TGA and Netpbm use the existing image pipeline. Animated WebP remains still. |
| J · Display | The controller records normal bounds in logical size and physical position. After the native window exists, it restores them on an available monitor and limits size to that display. Fullscreen, compact and maximized sizes do not replace the normal size. Shared icon buttons have delayed labels. |
| K · Packaging | WiX creates a per-user MSI. Its Viewer feature is required. Desktop and Explorer are optional. The Explorer feature adds a named verb and an Open With candidate for 26 extensions and leaves the Windows default choice alone. The separate portable archive uses a marker to keep settings and playlists in Data. Paths in saved playlists remain absolute. |

## Dropdown handling

The shared Slint selector dispatches the choice before closing the popup. Closing first can detach the row from its parent and lose the callback. Options still edits a draft until Apply. The EQ and video menus update the current session immediately.

The video worker validates the track and pauses the pipeline for each change. It flushes the held preroll buffer around the stream change, seeks at the saved position and rate, then restores the original play state. This prevents playbin from waiting on a paused sink and lets the new stream produce a frame before another change. The videoTracks check also requires the clock to advance without a playback warning after three consecutive changes.

## Verification on the development PC

Windows x64, NVIDIA GeForce RTX 5070 Ti Laptop GPU, Slint Skia renderer, GStreamer MSVC x64 1.26.11. Tests used generated numbered or silent videos, test images and muted audio. The review feature is excluded from both packages.

| Check | Evidence |
| --- | --- |
| Rust | The 0.11.1 suite includes 27 standard tests and seven explicit fixture or plugin tests. Coverage includes profile migration, settings write recovery, update selection, package integrity, portable extraction, paused track changes, stepping, variable frame times, 1080p and 4K playback, software decode, audio continuity and equalizer gains. |
| Preferences and input | Save and reopen, Cancel after reset, conflict and reassignment, image info on a remapped right click, startup folder and no autoplay. The geometry round trip restored 853 × 512 at (65, 76). A separate unit test clamps disconnected monitor coordinates. |
| Playback | The 7 s numbered 1080p run drew 210 frames using d3d12h264dec. Track selection switched between two silent audio tracks and toggled embedded captions. Screenshot review caught the caption overlapping the windowed controls. The corrected capture shows the cue above the seek bar. |
| Audio | Queue and playlist creation, reload, missing items, drag and dock, pointer controls and transitions. The 180 s muted FLAC run retained one playback generation through six layout switches. At 18 ten-second samples, the largest difference between the displayed position and timer target was 60 ms. Peak working set was 234 MiB. This measures UI clock progress, not sound latency. |
| Images | GIF frame advancement, ICO, PPM, TGA, previous filter and rapid navigation cases. |
| Display | Captured Files & Home, Controls, compact reference, full playlists, EQ, video and photos with Slint scale overrides at 100%, 125%, 150% and 200%. The compact expected and actual frames use matching bounds. The caret, text, art crop, icon strokes, spectrum bars, EQ labels, panel geometry and playlist details still differ from the concepts. Screenshots are sampled checks. Native cross-monitor DPI, every focus and hover state and pixel equivalence remain unverified. |
| Packaging | MSI administrative extraction and isolated viewer-only installation and removal. An unrelated file survived uninstall. Portable launch with a fresh plugin cache and system-only PATH loaded GStreamer from the extracted app, rendered via D3D12 and saved Data/settings.json. |

The dropdown retest clicked rendered menu rows at 100%, 125%, 150% and 200% Slint scale. All 12 cases passed. These scale overrides exercise layout and hit testing on one screen. The manual checklist covers physical displays, input, listening, clean-machine and long-session checks.

## Reproduce locally

From the repository root, use PowerShell 7.2+, the Windows source build environment in docs/Milestone-B.md and the GStreamer SDK root in GSTREAMER_1_0_ROOT_MSVC_X86_64. Generate the fixtures using the four scripts in crates/app/tests in video, image, audio and format order. These use local test files beneath target.

```powershell
cargo fmt --all -- --check
cargo clippy --release --workspace --all-features --all-targets --locked -- -D warnings
cargo test --release --workspace --locked
cargo test --release --locked -- --ignored --test-threads=1
cargo build --release --locked --features review
```

In the review build, set RAVE_REVIEW to the case name and SLINT_SCALE_FACTOR to the scale before launching target/release/rave-mp.exe with a fixture path. Cases quit automatically and write under target/review. Run settingsSave, settingsReload, settingsRuntime and geometrySave, geometryLoad in order with image-check/03.png. Use audio-check/01.flac for audioEQMini, audioEQ, audioSoak and the playlist cases. Use format-check/tracks.mkv for videoTracks and format-check/animated.gif for formatGIF. Prefix fixture paths with target/. Use a warm plugin cache for timed interaction checks. Remove both review variables before running a production build.

Use these additional review cases at the default logical window size. Each checks the result after clicking the menu and a row.

| RAVE_REVIEW | Fixture | Expected result |
| --- | --- | --- |
| settingsDropdowns | target/image-check/03.png | Images changes to Last folder and Details. Behavior changes to Wrap around. |
| settingsScale, settingsScaleReload | target/image-check/03.png | Select 125%, change both update switches and Apply. The second run verifies persistence and Cancel. |
| settingsGeneral, settingsAbout, settingsAboutSmall | target/image-check/03.png | Inspect the General and About pages at default width and the About page at minimum width. |
| audioDropdowns | target/audio-check/01.flac | Full Bass boost and compact Voice update gains without restarting playback. |
| videoDropdowns | target/format-check/tracks.mkv | Paused video selects Audio 2, disables captions and restores them. |

Install the WiX tool locally using a .NET SDK. The WiX UI extension is cached for the build user. The build script stages into a new directory each time and writes packages under target/packages.

```powershell
$env:DOTNET_ROLL_FORWARD = 'Major'
dotnet tool install wix --version 4.0.6 --tool-path target/wix
target\wix\wix.exe extension add WixToolset.UI.wixext/4.0.6 -g
./packaging/Build.ps1
```

## Distribution review

RAVE MP code is GPL-3.0-only. Name, logo and icon use BRANDING.md. Slint packages declare a GPL-3.0-only option. The MSI and ZIP carry the application terms, Rust metadata and available notice texts, the GStreamer version manifest and supplied license tree, and a native binary inventory with hashes. The inventory includes build dependencies. It does not establish redistribution clearance.

Review Rust.csv rows with zero notices against the exact upstream versions. The workspace application has its license at the repository root. Check Skia and bundled components separately. The full runtime includes codec and encoder plugins beyond the visible player functions. The supplied FFmpeg and x264 notices, for example, list different licenses. Confirm the required notices and corresponding sources for the binaries actually shipped, including GStreamer, plugin dependencies, Rust libraries and native runtime files. Review the runtime set and update it as needed before public release.

The source ZIP made with git archive contains the tracked project at the release commit, including Cargo.lock, selected branding, tests and build scripts. It excludes dependency source trees, ignored design work, fixtures, packages and local user data. Keep that distinction when preparing a public source distribution. Check SHA256SUMS after transfer. Do not publish the contents of target/review or a portable folder that has already been used.
