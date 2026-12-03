/**
 The written list of what the gallery captured: one record per image, with the view, the shape or setup, the colour
 scheme, the accent, the pixels it holds, the width the README must show it at, its PNG size and, once the AVIF search
 has run, the settings kept for it and the score they reached.

 The list is generated from the two captures and the search, never typed by hand, so a reader can check the run against
 the files. The desktop half and the Android half are two sections of one document, because the README shows them
 side by side.

 @example
 ```ts
 import { renderCaptureList, } from './capture-list.ts';

 const markdown = renderCaptureList({ desktop: { images, summary }, android: { images, summary }, },);
 ```

 @packageDocumentation
 */

import {
  ACCENT_ROW,
  DEFAULT_ACCENT,
  README_COLUMN_PX,
  type Scheme,
  VIEWS,
  type ViewName,
} from './capture-plan.ts';
import type { ExpectedImage, } from './capture-sessions.ts';
import {
  SHAPES,
  type ShapeName,
} from './window-shapes.ts';
import type { AndroidImage, } from './android/sessions.ts';
import {
  ANDROID_SETUPS,
  SETUPS,
  type AndroidSetupName,
} from './android/setups.ts';
import type { AndroidViewName, } from './android/steps.ts';

/**
 One desktop image as the list records it: what the capture promised and what the files hold.
 */
export type ListedImage = ExpectedImage & {
  /**
   Bytes of the AVIF written for it, or absent while the search has not run.
   */
  readonly avifBytes?: number;
  /**
   Settings the search kept, as `settingsName` spells them, or absent while the search has not run.
   */
  readonly avifSettings?: string;
  /**
   SSIMULACRA 2 the kept settings reached, or absent while the search has not run.
   */
  readonly avifScore?: number;
  /**
   Bytes of the stripped PNG capture.
   */
  readonly pngBytes: number;
};

/**
 One Android image as the list records it: what the capture promised, the rectangle the platform's own insets made, and
 what the files hold.
 */
export type ListedAndroidImage = AndroidImage & {
  readonly avifBytes?: number;
  readonly avifSettings?: string;
  readonly avifScore?: number;
  /**
   The crop geometry the file was cut with, `<width>x<height>+<x>+<y>`.
   */
  readonly crop: string;
  /**
   The width the README must show the image at, in CSS pixels.
   */
  readonly displayWidthCss: number;
  /**
   Bytes of the stripped PNG capture.
   */
  readonly pngBytes: number;
  /**
   The file's height in pixels, after the crop.
   */
  readonly pixelHeight: number;
  /**
   The file's width in pixels, after the crop.
   */
  readonly pixelWidth: number;
};

/**
 What one platform's run did, for the head of its section.
 */
export type CaptureRunSummary = {
  /**
   The images the AVIF search measured, which is how a reader knows whether the list holds AVIF sizes yet.
   */
  readonly avifSearched: boolean;
  /**
   The commit the app was built from, as `git rev-parse --short HEAD` prints it.
   */
  readonly commit: string;
  /**
   The compositor the desktop sessions were hosted by, or the emulators the Android sessions drove, by the version
   line each printed. Absent when the platform's own command did not record one.
   */
  readonly host?: string;
};

/**
 One platform's half of the list.
 */
export type CaptureSection<Image> = {
  readonly images: readonly Image[];
  readonly summary: CaptureRunSummary;
};

/**
 What one desktop view shows, in a sentence, so the list says what a reader is looking at.
 */
const VIEW_DESCRIPTIONS: Readonly<Record<ViewName, string>> = {
  library: 'the two-pane library with a track playing, its rows carrying their lengths and true peaks',
  search: 'the Search page over a query that matches several invented titles and folders',
  settings: 'the Settings page, with its templates, the Auto-play on select switch and the Text size group',
  menu: 'the track menu opened from the keyboard',
  hints: 'the key hint badges, held visible with Ctrl down',
  empty: 'the first-run pane of a library that holds nothing',
  player: 'the player with a track playing and its seek position moved',
  folders: 'the folder picker of the narrow window, open over the track list',
  'template-none':
    'the template editor over a library of loose files only, where the example track sits in no folder (D137)',
};

