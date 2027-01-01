/**
 The gallery's session table: one session per window shape and colour scheme, and the image list those sessions must
 produce.

 The driver that runs this table is `capture.ts`. Keeping the table here means a reader can see every view and every
 window size without starting a compositor, and the tests read it without one.

 @example
 ```ts
 import { SESSIONS, expectedImages, } from './capture-sessions.ts';

 SESSIONS.find(function isLightTwoPane(session,) { return session.label === 'two-pane-light'; },);
 ```

 @packageDocumentation
 */

import {
  captureScale,
  DEFAULT_ACCENT,
  displayWidthCss,
  imageName,
  isColumnWide,
  pixelWidth,
  type Scheme,
  SCHEMES,
  type ViewName,
} from './capture-plan.ts';
import {
  trashSteps,
} from './capture-step-notices.ts';
import {
  playingSteps,
  seekSteps,
} from './capture-step-playing.ts';
import {
  emptyLibrarySteps,
  narrowSteps,
  playerAndSearchSteps,
  settingsViewsSteps,
  shortSteps,
  templateNoneSteps,
  twoPaneSteps,
} from './capture-step-sessions.ts';
import type { CaptureStep, } from './capture-steps.ts';
import {
  SHAPES,
  type ShapeName,
} from './window-shapes.ts';

/**
 The libraries a capture opens: the gallery library, an empty folder, the library whose files are all loose, and one
 copy of the gallery library per colour scheme for the view that moves a file to the trash.

 Move to trash takes its file out of the library, so its session opens a copy the run makes for it and no other session
 sees a library with a track missing.
 */
export const LIBRARIES = [
  'gallery',
  'empty',
  'loose',
  'trash-light',
  'trash-dark',
] as const;

/**
 Which library a session opens.
 */
export type LibraryName = typeof LIBRARIES[number];
/**
 One session: a compositor at one size and appearance, the app with one library inside it, and the steps that take
 every view that shape shows.
 */
export type CaptureSession = {
  readonly accent: string;
  readonly heightCss: number;
  readonly label: string;
  readonly library: LibraryName;
  readonly scheme: Scheme;
  readonly shape: ShapeName;
  readonly widthCss: number;
  readonly steps: readonly CaptureStep[];
};
/**
 Builds one session of the table.

 @param label - the session's own name, which names its unit and its log

 @param shape - the window shape

 @param scheme - the colour scheme

 @param library - which library the app opens

 @param steps - what the session does

 @param accent - the accent the app is given

 @returns the session

 @example
 ```ts
 session({ label: 'two-pane-light', shape: 'two-pane', scheme: 'light', library: 'gallery', steps: twoPaneSteps(), },);
 ```
 */
function session(
  {
    label,
    shape,
    scheme,
    library,
    steps,
    accent = DEFAULT_ACCENT,
  }: {
    readonly accent?: string;
    readonly label: string;
    readonly library: LibraryName;
    readonly scheme: Scheme;
    readonly shape: ShapeName;
    readonly steps: readonly CaptureStep[];
  },
): CaptureSession {
  return {
    accent,
    heightCss: SHAPES[shape]
      .heightCss,
    label,
    library,
    scheme,
    shape,
    steps,
    widthCss: SHAPES[shape]
      .widthCss,
  };
}

/**
 Every session the desktop capture runs, in order: the two-pane window in both schemes, the taller two-pane window with
 the Settings-list views, the empty library, the narrow window, the three other shapes with their player and Search,
 the accent row, the template editor over the loose-only library in the taller two-pane window, and the trash
 confirmation in both schemes.

 The two-pane window comes first in each scheme, because its views are the ones the README shows first. The trash
 sessions come last, because each takes a file out of the copy of the library it opened.
 */
