# RAVE MP · Windows acceptance checks

Use copies of representative media. Record the build, monitor scale, device, result and any unexpected behavior. P0 checks block a public release. P1 checks cover usability and hardware coverage. Partial results below leave the corresponding checkbox open.

## 0.11.2 · Windows release checks

Local review exercised all six fixed scales and Automatic on one display, the four icon styles, reset and Cancel, and the saved choice after reopening. A muted three-entry M3U8 continued playing at 150% through the switch to compact mode. The MSI database and executable passed the registration and icon extraction checks. These checks leave the installed player and Windows defaults alone.

- [ ] Upgrade a 0.11.1 installation. Check preferences, playlists, shortcut, and unchanged default apps. Confirm About reports 0.11.2.
- [ ] With Explorer integration enabled, choose RAVE MP for test file types in Windows Default apps. Compare large icons with thumbnails off and small icons in Details. Apply each style, restart and check an unrelated file type stays unchanged. Check uninstallation removes the app's registrations.
- [ ] Try Automatic and fixed scale on different physical displays while playing audio or video. Check hit targets, compact mode, window placement, fullscreen and playback continuity.
- [ ] Check opening a local UTF-8 M3U8 with relative filenames, missing tracks and duplicates from Explorer. Confirm queue order and verify the original stays unchanged.

## 0.11.1 upgrade checks

**Local Windows results for build 2026.12.27.022148 UTC**

- **Upgrade passed.** Windows Installer removed both registered 0.11.0 products. The 0.11.1 executable matched the MSI and ZIP. All 393 binary hashes matched in each package. The desktop shortcut launched the new build and 26 Explorer commands remained registered. The settings file hash was unchanged across installation. This profile had no saved playlist file to compare.
- **Dropdown passed.** In the installed player, selecting Last folder changed the displayed Images value. Cancel and reopen restored Home folder. The installed profile remained on Automatic. In a disposable portable copy, changing 125% to 150%, applying and reopening enlarged the rendered window from 960 to 1152 capture pixels wide.
- **About passed for the current release list.** Installed and portable copies showed the same version and build with distinct package types. The automatic installed check and manual portable check both returned no published releases. Both preferences survived restart in the review build.
- **Local regression suite passed.** All 34 Rust tests, formatting and all-feature Clippy passed. The four rendered dropdown cases passed at 100%, 125%, 150% and 200% Slint scale. One earlier 125% video run missed a fixed 300 ms assertion. The final test waits for worker confirmation with a bounded timeout and checks for playback errors. Physical multi-monitor transitions and exact visual comparisons on other hardware remain open.

### Still to verify

- Test moving between physical monitors with different display scales, compact playback, offline update status and the external links in About.
- When a newer release is available, test stable and preview downloads, verification, cancelling installation and confirming a real update with each package type. Save settings and playlists before preparing a portable copy.

## 0.11.0 Windows desktop results

**Historical test run.** The initial run used the extracted ZIP from `cd4065c`. Dropdown retests used local production builds with the fixes in a separate portable profile. Windows UI automation exercised the actual controls on one display at the current desktop scale. The video reported `d3d12h264dec`. The audio files and both video tracks were silent. The installed player profile was left alone.

| Check | Result | Remaining work |
| --- | --- | --- |
| F · Disconnected storage | Partial. Temporarily renaming the test home folder while closed made Audio open This PC without starting playback. Restoring the folder and pressing Home recovered the FLAC. | Retest Last folder with a physically removed drive. |
| F · Native folder picker | Passed for the tested path. Browse returned `Essai été 音楽`. Cancel kept the original path. Apply survived two restarts. Home showed all three files and Audio showed only the FLAC. Tab and Enter reached and activated Options controls. | Check assistive focus under K. |
| G · Device input | Partial. Assigned K and Mouse back to Audio Mute, received the conflict prompt and reassigned the side button. The persisted K binding worked in both layouts. K entered text in Search and playlist naming without muting. Video and Images did not respond to the Audio binding. | Press a real side button and check a non-US keyboard layout. |
| H · Listening | Partial. Both layouts applied presets. Manual slider changes, bypass, compact switching and Reset worked. | Compare sound on speakers and headphones. |
| I · Video | Partial. The two-track fixture now accepts audio and subtitle changes while paused. Comma and period went from 3.200 s to 3.167 s and back. The separate speed menu applied 0.5× and the second caption appeared during playback. | Check real multilingual dialogue, seek behavior, non-Latin subtitles and a second GPU. |
| J · Window | Partial. Maximize, restore, fullscreen, compact and return preserved playback and the open playlist. Returning from another viewer left the track paused. | Physical display scaling, snap, HDR and disconnection. |
| J · Long session | Pending. Prior short fixture and 180-second muted audio results are in the verification report. | Feature-length 4K, sleep and wake, and physical audio output changes. |
| K · Clean machine | Partial. A named one-track playlist, folder and custom key survived a portable restart. The development PC has build tools installed. | Clean Windows x64 environment and removable storage. |
| K · Accessibility | Partial. Keyboard navigation changed the visible Options focus. The Windows accessibility snapshot still reported the disabled search field after focus moved to Options. | Verify with Narrator, setup UI and touch hardware. |

