/**
 The text of the Music Player release notes, with a placeholder wherever a run's own value goes.

 The placeholders are `@VERSION@`, `@ALPINE_BRANCH@`, `@SHA@`, `@RUN_URL@`, `@TAG@`, `@REPO@` and `@CERT@`, and the line
 `@CHANGES@` stands for the version's changelog entry. `music-player-release-notes.ts` fills them in.

 A string per line, as the text's own line breaks are what the published page shows.

 @module
 */

/**
 The release notes before a run's values are filled in.

 @example
 ```ts
 const notes = RELEASE_NOTES_TEMPLATE.replaceAll('@VERSION@', '0.1.21',);
 ```
 */
export const RELEASE_NOTES_TEMPLATE: string = [
  "Music Player @VERSION@, a **pre-release**. The project is under active development.",
  "",
  "Built by CI from commit @SHA@ ([workflow run](@RUN_URL@)). Source: [@TAG@](https://github.com/@REPO@/tree/@TAG@).",
  "",
  "[![#MadeWithSlint](https://raw.githubusercontent.com/slint-ui/slint/7577a165d15b7a097789cb7c417691ed3f8c1bcf/logo/MadeWithSlint-logo-whitebg.png)](https://slint.dev)",
  "",
  "@CHANGES@",
  "",
  "## Downloads",
  "",
  "- Windows setup: `music-player-@VERSION@-windows-x64-setup.exe` and `music-player-@VERSION@-windows-arm64-setup.exe`, one installer each. It installs Music Player for your account, adds it to the Start menu, Open with and Default apps, and is removed under Installed apps; your settings and cache stay.",
  "- Windows: `music-player-@VERSION@-windows-x64.exe` and `music-player-@VERSION@-windows-arm64.exe`, one standalone program each.",
  "- Windows without Microsoft's toolchain: `music-player-@VERSION@-windows-x64-gnu.exe` (x64 only), built with MinGW-w64 and GNU ld, one standalone program that needs no Visual C++ runtime, and `music-player-@VERSION@-windows-x64-gnu-setup.exe`, the same setup carrying it. It is built from the same source as `windows-x64.exe`; pick either one.",
  "- macOS: `music-player-@VERSION@-macos-arm64.dmg`, for Apple silicon Macs only. Intel Macs are not supported.",
  "- Linux: `music-player-@VERSION@-linux-x64.tar.gz` and `music-player-@VERSION@-linux-arm64.tar.gz`, with the program, a launcher file and an icon.",
  "- Alpine Linux: `music-player-@VERSION@-linux-musl-x64.tar.gz` (x86_64) and `music-player-@VERSION@-linux-musl-arm64.tar.gz` (aarch64), for Alpine @ALPINE_BRANCH@ or newer (musl libc), with the same contents as the Linux archives. The Linux archives above do not run on Alpine.",
  "- Flatpak (x86_64 only): `dev.monochromatic.musicplayer.flatpak`, one file for any Linux distribution with Flatpak. Install it with `flatpak install --user dev.monochromatic.musicplayer.flatpak`; it carries the release repository's address and public signing key, so `flatpak update` brings newer releases from the player's repository, and the runtime it runs on comes from Flathub. The repository also installs directly with `flatpak install --user https://music-player-flatpak.aquaticat.workers.dev/music-player.flatpakref`.",
  "- Android: `music-player-@VERSION@-android-arm64-v8a.apk` for phones, tablets and foldables (64-bit ARM), and `music-player-@VERSION@-android-x86_64.apk` for x86_64 emulators and Chromebooks (Android 8.0 or newer). Install the one that matches the device; each carries only its own native library.",
  "- `music-player-@VERSION@-desktop-third-party-licenses.txt` and `music-player-@VERSION@-android-third-party-licenses.txt`: the license notices of the desktop programs and of the Android app (see \"Licenses\").",
  "- `SHA256SUMS`: the SHA-256 of every file above.",
  "",
  "## What has been tested",
  "",
  "The maintainers have run the Linux x86_64 build on Wayland with PipeWire, and the Android app on emulators and on a Pixel 6.",
  "Jobs of this release workflow run the unit tests of the Alpine builds (in Alpine containers on both architectures, on debug builds, not on real Alpine hardware), of the three Windows builds, of the macOS build and of the Flatpak (inside its runtime, on a debug build), and the release is made only when they pass.",
  "Each Windows job also builds its setup file, installs it silently, starts the installed program once, removes it and checks its shortcuts and registry entries and that settings and cache stay; it does not click through the installer window, SmartScreen or the Start menu, Open with and Default apps dialogs.",
  "The release also starts each Alpine program with `--version` inside an Alpine image and starts the Windows and macOS programs with `--version`; it installs the Flatpak file in a throwaway installation and opens its window on a compositor without a screen, which proves neither sound nor a graphics card nor a real desktop.",
  "Interactive playback on Windows, macOS and physical Alpine machines, and use of the Flatpak on a real desktop or another Linux distribution, remain unverified.",
  "Expect problems and report them as issues.",
  "",
  "## Unsigned builds and first launch",
  "",
  "- **Windows**: the programs are not signed with a developer identity. SmartScreen may show \"Windows protected your PC\": choose \"More info\", then \"Run anyway\". The executable opens no console window; started from a terminal, it prints there. In PowerShell, redirect with `| Out-File file.txt`, because PowerShell does not read the output of a program like this one through `>`.",
  "- **macOS**: the app is not notarized, and carries only an ad-hoc signature with no developer identity. Open the disk image, drag Music Player to Applications, and try to open it once. Then open System Settings, go to Privacy & Security, scroll down and click \"Open Anyway\", and click \"Open\" when the warning appears again. macOS remembers the choice. These are the steps in [Apple's guide](https://support.apple.com/en-us/102445).",
  "- **Android**: the APK is signed with the project release key. Allow installing from your browser or file manager when Android asks. Updates install over this app only when they carry the same key. Certificate SHA-256: `@CERT@`.",
  "- **Linux**: extract the archive and run `bin/music-player`. `INSTALL.txt` inside shows how to add a menu entry. It needs PipeWire and glibc 2.39 or newer (it is built on Ubuntu 24.04).",
  "- **Alpine Linux**: install the runtime packages with this one command, then extract the archive and run `bin/music-player` (`INSTALL.txt` inside shows the rest, including the runtime directory a plain Alpine install lacks). Without PipeWire the player plays through the default ALSA device.",
  "",
  "```",
  "apk add fontconfig font-dejavu pipewire-libs libgcc wayland-libs-client wayland-libs-egl libxkbcommon mesa-egl mesa-gles mesa-dri-gallium alsa-lib",
  "```",
  "",
  "## Licenses",
  "",
  "Music Player is licensed under the [GNU Lesser General Public License, version 3 or later](https://github.com/@REPO@/blob/@TAG@/LICENSE).",
  "The desktop programs are built with the [Slint](https://slint.dev) toolkit, which this project uses under the [Slint Royalty-free Desktop, Mobile, and Web Applications License, version 2.0](https://slint.dev/terms-and-conditions#royalty-free); the Licenses page in Settings shows the \"Made with Slint\" widget that license asks for, this page shows the #MadeWithSlint badge at the top (the license accepts either; this project does both), and the license text is in the desktop notices. The code of this repository stays LGPL-3.0-or-later.",
  "The [source tree at @TAG@](https://github.com/@REPO@/tree/@TAG@) includes the adapted Rust audio decoders and the File details tables derived from Symphonia.",
  "The desktop player's Slint crates come from https://github.com/Aquaticat/slint.",
  "The notices identify the files covered by the Mozilla Public License and the upstream sources, including UniFFI for Android.",
  "",
  "Each program carries the license notices of everything built into it: the program's own license texts, the bundled typeface (desktop) and icons, the Rust standard library, every Rust crate and, for Android, every Android library.",
  "- Desktop: `music-player --licenses` prints them; the Licenses row of Settings shows them in the app; the Linux and Alpine archives hold them as `THIRD-PARTY-LICENSES.txt`, the Flatpak under `/app/share/licenses/dev.monochromatic.musicplayer` inside it, and the disk image beside the app and inside it (`Contents/Resources`). The Windows programs are single files, so their notices are `music-player-@VERSION@-desktop-third-party-licenses.txt` here and `--licenses` (in PowerShell, `music-player.exe --licenses | Out-File licenses.txt`; `>` leaves an empty file there, as for every Windows program without a console).",
  "- Android: inside the APK as `assets/THIRD-PARTY-LICENSES.txt`, and `music-player-@VERSION@-android-third-party-licenses.txt` here. The Licenses row under the About heading of Settings shows them in the app.",
  "",
  "## Verify a download",
  "",
  "Every file is attested with GitHub build provenance. With the [GitHub CLI](https://cli.github.com/):",
  "",
  "```",
  "gh attestation verify <file> --repo @REPO@",
  "sha256sum --check --ignore-missing SHA256SUMS",
  "```",
  "",
].join('\n',);