/**
 What one Android view shows, in a sentence.
 */
const ANDROID_VIEW_DESCRIPTIONS: Readonly<Record<AndroidViewName, string>> = {
  library: 'the cover library with a track playing, its rows carrying their lengths and true peaks',
  folders: 'the folder picker of the cover layout, open over the track list',
  menu: 'the track menu opened from the keyboard',
  search: 'the Search page over a query that matches several invented titles and folders',
  settings: 'the Settings page, with its templates, the Auto-play on select switch and the Licenses row',
  'template-none':
    'the template editor over a library of loose files only, where the example track sits in no folder (D137)',
  empty: 'the first-run pane of a device whose music permission is refused',
  player: 'the playing library and its deck, with the seek position moved',
};

/**
 Says how a reader is meant to show one image, in CSS pixels.

 @param displayWidthCss - the width the README gives the image

 @param pixelWidth - the image's own width

 @param why - what the platform answered when it cannot fill the column

 @returns one sentence naming the width and whether it needs an attribute

 @example
 ```ts
 readmeWidthSentence({ displayWidthCss: 1012, pixelWidth: 3036, why: 'the compositor ceiling', },);
 ```
 */
function readmeWidthSentence(
  {
    displayWidthCss,
    pixelWidth,
    why,
  }: {
    readonly displayWidthCss: number;
    readonly pixelWidth: number;
    readonly why: string;
  },
): string {
  if (displayWidthCss >= README_COLUMN_PX)
    return `${String(README_COLUMN_PX,)} CSS px, the README column, which the image fills without a width attribute`;
  return `${String(displayWidthCss,)} CSS px, which the README gives the image as its width attribute, because ${
    String(pixelWidth,)
  } pixels cannot fill the column: ${why}`;
}

/**
 Says which accent an image was captured with.

 @param accent - six hexadecimal digits

 @returns the hex colour and, for the colours of the accent row, how the row uses it

 @example
 ```ts
 describeAccent('2563EB',);
 ```
 */
function describeAccent(accent: string,): string {
  /**
   Where the colour stands in the accent row, or -1 when it is not one of the three.
   */
  const place = (ACCENT_ROW as readonly string[]).indexOf(accent,);
  /**
   Whether this is the accent every other image uses.
   */
  const isDefault = accent === DEFAULT_ACCENT;
  return `#${accent}${isDefault ? ' (the gallery default)' : ''}${
    place === (-1) ? '' : `, place ${String(place + 1,)} of the accent row`
  }`;
}

/**
 The line that states what one image's AVIF search found, or that it has not run.

 @param avifBytes - the AVIF's size, when the search has run

 @param avifScore - the score it reached

 @param avifSettings - the settings kept

 @returns the list line

 @example
 ```ts
 avifLine({ avifBytes: 400, avifScore: 91.5, avifSettings: 'lossless', },);
 ```
 */
function avifLine(
  {
    avifBytes,
    avifScore,
    avifSettings,
  }: {
    readonly avifBytes?: number;
    readonly avifScore?: number;
    readonly avifSettings?: string;
  },
): string {
  if (avifBytes === undefined)
    return '- AVIF: the settings search has not run yet';
  return `- AVIF: ${String(avifBytes,)} bytes, SSIMULACRA 2 ${(avifScore ?? 0).toFixed(2,)} at \`${
    avifSettings ?? ''
  }\``;
}

/**
 Renders the whole list as Markdown.

 @param desktop - the desktop half, absent when only the Android capture ran

 @param android - the Android half, absent when only the desktop capture ran

 @returns the Markdown document

 @example
 ```ts
 await writeFile('doc/captures.md', renderCaptureList({ desktop, android, },),);
 ```
 */
