# Milestone B · Local video playback

The 0.2.0 Windows prototype keeps the A.1 Home screen and window size. Open a local MP4, MKV, MOV, AVI, WMV, WebM or M4V from Files, the Windows picker, drag and drop or a command-line path. These extensions determine routing. Playback depends on the streams and available GStreamer plugins. See the [controls and shortcuts](../README.md#watching-video).

## Build on Windows

Use Rust MSVC x64 and the Windows C++ build tools. Use matching 64-bit MSVC GStreamer runtime and development packages with plugins. This review used the [1.26.11 packages](https://gstreamer.freedesktop.org/data/pkg/windows/1.26.11/msvc/) and Rust bindings 0.25 with the 1.24 API. Set the first line to the SDK directory containing bin and lib. For the local prototype the extracted tree is under `target\gst-sdk\unpacked\PFiles64\gstreamer\1.0\msvc_x86_64`.

```powershell
$sdk = 'C:\gstreamer\1.0\msvc_x86_64'
$env:GSTREAMER_1_0_ROOT_MSVC_X86_64 = "$sdk\"
$env:PATH = "$sdk\bin;$env:PATH"
$env:PKG_CONFIG_PATH = "$sdk\lib\pkgconfig"
pkg-config --modversion gstreamer-app-1.0
gst-inspect-1.0.exe playbin3
cargo run --release --locked
```

The local preview is `target\Milestone-B\bin\RAVE MP.exe`. Keep the whole Milestone-B directory together. Adjacent DLLs, the lib plugin directory and libexec scanner let it run independently of the development shell. A cold plugin registry took about 2.7 seconds to build on first video open. This preview and the SDK are local build outputs. A clean build from source requires the SDK. Packaging, dependency notices and release distribution remain separate work.

## How playback works

- [Session and video selection](../crates/app/src/video/mod.rs) retain a naturally sorted video-only list from the opened folder. The ends do not wrap. Previous and Next preserve play or pause and reset speed to 1×. Browsing other folders leaves the active video queue alone. Switching sections pauses the current video. Returning through Video or the corresponding Continue card retains the paused position. Closing the video, replacing it or quitting discards that position.
- [Input](../crates/app/src/video_input.rs), [picture overlay](../ui/player.slint) and [transport](../ui/transport.slint) separate window events, picture gestures and controls. A click waits 300 ms for a possible double-click. Holding a paused frame button or shortcut starts repeating after 400 ms at five requests per second. Speed and volume are session controls. Bindings are fixed for this trial.
- [Worker](../crates/app/src/video/worker.rs) owns the playback state off the UI thread. Updates carry a file generation so a late frame cannot replace a newer selection. There is one pending UI update. If drawing falls behind, a newer frame can replace an older pending frame.
- [Pipeline](../crates/app/src/video/pipeline.rs) uses playbin3 with a clocked appsink, standard audio output and scaletempo when available. GStreamer chooses the decoder. [Presentation](../crates/app/src/video/present.rs) copies mapped, square-pixel RGBA rows into an owned Slint buffer. This preserves aspect ratio and lets Skia draw the picture and overlay together. Even hardware decode transfers pixels through CPU memory. Direct GPU texture sharing remains a possible optimization.
- [Frame inspection](../crates/app/src/video/frames.rs) lazily opens a second, video-only pipeline with an unclocked sink. It seeks to a preceding keyframe, decodes forward and caches stream timestamps in presentation order. [Playback](../crates/app/src/video/playback.rs) accurately seeks the paused main pipeline to the chosen adjacent timestamp and displays its preroll frame. This avoids assuming a constant frame duration or caching a whole group of decoded pictures. Long keyframe intervals increase latency.

## Local review

Windows build 26300, Ryzen 9 9955HX, GeForce RTX 5070 Ti Laptop GPU, Slint 1.19.1 with Skia on Direct3D 12. Clips used H.264, 30 fps, 210 numbered frames, B-frames and keyframes 90 frames apart. Each row is one seven-second run in a 960 × 575 review window. The hardware decoder was also the automatic choice on this machine.

| Source | Decoder | Positions drawn | CPU | GPU video decode | GPU 3D |
| --- | --- | ---: | ---: | ---: | ---: |
| 1920 × 1080 | d3d12h264dec | 210/210 | 1.18% | 2.4% | 2.2% |
| 1920 × 1080 | avdec_h264 | 210/210 | 0.87% | 0% | 1.6% |
| 3840 × 2160 | d3d12h264dec | 210/210 | 2.09% | 6.6% | 1.7% |
| 3840 × 2160 | avdec_h264 | 210/210 | 2.88% | 0% | 0.8% |

The review build counted changed playhead fractions after Slint renders, excluding the end marker. Separate worker runs received all 210 frames with zero timestamp gaps in all four cases. Neither measurement checks physical display presentation. CPU uses process CPU time divided by elapsed time and logical processors. GPU values average three process-specific Windows engine counter samples. These short runs include sampling overhead and can include time after playback stops. Longer clips and additional hardware are needed to compare sustained load.

The [numbered tests](../crates/app/src/video/tests.rs) compared pixels in the burned-in numbers with sequentially decoded reference frames. All 32 forward and reverse steps matched across constant and irregular frame times at 0.25×, 1×, 1.5× and 2×, including the transition between frames 89 and 90. Reverse requests took 6–149 ms from command execution to CPU pixels in the first hardware run. Additional checks exercised the first and last frames, replay, a playing seek, a paused rate change and seeking beyond the end.

Compared the [Video reference](../Branding/Interface-Mockups/B-Motion-Shared-Navigation.png) at approximately 772 × 462 with the running build. Reviewed 600 × 360, fullscreen with controls faded, and simulated 100%, 125%, 150% and 200% Slint scales. The smaller A.1 header remains. The bar adds Files, info and ten-second skips, with frame buttons replacing skips on pause. Volume slider and info icon are hidden below 790 logical pixels. Their shortcuts remain available. Physical monitor transitions and exhaustive mouse and keyboard combinations remain untested.

The clips were silent. Volume and mute state changed in the UI, but audible output, pitch and A/V synchronization still need testing. Other codecs, damaged streams, HDR, very long frames and slow storage remain unverified. Subtitle selection, audio track selection, saved playback positions across restarts and custom shortcuts are deferred.

## Repeat the checks

Run from the repository root with the SDK available. The optional clip generator needs FFmpeg with libx264 and drawtext and uses Windows Consolas Bold. It skips existing output files.

```powershell
cargo fmt --all -- --check
cargo test --release --workspace --locked
cargo clippy --release --workspace --all-features --all-targets --locked -- -D warnings
.\crates\app\tests\make-video-fixtures.ps1
cargo test --release --locked -- --ignored --test-threads=1 --nocapture
cargo build --release --locked --features review
$env:SLINT_SCALE_FACTOR = '1'
$env:RAVE_REVIEW = 'videoClicks'
.\target\release\rave-mp.exe target\video-check\1080p.mp4
```

The review build uses isolated settings and writes screenshots, state and timing under `target/review`. Use a warm plugin cache for timed interactions. The click test dispatches pointer events to the picture, volume, mute, timeline, speed selector, reset, frame steps, info and Play. Other tags include `videoHome`, `videoContinue`, `videoNext`, `videoFiles`, `videoPause100`, `videoResize`, `videoFull` and `videoBench`. For a decoder comparison launch separate processes with `GST_PLUGIN_FEATURE_RANK` set to `d3d12h264dec:512` or `avdec_h264:512`. Check the decoder in the state file. Use a fresh shell to restore automatic selection.
