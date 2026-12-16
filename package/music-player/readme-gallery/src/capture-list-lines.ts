/**
 The sentences one image's list entry is made of: the width the README must give it, the accent it was captured with,
 and what the AVIF search found for it.

 They are pure strings, kept apart from the document that arranges them, so the list's own file stays readable.

 @example
 ```ts
 import { readmeWidthSentence, } from './capture-list-lines.ts';

 readmeWidthSentence({ displayWidthCss: 443, pixelWidth: 1329, why: 'no scale fits' },);
 ```

 @packageDocumentation
 */

import {
  ACCENT_ROW,
  DEFAULT_ACCENT,
  README_COLUMN_PX,
} from './capture-plan.ts';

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
export function readmeWidthSentence(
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
export function describeAccent(accent: string,): string {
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
export function avifLine(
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
