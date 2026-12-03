/**
 The names and bounds every part of the Android capture shares: where the guest keeps its library, which timing each
 wait is given, and what the installed app is called.

 They live in one module so the run, the device preparation and the session driver never import each other for a
 constant.

 @example
 ```ts
 import { DEVICE_LIBRARY_PATH, } from './paths.ts';

 DEVICE_LIBRARY_PATH; // '/sdcard/Music'
 ```

 @packageDocumentation
 */

/**
 How often a wait on a label asks the accessibility tree again.
 */
export const LABEL_POLL_MS = 500;

/**
 Rotations the emulator's screen can hold, which is the cycle a setup's rotation count is taken modulo.
 */
export const ROTATION_CYCLE = 4;

/**
 How many of the app's accessibility nodes a timed-out wait quotes, so a reader can see what the app drew instead.
 */
export const LABEL_DUMPED_NODES = 24;

/**
 Milliseconds the app is given to draw its first frame after a cold start, before its own labels are looked for.
 */
export const START_SETTLE_MS = 1_500;

/**
 Milliseconds the demo-mode broadcasts and the night-mode change are given to reach the system bars.
 */
export const MODE_SETTLE_MS = 1_000;

/**
 Milliseconds the display is given to lay itself out after a posture or rotation change, and the filesystem after a
 library push.
 */
export const DISPLAY_SETTLE_MS = 2_500;

/**
 Milliseconds the crease detection is given to log its reading after the app starts on a folded posture.
 */
export const CREASE_SETTLE_MS = 6_000;

/**
 The marker an app that draws the tabletop hinge band writes into its log: E3's reading of the fold. An app without E3
 never writes it, so the tabletop sessions are skipped rather than shot on a layout the app does not draw.
 */
export const TABLETOP_MARKER = 'tabletopBand=';

/**
 The corpus the owned AVD carries, which is deleted from the private copy before anything is pushed. The path is
 written out in full because a deletion path is never computed.
 */
export const OWNED_CORPUS_PATH = '/sdcard/Music/RealAppTest';

/**
 The device directory the invented library is pushed into, which is the Music folder a user would keep audio in.
 */
export const DEVICE_LIBRARY_PATH = '/sdcard/Music';

/**
 The file the device writes one screen capture into before it is pulled, which each shot overwrites.
 */
export const DEVICE_SHOT_PATH = '/sdcard/readme-gallery-shot.png';

/**
 Directory the Android PNG captures go into, below the run's output root.
 */
export const ANDROID_PNG_DIRECTORY = 'android-png';

/**
 Directory the Android raw display captures and the emulators' logs go into, below the run's output root.
 */
export const ANDROID_SHOT_DIRECTORY = 'android-shots';

/**
 The application id of the debug build the capture drives.
 */
export const APP_ID = 'dev.monochromatic.musicplayer';

/**
 The launch component of the production screen, which the debug build shares with the release one.
 */
export const MAIN_COMPONENT: string = `${APP_ID}/.MainActivity`;
