/**
 The Android gallery's session table: one session per setup, colour scheme and open library, and the images those
 sessions must produce.

 It is the Android half of `../capture-sessions.ts`: the desktop table describes compositor windows and this one
 describes emulator setups, and both name the view, the shape and the colour scheme in every image's name so a reader
 of the asset folder knows what a file holds without opening it.

 @example
 ```ts
 import { ANDROID_SESSIONS, expectedAndroidImages, } from './sessions.ts';

 expectedAndroidImages().filter(function isSearch(image,) { return image.view === 'search'; },).length;
 ```

 @packageDocumentation
 */

import type { Scheme, } from '../capture-plan.ts';
import {
  ANDROID_SETUPS,
  type AndroidAvd,
  type AndroidDevice,
  type AndroidSetupName,
  deviceOf,
  SETUPS,
} from './setups.ts';
import {
  type AndroidStep,
  type AndroidViewName,
  PLAY_TRACK,
  PLAY_TRACK_QUERY,
  playSteps,
  seekSteps,
  TRASH_TRACK_QUERY_SECOND,
  TRASH_TRACK_SECOND,
} from './steps.ts';
import {
  licensesSteps,
  mainDeviceSteps,
  mediaCardSteps,
  playerAndSearchSteps,
  playerSearchAndDeckOpenedSteps,
  templateNoneSteps,
  trashSteps,
} from './steps-views.ts';
import { shuffleFolderModeSteps, } from './steps-views-states.ts';

/**
 The libraries an Android session opens: the gallery library, the loose-only library, and no library at all, which is
 the app with its music permission refused.
 */
export const ANDROID_LIBRARIES = [
  'gallery',
  'loose',
  'none',
] as const;

/**
 Which library a session opens.
 */
export type AndroidLibrary = typeof ANDROID_LIBRARIES[number];

/**
 The setup the README shows every view on: the Fold's cover display, the phone-shaped layout.
 */
export const MAIN_DEVICE_SETUP: AndroidSetupName = 'fold-cover';

/**
 One Android session: one setup at one colour scheme, with one library open, and the steps that take every view that
 session shows.
 */
export type AndroidSession = {
  readonly label: string;
  readonly library: AndroidLibrary;
  readonly scheme: Scheme;
  readonly setup: AndroidSetupName;
  readonly steps: readonly AndroidStep[];
};

/**
 Builds one session of the table.

 @param setup - the emulator setup

 @param scheme - the colour scheme

 @param library - which library the app has open

 @param steps - what the session does

 @param label - the session's own name, which names its log

 @returns the session

 @example
 ```ts
 session({ label: 'fold-cover-light', setup: 'fold-cover', scheme: 'light', library: 'gallery', steps: mainDeviceSteps('fold-cover',), },);
 ```
 */
function session(
  {
    setup,
    scheme,
    library,
    steps,
    label,
  }: {
    readonly label: string;
    readonly library: AndroidLibrary;
    readonly scheme: Scheme;
    readonly setup: AndroidSetupName;
    readonly steps: readonly AndroidStep[];
  },
): AndroidSession {
  return {
    label,
    library,
    scheme,
    setup,
    steps,
  };
}

/**
 The two colour schemes every view is captured in, in the table's order.
 */
const SCHEMES_OF_THE_GALLERY = [
  'light',
  'dark',
] as const;

/**
 The order the brief names for other-setup sessions: the setups whose screens changed most first.
 */
const OTHER_SETUP_ORDER: readonly AndroidSetupName[] = [
  'fold-inner',
  'fold-tabletop',
  'phone-360',
  'phone-landscape',
];

/**
 Rank that `Array.prototype.indexOf` returns when the setup has no table entry.
 */
const MISSING_SETUP_RANK = -1;

/**
 Rank of a setup in the other-setup session order; setups outside the list sort after it.

 @param setup - setup name to rank

 @returns position in the retake order
 */
function setupOrderRank(setup: AndroidSetupName,): number {
  /**
   Position of the setup in the retake order, or the missing rank when it has no entry.
   */
  const rank = OTHER_SETUP_ORDER.indexOf(setup,);
  if (rank === MISSING_SETUP_RANK)
    return OTHER_SETUP_ORDER.length;
  return rank;
}


/**
 Every session the Android capture runs, in order per device: the main device's every view in both schemes, then the
 player and Search on each other setup, then the two trash sessions, then the main device's two library states.

 The trash sessions come after every other session that opens the pushed gallery library, because each moves one of its
 files to the platform's trash, and before the sessions that swap the library.

 The library states come last on a device because reaching them costs a library push or a permission change, and every
 session before them needs the pushed gallery library.
 */
