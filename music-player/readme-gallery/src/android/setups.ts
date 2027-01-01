/**
 The Android setups the gallery captures: the device, the display the capture reads, and the posture or rotation the
 setup is reached by.

 A setup is one device in one state, not one window size: the Fold's cover display and its inner display are two
 displays of one device, the phone's landscape state is a usual-height Pixel 8 after the emulator's `rotate` command,
 and the tabletop state is the Fold folded halfway. The pixel sizes are the devices' own, recorded in
 `../doc/captures.md` ("The Android setups") and re-read from the emulator by
 `capture:android` before it shoots anything.

 @example
 ```ts
 import { ANDROID_SETUPS, SETUPS, } from './setups.ts';

 SETUPS['fold-cover'].display; // 'cover'
 ```

 @packageDocumentation
 */

/**
 The two emulated devices the gallery drives: the owned Pixel 9 Pro Fold, and the phone AVDs the round created from
 the installed system image with the `Nexus 5` and `Pixel 8` device definitions.
 */
export const ANDROID_DEVICES = [
  'fold',
  'phone',
] as const;

/**
 One emulated device the gallery drives.
 */
export type AndroidDevice = typeof ANDROID_DEVICES[number];

/**
 The private AVDs the gallery launches: the Fold's copy, the 360 dp Nexus 5 phone, and the usual-height Pixel 8 phone.
 */
export const ANDROID_AVDS = [
  'fold',
  'phone-360',
  'phone-landscape',
] as const;

/**
 One private AVD the gallery launches.
 */
export type AndroidAvd = typeof ANDROID_AVDS[number];

/**
 The display a setup is captured from: the Fold's cover panel, its inner panel, or the phone's only display.
 */
export const DISPLAYS = [
  'cover',
  'inner',
  'primary',
] as const;

/**
 One display of one device.
 */
export type DisplayName = typeof DISPLAYS[number];

/**
 The names of the setups, in the order the gallery lists them: the main device first, then the setups the README shows
 the player and Search on.
 */
export const ANDROID_SETUPS = [
  'fold-cover',
  'fold-inner',
  'phone-360',
  'phone-landscape',
  'fold-tabletop',
] as const;

/**
 One Android setup: which device, which display, how it is reached, and what it is for.

 `command` is what the run sends the emulator or the device before the session starts, in order.
 */
export type AndroidSetup = {
  /**
   The private AVD the setup's emulator launches.
   */
  readonly avd: AndroidAvd;
  /**
   The device state the Fold is put in before the capture, when the setup reads the Fold: `cmd device_state base-state`.
   */
  readonly baseState?: 0 | 2;
  /**
   The device the setup runs on.
   */
  readonly device: AndroidDevice;
  /**
   The display's density in dots per inch, which turns its pixel width into the dp width the app's layout follows.
   */
  readonly densityDpi: number;
  /**
   The display `screencap -d` reads.
   */
  readonly display: DisplayName;
  /**
   The display's pixel size in the setup's own state.
   */
  readonly heightPx: number;
  /**
   Rotations the emulator is given before the session, by `adb emu rotate`.
   */
  readonly rotations?: number;
  /**
   The posture the run asks the emulator for with `adb emu posture`, before it confirms it with `cmd device_state`.
   */
  readonly posture?: 2;
  readonly widthPx: number;
  /**
   Why the README shows this setup.
   */
  readonly why: string;
};

/**
 What the README shows each setup for, each owner answer named where it decided something.
 */
export const SETUPS: Readonly<Record<AndroidSetupName, AndroidSetup>> = {
  'fold-cover': {
    avd: 'fold',
    densityDpi: 390,
    baseState: 0,
    device: 'fold',
    display: 'cover',
    widthPx: 1_080,
    heightPx: 2_424,
    why: 'the cover display of the Fold, the phone-shaped layout: the main Android device, which shows every view '
      + 'the gallery has, as the owner asked for on 2026-12-02T20:39-05:00 ("how it works on foldables")',
  },
  'fold-inner': {
    avd: 'fold',
    densityDpi: 390,
    baseState: 2,
    device: 'fold',
    display: 'inner',
    widthPx: 2_076,
    heightPx: 2_152,
    why: 'the Fold opened on its inner display, where the app shows its two panes side by side',
  },
  'phone-360': {
    avd: 'phone-360',
    densityDpi: 480,
    device: 'phone',
    display: 'primary',
    widthPx: 1_080,
    heightPx: 1_920,
    why: 'a 360 dp phone: the Nexus 5 device definition on the installed system image, which is the narrowest '
      + 'Android width the owner named ("small Androids")',
  },
  'phone-landscape': {
    avd: 'phone-landscape',
    densityDpi: 420,
    device: 'phone',
    display: 'primary',
    rotations: 1,
    widthPx: 2_400,
    heightPx: 1_080,
    why: 'a usual-height phone: the Pixel 8 device definition on the installed system image, 2400 by 1080 pixels '
      + 'at 420 dpi, held sideways by the emulator\'s own `rotate` command',
  },
  'fold-tabletop': {
    avd: 'fold',
    densityDpi: 390,
    device: 'fold',
    display: 'inner',
    posture: 2,
    rotations: 1,
    widthPx: 2_152,
    heightPx: 2_076,
    why: 'the Fold half-opened in tabletop posture (`adb emu posture 2`), where E3 keeps every row\'s text off the '
      + 'hinge band, so the frame is E3\'s own visual check',
  },
};

/**
 One of the setups.
 */
export type AndroidSetupName = typeof ANDROID_SETUPS[number];

/**
 The device a setup runs on.

 @param setup - the setup's name

 @returns the device

 @example
 ```ts
 deviceOf('phone-landscape',); // 'phone'
 ```
 */
export function deviceOf(setup: AndroidSetupName,): AndroidDevice {
  return SETUPS[setup]
    .device;
}
/**
 The density Android counts dp against.
 */
export const ANDROID_BASE_DENSITY_DPI = 160;

/**
 The width, in dp, at or above which the app draws its two-pane layout: `COVER_LAYOUT_MAX_WIDTH_DP` of the app, read
 by `isCoverLayout` in `package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/`
 `PlayerContent.kt`.
 */
export const COVER_LAYOUT_MAX_WIDTH_DP = 600;

/**
 Tells whether the app draws its cover layout on a setup.

 The phone in landscape is 914 dp wide and so draws the two-pane layout, while the 360 dp phone upright is 360 dp and
 draws the cover; the Fold's inner display is 852 dp and the cover display 443 dp.

 @param setup - the setup's name

 @returns whether that setup draws the cover layout

 @example
 ```ts
 usesCoverLayout('phone-landscape',); // false
 ```
 */
export function usesCoverLayout(setup: AndroidSetupName,): boolean {
  /**
   The setup, which names its own pixel width and density.
   */
  const own = SETUPS[setup];
  /**
   Width in density-independent pixels, the unit the app's threshold is written in.
   */
  const widthDp = (own.widthPx / own.densityDpi) * ANDROID_BASE_DENSITY_DPI;
  return widthDp < COVER_LAYOUT_MAX_WIDTH_DP;
}
