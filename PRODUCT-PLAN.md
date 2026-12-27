# RAVE MP · First release

**Status** — [Milestones F through K are in local verification](docs/Milestones-F-K.md). The name, B — Motion branding, [shared navigation](#proposed-experience), [audio Files layout](#playlist-placement-and-audio-files), [compact player with the panel closed](#compact-audio-player) and [full player with Playlists open](#full-and-compact-audio) are approved. The defaults below are design targets. See the [viewer guide](README.md) for implemented behavior and [acceptance checklist](MANUAL-TESTING.md) for outstanding checks.

## Confirmed requirements

- Build the Windows viewer in Rust with Slint for the interface and GStreamer for audio and video playback. The [technical prototype](#technical-prototype) will guide the choice of rendering and frame-stepping strategies.
- Release RAVE MP software under [GNU GPL version 3 only](LICENSE) (`GPL-3.0-only`). Make official Windows builds available at no charge and publish the corresponding source code. Keep the name, logo and app icon under [separate branding terms](BRANDING.md) so users can distinguish official releases from forks.
- One Windows app handles images, videos, and audio. **Previous and Next stay in the active category**, regardless of how the user invokes them.
- Users can switch directly between **Home, Audio, Video and Images**. Leaving a section pauses playback and keeps the current position. All four sections share a visual design and navigation, with dedicated controls for each media type.
- Use the smaller interface scale and [Hybrid Home](#hybrid-home). Remember the last Home Files panel state across restarts.
- Home can browse all supported media together. Audio, Video and Images share the [Files panel](#files-panel) and limit listings and search results to the active viewer.
- Remember the last Files display mode independently for each viewer across restarts. Provide List, Details and Thumbnails in all three.
- In one Options window, let users choose a home folder and startup behavior for each viewer, change its display mode and toggle recent files on the Home screen.
- Image browsing supports including or excluding formats such as JPEG and PNG. By default, images of different formats belong together.
- Video playback supports speed adjustment and stepping exactly one frame forward or backward while paused.
- Audio has an optional compact player for listening while working in other windows. Users can create, save and reopen named audio playlists.
- Full and compact audio provide the same features, including a built-in file browser for finding audio. Switching between audio layouts preserves playback, settings and edits in progress. In full mode the playlist panel can dock on either side.
- Users can change the default shortcuts and assign two inputs to one action. For example, Space and a left-click on the video can both control Play/Pause.
- Make image filter persistence, video navigation behavior, video arrow keys, frame-step repeat and folder boundaries configurable.
- Keep original files intact. Leave library management for later.

## 0.11.2 · Windows File Explorer icons

**C · Motion** is the approved default for media files associated with RAVE MP. Its angled shape and two trailing bars echo the app icon. Keep **A · Documents**, **B · Glass tiles** and **D · Outline** available as alternative styles in Options. Changing the style should preserve the user's Windows default apps.

The mockups pair a green landscape with images, a blue play symbol with video, a violet waveform with audio and an amber list with playlists. Each category has a distinct symbol so users can tell files apart by shape as well as color.

**Options → General → File icon style** shows a preview of each style across all four categories. Apply saves one style across categories. Restore defaults selects Motion. Show the file extension on large icons and omit it from the artwork at small sizes for legibility.

## Hybrid Home

**[C · Hybrid](Branding/Interface-Mockups/Home-Compact/C-Hybrid.png)** is the approved design. Use the space beneath the shared header for pinned folders, Continue, Open file, Open folder and a mixed-media browser. This gives Home a purpose even when recent history is disabled. The earlier centered-logo Home remains a record of Milestone A.

| Files state | Reference | What the user sees |
|---|---|---|
| Collapsed | [A · Dashboard](Branding/Interface-Mockups/Home-Compact/A-Dashboard.png) | The dashboard has the available space. Keep a visible control to reopen Files. |
| Expanded | C · Hybrid | The dashboard stays above Files. Browse folders, search and choose media in the lower panel. |
| Maximized | [B · Media Explorer](Branding/Interface-Mockups/Home-Compact/B-Media-Explorer.png) | Files fills the Home content area with the folder tree and file view. Keep the shared header and a way to restore the split layout. |

Restore the last state when returning to Home and after relaunch. Maximizing Files leaves the Windows window size and fullscreen state alone. Keep this preference independent of each viewer's List, Details or Thumbnails setting and the recent-files toggle. **First launch** uses Expanded so both the dashboard and browser are discoverable.

Keep the folder, search, selection and scroll position when changing panel states within a session. Opening an item in Home's browser takes it to the corresponding viewer, where Previous and Next stay in that category.

**Review check** — Try each state, visit a viewer, return to Home and restart. Confirm the state is restored even with history off. Check that maximizing Files never resizes the outer window.

## Options → Files & Home

![Proposed Files and Home page in Options](Branding/Interface-Mockups/Screens/B-Motion-Options-Files-Home.png)

Open **Options** from the gear in any section. The mockup shows example choices. The proposed first-run defaults use the user's Windows folders.

| Viewer | Home folder | On startup | View |
|---|---|---|---|
| Audio | Music | Home folder | List |
| Video | Videos | Home folder | Details |
| Images | Pictures | Home folder | Thumbnails |

- **Home folder** lets the user browse for a location or enter a path. The house button in Files goes there without leaving the viewer.
- **On startup** determines where Files opens on its first use after launch. **Home folder** always starts at the chosen location. **Last folder** restores the last folder successfully browsed in that viewer. If unavailable, try its home folder, then This PC. Preserve the configured paths if a drive is temporarily disconnected.
- **View** reflects the last mode selected in Files. Choosing a new mode in Files saves it immediately. Applying a change in Options updates the same preference. Full and compact Audio share one set of choices.
- **Apply** saves changes locally. **Cancel** discards pending edits. **Restore defaults** resets this page's choices for review before applying. Folder startup changes take effect on the next launch and never open media by themselves.

### Recent files on Home

![Home with recent files off on the left and on on the right](Branding/Interface-Mockups/Screens/B-Motion-Home-Recents.png)

Proposed default for **Show recent files on Home** is off. When enabled, show a local list of successfully opened files from all three viewers. Turning it off hides the list and stops adding entries. **Clear recent files** removes the saved entries, including when hidden. It leaves media, playlists, home folders, remembered folder locations and display modes intact.

## Options → Behavior

Start with these defaults so users can open a file without setting anything up. Keep the choices in Options, with a link to Controls for shortcut changes. Save preferences locally across restarts and offer **Restore defaults** for this section.

| Setting | Default | Other choices |
|---|---|---|
| Remember image filters | Reset when changing folders or restarting, so a forgotten filter won't hide files in a new folder | Remember separately for each folder, or use one filter across all folders |
| When switching videos with Previous or Next | Keep playing if playing, stay paused if paused | Always play, or always pause |
| Left and Right in video | Seek backward or forward 10 seconds, so a quick seek keeps the current video open | Switch videos, or customize in Controls |
| Hold to step frames | On. Tap for one frame. Hold for 400 ms to begin repeating at five frames per second | Off, for exactly one frame per press |
| At the first or last file | Stop at the boundary, so it's clear when every matching file has been viewed | Wrap from last to first and first to last |
| When opening audio | Full player | Compact player, or remember the last audio view |
| Full audio playlist panel | Right | Left. Changing sides in the panel also updates this preference. |

The video arrow setting is a shortcut preset. It reflects the actual assignments in **Controls**. Restoring behavior defaults must respect custom shortcuts and warn before replacing any.

## Proposed experience

![Shared header across Home, Audio, Video and Images](Branding/Interface-Mockups/B-Motion-Shared-Navigation.png)

This comparison shows the four views of one window side by side. The shared header centers the navigation. Keep the filename available in file info. The Video and Images mockups still need the Files button, along with the image filter and paused frame controls described below.

### Switching sections

Keep **Home · Audio · Video · Images** in the same order across the top. Mark the active section with bold text and a cyan underline. Let users visit a section before choosing a file. Show relevant open and drop actions in an empty section. Home accepts all supported media.

| Action | Proposed behavior |
|---|---|
| Switch to a different section, including Home | Pause the outgoing media before showing the destination. Retain each section's place for this session. Only the active section can play. |
| Return to Audio or Video | Show the same track or frame, paused until Play. Restore the audio queue, playlist edits and browser location, or the video's speed and position. |
| Return to Images | Restore the same image, folder, filter, zoom and pan. |
| Open a specific file from another section | Once the file can open, pause the outgoing section and open the chosen file in its section using the normal playback defaults. A canceled file picker leaves playback alone. |
| Change audio layout, browse files, move a panel or reselect the active section | Continue playing or stay paused. None of these actions changes sections. |

Keep the full window's size, monitor and fullscreen state when switching sections. Retain this working state in memory even when recent-file history is off. The four sections share one navigation bar, settings menu, icon style, typography and control spacing. Align volume, timeline, transport and fullscreen controls wherever they apply. Give the remaining space to the current media's tools.

### A folder with several kinds of media

Suppose a folder contains `01.jpg`, `02.mp4`, `03.png`, `04.mp3`, `05.jpeg`, `06.mkv` and `07.flac`. Opening a file sets the category. The list below works in both directions.

| File opened | Navigation sequence | Position on open |
|---|---|---|
| `03.png` | `01.jpg` → `03.png` → `05.jpeg` | 2 of 3 images |
| `02.mp4` | `02.mp4` → `06.mkv` | 1 of 2 videos |
| `04.mp3` | `04.mp3` → `07.flac` | 1 of 2 tracks |

Use the section switcher or open a file to change categories. Previous and Next stay within the active section.

## How the window should feel

- Use a charcoal background, white controls, cobalt blue `#2D4EFA` for primary actions and ice cyan `#59E5FF` for progress and focus. Keep the artwork free of color overlays.
- Target a 960 × 575 logical-pixel starting window, about 15% smaller than the prototype. Use a 44 px header, 16 px navigation text and 22 px navigation icons as starting measurements. Keep Windows display scaling active.
- Keep the small Motion logo on the left of the title bar, section navigation in the center, and settings and standard Windows controls on the right. Preserve dragging, snapping and resizing. On narrow windows, collapse section labels into an accessible menu showing the active section.
- Keep the viewing area stable when controls appear or disappear. Preserve aspect ratio. Fit the whole picture by default and center small photos at their natural size.
- In a normal window, keep navigation and basic tools easy to find. In fullscreen, hide the title bar and fade controls after about two seconds of inactivity. Keep them visible while focused, hovered, dragging, or using a menu.
- Put less common actions under **More**. On narrow windows, move secondary actions there first. Keep essential controls accessible by keyboard, use visible focus, and show shortcuts in tooltips.

## What changes with the file

| View | Main controls and content | Secondary actions |
|---|---|---|
| [Home](#hybrid-home) | Pinned folders, Continue, Open file, Open folder, drag and drop, mixed-media Files | Three Files states and [optional local history](#recent-files-on-home) |
| [Images](#image-formats) | Previous and next image, filtered position, format filter, Fit, 100%, zoom, drag to pan, fullscreen | Browse images, temporary rotation, dimensions, file size and location |
| [Video](#video-inspection-and-speed) | Timeline, time, Play/Pause, ten-second skips, frame steps when paused, speed, previous and next video, volume and fullscreen | Browse videos, subtitle selection, audio track selection and file info |
| [Audio](#full-and-compact-audio) | Embedded cover, title, artist, album, spectrum, timeline, Play/Pause, volume and track navigation | Browse audio files, switch layouts, manage the queue and playlists, adjust the equalizer, repeat, shuffle and pin |

Use the filename when music metadata is missing. Show a simple local placeholder when there's no cover art. Opening files should never require a network connection. Mockups illustrate placement.

## Files panel

Use the same folder button, panel layout and keyboard controls in all three viewers. Keep folders and drives accessible even when the current folder has no matching files. Apply the viewer's media rules before searching filenames. Switching sections immediately updates the allowed file types.

| Viewer | Files shown in the [mixed folder](#a-folder-with-several-kinds-of-media) | Suggested starting folder |
|---|---|---|
| Audio | `04.mp3`, `07.flac` | Music |
| Video | `02.mp4`, `06.mkv` | Videos |
| Images | `01.jpg`, `03.png`, `05.jpeg`. With **JPEG only**, hide `03.png`. | Pictures |

### Display modes

![The same folder shown in List, Details and Thumbnails](Branding/Interface-Mockups/Screens/B-Motion-Files-Views.png)

**List** shows compact filenames and icons. **Details** adds size, date and relevant metadata such as duration for audio and video or dimensions for images and video. **Thumbnails** shows image previews, video frames or album artwork with filenames. Use a file icon when a preview is unavailable. Load previews off the UI thread.

Keep the same selection, folder, search, filters and playback when changing modes. The three modes use the same eligible files.

### Proposed behavior

- Use the viewer's startup preference on a normal launch. Opening a specific file directly takes priority and shows its containing folder. During the session, preserve the folder, search and selection when returning to a viewer. Full and compact Audio share one location.
- Offer This PC, local and removable drives, Back, clickable folder breadcrumbs and **Search this folder**. Read folders on demand off the UI thread. If a drive disappears, show the unavailable location and offer another folder.
- In Images, apply the [format filter](#image-formats) for the folder being browsed, including the user's filter persistence preference. Show the active filter and a way to clear it. When nothing matches, keep subfolders visible and offer to clear any active search or filter.
- Browsing, searching and selecting leave playback, the displayed image and the current navigation list alone. Double-click a file or press Enter to open it in the current viewer. Use the folder's eligible files for Previous and Next. A filename search only narrows the panel.
- In Video and Images, offer **Open** for the selected file. [Audio](#playlist-placement-and-audio-files) also offers queue and playlist actions.

## Full and compact audio

**Approved full player with Playlists open**

![Full audio player with artwork on the left, Playlists on the right and playback controls along the bottom](Branding/Interface-Mockups/Screens/B-Motion-Audio-Full-Playlists.png)

Use one playback session for both layouts. The list button opens a collapsible panel on the preferred side in full mode and below the controls in compact mode. Keep the artwork, track information and playback controls visible while the panel is open. Both layouts offer the same three tabs.

- **Queue** shows the current track and playback order. Play a track, reorder or remove entries, add tracks to a playlist or save the queue as a new playlist.
- **Playlists** supports the [entire playlist workflow](#audio-playlists), including creating, editing, renaming, deleting, playing and appending saved lists.
- **Equalizer** offers ten bands, presets, bypass and reset. Start with the EQ off. Bypass retains adjustments. Reset returns all bands to 0 dB.

Both views support seeking, elapsed and total time, track navigation, play/pause, volume, mute, shuffle, repeat, pinning, a hideable spectrum and the same customizable keyboard and mouse controls. Keep the view switch separate from fullscreen.

Switching layouts keeps a playing track moving without a gap and a paused track at its exact position. Preserve queue order, shuffle, repeat, volume, mute, EQ, spectrum visibility and pin state. Keep the same panel open or closed, with the same tab, selected playlist and unfinished edits. For example, a user can start naming a playlist in compact mode and finish typing in full mode.

### Playlist placement and audio files

![Audio view with the playlist on the left and Files on the right](Branding/Interface-Mockups/Screens/B-Motion-Audio-Files-Left-Playlist.png)

In full mode, offer **Dock left** and **Dock right** in the panel header menu. Move Queue, Playlists and Equalizer together. Default to the approved right-hand placement and remember the choice across restarts. Keep the active tab, list selection, scroll position and edits intact.

The folder button toggles **Files** independently on the opposite side. On wide windows, open both panels to drag tracks directly into a queue or playlist. Either panel can close independently. On narrow windows and in compact mode, show one panel at a time and keep both add actions accessible. In compact mode, offer Files from the panel menu below the player. Preserve the full window's docking preference.

- In the [Files panel](#files-panel), select one or more tracks with the mouse or keyboard. Opening a track starts the normal folder queue.
- **Add to queue** appends the selection. **Add to playlist** lets the user pick an existing list or create one. Dragging files onto a list adds references in the indicated order. Both actions leave the playing track and original files untouched.

## Compact audio player

**Approved design** — The mockup below sets the visual standard for compact mode with the queue closed. Its starting size and the behavior of controls remain proposals.

![Compact audio concept with cover art, track information, spectrum display and playback controls](Branding/Interface-Mockups/Screens/B-Motion-Compact-Audio.png)

Use the [original compact audio mockup](Branding/Interface-Mockups/Screens/B-Motion-Compact-Audio.png) as the visual reference for the running player. Match the window itself, excluding the surrounding desktop and shadow. The source image is 2043 × 770 pixels. The player occupies approximately 1850 × 580 pixels, close to a 3.2:1 aspect ratio. The proposed starting size is 480 × 150 logical pixels with the queue closed.

### Visual comparison

- Preserve the slim Motion title bar, fine border, rounded corners, near-black surface, artwork and metadata alignment, segmented blue-to-cyan spectrum, right-aligned timer, thin seek bar and cobalt pause button.
- At the proposed size, use the mockup proportions as initial guides. The title bar ends about 23 logical pixels from the top, the seek bar is centered around 103, and the playback controls around 126. Keep the clickable areas larger than the visible glyphs.
- Compare a screenshot against the reference scaled to the same window bounds. Match the artwork, track details and volume, with the pause button visible and the timer at 01:28 / 04:32. Freeze the spectrum for comparison. Check an overlay for differences in spacing, alignment, color, typography and icons.
- Review at 100%, 125%, 150% and 200% Windows scaling. Check readability, clipping, hit areas and keyboard focus separately. Live audio, replacement artwork, long titles and font rendering can change individual pixels.

### Behavior

- **Switch views.** A compact button on the full audio toolbar and an expand button on the mini player toggle the layout. Keep the same track, playback position, play or pause state, queue, volume, mute, shuffle and repeat. Resizing must not interrupt audio.
- **Keep controls visible.** Include previous, play/pause, next, seeking, elapsed and total time, volume, mute, shuffle, repeat and queue. Use the same audio shortcuts in both views. Let the user hide the spectrum display to give long titles more space.
- **Show the queue on demand.** Expand the current playback order below the controls. Highlight the current track. Selecting another plays it. Closing the list leaves playback alone.
- **Place the window.** Drag by the title bar. Pin above other windows only when requested. Remember each layout's size and position separately and keep it on a connected display. Honor the same pin setting in both audio views.
- **Switch sections.** Offer Home, Video and Images from the compact title bar menu. Selecting one or opening a photo or video pauses audio and restores the full window. Expanding into full Audio alone keeps playback uninterrupted. Previous and Next inside compact mode visit audio files only.

### Compact player variations for review

Keep the approved compact player's controls and spacing where mockups differ. The panel uses the same three tabs as the full player. The optional ultra-compact strip remains a proposed layout.

| Concept | Proposed interaction |
|---|---|
| [Queue](Branding/Interface-Mockups/Screens/B-Motion-Audio-Queue.png) | The list button opens an attached panel below the playback controls. Highlight the playing track, show artist and duration, and scroll longer queues. |
| [Playlists](Branding/Interface-Mockups/Screens/B-Motion-Audio-Playlists.png) | Create an empty list or save a copy of the current queue. Open saved lists to edit or play them. |
| [Equalizer](Branding/Interface-Mockups/Screens/B-Motion-Audio-Equalizer.png) | Switch tabs in the same panel. Offer ten bands, presets, a bypass switch that retains adjustments, and Reset to return the bands to 0 dB. Start with the EQ off. |
| Ultra-compact strip | Choose the strip from the title bar menu in either audio view or double-click empty title bar space in compact mode. Keep cover art, track, artist, elapsed time, playback controls, volume, pin, expand and close. Expand returns to the previous full or compact layout. |

Switching tabs, collapsing the panel or entering the strip should preserve playback position and queue order. Keep the panel within the current monitor's usable area. If the player is near the bottom edge, move it up only as far as needed and return it when the panel closes.

## Audio playlists

The **Queue** is the current playback order. **Playlists** are named lists saved locally across restarts. Both the compact and full audio players share the same playlists. The following workflow is proposed for the first release.

1. Open **Playlists → New playlist**, enter a name and choose whether to **Include current queue**. Show the track count. Uncheck the option to start empty. Creating a list leaves playback alone.
2. Drag audio files from different folders into the list, use **Add files**, or choose **Add to playlist** on a queue item. Drag tracks to reorder them. Save changes locally as the user edits.
3. Open a saved list to inspect it without switching tracks. **Play** loads a copy into the queue. **Add to queue** appends tracks without interrupting the current track. Reordering or shuffling the queue never rewrites the saved playlist.
4. Rename or delete a playlist from its menu. Confirm deletion. Store references to the original files, so removing a track or playlist leaves files untouched. Mark missing tracks unavailable and skip them during playback.

## Opening and navigating

| Action | Proposed result |
|---|---|
| Launch without a file | Show Home. Keep recent files off by default and allow local history if enabled. |
| Open a file directly | Activate its section in the same window, pausing any other section first. Play the chosen video or audio with the current volume and mute setting. |
| Open a folder from Home | In A.1, show all supported categories together in Files, expanding it if collapsed. Sort naturally by filename. Opening an item selects its viewer. |
| Enter a folder in Files | Stay in the active viewer and show its eligible files and subfolders. Never prompt for a different media category. |
| Browse images | Move only among matching images. Preload adjacent matching images and reset zoom and pan for each new one. |
| Browse videos | Move only among videos. Apply the selected playback behavior in either direction. With the default, treat an ended video as paused. Opening a file directly is separate from Previous and Next. |
| Browse audio | A directly opened track starts a folder queue. Playing a playlist uses its tracks in saved order, even across folders. Previous, Next, automatic advance, shuffle and repeat operate on the active audio queue. |
| Finish a video | Stop on its final frame with Replay available. Keep the next file one action away. |
| Reach a boundary | By default, disable the unavailable direction. With wrapping enabled, cycle only through matches in the active category and filter. With a single match, disable both directions. |
| Encounter a broken or unsupported file | Show the filename and a short explanation in the viewer. Keep navigation and Open available. |

Use one navigation list for toolbar buttons, keyboard shortcuts, mouse buttons, the position counter, and preloading. Wrapping affects manual file navigation only. Audio repeat controls automatic playback at the end of a queue. Keep volume and mute unchanged between files. Remember a video's position during the current folder session. Avoid saving viewing history when history is off.

## Image formats

Place a **Filter** button beside the image counter. Its menu lists the image formats found in the folder, with counts. Treat extensions case-insensitively and group equivalent extensions such as .jpg and .jpeg under JPEG.

| Mode | Example | Images available in the example folder |
|---|---|---|
| All images | Default or Clear filter | 01.jpg, 03.png, 05.jpeg |
| Only selected | Check JPEG | 01.jpg, 05.jpeg |
| Exclude selected | Check PNG | 01.jpg, 05.jpeg |

Allow multiple checkboxes in either mode. Show the matching count before applying. An active filter stays visible beside the counter, for example **JPEG only · 1 of 2**, with a one-click reset. Filtering never changes files on disk.

- Keep the current image when it matches. Otherwise show the next matching image in folder order, falling back to the previous match at the end.
- If nothing matches, show **No matching images** with **Edit filter** and **Clear filter**. Never fall through to video or audio.
- Apply the selected filter persistence setting. In per-folder mode, new folders start with all formats. Offer a way to clear remembered folder filters independently of recent files.
- Explicitly opening an excluded image temporarily shows all images in that folder. Preserve any saved filter for the next visit unless the user edits or clears it.

## Video inspection and speed

- When paused, show **Previous frame** and **Next frame** beside Play. Keep the previous and next **video** buttons in their usual locations, with separate icons and tooltips.
- Each tap moves one displayed frame in presentation order and leaves playback paused and silent. Update the time display with milliseconds. Holding either frame control or its shortcut follows the repeat preference. Stop repeating on release, loss of focus, resume, or a file change. At the first or last frame, stop there even if folder wrapping is on.
- A frame step must work at any playback speed, including on variable-frame-rate video. Verify with visibly numbered frames. Stepping back and then forward should return to the same frame without relying on a fixed time skip.
- Keep the current speed visible on the playback bar. Offer 0.25×, 0.5×, 0.75×, 1×, 1.25×, 1.5×, 1.75× and 2×, with a one-click reset to 1×. Changing speed preserves position and pause state. Resume at the selected speed. Start each new video at 1×.

## Keyboard and mouse

Under **Options → Controls**, give each action two independent shortcut slots. Either slot accepts a keyboard shortcut or mouse action. The user can assign, clear, or restore each binding. Save changes locally and reflect them in tooltips.

| Applies to | Action | Primary | Alternate |
|---|---|---|---|
| Video | Play/Pause | Space | Left-click on the video |
| Audio | Play/Pause | Space | Unassigned |
| Audio | Toggle compact view | Ctrl+M | Unassigned |
| Video, paused | Previous frame | Comma | Unassigned |
| Video, paused | Next frame | Period | Unassigned |
| Images and audio | Previous file | Left arrow | Mouse back |
| Images and audio | Next file | Right arrow | Mouse forward |
| Video | Previous video | Ctrl+Left | Mouse back |
| Video | Next video | Ctrl+Right | Mouse forward |
| Video | Seek back ten seconds | Left arrow | J |
| Video | Seek forward ten seconds | Right arrow | L |

Choosing **Switch videos** swaps the plain and Ctrl-modified arrow bindings for video only. J, L and the mouse buttons keep their functions. If the user remaps these arrow bindings individually, display **Custom**. Preview any affected custom bindings before switching presets and let the user cancel.

Allow the same input in different viewers. For overlapping assignments, identify the existing action and offer **Reassign** or **Cancel**. Keep a **Restore defaults** option. A single click on video applies only to the picture itself. A double-click toggles fullscreen once without changing playback. Clicking controls, dragging, or scrubbing must never also trigger Play/Pause.

### Other suggested defaults

| Input | Proposed behavior |
|---|---|
| J / L in audio | Seek back / forward ten seconds |
| Mouse wheel over a photo | Zoom around the cursor |
| Drag a zoomed photo | Pan within its edges |
| 0 / 1 on a photo | Fit / actual pixels |
| Up / Down or wheel over playback area | Adjust player volume |
| M | Mute or unmute |
| Double-click the viewing area or press F11 | Toggle fullscreen |
| Esc | Dismiss the active menu or panel first, then leave fullscreen |
| Ctrl+O / Ctrl+Shift+O | Open file / folder |
| I | Toggle file information |

When a slider or menu has keyboard focus, its own controls take priority. Never change files while the user is adjusting a focused slider.

## Technical prototype

**Milestone A** establishes the native Windows interface, Home, shared navigation and local selection. Compare the [reference](Branding/Interface-Mockups/B-Motion-Shared-Navigation.png) with the release build and review [startup, memory and rendering results](docs/Milestone-A.md) before extending the prototype.

**[Milestone A.1](docs/Milestone-A1.md)** introduces the smaller scale, Hybrid Home, persistent Files states and a shared browser. Continue reopens selections until playback and actual position tracking are available.

**[Milestone B](docs/Milestone-B.md)** tests GStreamer video playback, controls over video and frame stepping. The current video retains its place in memory when switching sections.

**[Milestone C](docs/Milestone-C.md)** adds still-image viewing, image-only navigation, format filters, background decoding and adjacent-image prefetch. The current image, zoom, pan and temporary rotation survive section changes.

**[Milestone D](docs/Milestone-D.md)** tests one GStreamer audio session across full and compact layouts, with a temporary queue, Files, a live spectrum and pause on section changes. The current trial shows one panel at a time. Saved playlists and the equalizer remain planned for both layouts.

**[Milestone E](docs/Milestone-E.md)** adds local saved playlists to both layouts, including creation from the queue, multi-file selection, drag ordering and independent Files and playlist panels on wide windows. The equalizer and custom input settings remain planned.

Keep Slint responsible for layout and input. Let Rust own navigation, session state and commands. Keep GStreamer playback, video presentation and background image decoding in separate modules. This lets us change how frames reach the window without rewriting the controls.

| Trial | What to demonstrate | Evidence to collect |
|---|---|---|
| Video and controls | Play a local 1080p clip, then a supported 4K clip. Pause, seek, change speed, resize and enter fullscreen while the toolbar fades in and out. | Check that controls stay visible when needed and accept clicks. Record decoder, rendering path, dropped frames, CPU and GPU load. Compare a simple working path with hardware acceleration on the same machine. |
| Frame accuracy | Use numbered clips at constant and variable frame rates, including long intervals between keyframes. Step in both directions after seeking and across keyframes. | Compare the displayed numbers with the expected sequence. A step back followed by a step forward must return to the original frame, paused and silent. Measure reverse-step delay separately from accuracy. |
| Audio continuity and visual fidelity | Toggle between full and [compact Audio](#compact-audio-player) during playback. Switch to Home, then return. | Check for gaps, resets or position loss. Returning from Home must stay paused. Compare screenshots at 100%, 125%, 150% and 200% scaling and record any untested scales. |
| Image browsing | Rapidly browse a mixed folder of large images and other media. Prefetch adjacent images within a memory budget. | Verify that only images open, old requests never replace newer selections, and the UI remains responsive. Measure first display, cached navigation and peak memory. |

Review a local release build, screenshot comparisons and a short results table listing the test hardware, files, measurements and unresolved issues. Defer advanced Files preferences, playlist, equalizer and Options interfaces and the installer until the core interactions are proven.

## Delivery order

1. **Verify navigation.** Run the example folder through all three viewers in both directions with toolbar, keyboard and mouse. Test image filters, counts, no matches and explicit file opens. Switch from playing audio to Video, start a video, then visit Images and Home. Return to both players and verify the exact paused positions, intact queue, no background playback and no unexpected resize. Check image zoom and filters after a round trip.
2. **Finish everyday controls.** Test forward and reverse frame stepping, speed changes while paused and playing, two bindings for one action, conflict handling and persistence after restart. Check single clicks, double-clicks, scrubbing, rapid navigation, audio metadata and error recovery.
3. **Check configurable behavior.** Test all filter modes across two folders and a restart. Try Previous and Next from playing, paused and ended videos. Check both arrow presets and custom bindings. Tap and hold both frame directions with repeat on and off. Check both boundaries with zero, one and several matches. Verify that resetting preferences leaves unrelated bindings intact.
4. **Check audio views and playlists.** In each layout, exercise playback, custom shortcuts, queue editing, EQ, spectrum and pinning. Create an empty list and one from the queue. Add tracks from two folders, reorder, restart and verify both lists. Check that queue edits leave saved lists intact and deleting a list leaves every audio file intact. Switch both ways while playing, paused and partway through naming a playlist. Verify uninterrupted playback or an unchanged pause position, retained settings, queue order, active tab and draft text. Check monitor removal and returning to a photo or video.
5. **Check docking and Files.** Move the playlist panel both ways during playback. Verify that Files swaps sides, a restart restores the chosen side, and both panels can close. Browse a mixed folder, search, select several tracks, drag to a playlist and append to the queue. Test both add actions in compact mode, a narrow window and a disconnected drive. Verify playback continues through browsing and stops advancing when leaving Audio.
6. **Check Files in every viewer.** Open the example folder in each viewer. Verify the exact lists above with a subfolder and a text file present. Search for a filename from another category, test JPEG-only and PNG exclusion, then clear filters. Confirm subfolders remain accessible with zero matches. Switch sections during a search and check for stale results. Verify browsing leaves the active media untouched and opening a result keeps Previous and Next in the same category.
7. **Check Files & Home preferences.** Set different folders, modes and startup choices for each viewer. Change a mode in Files and confirm it in Options. Restart and verify each choice, including a disconnected drive and an explicit file launch. Verify that disabling recent files stops new entries, clearing the list leaves viewer preferences intact and Cancel discards pending changes.
8. **Verify compatibility and polish.** Test a representative set of the user's files, high-DPI scaling, multiple monitors, keyboard access and window restoration. Compare all four sections at the same window size for aligned shared controls. Measure opening time, navigation latency, memory growth and dropped frames before setting benchmarks.

Start compatibility testing with JPEG, PNG, WebP, GIF, MP4, MKV, MOV, MP3, FLAC and WAV. Track video and audio codecs separately from file extensions. Confirm priorities for HEIC, AVIF, RAW, HDR, animated images and subtitles before promising support.

**Later candidates** — Optional thumbnail strip, slideshows, timeline previews, picture-in-picture, playlist import and export, and library organization tools. Editing media, cloud accounts and automatic library scans are outside the first release.

## Release preparation

Before distributing a Windows build, check the licenses of bundled libraries, media plugins, codecs and assets. Include the GPL text and required third-party notices. Publish the matching source and build instructions alongside each release. Keep the product name, logo and icon easy for downstream builds to replace.

## Decisions to discuss first

1. Should folders opened directly from Windows also use the Home browser, or offer a choice of media categories?
2. Should playback speed reset per video or carry over to the next one?
3. How should the window resize, and should the controls stay visible, fade away, or offer a pin?
