/**
 The settings of one AVIF candidate, and the names and comparisons the search and its records read them by.

 This module is the vocabulary of the search: the four axes `avifenc` offers, the candidate's own record, the command
 line one candidate is encoded with, and the choice of which measured candidate is kept.

 @example
 ```ts
 import { avifencArguments, settingsName, } from './avif-settings.ts';

 settingsName({ kind: 'lossy', quality: 80, speed: 6, chroma: '444', tuning: 'ssim', },); // 'q80 s6 444 ssim'
 ```

 @packageDocumentation
 */

import { nonNullishOrThrow, } from '@monochromatic-dev/or-throw-core/ts';

import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

/**
 The score below which a candidate is not kept. SSIMULACRA 2 runs from 0 to 100; the owner set this bar to 85 on
 2026-12-03T21:00:36-05:00, in place of the 90 of 2026-12-02T20:48:41-05:00.
 */
export const SSIMULACRA2_THRESHOLD = 85;

/**
 Chroma subsampling the encoder offers, as `avifenc -y` spells it.
 */
export type ChromaSubsampling = '420' | '422' | '444';

/**
 Distortion metric the AV1 encoder tunes for, as `-a c:tune=` spells it.
 */
export type Tuning = 'iq' | 'psnr' | 'ssim';

/**
 The settings of one candidate file.

 A lossy candidate names all four searched axes; the lossless candidate names none, because `--lossless` sets every
 default itself and warns when a setting would make the file lossy.
 */
export type AvifSettings = {
  readonly chroma: ChromaSubsampling;
  readonly kind: 'lossy';
  /**
   Encoder quality, 0 to 100, where 100 is lossless in name only (`--lossless` is the setting that is lossless).
   */
  readonly quality: number;
  /**
   Encoder speed, 0 (slowest) to 10 (fastest).
   */
  readonly speed: number;
  readonly tuning: Tuning;
} | {
  readonly kind: 'lossless';
};

/* oxlint-disable eslint/no-magic-numbers -- The ladder's values are the encoder's own quality scale, one entry per
   step the search walks; naming each as a constant would say `FORTY = 40` and hide the ladder's shape. */
/**
 The qualities the first phase walks, cheapest first. The step is coarse at the cheap end, where a capture of flat
 panels sits, and fine near the top of the scale, where each step of quality costs the most bytes.
 */
export const QUALITY_LADDER: readonly number[] = [
  40,
  50,
  60,
  70,
  80,
  88,
  94,
  98,
];
/* oxlint-enable eslint/no-magic-numbers */

/**
 A lossy candidate without its quality rung: the reference cell and the widening cells share this shape.
 */
export type LossyCell = {
  readonly chroma: ChromaSubsampling;
  readonly speed: number;
  readonly tuning: Tuning;
};

/**
 The cell the first phase uses. 4:4:4 at the encoder's default speed, tuned for SSIM, is the cell that keeps the chroma
 of coloured text, which is what a capture of an app mostly holds.
 */
export const REFERENCE_CELL: LossyCell = {
  chroma: '444',
  speed: 6,
  tuning: 'ssim',
};

/**
 The non-reference cells the second phase measures at the quality the first phase found.

 Measured across 100 captures on 2026-12-04 (`target/gallery/avif-measurements.json`) and 108 captures on 2026-12-18
 (`doc/captures.md`): every single winner used speed 6 and either `REFERENCE_CELL` (`s6 444 ssim`: 45 + 50 wins) or one
 of these three cells (`s6 422 ssim`: 27 + 24, `s6 420 ssim`: 17 + 19, `s6 420 iq`: 11 + 15).
 Every speed 10 cell (0 wins, best file 1.372x larger), every `psnr` cell (0 wins, best 1.054x larger),
 `s6 422 iq` (0 wins, best 1.004x larger) and `s6 444 iq` (0 wins, best 1.010x larger) were permanently culled.
 */
export const WIDENING_CELLS: readonly LossyCell[] = [
  {
    chroma: '422',
    speed: 6,
    tuning: 'ssim',
  },
  {
    chroma: '420',
    speed: 6,
    tuning: 'ssim',
  },
  {
    chroma: '420',
    speed: 6,
    tuning: 'iq',
  },
];

/**
 The lossless setting, which every image measures as its fallback.
 */
export const LOSSLESS: AvifSettings = { kind: 'lossless', };

/**
 One measured candidate: what it was encoded with, how big the file is, and what it scored.
 */
export type Measurement = {
  readonly bytes: number;
  readonly score: number;
  readonly settings: AvifSettings;
};

