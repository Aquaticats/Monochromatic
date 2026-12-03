/**
 The written list of what the gallery captured: one record per image, with the view, shape, scheme, accent, the pixels
 it holds, the width the README must show it at, its PNG size and, once the AVIF search has run, the settings kept for
 it and the score they reached.

 The list is generated from the capture and the search, never typed by hand, so a reader can check the run against the
 files.

 @example
 ```ts
 import { renderCaptureList, } from './capture-list.ts';

 const markdown = renderCaptureList({ images, shapes, runs, },);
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

/**
 One image as the list records it: what the capture promised and what the files hold.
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
 What the whole run did, for the head of the list.
 */
export type CaptureRunSummary = {
  /**
   The commit the app was built from, as `git rev-parse --short HEAD` prints it.
   */
  readonly commit: string;
  /**
   The compositor the sessions were hosted by, by its version line.
   */
  readonly compositor: string;
  /**
   The images the AVIF search measured, which is how a reader knows whether the list holds AVIF sizes yet.
   */
  readonly avifSearched: boolean;
};

/**
 What one view shows, in a sentence, so the list says what a reader is looking at.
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
 Says how a reader is meant to show one image, in CSS pixels.

 @param image - the image

 @returns one sentence naming the width and whether it needs an attribute

 @example
 ```ts
 readmeWidthSentence({ displayWidthCss: 1012, pixelWidth: 3036, ...rest, },);
 ```
 */
function readmeWidthSentence(image: ListedImage,): string {
  if (image.displayWidthCss >= README_COLUMN_PX)
    return `${String(README_COLUMN_PX,)} CSS px, the README column, which the image fills without a width attribute`;
  return `${String(image.displayWidthCss,)} CSS px, which the README gives the image as its width attribute, because `
    + `the compositor's ceiling scale cannot make ${String(image.pixelWidth,)} pixels fill the column`;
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
 Renders the whole list as Markdown.

 @param images - every image, in the order it was shot

 @param summary - the commit, the compositor and whether the AVIF search ran

 @returns the Markdown document

 @example
 ```ts
 await writeFile('doc/captures.md', renderCaptureList({ images, summary, },),);
 ```
 */
export function renderCaptureList(
  {
    images,
    summary,
  }: {
    readonly images: readonly ListedImage[];
    readonly summary: CaptureRunSummary;
  },
): string {
  /**
   The shapes that appear in the list, in the order of the table, with the sizes they hold.
   */
  const shapes = [...new Set(images.map(function shapeOf(image,) {
    return image.shape;
  },),),];

  /**
   The document's lines, joined at the end.
   */
  const lines: string[] = [
    '# What the desktop gallery captures',
    '',
    'Unapproved and non-final.',
    `Captured from the release build of commit \`${summary.commit}\` in the nested Wayland compositor`
      + ` (${summary.compositor}), headless, with a private appearance portal and a private PipeWire null sink.`,
    `Every image below was written by \`mise run //package/music-player/readme-gallery:gallery\`, which builds the`
      + ' invented library, drives the app, strips each screenshot, and searches the AVIF settings of each capture.',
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
          + ` scale ${String(images.find(function ofShape(image,) {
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
    `The owner's layout answer of 2026-12-02T22:19:09-05:00 shows every view in both colour schemes as two full-size`
      + ` images, stacked, and the narrow windows and phones side by side near true size; the three accents`
      + ` (${ACCENT_ROW.map(function hexOf(accent,) {
        return `#${accent}`;
      },)
        .join(', ',)}) form an accent row.`,
    `The colour scheme of each image is in its name, so a README \`<picture>\` can pick one scheme per reader.`,
    '',
    '## The views',
    '',
    ...VIEWS.filter(function shownIn(view,): boolean {
      return images.some(function isView(image,): boolean {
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
    '## The images',
    '',
  ];

  for (const image of images) {
    lines.push(
      `### \`${image.name}.avif\``,
      '',
      `- View: ${VIEW_DESCRIPTIONS[image.view]}`,
      `- Window shape: ${image.shape}, ${String(image.pixelWidth,)} by ${String(image.pixelHeight,)} pixels`,
      `- Colour scheme: ${image.scheme as Scheme}`,
      `- Accent: ${describeAccent(image.accent,)}`,
      `- README width: ${readmeWidthSentence(image,)}`,
      `- PNG capture: \`${image.name}.png\`, ${String(image.pngBytes,)} bytes`,
      ...image.avifBytes === undefined ? ['- AVIF: the settings search has not run yet',] : [
        `- AVIF: ${String(image.avifBytes,)} bytes, SSIMULACRA 2 ${(image.avifScore ?? 0).toFixed(2,)} at`
          + ` \`${image.avifSettings ?? ''}\``,
      ],
      '',
    );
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
    '- The Android gallery: it is a later round, and `mise run //package/music-player/readme-gallery:capture:desktop`'
      + ' leaves `capture:android` beside it.',
    '- Nothing of the owner\'s D135 to D139 round: it landed on main before this capture ran, so every image shows the'
      + ' merged deck and Settings, including the template editor\'s "None for this track" at `desktop-template-none-two-pane-light`.',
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
