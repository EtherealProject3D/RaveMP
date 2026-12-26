# Milestone D · Shared audio playback

The [audio controls](../README.md#playing-audio) work in the full and compact Windows players. Follow the [Windows setup](Milestone-B.md#build-on-windows) and include the GStreamer playback, spectrum, codec and Windows audio plugins. The local preview lives at `target\Milestone-D\bin\RAVE MP.exe`. Keep bin, lib and libexec together. No installation or file association is required.

## Session and playback

- A [Player](../crates/app/src/audio/mod.rs) belongs to the window session. It owns the active queue, worker and window placement. Changing layouts resizes that window without reopening the track, seeking or changing GStreamer state. Both views share the pin setting and use the [same transport](../ui/audio-controls.slint). The compact title bar has a menu under the wordmark.
- A background [worker](../crates/app/src/audio/worker.rs) owns a single [playbin3 stream](../crates/app/src/audio/engine.rs) with audio output and software volume. Each open has a generation number so old replies cannot overwrite the new track. Commands wake the worker. It polls roughly every 45 ms while playing and sleeps after playback settles into pause. Leaving Audio cancels a pending play request, pauses the pipeline and restores the full window. Returning through the section or the current Continue item keeps the track paused.
- The [metadata reader](../crates/app/src/audio/metadata.rs) uses embedded tags and bounded cover art. It ignores external artwork URLs. The extension identifies the file type. Rate and channel layout describe the decoded signal at the spectrum filter. A 64-bin analysis every 50 ms drives 21 segmented bars. Hiding the spectrum gives the compact title more room. The filter remains in place to avoid rebuilding the audio path.
- The [queue](../crates/app/src/audio/queue.rs) starts with the folder’s audio entries in natural order. Searching and browsing leave playback order alone. The queue stores paths separately from playback indices so shuffle can preserve the current entry, including duplicate paths, and restore manual order. The current row stays in the queue while loaded. Manual Previous and Next preserve play or pause. End of track advances automatically, repeats as configured or stops. A bad file leaves the queue available for recovery.
- The [layout](../crates/app/src/audio/layout.rs) remembers normal full bounds and compact position during this session. Compact uses 480 × 150 logical pixels, growing to 480 × 450 for Files or Queue. Placement uses connected monitor bounds. The full queue’s dock side persists in settings. Opening a panel replaces the other panel in this trial. At the smallest width, Files uses the stage and the transport remains below it. In a short narrow stage, the player gives priority to text and controls over cover art.

## Local release review

Windows x64, Ryzen 9 9955HX, NVIDIA RTX 5070 Ti Laptop GPU, Slint 1.19.1 with Skia on Direct3D 12, GStreamer MSVC 1.26.11. Tests used generated silent files and a muted low-level noise signal. They did not read the user's media library.

| Check | Observation |
| --- | --- |
| Formats | MP3, FLAC, WAV, Ogg Vorbis, M4A, AAC and Opus reached playback. Tagged FLAC supplied title, artist, album, art and duration. The noise sample produced nonzero spectrum levels while muted. |
| Layout continuity | Eight switches over 2.4 seconds, one playback generation. At 100 ms sampling intervals the displayed media position tracked elapsed time within 40 ms in the first run and 50 ms in the portable build. Volume, mute, shuffle, repeat and queue order stayed unchanged. |
| Pause | Switching twice while paused retained the exact reported millisecond position. Switching to Home from compact restored full size. Returning to Audio kept the same paused position. |
| Pointer and transition checks | Play, pause, seek, volume, shuffle, repeat, queue, Files, append, track selection, Previous, Next, spectrum, pin, layout and Home menu actions passed. End-of-track advance, repeat one, damaged-file recovery, reorder, removal, docking and closing also passed. |
| Mixed folder | Opened FLAC, a numbered 1080p MP4 and a PNG. Returning to each retained the two-track queue, 2,090 ms paused audio position, paused video fraction and 2× image zoom. The full window returned to 960 × 575. |
| Portable startup | The first mixed run detected playback after 3.25 seconds. Subsequent direct file launches detected it in about 0.6–0.8 seconds. These timings include window startup and polling. The review now waits for playback before timing transitions. |
| Memory | About 180 MiB peak process working set for a tagged FLAC in the compact player with Files. This short run includes rendering and the review harness. |

### Visual comparison

The review build freezes a separate comparison view with artwork sampled from the [approved compact reference](../Branding/Interface-Mockups/Screens/B-Motion-Compact-Audio.png), a 01:28 / 04:32 timer, 67% volume and fixed bars. The live player only displays artwork from the file or a fallback icon. The comparison uses a crop of the reference window, resized to the screenshot bounds, and a half-opacity overlay.

| Slint scale override | Compact screenshot |
| --- | --- |
| 100% | 480 × 150 |
| 125% | 600 × 188 |
| 150% | 720 × 225 |
| 200% | 960 × 300 |

The seek line, buttons, artwork and timer occupy the intended areas. The compact menu adds a small chevron. Text metrics, glyph weight, logo sampling and spectrum segmentation still differ. The full player uses shared navigation, a blue backdrop and the temporary queue in place of the future playlist editor. The review also covered the full queue at all four scales, long titles and the 600 × 360 minimum full window. Screenshots use simulated scale factors. Native Windows DPI changes, monitor removal, keyboard focus traversal, window snapping, dragging and audible continuity on speakers or Bluetooth still need hands-on verification. Clock readings alone cannot prove uninterrupted sound at the device.

## Reproduce

Run from the repository root in the configured PowerShell session. Use FFmpeg on PATH for [fixture creation](../crates/app/tests/make-audio-fixtures.ps1). The mixed review also uses the numbered 1080p and PNG fixtures from milestones B and C. Generate these first. The optional review feature writes screenshots, overlays, timings and isolated settings under `target\review`.

```powershell
.\crates\app\tests\make-audio-fixtures.ps1
cargo test --release --locked audio:: -- --include-ignored --test-threads=1
cargo build --release --locked --features review
$env:RAVE_REVIEW = 'audioContinuity'
$env:SLINT_SCALE_FACTOR = '1'
cargo run --release --locked --features review -- target/audio-check/01.flac
```

Use `audioReference`, `audioReferenceFullQueue`, `audioCompactFiles`, `audioCompactQueue`, `audioNarrowQueue`, `audioClicks` or `audioTransitions` in place of `audioContinuity`. For `audioMixed`, pass `target/audio-check/mixed` as the path. The comparison and click checks expect the supplied file names. Use a fresh shell for a normal build.

Saved playlists, the equalizer, custom bindings, simultaneous side panels and installation remain outside this playback trial. No media files are edited.
