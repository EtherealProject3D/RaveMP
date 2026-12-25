# Media viewer project guidelines

## Code authorization

- Start in discussion mode. Research, read-only review, planning, and documentation-only edits can proceed without a phrase.
- Wait for the user to say **“Make it so”** as an instruction before writing or changing code. Quoting, defining, or discussing the phrase does not count as approval.
- Apply this rule to application code, tests, scripts, and executable build or automation instructions. Deleting or refactoring code also counts as a code change.
- Approval covers the agreed task, including its tests and related documentation. Return to discussion mode when the task is complete. Do not carry approval over to unrelated work or a new session.
- Before starting initial implementation, agree with the user on the project identity, design, and architecture.

## Product direction

Build a fast Windows viewer with a custom, polished interface. Keep photos, video, and audio in one window with consistent navigation. Support creating and saving audio playlists alongside the temporary playback queue. Defer broader library management. Keep original media intact unless the user explicitly requests a change.

Keep Home, Audio, Video and Images directly accessible in the same window. Share navigation, styling and the placement of common controls. Tailor the remaining tools to the media type. Pause playback when leaving a section, including when going Home, and retain the user's place.

Use one built-in Files panel across Audio, Video and Images. Keep folders accessible and limit file listings and search results to supported files for the active viewer. In Images, respect the applicable format filter.

Remember List, Details or Thumbnails independently for each viewer across restarts. In Options, let users set each viewer's home folder, choose whether to start there or in its last folder, and control recent files on Home independently of folder and view preferences.

Full and compact audio are two layouts of one playback session. Make every audio feature available in both, including Files, queue and playlist management, the equalizer, spectrum, pinning and custom controls. Let users dock the full player's playlist panel on either side. Changing audio layouts or panels must preserve playback, settings and work in progress.

Previous and Next stay in the active media category. The image viewer can include or exclude specific image formats. The video player supports speed changes and stepping one frame backward or forward while paused. Let users customize keyboard and mouse bindings, including two bindings for the same action.

## Licensing

Use [GNU GPL version 3 only](LICENSE) (`GPL-3.0-only`) for RAVE MP software and Cargo license metadata. Keep the name, logo and app icon under the [branding terms](BRANDING.md). Isolate brand assets and product naming so forks can replace them without changing playback or navigation logic.

## Visual identity

The project name is **RAVE MP**. The user chose **B — Motion** after comparing all four designs in the interface mockups. Use the angled cobalt play stack with two cyan bars and the 3A lettering for future design work.

- Use the [logo](Branding/Play-Stacks/B.png) and [app icon](Branding/Play-Stacks/Icons/B-Motion.png). Keep editable PSD sources and unused design concepts local. Add selected public assets to the allowlist in `.gitignore`.
- Use the [compact player with the panel closed](Branding/Interface-Mockups/Screens/B-Motion-Compact-Audio.png) and [full player with Playlists open](Branding/Interface-Mockups/Screens/B-Motion-Audio-Full-Playlists.png) as approved visual references for those states.
- Follow the [shared navigation design](Branding/Interface-Mockups/B-Motion-Shared-Navigation.png) and [audio Files panel](Branding/Interface-Mockups/Screens/B-Motion-Audio-Files-Left-Playlist.png) for the common header and file browser. Adapt file types and actions to the active viewer.
- The [first-release plan](PRODUCT-PLAN.md) separates confirmed requirements from proposed defaults and open design questions.

## Visual fidelity

- Treat approved mockups as the visual standard for implementation. Preserve their custom controls, typography, colors, spacing and layout. Discuss significant changes with the user before making them, including any simplifications or substitutions for implementation convenience.
- Before calling a screen complete, compare a screenshot of the running app with its approved reference at matching window bounds. Correct discrepancies and check readability and alignment at 100%, 125%, 150% and 200% Windows scaling.
- Verify every visible control works and has appropriate interaction states. Record any remaining visual differences or untested display scales.

## Maintainability

- GitHub Actions is disabled for this repository to avoid consuming Actions storage. Run checks locally until the project owner chooses to enable workflows.

- Give each module one clear responsibility. Separate interface code, navigation, media decoding, rendering, and settings as the application grows.
- Review growing files for responsibilities that can be separated. Keep related logic together and avoid arbitrary line limits.
- Keep slow work off the UI thread. Test changes and check formatting and Clippy before reporting code work complete.
- Review relevant documentation before working. Update affected usage instructions, architecture notes, and changelog entries alongside changes. Record significant decisions and their rationale.
