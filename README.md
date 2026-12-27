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

**RAVE MP 0.11.2 · Windows x64.** [Download v0.11.2](https://github.com/EtherealProject3D/RaveMP/releases/tag/v0.11.2) · [Install or run portable](#k--windows-packages) · [Build and verification notes](docs/Milestones-F-K.md) · [Manual checks](MANUAL-TESTING.md). The images below are design references.

## Try the prototype

To build from source, use 64-bit Windows with the Rust MSVC toolchain, Visual Studio C++ build tools, Windows SDK and matching GStreamer MSVC x64 runtime and development packages. Follow the [build and review notes](docs/Milestone-B.md) to set up your shell, then run `cargo run --release --locked` from the repository root. Keep the runtime available when launching `target\release\rave-mp.exe`.

Choose **Open folder** to fill the browser. Click **Files** to collapse or reopen it. The diagonal arrows maximize the panel within Home or restore the split view. The app remembers the last layout. Use **+** to pin a folder or the pushpin to toggle the current location. Removing a pin leaves the folder intact.

Double-click a file or select it and press Enter. **Continue** returns to the current image with its view intact, returns to the current video or audio track paused and reopens older selections. Enable **Recent files** under the gear menu’s **Files & Home** tab to keep a local history across launches. Collapse Files to see that list. This preference starts off.

### F · Options

In **General → Interface scale**, choose Automatic to follow Windows or a fixed scale of 100%, 110%, 125%, 150%, 175% or 200%. **Apply** resizes the running interface without restarting playback. Image zoom remains independent. Cancel leaves the current size alone.

In **General → File icon style**, preview Documents, Glass tiles, Motion (default) or Outline. Apply saves one style for all categories. Green indicates images, blue video, violet audio and amber playlists. The Files panel uses the selected symbols and keeps available thumbnails.

For Windows Explorer icons, install the MSI with **Explorer integration** and choose RAVE MP for the desired extensions under **Windows Settings → Apps → Default apps**. Existing Windows choices stay intact. Thumbnails and a file's own artwork can take precedence over file icons. The portable player changes only its own Files panel.

Use **Open file → Audio playlists** in Home or Audio to play an existing UTF-8 M3U or M3U8 file. The player puts available local audio tracks in the temporary queue in playlist order. It skips missing tracks, streams and nested playlists. The file stays unchanged. The limit is 2 MiB and 10,000 playable entries.

**About & Updates** shows the app version, build ID, platform and package type. The app checks public GitHub Releases at startup at most once every 24 hours by default. Turn off automatic checks here or enable previews, then choose Apply. Manual checks work even when automatic checks are off. The check sends a request to GitHub with the app version. It does not send your library, filenames or settings.

When an update is available, a cyan dot appears on the gear. Read **What’s new**, then choose **Download update**. The player verifies the package against GitHub’s SHA-256 digest and asks before installing. Windows Installer closes the session for upgrades. **Prepare new copy** creates a separate portable folder alongside the existing one and copies saved preferences and playlists. Apply pending changes first. The original folder stays available.

Open the gear for Files & Home. Each viewer can open its home folder or last successfully visited folder. A blank home path means This PC. The house button goes home immediately. Startup folder changes apply on the next launch. Behavior controls video navigation, frame repeat, wrapping, image filters and the initial audio layout. Apply saves the draft, Cancel discards it and Restore defaults resets just the visible page. Last-folder mode saves paths independently of recent files.

### G · Controls

In Options → Controls, choose a slot, press a key combination or choose a mouse action. Reassign moves an occupied shortcut within that viewer. Clear removes a single binding. Apply saves all changes. The Behavior arrow preset replaces the four video seek and neighbor bindings. Left, middle and right clicks target the image, video or album art. Double-click on a photo or video still controls fullscreen. Escape, Tab, F5, F11, Ctrl+O, Ctrl+Shift+O, Ctrl+1 through 4, Ctrl+M and Ctrl+P stay reserved.

### H · Equalizer and track details

Open the queue and select EQ or Equalizer in either layout. Drag a slider or use its wheel to adjust a band, double-click to zero one, or reset all bands. The switch bypasses the saved curve. Choose Custom to recall the last manual adjustment after trying presets. Presets use the GStreamer band centers, rounded in the display. Embedded artwork takes priority over local cover.jpg, folder.jpg and cover.png. Inactive rows use filenames to avoid scanning every track.

### I · Video tracks and image formats

Press I in Video to choose an audio track, select subtitles or turn them off. You can switch tracks while paused and resume from the same frame. A matching UTF-8 .srt beside the video is picked up at open. For driver issues, enable software decoding in General and reopen the file. Video normally tries the system-ranked decoder, then retries software on startup failure. GIFs loop while visible. To bound memory, animations over 500 frames or 96 MiB of decoded frames stay on frame one. The image filter groups PBM, PGM, PPM and PNM as PNM.

### J · Window and display

Hover an icon for its label. RAVE MP saves normal window size and position independently of compact audio and fullscreen. Reopening after a monitor is disconnected brings the viewer back to an available display.

### K · Windows packages

Run the MSI to install for your account. Select the desktop shortcut and Explorer integration independently. Windows still decides the default application. Use Settings → Apps → Installed apps to uninstall. Your playlists and preferences stay in %LOCALAPPDATA%\RAVE MP. For portable use, extract the whole ZIP to a writable folder, keep portable.txt in place and open bin\RAVE MP.exe. The portable app keeps settings and playlists in Data and stores absolute paths to media. The GStreamer plugin cache may still use your Windows profile.

### Playing audio

Open a local MP3, FLAC, WAV, Ogg, M4A, AAC or Opus file. Playback starts with the audio files in that folder in natural order. Click the inward arrows above the album artwork area or press **Ctrl+M** for the compact player. Use the outward arrows to return. The pin keeps the window on top. In compact mode, click the RAVE MP logo to reach Files, the spectrum switch and other sections. Leaving Audio pauses playback.

Open **Queue** to play a row, reorder tracks, remove other entries or dock the full queue on either side. Choose **Add files**, select a track and click **+ Queue** to append it without interrupting playback. Double-clicking a file starts a fresh folder queue. Shuffle keeps the current track and disables manual ordering until turned off. Repeat cycles through off, all and one. The queue lasts until you close the track, open another file in Audio or quit.

| Action | Shortcut |
| --- | --- |
| Toggle layout | Ctrl+M |
| Play or pause | Space |
| Previous or next track | Left or Right, mouse back or forward |
| Skip ten seconds | J or L |
| Volume or mute | Up or Down, M |
| Queue or Files | Q or F |
| Close the menu or panel | Esc |
| Close playback and clear the queue | Ctrl+W |

While Files is open, use its search and selection keys or the player buttons. **Ctrl+M** still switches layouts. Click the spectrum to hide it for more title space in compact mode. Restore it from the logo menu or the full player’s spectrum button. See the [Milestone D review](docs/Milestone-D.md) for playback checks and limitations.

### Saved playlists

Open **Audio → Playlists** before choosing a track, or use **Ctrl+P** in Audio. During playback, the list button opens the shared **Queue** and **Playlists** panel. On the compact player it opens below the controls.

1. Choose **New playlist**, name it and decide whether to include the current queue. **Save as playlist** in Queue uses the displayed playback order. You can start naming a list and switch layouts before saving.
2. Use **Add files** to pick tracks, or select tracks in Files and click **+ Playlist**. Ctrl-click selects individual files. Shift-click and Shift+Arrow extend a range. The plus on a queue row adds that entry to a playlist.
3. Use the grip on a playlist row to drag it up or down. The × removes just that entry. Use **•••** to rename or delete the list. Deletion asks for confirmation. RAVE MP leaves the media files intact.
4. Choose **All playlists** to browse saved lists. **Play** replaces the queue with a copy. **Add to queue** appends without interrupting the current track. With no track loaded, it prepares a paused queue. Missing files stay visible in the playlist and are skipped when loading it.

With at least 1,140 logical pixels of width during playback, open Files and the list panel together to drag selections across. **Dock left** or **Dock right** moves the list and puts Files opposite. In compact mode or narrower windows use the add buttons.

Lists are stored on this PC in `%LOCALAPPDATA%\RAVE MP\playlists.json`. This includes file paths even with recent history disabled. See the [Milestone E notes](docs/Milestone-E.md) for persistence, Windows integration and verification.

### Viewing images

Open JPEG, PNG, WebP, GIF, BMP, ICO, TGA or Netpbm images. GIF animation pauses when you leave Images. The side arrows move through images in natural filename order. The counter shows your position among matching images. Zoom, pan and temporary rotation reset for each new image. Switching sections preserves your view. RAVE MP leaves your original files untouched.

| Action | Control |
| --- | --- |
| Previous or next matching image | Left or Right arrow, mouse back or forward |
| Fit the whole image or see actual pixels | 0 or 1, or click the Fit / percentage button |
| Zoom around the pointer | Mouse wheel |
| Zoom around the center | − or + |
| Pan within the image | Drag while zoomed in |
| Rotate left temporarily | R |
| Show file details | I |
| Open the format filter | F or Filter beside the counter |
| Toggle fullscreen | F11 or double-click the picture |

In **Filter**, choose **Include only** or **Exclude**, check one or more formats and review the matching count before clicking **Apply**. JPEG includes both .jpg and .jpeg. Clear a filter with the × beside its name. Opening an excluded image directly shows all formats for that visit.

The folder button opens **Files**. Searching narrows the displayed list. Previous and Next still use all matching images in the opened image’s folder. Click **Back to image** or press Esc to return.

**Options → Behavior → Remember image filters** defaults to resetting on folder changes and restart. You can remember a filter per folder or use one across folders. Per-folder mode saves folder paths locally even when recent files are off. Clear saved folder filters there independently of history. See the [Milestone C review](docs/Milestone-C.md) for size limits and performance.

### Watching video

Click the picture to play or pause. Double-click for fullscreen. Drag the timeline to seek on release. Use the speed menu for 0.25× to 2× and the reset arrow for 1×. Pause to replace the ten-second skip buttons with frame controls. Hold a frame control to repeat. The outer buttons always move between videos in the folder.

The folder button opens Video Files. **Back to video** returns to the picture. Switching to another section pauses playback and keeps your place in memory.

| Action | Shortcut |
| --- | --- |
| Switch to Home, Audio, Video or Images | Ctrl+1 through Ctrl+4 |
| Choose a file or folder | Ctrl+O or Ctrl+Shift+O |
| Move through Files after selecting an item | Arrow keys |
| Play, pause or replay | Space |
| Step one frame back or forward while paused | Comma or period |
| Skip ten seconds back or forward | Left or Right, J or L |
| Previous or next video | Ctrl+Left or Ctrl+Right, mouse back or forward |
| Adjust volume or mute | Up or Down, wheel over picture, M |
| Show video info or close the video | I or Ctrl+W |
| Refresh the folder | F5 |
| Enter or leave fullscreen | F11 |
| Dismiss an overlay, return from Video Files or exit fullscreen | Esc |

You can also drop a file or folder onto the window or supply a path as the first argument. Open the gear menu to keep the window on top for this session. See the [A.1 review and architecture notes](docs/Milestone-A1.md) and [changelog](CHANGELOG.md).

## One window for a mixed folder

Imagine opening a photo in a folder full of pictures, video clips and music. **Next** takes you to the next photo. Switch to **Video** to see the clips, then step through a shot one frame at a time. When you return to **Images**, your photo, zoom and filters are still there.

![RAVE MP interface concepts for Home, Audio, Video and Images](Branding/Interface-Mockups/B-Motion-Shared-Navigation.png)

## Viewer features

| View | What you can do |
| --- | --- |
| **Images** | Customize input bindings and choose a startup folder. |
| **Video** | Choose subtitle and audio tracks and customize playback defaults. |
| **Audio** | Build playlists across folders, edit the queue and adjust a ten-band equalizer. Switch between full and compact layouts without interrupting playback. |
| **Home** | Pin folders, resume media and browse photos, video and audio together. [Hybrid Home](PRODUCT-PLAN.md#hybrid-home) remembers whether Files was collapsed, expanded or maximized. Recent files are optional. |

Each viewer has a [Files panel](Branding/Interface-Mockups/Screens/B-Motion-Files-Views.png) that shows just the relevant media. Choose a home folder or reopen the last folder, and remember List, Details or Thumbnails separately for each viewer. Assign up to two keyboard or mouse shortcuts to each configurable action.

## Audio design references

The player supports a temporary queue, saved playlists and side-by-side browsing. The same ten-band equalizer serves both layouts.

![Full audio layout with the Night Drive playlist on the left and Files on the right](Branding/Interface-Mockups/Screens/B-Motion-Audio-Files-Left-Playlist.png)

The compact design references show the [queue](Branding/Interface-Mockups/Screens/B-Motion-Audio-Queue.png), [playlists](Branding/Interface-Mockups/Screens/B-Motion-Audio-Playlists.png) or [equalizer](Branding/Interface-Mockups/Screens/B-Motion-Audio-Equalizer.png) when you need them.

<p align="center">
  <img src="Branding/Interface-Mockups/Screens/B-Motion-Compact-Audio.png" width="640" alt="Compact RAVE MP audio player with artwork, spectrum and playback controls">
</p>

See the [first-release plan](PRODUCT-PLAN.md) for confirmed behavior, proposed defaults and open design decisions.

## License and branding

RAVE MP is a free and open-source project. Its software is licensed under the [GNU General Public License, version 3 only](LICENSE) (`GPL-3.0-only`). Windows downloads are free. See [source archives and notices](SOURCES.md) for the matching sources.

The RAVE MP name, logo and app icon have [separate branding terms](BRANDING.md). You can credit RAVE MP and share unchanged official releases with their original branding. Give modified builds you distribute their own identity unless you have permission to use ours.
