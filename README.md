<p align="center">
  <img src="Branding/Play-Stacks/B.png" width="360" alt="RAVE MP">
</p>

<h1 align="center">RAVE MP</h1>

<p align="center">
  A Windows media viewer for photos, video and music, built with Rust and Slint.<br>
  <a href="PRODUCT-PLAN.md">Product plan</a> ·
  <a href="Branding/Interface-Mockups/Screens/B-Motion-Options-Files-Home.png">Options preview</a> ·
  <a href="AGENTS.md">Development guidelines</a> ·
  <a href="#license-and-branding">License</a>
</p>

**Milestone A.1 · Hybrid Home and Files.** Browse local media, search folders and pin favorites. Open a file to select it in Audio, Video or Images. Windows supplies thumbnails where available. Full image display and playback are planned for later milestones. The images below are design references.

## Try the prototype

Use 64-bit Windows with the Rust MSVC toolchain, Visual Studio C++ build tools and the Windows SDK. From the repository root, run `cargo run --release --locked`. The executable is `target\release\rave-mp.exe`. Milestone A.1 runs without GStreamer.

Choose **Open folder** to fill the browser. Click **Files** to collapse or reopen it. The diagonal arrows maximize the panel within Home or restore the split view. The app remembers the last layout. Use **+** to pin a folder or the pushpin to toggle the current location. Removing a pin leaves the folder intact.

Double-click a file or select it and press Enter. **Continue** reopens selections from this session. Enable **Recent files** in the gear menu to keep a local history across launches. Collapse Files to see that list. This preference starts off.

| Action | Shortcut |
| --- | --- |
| Switch to Home, Audio, Video or Images | Ctrl+1 through Ctrl+4 |
| Choose a file or folder | Ctrl+O or Ctrl+Shift+O |
| Move between files after selecting one | Arrow keys |
| Refresh the folder | F5 |
| Enter or leave fullscreen | F11 |
| Dismiss Window options or leave fullscreen | Esc |

You can also drop a file or folder onto the window or supply a path as the first argument. Open the gear menu to keep the window on top for this session. See the [A.1 review and architecture notes](docs/Milestone-A1.md) and [changelog](CHANGELOG.md).

## One window for a mixed folder

Imagine opening a photo in a folder full of pictures, video clips and music. **Next** takes you to the next photo. Switch to **Video** to see the clips, then step through a shot one frame at a time. When you return to **Images**, your photo, zoom and filters are still there.

![RAVE MP interface concepts for Home, Audio, Video and Images](Branding/Interface-Mockups/B-Motion-Shared-Navigation.png)

## Planned features

| View | What you'll be able to do |
| --- | --- |
| **Images** | Zoom, pan and browse by format. Include only JPEGs or exclude PNGs without changing the original files. |
| **Video** | Adjust playback speed, pause and step forward or backward one frame at a time. |
| **Audio** | Build playlists across folders, edit the queue and adjust a ten-band equalizer. Switch between full and compact layouts without interrupting playback. |
| **Home** | Pin folders, resume media and browse photos, video and audio together. [Hybrid Home](PRODUCT-PLAN.md#hybrid-home) remembers whether Files was collapsed, expanded or maximized. Recent files are optional. |

Each viewer will have a [Files panel](Branding/Interface-Mockups/Screens/B-Motion-Files-Views.png) that shows just the relevant media. Choose a home folder or reopen the last folder, and remember List, Details or Thumbnails separately for each viewer. Assign up to two keyboard or mouse shortcuts to each action.

## A closer look at Audio

Dock playlists on either side and browse files on the other. Drag tracks into a saved playlist while the current song keeps playing.

![Full audio layout with the Night Drive playlist on the left and Files on the right](Branding/Interface-Mockups/Screens/B-Motion-Audio-Files-Left-Playlist.png)

The compact layout keeps playback controls within reach while you work. Expand the [queue](Branding/Interface-Mockups/Screens/B-Motion-Audio-Queue.png), [playlists](Branding/Interface-Mockups/Screens/B-Motion-Audio-Playlists.png) or [equalizer](Branding/Interface-Mockups/Screens/B-Motion-Audio-Equalizer.png) when you need them.

<p align="center">
  <img src="Branding/Interface-Mockups/Screens/B-Motion-Compact-Audio.png" width="640" alt="Compact RAVE MP audio player with artwork, spectrum and playback controls">
</p>

See the [first-release plan](PRODUCT-PLAN.md) for confirmed behavior, proposed defaults and open design decisions.

## License and branding

RAVE MP is a free and open-source project. Its software is licensed under the [GNU General Public License, version 3 only](LICENSE) (`GPL-3.0-only`). Official Windows releases will be free to download, with corresponding source code available.

The RAVE MP name, logo and app icon have [separate branding terms](BRANDING.md). You can credit RAVE MP and share unchanged official releases with their original branding. Give modified builds you distribute their own identity unless you have permission to use ours.
