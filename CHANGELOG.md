# Changelog

## 0.11.2 · Windows release

- Apply interface scaling without restarting the player. Automatic returns to the Windows display scale.
- Preview and save Motion (default), Documents, Glass tiles or Outline under General. Files uses the chosen symbols. Optional MSI Explorer integration adds format-specific icons for 28 extensions without changing default apps.
- Open UTF-8 M3U and M3U8 playlists of local audio as a temporary queue.

## 0.11.1 · Windows preview

Added automatic Windows scaling and six fixed sizes in General. About & Updates shows the version, build ID and package type. Update checks support stable and preview releases, verified downloads, an installation prompt and separate portable copies. Windows Installer now replaces older builds even when they share the same version number. Settings write errors remain visible in Options until a save succeeds.

Fixed dropdowns that closed without applying the selected folder startup mode, file view, behavior, EQ preset, video audio track or subtitle choice. Fixed a playback stall when changing tracks while paused.

## 0.11.0 · K · Windows packages

Prepared unsigned per-user Windows Installer and portable x64 packages. Added an inventory of Rust dependencies and bundled GStreamer notices. Preserved the last custom EQ curve and captured the current folder when enabling last-folder startup.

## 0.10.0 · J · Window and display

Added delayed icon labels and persisted normal window geometry, with a fallback for disconnected monitors. Added a sustained playback check.

## 0.9.0 · I · Video tracks and image formats

Added track selection, local SRT detection, a software decoder fallback, animated GIFs and support for ICO, TGA and Netpbm files.

## 0.8.0 · H · Equalizer and track details

Added ten-band audio processing before spectrum analysis, saved curves, presets, bypass, album folder art, bitrate and richer current-track rows.

## 0.7.0 · G · Controls

Added two editable bindings per action with viewer-specific conflict resolution and a staged reset.

## 0.6.0 · F · Options

Added per-viewer startup choices and staged changes to Files, history, layout, frame stepping, video navigation and folder boundaries.

## 0.5.0 · Milestone E · Local prototype

- Added saved playlists in both audio layouts. Create an empty list or copy the queue, add tracks, drag to reorder, rename and confirm deletion. Playback and saved order stay independent.
- Added selection of multiple audio files, side-by-side Files and playlist panels on wide windows, missing-track checks and separate local playlist storage. See the [E review](docs/Milestone-E.md).
- Documented the optional per-user desktop shortcut and Explorer menu configured on the development PC. Running a build makes no shell changes.

## 0.4.0 · Milestone D · Local prototype

- Added full and compact audio playback, embedded cover art, track metadata, a live spectrum and shared transport controls. Returning from another section keeps the current track paused.
- Added a temporary audio-only queue with shuffle, repeat, ordering, removal, a remembered dock side and additions from Files.
- Added local audio fixtures and release checks for continuity, queue transitions, pointer controls and visual comparison. See the [D review](docs/Milestone-D.md).

## 0.3.0 · Milestone C · Local prototype

- Added a still-image viewer for JPEG, PNG, WebP, GIF and BMP with orientation handling, Fit, actual pixels, cursor-centered zoom, bounded pan, temporary rotation, file info and fullscreen.
- Added image-only navigation, format counts and include/exclude filters shared with Files. Filter memory can reset, follow the folder or apply globally. Recent-file history remains separate.
- Added background decoding, a bounded cache for adjacent files and review cases for rapid browsing, pointer controls and settings across launches. See the [C review](docs/Milestone-C.md).

## 0.2.0 · Milestone B · Local prototype

- Added local GStreamer video playback inside the shared Slint window, with a timeline, volume, speed, video info, fullscreen and video-only navigation.
- Added paused frame inspection in both directions, millisecond timestamps and hold-to-repeat controls. Switching sections pauses playback and preserves the current video for Continue.
- Added a playback worker, bounded frame delivery, numbered-frame tests and a local hardware/software comparison. See the [B review](docs/Milestone-B.md) for setup, results and limitations.

## 0.1.0 · Milestone A.1 · Local prototype

- Adopted a 960 × 575 starting window and 44 px shared header.
- Added Hybrid Home with three persistent Files states, pinned folders, Continue and optional local recent files.
- Replaced folder counts with an interactive browser, path navigation, search, category filters and Windows thumbnails. Each section remembers its own Thumbnails, List or Details view.
- Added tests for navigation, file routing, settings and history. See the [A.1 review](docs/Milestone-A1.md) for measurements and limits.

## 0.0.1 · Milestone A · Local prototype

- Added the Windows application with the B — Motion logo, icon, Home screen and shared navigation in Rust and Slint.
- Added native file and folder dialogs, a single drop target, extension-based routing and background folder counts. Each section retains its last result for the current session.
- Added keyboard shortcuts, window controls, fullscreen, a session-only pin and responsive navigation.
- Added local tests and an optional screenshot and first-frame measurement mode. See the [review notes](docs/Milestone-A.md) for results and limitations.

Media decoding, playback and saved preferences are planned for future work.
