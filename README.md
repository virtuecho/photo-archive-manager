<img src="resources/icons/AppIcon.png" width="96" alt="Photo Archive Manager">

# Photo Archive Manager

**English | [简体中文](README.zh-CN.md)**

Photo Archive Manager is an offline desktop app for organizing, checking, backing up, and encrypting photo archives. It keeps your original files in place while you review and copy them.

## How it works

1. Choose photo folders and review the scan.
2. Organize files, check metadata or duplicates, and create verified backups.
3. Create an encrypted archive when you are ready to store a long-term copy.

Photos stay on your device. The app verifies copies and archives and preserves existing destination files. Enter the password again when resuming an archive.

On first launch, the interface defaults to English. Choose **English** or **中文** in the app header to switch languages immediately; the choice is remembered for the next launch.

Long lists show 25 entries per page. Use Previous, Next, or edit the page number. Copy and integrity checks summarize successful items and list failures separately.

Completion leaves results on screen. Continue below the results or switch stages directly. Each stage keeps its results for the session. Duplicate exclusions apply immediately. Save the review to keep the file list and hashes across restarts. More actions lets you clear results or quit the application.

Compare photos opens a centered two-column viewer. Hover over a shortened path to see it in full. Press Esc, click Close, or click outside to return to your place.

Drop files or folders into Source Selection. Metadata Review reads dropped files immediately or selects one dropped folder. Duplicate Review accepts a folder. In routing, verification, backup and archive, drop one folder and click the button for its role. Start the task separately.

Choose a stage in the sidebar or the Stages menu in a narrow window. Press Command+1–8 on Mac or Ctrl+1–8 on Windows to switch stages. The Aa menu sets the interface scale for this session. Task progress, pause and cancel controls stay at the bottom.

In Metadata Review, search by filename or filter by Needs review, Accepted, or Read errors. Accepting a warning updates both counts immediately. You can undo it in Accepted. These decisions apply to the current session and leave files unchanged.

## Install from a release

Choose the ZIP for your computer. On a Mac, check **About This Mac** for an Apple chip (arm64) or Intel processor (x86_64). Extract the ZIP and drag **Photo Archive Manager.app** to Applications. On Windows x86_64, extract the whole folder and open `photo-archive-manager.exe`.

The macOS preview is ad-hoc signed and has no Apple notarization. If macOS cannot verify the developer, review [Apple’s instructions](https://support.apple.com/en-us/102445). If it reports damage, stop and compare the ZIP with the published `SHA256SUMS.txt`. Download a fresh copy if the digest differs. Report a persistent warning with the filename and macOS version.

## Get a build

On an Apple Silicon Mac, run `./scripts/build-releases.sh`. It builds the available platform targets and writes versioned ZIP files to `target/Releases/`. macOS ZIPs contain a `.app` bundle. Platform and CPU architecture are part of every ZIP filename.

See [Build and release guide](docs/release.md) for prerequisites, exact filenames, output locations, and current verification limits.

## More information

- [Technical design and diagrams](docs/technical-design.md)
- [Implementation status](docs/implementation-status.md)
- [Build and release guide](docs/release.md)
- [Clean-machine acceptance checklist](docs/acceptance-checklist.md)
- [Third-party software and licenses](resources/THIRD_PARTY_NOTICES.md)
