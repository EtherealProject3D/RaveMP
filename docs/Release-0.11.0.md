# RAVE MP 0.11.0 · Draft release notes

**Windows x64 preview** · Local testing only · Unsigned

This update adds per-viewer folders and startup behavior, a two-slot shortcut editor, a shared ten-band equalizer, selectable audio and subtitle tracks, animated GIFs, additional still formats and window restoration. See the [viewer guide](../README.md) for controls and the [verification report](Milestones-F-K.md) for limits.

## Which package to use

- **RAVE-MP-0.11.0-win64.msi** installs for your account. Desktop and Explorer integration are optional. Windows Settings handles removal.
- **RAVE-MP-0.11.0-win64-portable.zip** runs from a writable directory. Extract the whole archive and launch bin/RAVE MP.exe. Keep Data if you replace the portable copy.
- **RAVE-MP-0.11.0-source.zip** contains the tracked project, including the build scripts and lockfile. Dependencies have separate source and notice requirements. See the distribution review before publication.

## Local release record

The development PC was upgraded from the manually deployed 0.5.0 preview. The final installer registered 0.11.0 in Installed apps. The existing desktop link opened the new build. The registered command opened local PNG, MP4 and FLAC test files. Explorer exposed the named action for those types and ICO. The 26 command paths and SupportedTypes count matched. Windows default choices for PNG, MP4 and FLAC were unchanged.

All 393 executable and DLL hashes matched the inventory in both the installed and portable copies. The portable production executable ran from a fresh extraction with a system-only PATH and a separate plugin cache. The final portable runtime also passed the review executable's video track, EQ and animated GIF cases.

Run packaging/Archive.ps1 from the matching clean commit after packaging to create the source ZIP and SHA256SUMS.txt. Keep the MSI, portable ZIP, project source and checksums together. No public release has been made. Before publishing, resolve the distribution review and the [priority checks](../MANUAL-TESTING.md).
