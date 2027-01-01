/**
 The paths each platform's build or test reads, which `music-player-release-selection.ts` compares a branch's change
 with, so a platform the change reaches and the run does not build is said, and which the push checks name as what
 the desktop player's checks read.

 @module
 */

/**
 The Rust path dependencies shared by every player binary.
 */
const PLAYER_LIBRARIES = [
  'package/audio-decode/aac/',
  'package/audio-decode/mp3/',
  'package/audio-decode/core-rust/',
  'package/audio-file-facts/core-rust/',
  'package/file-read-ahead/core-rust/',
  'package/music-player/folder-rail/',
  'package/music-player/license-notice-blocks/',
  'package/music-player/play-queue/',
  'package/music-player/play-session/',
  'package/music-player/paired-text/',
  'package/music-player/row-templates/',
  'package/music-player/search-core/',
  'package/music-player/sound-output-recovery/',
  'package/music-player/theme-roles/',
  'package/music-player/truepeak-core/',
  'package/sound-engine/core-rust/',
] as const;

/**
 Paths the glibc desktop builds and the Windows tests read.
 */
export const DESKTOP_INPUTS: readonly string[] = [
  'package/music-player/desktop-app/',
  'package/debounced-folder-watch/core-rust/',
  'package/drive-answer/core-rust/',
  'package/desktop-notification/core-rust/',
  'package/drive-unmount-notice/core-rust/',
  'package/font/roboto-flex/',
  'package/fs-id/core-rust/',
  'package/media-controls/core-rust/',
  'package/mounted-volumes/core-rust/',
  'package/common-folder/core-rust/',
  'package/disk-stored-names/core-rust/',
  'package/opened-files/core-rust/',
  'package/trash-and-put-back/core-rust/',
  'package/show-in-file-manager/core-rust/',
  'package/speed-comparison-in-turns/core-rust/',
  ...PLAYER_LIBRARIES,
];

/**
 Paths the Alpine platforms read: the desktop program, the shared core, and the nested compositor its container test
 starts the program inside.
 */
const ALPINE_INPUTS: readonly string[] = [
  ...DESKTOP_INPUTS,
  'package/nested-wayland-session/',
];

/**
 Paths the Flatpak reads: the desktop program, and what only its tests inside the runtime compile or open, the crate that
 starts programs for them and the theme fixture they share with the Android app.
 */
const FLATPAK_INPUTS: readonly string[] = [
  ...DESKTOP_INPUTS,
  'package/starting-and-watching-programs/',
  'package/music-player/android-app/app/src/test/resources/',
];

/**
 Paths the Android build reads.
 */
const ANDROID_INPUTS: readonly string[] = [
  'package/music-player/android-app/',
  'package/compose-from-slint/cli/',
  'package/compose-from-slint/compose-support/support/src/',
  'package/font/roboto-flex/',
  'package/music-player/desktop-app/ui/',
  'package/music-player/desktop-app/asset/icon.svg',
  ...PLAYER_LIBRARIES,
];

/**
 The path prefixes whose change each platform's build or test reads.

 A selection is the caller's to make, so a change here does not add a platform to it: it is reported as a platform the
 change reaches that the run does not build.
 */
export const PLATFORM_INPUTS: Readonly<Record<string, readonly string[]>> = {
  'linux-x64': DESKTOP_INPUTS,
  'linux-arm64': DESKTOP_INPUTS,
  'macos-arm64': DESKTOP_INPUTS,
  'windows-x64': DESKTOP_INPUTS,
  'windows-x64-gnu': DESKTOP_INPUTS,
  'windows-arm64': DESKTOP_INPUTS,
  'linux-musl-x64': ALPINE_INPUTS,
  'linux-musl-arm64': ALPINE_INPUTS,
  'linux-flatpak-x64': FLATPAK_INPUTS,
  android: ANDROID_INPUTS,
};