export const ANDROID_SESSIONS: readonly AndroidSession[] = [
  ...ANDROID_SETUPS.filter(function isAnOtherSetup(setup,): boolean {
    return setup !== MAIN_DEVICE_SETUP;
  },)
    .toSorted(function bySetupOrder(
      first,
      second,
    ): number {
      return setupOrderRank(first,) - setupOrderRank(second,);
    },)
    .flatMap(function ofSetup(setup,) {
      return SCHEMES_OF_THE_GALLERY.map(function ofScheme(scheme,) {
        return session({
          label: `${setup}-${scheme}`,
          setup,
          scheme,
          library: 'gallery',
          steps: setup === 'fold-inner'
            ? [
              ...playerAndSearchSteps(),
              ...licensesSteps(true,),
            ]
            : setup === 'phone-landscape'
              ? playerSearchAndDeckOpenedSteps()
              : playerAndSearchSteps(),
        },);
      },);
    },),
  ...SCHEMES_OF_THE_GALLERY.map(function mainDeviceOf(scheme,) {
    return session({
      label: `${MAIN_DEVICE_SETUP}-${scheme}`,
      setup: MAIN_DEVICE_SETUP,
      scheme,
      library: 'gallery',
      steps: mainDeviceSteps(),
    },);
  },),
  ...SCHEMES_OF_THE_GALLERY.map(function modeOf(scheme,) {
    return session({
      label: `${MAIN_DEVICE_SETUP}-mode-${scheme}`,
      setup: MAIN_DEVICE_SETUP,
      scheme,
      library: 'gallery',
      steps: [
        ...playSteps(),
        ...seekSteps(),
        { does: 'ensurePlaying', },
        ...shuffleFolderModeSteps(),
      ],
    },);
  },),
  session({
    label: `${MAIN_DEVICE_SETUP}-cards`,
    setup: MAIN_DEVICE_SETUP,
    scheme: 'light',
    library: 'gallery',
    steps: mediaCardSteps(),
  },),
  ...SCHEMES_OF_THE_GALLERY.map(function trashOf(scheme,) {
    return session({
      label: `${MAIN_DEVICE_SETUP}-trash-${scheme}`,
      setup: MAIN_DEVICE_SETUP,
      scheme,
      library: 'gallery',
      steps: scheme === 'light'
        ? trashSteps({
          query: PLAY_TRACK_QUERY,
          track: PLAY_TRACK,
        },)
        : trashSteps({
          query: TRASH_TRACK_QUERY_SECOND,
          track: TRASH_TRACK_SECOND,
        },),
    },);
  },),
  ...SCHEMES_OF_THE_GALLERY.map(function templateOf(scheme,) {
    return session({
      label: `${MAIN_DEVICE_SETUP}-template-none-${scheme}`,
      setup: MAIN_DEVICE_SETUP,
      scheme,
      library: 'loose',
      steps: templateNoneSteps(),
    },);
  },),
];

/**
 The two step kinds that write one Android image: a shot of the app's own rectangle, and a shot of the media card the
 platform draws for the app's session.

 A record rather than a union of its own, because both steps name the view they shoot and nothing else a shot needs.
 */
type AndroidShotStep = Extract<AndroidStep, { readonly does: 'shot' | 'shootCard' }>;

/**
 One image the Android capture produces: the view, the setup, the colour scheme, and the display it was shot from.

 The pixel size and the crop are not part of the promise: the platform reports its bar sizes at capture time, so the
 record the run writes holds the rectangle each file really kept, and the list states it.
 */
export type AndroidImage = {
  readonly device: AndroidDevice;
  /**
   The display's height in pixels, which the crop is taken from.
   */
  readonly displayHeightPx: number;
  /**
   The display's width in pixels, which the crop keeps whole.
   */
  readonly displayWidthPx: number;
  readonly name: string;
  readonly scheme: Scheme;
  readonly setup: AndroidSetupName;
  readonly view: AndroidViewName;
};

/**
 Names one Android image so a reader of the folder knows the view, the setup and the colour scheme.

 @param view - the state the image shows

 @param setup - the emulator setup

 @param scheme - the colour scheme

 @returns the file name without an extension

 @example
 ```ts
 androidImageName({ view: 'player', setup: 'phone-360', scheme: 'dark', },); // 'android-player-phone-360-dark'
 ```
 */
export function androidImageName(
  {
    view,
    setup,
    scheme,
  }: {
    readonly scheme: Scheme;
    readonly setup: AndroidSetupName;
    readonly view: AndroidViewName;
  },
): string {
  return [
    'android',
    view,
    setup,
    scheme,
  ].join('-',);
}

/**
 Every image the Android sessions produce, in the order they are shot.

 @returns one entry per shot step of every session

 @example
 ```ts
 expectedAndroidImages().filter(function isPhone(image,) { return image.setup === 'phone-360'; },).length;
 ```
 */
export function expectedAndroidImages(): readonly AndroidImage[] {
  return ANDROID_SESSIONS.flatMap(function imagesOf(entry,) {
    /**
     The setup this session runs on.
     */
    const own = SETUPS[entry.setup];
    return entry.steps
      .filter(function isShot(step,): step is AndroidShotStep {
        return (step.does === 'shot') || (step.does === 'shootCard');
      },)
      .map(function imageOf(step,) {
        return {
          device: own.device,
          displayHeightPx: own.heightPx,
          displayWidthPx: own.widthPx,
          name: androidImageName({
            view: step.view,
            setup: entry.setup,
            scheme: entry.scheme,
          },),
          scheme: entry.scheme,
          setup: entry.setup,
          view: step.view,
        };
      },);
  },);
}

/**
 The sessions one device runs, in the table's order.

 @param device - the device

 @returns that device's sessions

 @example
 ```ts
 sessionsOfDevice('phone',).length; // 4
 ```
 */
export function sessionsOfDevice(device: AndroidDevice,): readonly AndroidSession[] {
  return ANDROID_SESSIONS.filter(function isDevice(entry,): boolean {
    return deviceOf(entry.setup,) === device;
  },);
}

/**
 The sessions one private AVD runs, in the table's order.

 @param avd - the private AVD profile

 @returns that AVD's sessions

 @example
 ```ts
 sessionsOfAvd('phone-360',).length; // 2
 ```
 */
export function sessionsOfAvd(avd: AndroidAvd,): readonly AndroidSession[] {
  return ANDROID_SESSIONS.filter(function isAvd(entry,): boolean {
    /**
     The setup whose AVD this entry names.
     */
    const setup = SETUPS[entry.setup];
    return setup.avd === avd;
  },);
}
