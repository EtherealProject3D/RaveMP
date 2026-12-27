# RAVE MP v0.11.2 · Source and third-party notices

The [v0.11.2 release](https://github.com/EtherealProject3D/RaveMP/releases/tag/v0.11.2) includes two Windows packages, application and dependency sources, and SHA-256 checksums. Both packages contain Windows x64 build 2026.12.27.032949 UTC. The preview notes inside them predate publication.

## Application and Rust dependencies

The source ZIP contains the tracked project, Cargo.lock, tests and packaging scripts. See the [build instructions](docs/Milestones-F-K.md#reproduce-locally), [software license](LICENSE) and [separate branding terms](BRANDING.md).

The dependencies ZIP includes the original crates.io packages for the Windows build. Each .crate is a gzip-compressed tar archive with a SHA-256 recorded in Cargo.lock. In third-party, repositories.csv maps crates without top-level notices to upstream revisions. The supplemental license files were retrieved at those revisions. The workspace license is in the application archive.

## Rendering

Slint 1.19.1 is used under GPL-3.0-only. The Windows build uses [rust-skia bindings 0.157.0](https://github.com/rust-skia/rust-skia/tree/30669978c3f39a73e8a7ac74eead8d414eb1891d), [Skia m157.2 source](https://codeload.github.com/rust-skia/skia/tar.gz/m157.2) and [Windows MSVC binaries](https://github.com/rust-skia/skia-binaries/releases/tag/0.157.0). The x86_64-pc-windows-msvc configuration includes d3d, ganesh, gl, jpegd, jpege and pdf.

## Media runtime

The runtime comes from [GStreamer 1.26.11 for Windows MSVC](https://gstreamer.freedesktop.org/data/pkg/windows/1.26.11/msvc/). Download the [matching Cerbero source archive and build recipes](https://gstreamer.freedesktop.org/data/pkg/src/1.26.11/cerbero-1.26.11.tar.gz) and [published checksum](https://gstreamer.freedesktop.org/data/pkg/src/1.26.11/cerbero-1.26.11.tar.gz.sha256sum). The SHA-256 is `0aaba7b31fc40db84f6a732efabd6084519e4ba9146b940ab7fed6ebc8191c35`.

The Notices folder lists runtime versions, native binary hashes, Rust packages and license texts. Components retain their own terms. The inventory includes build dependencies and plugins beyond the formats advertised in the player.
