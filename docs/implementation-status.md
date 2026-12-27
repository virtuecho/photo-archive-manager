# Implementation status

**English | [简体中文](implementation-status.zh-CN.md)**

This page summarizes the implemented workflows and what has actually been verified. Cross-compiling a target does not count as acceptance on that platform.

## Implemented workflows

The app has eight directly accessible stages: scan folders; set extension-based organization rules; copy files; verify copies; inspect metadata; review exact and visual duplicate candidates; back up to multiple targets; and create encrypted 7z archives.

- Scanning runs in the background, can be cancelled, and skips symbolic links and special files. Parent and child folder selections are normalized to avoid scanning the same files twice.
- Organization and backup copies retain relative paths, stream file data, compare SHA-256, and avoid overwriting existing destinations. Checkpoints can restore selected copy plans and backup mappings after restart; resumed tasks reread and verify files.
- The copy preview refreshes after copying, when you change the plan, or when you return to the stage. Each write still refuses to overwrite an existing file.
- If saving a checkpoint fails, the previous checkpoint remains available. Retries skip successful copies but save the complete plan so recovery can verify them after a restart.
- Metadata inspection reads GPS and capture-time fields through the bundled ExifTool runtime. It distinguishes missing, partial, invalid, unsupported, and read-error states. A user may acknowledge a warning without changing the field state.
- Duplicate review finds byte-identical files and image candidates for JPEG, PNG, HEIC, and HEIF. Candidate groups can be previewed side by side and excluded. Video does not participate in perceptual-hash comparison.
- Archive creation uses encrypted 7z Store mode, supports split volumes, and checks paths and SHA-256 before committing. Optional isolated restore verification rereads restored files. A resumed archive task requires the password again and rebuilds from the beginning.
- The archive writer creates its temporary file exclusively and buffers small writes in 1 MiB batches before syncing the completed archive.
- The interface supports US English and Simplified Chinese. English is the first-run default; the visible **English** and **中文** controls switch immediately without restarting and remember the selection.
- Review either photo in a pair using Exclude A or Exclude B. Adjusting the visual similarity threshold updates labels immediately and preserves selections. Changing the time window requires a rescan.
- An unfinished switch request stays on the results page if the task finishes first. While a task is paused, other stages are read-only. Backup and archive jobs keep their recovery records until the worker finishes.
- Source Selection accepts multiple files or folders from either picker. Routing counts are calculated once per scan. A long destination path is shortened on screen and shown in full on hover.
- Backup shows copy failures even if no files reached verification. A recheck lists only the current verification results. Unfinished backups are marked for attention.
- Encrypted Archive groups folder choices, volume settings and password fields. Keep all volumes together. Optional restore verification shows its disk space requirement when selected. Leaving this stage clears both password fields.
- In a short window, scroll the Stages menu to reach all eight stages. The bottom bar reserves room for navigation. Hover over a shortened completion message to read it in full.

## Build and package outputs

The platform binaries have stable target-specific paths, and the release packager writes versioned, architecture-labelled ZIPs under `target/Releases/`. macOS ZIPs contain a `Photo Archive Manager.app` bundle. The [release guide](release.md) lists exact names and rebuild commands.

The ZIP packager sorts entries, fixes their timestamps, includes checksums, and records the platform acceptance status. This makes archive metadata predictable; compiled binaries are not promised to be bit-for-bit identical across different toolchains.

## Verification evidence

- On the Apple Silicon build host, native window and folder-picker use and temporary-folder scanning have been exercised. The arm64 app includes the ExifTool/Perl runtime; its build checks the payload digest and remaps repository and Cargo cache paths.
- The macOS Intel target has a Rosetta smoke check for the app and its embedded ExifTool. This does not replace testing on Intel hardware.
- The Windows x86_64 app is cross-compiled and checked for the GUI subsystem and unexpected MinGW runtime DLL imports. It has not yet been run through full workflows on Windows.
- On macOS 14.7.5, the previous package layout failed strict signature verification with a missing resource seal. Both rebuilt ZIPs passed after extraction and displayed a main window on Apple Silicon (Intel via Rosetta). Gatekeeper rejected the ad-hoc build in a distribution assessment. A local launch does not guarantee launch after downloading.
- For 0.1.3, 56 standard tests and two ExifTool fixture tests passed on Apple Silicon. A separate UI simulation exercised file and folder drops, all eight stages, keyboard navigation, password clearing, list pagination, metadata search and undo, backup copy failures and preview dismissal. Native macOS windows were reviewed in both languages, including an 820 × 560 window at 150% scale.
- For 0.1.2, 55 standard tests and two ExifTool fixture tests passed. A separate simulated UI run exercised drops, the last page of an 88-item list, navigation, preview loading and Escape. Native Finder and Explorer drag gestures still need hands-on verification.
- For 0.1.1, 54 standard tests passed. The three opt-in tests also passed separately using generated JPEG and MOV metadata samples and a 2,000,000,001-byte archive input. The optimized split-and-verify test took 17.85 seconds on the build host. This is a synthetic test, not a throughput estimate for a photo library.
- HEIC/HEIF preview decoding has been exercised with generated HEIC samples. Real camera and phone sample coverage is still needed.

## Remaining acceptance work

- Run offline, clean-machine startup and full workflows on macOS arm64, macOS Intel, and Windows x86_64.
- Sign and notarize macOS packages; verify Finder launch, file pickers, Dock behavior, and Gatekeeper distribution.
- Test real-device HEIC/HEIF samples and platform-specific path, permission, and removable-drive behavior.
- Validate large archive temporary-space requirements. The implementation writes a complete temporary archive before splitting; peak temporary use can approach twice the final archive size. Isolated restore checking also needs space for a restored copy.
- The archive dependency's internal password buffer is not guaranteed to be zeroized. The app clears its own password strings.

See the [acceptance checklist](acceptance-checklist.md) for the remaining hands-on checks and the [technical design](technical-design.md) for safety flows.