/**
 Names one candidate in a log line or a record.

 @param settings - the candidate's settings

 @returns a word that says every axis the candidate set

 @example
 ```ts
 settingsName({ kind: 'lossy', quality: 80, speed: 6, chroma: '444', tuning: 'ssim', },); // 'q80 s6 444 ssim'
 ```
 */
export function settingsName(settings: AvifSettings,): string {
  if (settings.kind === 'lossless')
    return 'lossless';
  return `q${String(settings.quality,)} s${String(settings.speed,)} ${settings.chroma} ${settings.tuning}`;
}

/**
 The `avifenc` argument vector of one candidate.

 The two metadata options are explicit so the encoder never carries the input's Exif or XMP into a published file: a
 capture holds only the app window, and its metadata is stripped before it is committed.

 @param settings - the candidate's settings

 @param input - PNG capture to encode

 @param output - AVIF file to write

 @returns the arguments, in order

 @example
 ```ts
 const args = avifencArguments({ settings: LOSSLESS, input: 'in.png', output: 'out.avif', },);
 ```
 */
export function avifencArguments(
  {
    settings,
    input,
    output,
  }: {
    readonly input: string;
    readonly output: string;
    readonly settings: AvifSettings;
  },
): readonly string[] {
  /**
   The options every candidate carries.
   */
  const common = [
    '--ignore-exif',
    '--ignore-xmp',
    '--ignore-icc',
  ];
  if (settings.kind === 'lossless')
    return [
      ...common,
      '--lossless',
      input,
      output,
    ];
  return [
    ...common,
    '--speed',
    String(settings.speed,),
    '--qcolor',
    String(settings.quality,),
    '--yuv',
    settings.chroma,
    '--advanced',
    `c:tune=${settings.tuning}`,
    input,
    output,
  ];
}

/**
 The smallest measured candidate that scores at least the threshold.

 @param measurements - every candidate measured for one capture

 @param threshold - the score a candidate must reach

 @returns the candidate to keep

 @throws CheckFailureError when no measured candidate reaches the threshold

 @example
 ```ts
 chooseSettings({ measurements, threshold: SSIMULACRA2_THRESHOLD, },);
 ```
 */
export function chooseSettings(
  {
    measurements,
    threshold = SSIMULACRA2_THRESHOLD,
  }: {
    readonly measurements: readonly Measurement[];
    readonly threshold?: number;
  },
): Measurement {
  /**
   The candidates that hold the threshold.
   */
  const qualifying = measurements.filter(function holds(measurement,): boolean {
    return measurement.score >= threshold;
  },);
  if (qualifying.length === 0) {
    /**
     The best score any candidate reached, for the message.
     */
    const best = bestOf(measurements,);
    throw new CheckFailureError(
      `no candidate scored at least ${String(threshold,)}: the best was ${settingsName(best.settings,)} at ${
        best.score
          .toFixed(2,)
      }`,
    );
  }
  return qualifying.reduce(function smaller(
    smallest,
    measurement,
  ) {
    return measurement.bytes < smallest.bytes ? measurement : smallest;
  },);
}

/**
 The file a capture's AVIF is published as, from the capture's own name.

 @param pngName - file name of the PNG capture, without its extension

 @returns the AVIF file name

 @example
 ```ts
 avifFileName('desktop-library-two-pane-light',); // 'desktop-library-two-pane-light.avif'
 ```
 */
export function avifFileName(pngName: string,): string {
  return `${pngName}.avif`;
}

/**
 The measurement a report keeps, as one line a reader can compare.

 @param measurement - a measured candidate

 @returns the settings, the size and the score

 @example
 ```ts
 describeMeasurement({ settings: LOSSLESS, bytes: 576022, score: 100, },);
 ```
 */
export function describeMeasurement(measurement: Measurement,): string {
  return `${settingsName(measurement.settings,)}: ${String(measurement.bytes,)} bytes, SSIMULACRA 2 ${
    measurement.score
      .toFixed(2,)
  }`;
}

/**
 The best-scoring candidate of a list, which a refusal message names.

 @param measurements - measured candidates

 @returns the one with the highest score

 @throws CheckFailureError when nothing was measured

 @example
 ```ts
 bestOf(measurements,);
 ```
 */
export function bestOf(measurements: readonly Measurement[],): Measurement {
  /**
   The first candidate, which the search always measures before it compares any.
   */
  const [first, ...rest] = measurements;
  /**
   The candidate to start the comparison from.
   */
  const start = nonNullishOrThrow(first,);
  return rest.reduce(
    function higher(
      highest,
      measurement,
    ) {
      return measurement.score > highest.score ? measurement : highest;
    },
    start,
  );
}