### Dropdown regression checks

1. **Options passed.** In Files & Home, select Last folder and Details for Images. In Behavior, select Wrap around. Apply and restart. All three choices persisted. Tab, Tab, Enter selected Always play in the open video behavior menu. Cancel preserved Keep play state.
2. **Equalizer passed.** In full Audio, Bass boost set 29 Hz to +5 dB. Compact retained it. Choosing Voice there set 29 Hz to −5 dB and 947 Hz to +3 dB. Reset restored Flat and zeroed both bands.
3. **Video passed on the silent MKV.** Pause and press I. In the open audio menu, Tab, Tab, Enter switched Audio 1 EN to Audio 2 FR. Turning subtitles off and on removed and restored the visible caption on frame 41 at 1.400 s. Clicking Audio 1 EN restored the original selection at the same position. Playback resumed and reached Replay.

The initial build closed the popup without applying the choice. Once that was fixed, switching audio while paused exposed a separate playback stall. The [review cases](docs/Milestones-F-K.md) now click rendered rows and check the resulting state.

**Rapid switching.** The original playback test could pass on menu values even when the stream stopped. After serializing stream changes, all 14 runs switched audio and toggled subtitles twice with the clock advancing and no player error. GStreamer intermittently logged “Got data flow before segment event” during these back-to-back commands. Check for audible or visible glitches with real media before release.

## F · Preferences

- [ ] **P1 · Disconnected storage.** Pick a removable drive as the last folder and a local folder as home. Exit, unplug the drive, reopen and visit that viewer. Expect the home folder or This PC, a responsive window and no media autoplay. Reconnect and confirm the drive can be browsed. Requires physical media removal.
- [x] **P1 · Native folder picker.** Open the gear, browse to a folder with non-ASCII characters, cancel, then repeat with Apply. Only the second choice should survive restart. Check the Windows picker and keyboard focus on your desktop.

## G · Controls

- [ ] **P1 · Device input.** Assign a side button and a key on your keyboard layout, try both across the three viewers and then type in search and playlist fields. Expect only the active viewer to respond, with text editing uninterrupted. Check physical mouse drivers and any non-US layout.

## H · Equalizer and track details

- [ ] **P0 · Listening check.** At low volume, try a familiar recording on speakers and headphones. Compare Flat, Voice, bass boost, bypass, seek, compact mode and the next track. Listen for clicks, clipping and dropouts. Automated checks are muted and cannot establish sound quality.

## I · Video tracks and image formats

- [ ] **P1 · Real media.** Use a multilingual video with dialogue and embedded or sidecar subtitles. Switch language, disable and re-enable subtitles, seek, step backward and change speed. Verify speech, lip sync and subtitle timing, including non-Latin text. Repeat with software decoding on a second GPU. The local test uses silent audio tracks and generated captions.

## J · Window and display

- [ ] **P1 · Windows scaling and input.** Move the window between physical displays at 100%, 125%, 150% and 200%. Try snapping, maximizing, fullscreen, compact mode, then disconnect one display and relaunch. Expect sharp labels, reachable controls and a visible window. Slint scale overrides do not simulate Windows monitor changes, Snap Layouts or HDR.
- [ ] **P1 · Long session.** Play a feature-length 4K file on the target GPU, sleep and wake the PC, then switch audio outputs. Check sync, memory growth and recovery. The short local fixtures cannot verify a full film or device changes.

## K · Windows packages

- [ ] **P0 · Clean Windows account.** Use a clean Windows x64 machine without Rust or GStreamer. Verify the installer feature choices, the installed shortcut, Explorer’s Open With and classic context menu on a photo, video and song. Confirm existing defaults are unchanged. Run the portable ZIP from a writable removable drive. Verify playback, preferences and playlists after restart, then uninstall the MSI. Expect only the installed app and its registrations to disappear. This machine already has developer tools and previous RAVE MP registrations.
- [ ] **P1 · Installer UI and accessibility.** Check keyboard navigation and Narrator labels in setup and Options, as well as pointer targets on a touchscreen. The automated installation uses silent mode. Check Windows trust prompts for the unsigned build.