export const SESSIONS: readonly CaptureSession[] = [
  ...SCHEMES.map(function twoPaneOf(scheme,) {
    return session({
      label: `two-pane-${scheme}`,
      shape: 'two-pane',
      scheme,
      library: 'gallery',
      steps: twoPaneSteps(),
    },);
  },),
  ...SCHEMES.map(function twoPaneTallOf(scheme,) {
    return session({
      label: `two-pane-tall-${scheme}`,
      shape: 'two-pane-tall',
      scheme,
      library: 'gallery',
      steps: settingsViewsSteps(),
    },);
  },),
  ...SCHEMES.map(function emptyOf(scheme,) {
    return session({
      label: `empty-${scheme}`,
      shape: 'two-pane',
      scheme,
      library: 'empty',
      steps: emptyLibrarySteps(),
    },);
  },),
  ...SCHEMES.map(function narrowOf(scheme,) {
    return session({
      label: `narrow-${scheme}`,
      shape: 'narrow',
      scheme,
      library: 'gallery',
      steps: narrowSteps(),
    },);
  },),
  ...SCHEMES.map(function shortOf(scheme,) {
    return session({
      label: `short-${scheme}`,
      shape: 'short',
      scheme,
      library: 'gallery',
      steps: shortSteps(),
    },);
  },),
  ...([
    'ultrawide',
    'portrait',
    'smallest',
  ] as const).flatMap(function otherShapes(shape,) {
    return SCHEMES.map(function ofShape(scheme,) {
      return session({
        label: `${shape}-${scheme}`,
        shape,
        scheme,
        library: 'gallery',
        steps: playerAndSearchSteps(),
      },);
    },);
  },),
  session({
    label: 'accent-blue',
    shape: 'two-pane',
    scheme: 'light',
    library: 'gallery',
    steps: [
      ...playingSteps(),
      ...seekSteps(),
      {
        does: 'shot',
        view: 'library',
      },
    ],
    accent: '2563EB',
  },),
  session({
    label: 'accent-teal',
    shape: 'two-pane',
    scheme: 'light',
    library: 'gallery',
    steps: [
      ...playingSteps(),
      ...seekSteps(),
      {
        does: 'shot',
        view: 'library',
      },
    ],
    accent: '0F766E',
  },),
  ...SCHEMES.map(function templateNoneOf(scheme,) {
    return session({
      label: `template-none-${scheme}`,
      shape: 'two-pane-tall',
      scheme,
      library: 'loose',
      steps: templateNoneSteps(),
    },);
  },),
  ...SCHEMES.map(function trashOf(scheme,) {
    return session({
      label: `trash-${scheme}`,
      shape: 'two-pane',
      scheme,
      library: scheme === 'light' ? 'trash-light' : 'trash-dark',
      steps: trashSteps(),
    },);
  },),
];

/**
 One image the capture has to produce, with the size it must be and the width the README must show it at.
 */
export type ExpectedImage = {
  readonly accent: string;
  /**
   CSS width the README gives the image, which is the column when the image is wide enough to fill it.
   */
  readonly displayWidthCss: number;
  /**
   File name the capture writes, without an extension.
   */
  readonly name: string;
  /**
   Pixel height the PNG must have.
   */
  readonly pixelHeight: number;
  /**
   Pixel width the PNG must have.
   */
  readonly pixelWidth: number;
  /**
   Output scale the compositor is given.
   */
  readonly scale: number;
  readonly scheme: Scheme;
  readonly shape: ShapeName;
  readonly view: ViewName;
};

/**
 Every image the sessions produce, in the order they are shot.

 @returns one entry per shot step of every session

 @example
 ```ts
 expectedImages().filter(function isSearch(image,) { return image.view === 'search'; },).length;
 ```
 */
export function expectedImages(): readonly ExpectedImage[] {
  return SESSIONS.flatMap(function imagesOf(sessionEntry,) {
    /**
     The compositor scale this session's window is rendered at.
     */
    const scale = captureScale({ widthCss: sessionEntry.widthCss, },);
    /**
     The PNG's width in pixels.
     */
    const width = pixelWidth({
      widthCss: sessionEntry.widthCss,
      scale,
    },);
    return sessionEntry.steps
      .filter(function isShot(step,): step is Extract<CaptureStep, { readonly does: 'shot' }> {
        return step.does === 'shot';
      },)
      .map(function entryOf(step,) {
        return {
          accent: sessionEntry.accent,
          displayWidthCss: displayWidthCss({ pixels: width, },),
          name: imageName({
            view: step.view,
            shape: sessionEntry.shape,
            scheme: sessionEntry.scheme,
            accent: sessionEntry.accent,
          },),
          pixelHeight: pixelWidth({
            widthCss: sessionEntry.heightCss,
            scale,
          },),
          pixelWidth: width,
          scale,
          scheme: sessionEntry.scheme,
          shape: sessionEntry.shape,
          view: step.view,
        };
      },);
  },);
}

/**
 The images whose pixel width cannot reach the README column's density, which the README must show at a fraction of
 their pixel width instead of the column.

 @returns the images that need an explicit width, with the width they need

 @example
 ```ts
 imagesNeedingDisplayWidth().map(function nameOf(image,) { return image.name; },);
 ```
 */
export function imagesNeedingDisplayWidth(): readonly ExpectedImage[] {
  return expectedImages()
    .filter(function isNarrow(image,): boolean {
      return !isColumnWide({ pixels: image.pixelWidth, },);
    },);
}
