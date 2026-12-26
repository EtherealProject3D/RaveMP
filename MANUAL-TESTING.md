# RAVE MP · Windows acceptance checks

Use copies of representative media. Record the build, monitor scale, device, result and any unexpected behavior. P0 checks block a public release. P1 checks cover usability and hardware coverage. All items below still need a human pass.

## F · Preferences

- [ ] **P1 · Disconnected storage.** Pick a removable drive as the last folder and a local folder as home. Exit, unplug the drive, reopen and visit that viewer. Expect the home folder or This PC, a responsive window and no media autoplay. Reconnect and confirm the drive can be browsed. Requires physical media removal.
- [ ] **P1 · Native folder picker.** Open the gear, browse to a folder with non-ASCII characters, cancel, then repeat with Apply. Only the second choice should survive restart. Check the Windows picker and keyboard focus on your desktop.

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