export function renderCaptureList(
  {
    desktop,
    android,
  }: {
    readonly android?: CaptureSection<ListedAndroidImage>;
    readonly desktop?: CaptureSection<ListedImage>;
  },
): string {
  /**
   The shapes that appear in the desktop half, in the table's order.
   */
  const shapes = [...new Set((desktop?.images ?? []).map(function shapeOf(image,) {
    return image.shape;
  },),),];
  /**
   The setups that appear in the Android half, in the table's order.
   */
  const setups = ANDROID_SETUPS.filter(function isShown(setup,): boolean {
    return (android?.images ?? []).some(function ofSetup(image,): boolean {
      return image.setup === setup;
    },);
  },);

  /**
   The document's lines, joined at the end.
   */
  const lines: string[] = [
    '# What the gallery captures',
    '',
    'Unapproved and non-final.',
  ];
  if (desktop !== undefined) {
    lines.push(
      `Captured from the release build of commit \`${desktop.summary
        .commit}\` in the nested Wayland compositor`
        + ` (${desktop.summary
          .host
          ?? 'unknown'}), headless, with a private appearance portal and a private PipeWire`
        + ' null sink.',
      'Every desktop image below was written by `mise run //package/music-player/readme-gallery:capture:desktop`,'
        + ' which builds the invented library, drives the app, strips each screenshot, and searches the AVIF settings'
        + ' of each capture.',
      '',
      '## The window shapes',
      '',
      ...shapes.flatMap(function shapeLines(shape,) {
        return [
          `### ${shape}`,
          '',
          `${String(SHAPES[shape]
            .widthCss,)} by ${String(SHAPES[shape]
              .heightCss,)} logical pixels, captured at`
            + ` scale ${String(desktop.images
              .find(function ofShape(image,) {
              return image.shape === shape;
            },)
              ?.scale
              ?? 0,)}.`,
          '',
          SHAPES[shape]
            .why,
          '',
        ];
      },),
      '## How the gallery is laid out',
      '',
      `The owner's layout answer of 2026-12-02T22:19:09-05:00 shows every view in both colour schemes as two`
        + ` full-size images, stacked, and the narrow windows and phones side by side near true size; the three accents`
        + ` (${ACCENT_ROW.map(function hexOf(accent,) {
          return `#${accent}`;
        },)
          .join(', ',)}) form an accent row.`,
      'The colour scheme of each image is in its name, so a README `<picture>` can pick one scheme per reader.',
      '',
    );
  }
  if (android !== undefined) {
    lines.push(
      `Captured from the debug build of commit \`${android.summary
        .commit}\` on an Android emulator`
        + ` (${android.summary
          .host
          ?? 'unknown'}), headful on the host GPU, from a private copy-on-write copy of the`
        + ' owned Pixel 9 Pro Fold AVD and a 360 dp phone AVD made from the installed system image.',
      'Every Android image below was written by `mise run //package/music-player/readme-gallery:capture:android`,'
        + ' which pushes the invented library into the emulator, rescans MediaStore, drives the app over adb, crops'
        + ' the status bar, the display cutout and the navigation bar away, and strips each capture.',
      '',
      '## The Android setups',
      '',
      ...setups.flatMap(function setupLines(setup,) {
        /**
         The setup's own entry, which names its size and why the README shows it.
         */
        const own = SETUPS[setup];
        return [
          `### ${setup}`,
          '',
          `${String(own.widthPx,)} by ${String(own.heightPx,)} pixels on the ${own.device} emulator's ${own.display}`
            + ' display.',
          '',
          own.why,
          '',
        ];
      },),
    );
  }
  lines.push(
    '## The views',
    '',
    ...VIEWS.filter(function shownIn(view,): boolean {
      return (desktop?.images ?? []).some(function isView(image,): boolean {
        return image.view === view;
      },);
    },)
      .flatMap(function viewLines(view,) {
        return [
          `### ${view}`,
          '',
          VIEW_DESCRIPTIONS[view],
          '',
        ];
      },),
    ...(Object.keys(ANDROID_VIEW_DESCRIPTIONS,) as AndroidViewName[])
      .filter(function shownOnAndroid(view,): boolean {
        return (android?.images ?? []).some(function isView(image,): boolean {
          return image.view === view;
        },);
      },)
      .flatMap(function viewLines(view,) {
        return [
          `### ${view} (Android)`,
          '',
          ANDROID_VIEW_DESCRIPTIONS[view],
          '',
        ];
      },),
  );

  if (desktop !== undefined) {
    lines.push(
      '## The desktop images',
      '',
    );
  }
  for (const image of desktop?.images ?? []) {
    lines.push(
      `### \`${image.name}.avif\``,
      '',
      `- View: ${VIEW_DESCRIPTIONS[image.view as ViewName]}`,
      `- Window shape: ${image.shape}, ${String(image.pixelWidth,)} by ${String(image.pixelHeight,)} pixels`,
      `- Colour scheme: ${image.scheme as Scheme}`,
      `- Accent: ${describeAccent(image.accent,)}`,
      `- README width: ${
        readmeWidthSentence({
          displayWidthCss: image.displayWidthCss,
          pixelWidth: image.pixelWidth,
          why: "the compositor's ceiling scale cannot make it fill the column",
        },)
      }`,
      `- PNG capture: \`${image.name}.png\`, ${String(image.pngBytes,)} bytes`,
      avifLine(image,),
      '',
    );
  }

  if (android !== undefined) {
    lines.push(
      '## The Android images',
      '',
    );
    for (const image of android.images) {
      lines.push(
        `### \`${image.name}.avif\``,
        '',
        `- View: ${ANDROID_VIEW_DESCRIPTIONS[image.view as AndroidViewName]}`,
        `- Setup: ${image.setup}, ${String(image.displayWidthPx,)} by ${String(image.displayHeightPx,)} pixels`,
        `- Colour scheme: ${image.scheme as Scheme}`,
        `- Crop: \`${image.crop}\`, which removes the status bar, the display cutout and the navigation bar`,
        `- README width: ${
          readmeWidthSentence({
            displayWidthCss: image.displayWidthCss,
            pixelWidth: image.pixelWidth,
            why: 'no Android display is 3036 pixels across',
          },)
        }`,
        `- PNG capture: \`${image.name}.png\`, ${String(image.pngBytes,)} bytes`,
        avifLine(image,),
        '',
      );
    }
  }

  lines.push(
    '## What the AVIF settings mean',
    '',
    `The owner's rule of 2026-12-02 keeps, for each image, the settings of the smallest file that scores at least 90 in`
      + ' SSIMULACRA 2 against the PNG capture. The settings searched are `avifenc`\'s quality, speed, chroma'
      + ' subsampling and codec tuning, plus its lossless setting.',
    'The search walks a quality ladder at one reference cell and stops at the first quality that holds the threshold;'
      + ' it widens to the other speeds, subsamplings and tunings only when a lossy setting qualified, and it always'
      + ' measures the lossless setting as its fallback.',
    '',
    '## What is not here',
    '',
  );
  if (android !== undefined) {
    lines.push(
      '- The Fold half-opened in tabletop posture: E3 (the tabletop layout) is not on main, so those views wait for'
        + ' it. `mise run //package/music-player/readme-gallery:capture:android` shoots them once the app it installs'
        + ` logs \`tabletopBand=\`.`,
    );
  }
  lines.push(
    "- The Android app's feedback messages and its trash flow, which neither half of the gallery shows.",
    '- Nothing of the owner\'s D135 to D139 round: it landed on main before the desktop capture ran, so every desktop'
      + ' image shows the merged deck and Settings, including the template editor\'s "None for this track" at'
      + ' `desktop-template-none-two-pane-light`.',
    '- The desktop title bar, the taskbar progress and the loading indicators, which the nested compositor does not'
      + ' draw or which do not last long enough for a stable frame.',
    '',
  );
  return lines.join('\n',);
}

/**
 The name of one shape as the list heads it.

 @param shape - the shape's name

 @returns the name, unchanged, so a reader can search for it

 @example
 ```ts
 shapeHeading('two-pane',); // 'two-pane'
 ```
 */
export function shapeHeading(shape: ShapeName,): string {
  return shape;
}

/**
 The name of one Android setup as the list heads it.

 @param setup - the setup's name

 @returns the name, unchanged, so a reader can search for it

 @example
 ```ts
 setupHeading('fold-cover',); // 'fold-cover'
 ```
 */
export function setupHeading(setup: AndroidSetupName,): string {
  return setup;
}
