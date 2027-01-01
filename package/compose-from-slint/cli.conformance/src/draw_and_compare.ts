/**
 Draws one example in every variant on both sides, compares their numbers, screen-reader facts and pictures,
 and records each variant's result.
 */

import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  compareVariant,
} from './compare.ts';
import type {
  ComposeResult,
} from './compose.ts';
import {
  mapWithConcurrency,
} from './concurrency.ts';
import type {
  Example,
} from './examples.ts';
import type {
  Options,
} from './options.ts';
import {
  writeFailurePictures,
} from './failure_pictures.ts';
import {
  decodePng,
} from './png.ts';
import {
  measureSlint,
} from './slint.ts';
import type {
  Variant,
} from './variants.ts';
import type {
  SideMeasurement,
} from './measurement.ts';
import {
  variantFailures,
  type VariantDrawing,
} from './variant_check.ts';

/**
 One variant's comparison for the report.
 */
export type ExampleComparison = {
  /**
   Example name.
   */
  readonly example: string;
  /**
   Slint source path for failure lines.
   */
  readonly slintFile: string;
  /**
   Variant name.
   */
  readonly variant: string;
  /**
   Failure lines of this variant.
   */
  readonly failures: readonly string[];
  /**
   Whether the variant passed.
   */
  readonly passed: boolean;
  /**
   Slint's measurement.
   */
  readonly slint: SideMeasurement;
  /**
   Compose's measurement.
   */
  readonly compose: SideMeasurement;
  /**
   Why Slint did not draw this variant, when it threw or never answered.
   */
  readonly slintError?: string;
  /**
   Why Compose did not draw this variant, when it threw.
   */
  readonly composeError?: string;
  /**
   The not-drawn line naming a side whose picture is missing, when a side did not draw.
   */
  readonly notDrawn?: string;
};

/**
 Longest a side may take to draw one variant before the screen counts as not drawing.

 Measured on 2027-01-01: the whole player window took 15,810 ms for Slint to draw in
 `doc/audit/compose-from-slint-the-players-screens-drawn-by-compose-and-by-slint-2027-01-01.md`, so the
 earlier 10,000 ms limit failed it although its picture was drawn. 30,000 ms leaves room for a slower
 rented machine and the 600 ms settle wait the Slint side adds.
 */
const DRAW_LIMIT_MS = 30_000;

/**
 Tells whether a picture is one solid colour, which is an empty drawing.

 @param picture - decoded picture

 @returns whether every pixel has the same colour

 @example
 ```ts
 pictureIsOneColour(picture);
 ```
 */
function pictureIsOneColour(picture: { readonly rgba: Buffer; }): boolean {
  /**
   Channels in one RGBA pixel.
   */
  const channels = 4;
  /**
   Bytes of the picture's pixel buffer.
   */
  const total = picture.rgba
    .length;
  if (total === 0) return true;
  /**
   First pixel's channel values, the colour every other pixel is compared with.
   */
  const first = picture.rgba
    .subarray(
    0,
    channels,
    );
  for (
    let offset = channels;
    offset < total;
    offset += channels
  ) {
    for (let channel = 0; channel < channels; channel += 1) {
      if (picture.rgba[offset + channel] !== first[channel]) return false;
    }
  }
  return true;
}

/**
 One example's drawings, comparisons and timings.
 */
export type ExampleRun = {
  /**
   Time Slint spent drawing.
   */
  readonly slintMs: number;
  /**
   Time spent comparing and writing pictures.
   */
  readonly compareMs: number;
  /**
   Total Compose drawing time.
   */
  readonly composeMs: number;
  /**
   Comparison records in variant order.
   */
  readonly comparisons: readonly ExampleComparison[];
};

/**
 Number of Slint viewers the bench runs at once: enough to hide startup, few enough for a small machine.
 */
const SLINT_CONCURRENCY = 3;

/**
 One variant's drawings and their files, kept for cross-variant checks and failure pictures.
 */
type DrawnVariant = {
  /**
   Slint's drawing of the variant.
   */
  readonly drawing: VariantDrawing;
  /**
   Path of Slint's picture file.
   */
  readonly slintPicturePath: string;
  /**
   Path of Compose's picture file.
   */
  readonly composePicturePath: string;
  /**
   Slint's PNG bytes.
   */
  readonly slintPng: Buffer;
  /**
   Compose's PNG bytes.
   */
  readonly composePng: Buffer;
};

/**
 Draws one example in every variant on both sides, compares them, and records each variant's result.

 @param example - the example to draw and compare

 @param options - output and font paths

 @param variants - variants to draw for this example

 @param compose - Compose's measurements of every case

 @returns the measurement pairs in variant order

 @example
 ```ts
 await drawAndCompareExample({ example, options, planned, compose });
 ```
 */
export async function drawAndCompareExample({
  example,
  options,
  variants,
  compose,
}: {
  readonly example: Example;
  readonly options: Options;
  readonly variants: readonly Variant[];
  readonly compose: { readonly results: ReadonlyMap<string, ComposeResult> };
},): Promise<ExampleRun> {
  /**
   When Slint drawing started.
   */
  const slintStarted = performance.now();
  /**
   Slint measurements for this example's variants, or the reason a variant could not be drawn.
   */
  const slintResults = await mapWithConcurrency({
    items: variants,
    limit: SLINT_CONCURRENCY,
    step: async function drawSlint(variant,) {
      /**
       Picture path for this variant's Slint drawing.
       */
      const picturePath = join(
        options.output,
        'slint',
        example.name,
        `${variant.name}.png`,
      );
      await mkdir(
        dirname(picturePath,),
        { recursive: true, },
      );
      try {
        return await measureSlint({
          example: example.name,
          slintFile: example.slintPath,
          component: example.caseFile
            .component,
          width: example.caseFile
            .width,
          height: example.caseFile
            .height,
          variant,
          workDir: options.output,
          picturePath,
          ...(example.caseFile
            .edition
            === undefined ? {} : { edition: example.caseFile
              .edition, }),
          ...(example.caseFile
            .experimentalFeatures
            === undefined ? {} : { experimentalFeatures: example.caseFile
              .experimentalFeatures, }),
          ...(example.caseFile
            .state
            === undefined ? {} : { state: example.caseFile
              .state, }),
        },);
      } catch (error) {
        return String(error,);
      }
    },
  },);
  /**
   Time Slint spent drawing the example's variants.
   */
  const slintMs = performance.now() - slintStarted;
  /**
   When comparison started.
   */
  const compareStarted = performance.now();
  /**
   Total Compose drawing time read from Compose's measurements.
   */
  const composeTime = { totalMs: 0, };
  /**
   Comparison records for this example's variants.
   */
  const comparisons: ExampleComparison[] = [];
  /**
   Drawings of the variants both sides drew, by variant name.
   */
  const drawnVariants = new Map<string, DrawnVariant>();
  /* oxlint-disable eslint/no-await-in-loop -- variants are compared in fixed order so PASS lines and failure folders follow variant order. */
  for (let index = 0; index < variants.length; index += 1) {
    /**
     Variant being compared.
     */
    const variant = variants[index];
    if (variant === undefined) throw new Error(`no variant at index ${String(index)}`,);
    /**
     Compose's result for this variant.
     */
    const composeResult = compose.results
      .get(`${example.name}/${variant.name}`,);
    /**
     Slint's measurement for this variant, or the reason it could not be drawn.
     */
    const slintAnswer = slintResults[index];
    /**
     Reason Slint gave no measurement for this variant.
     */
    const slintError = ((typeof slintAnswer) === 'string') ? slintAnswer : undefined;
    /**
     Failure lines collected for this variant, including picture differences.
     */
    const failures: string[] = [];
    /**
     The not-drawn line for a missing picture of this variant.
     */
    let notDrawn: string | undefined;
    /**
     Empty measurements standing in when one side did not draw.
     */
    const empty = {
      example: example.name,
      variant: variant.name,
      width: example.caseFile
        .width,
      height: example.caseFile
        .height,
      elements: [],
      elapsedMs: 0,
    };
    /**
     Slint's measurement for this variant.
     */
    const slint: SideMeasurement = ((typeof slintAnswer) === 'string')
      ? empty
      : slintAnswer ?? empty;
    if ((typeof slintAnswer) === 'string') {
      notDrawn = `Slint picture not drawn: ${slintAnswer}`;
    }
    if (composeResult === undefined) {
      throw new Error(`Compose gave no answer for ${example.name} ${variant.name}`,);
    }
    composeTime.totalMs += composeResult.measurement
      .elapsedMs;
    /**
     Reason Compose gave no drawing for this variant.
     */
    const composeError = composeResult.error;
    if (composeError !== undefined) {
      /**
       The Compose side's reason, on the first line of its message.
       */
      const reason = composeError.split('\n',)[0] ?? '';
      notDrawn = notDrawn === undefined
        ? `Compose picture not drawn: ${reason}`
        : `${notDrawn}; Compose picture not drawn: ${reason}`;
    }
    /**
     Comparison of both sides with its failure lines.
     */
    const comparison = (slintError !== undefined) || (composeError !== undefined)
      ? {
        example: example.name,
        slintFile: example.slintDisplayPath,
        variant: variant.name,
        failures: [],
        passed: false,
        slint,
        compose: composeResult.measurement,
      }
      : compareVariant({
        slint,
        compose: composeResult.measurement,
        slintFile: example.slintDisplayPath,
      },);
    if ((slintError === undefined) && (composeError === undefined)) {
      failures.push(...comparison.failures,);
      if (slint.elapsedMs > DRAW_LIMIT_MS) {
        failures.push(`FAIL ${example.slintDisplayPath} element=window variant=${variant.name}: Slint took ${String(Math.round(slint.elapsedMs,))} ms to draw, more than ${String(DRAW_LIMIT_MS)} ms`);
      }
      /**
       Compose's drawing time of this variant.
       */
      const composeElapsedMs = composeResult.measurement
        .elapsedMs;
      if (composeElapsedMs > DRAW_LIMIT_MS) {
        failures.push(`FAIL ${example.slintDisplayPath} element=window variant=${variant.name}: Compose took ${String(Math.round(composeElapsedMs,))} ms to draw, more than ${String(DRAW_LIMIT_MS)} ms`);
      }
      /**
       Picture path for this variant's Slint drawing.
       */
      const slintPicturePath = join(
        options.output,
        'slint',
        example.name,
        `${variant.name}.png`,
      );
      /**
       Slint's picture bytes.
       */
      const slintPng = await readFile(slintPicturePath,);
      /**
       Compose's picture bytes.
       */
      const composePng = await readFile(composeResult.picturePath,);
      /**
       Decoded Slint picture.
       */
      const slintPicture = await decodePng(slintPng,);
      /**
       Decoded Compose picture.
       */
      const composePicture = await decodePng(composePng,);
      if (pictureIsOneColour(slintPicture,)) failures.push(`FAIL ${example.slintDisplayPath} element=window variant=${variant.name}: Slint picture is one solid colour, an empty drawing`);
      if (pictureIsOneColour(composePicture,)) failures.push(`FAIL ${example.slintDisplayPath} element=window variant=${variant.name}: Compose picture is one solid colour, an empty drawing`);
      if ((slintPicture.width !== composePicture.width) || (slintPicture.height !== composePicture.height)) {
        failures.push(
          `FAIL ${example.slintDisplayPath} element=window variant=${variant.name}: Slint picture is ${String(slintPicture.width)}x${String(slintPicture.height)}; Compose picture is ${String(composePicture.width)}x${String(composePicture.height)}; picture sizes differ`,
        );
      }
      drawnVariants.set(
        variant.name,
        {
          drawing: {
            variant,
            slint,
            compose: composeResult.measurement,
            slintPicture,
            composePicture,
          },
          slintPicturePath,
          composePicturePath: composeResult.picturePath,
          slintPng,
          composePng,
        },
      );
    }
    comparisons.push({
      ...comparison,
      failures,
      passed: failures.length === 0 && notDrawn === undefined,
      ...(slintError === undefined ? {} : { slintError, }),
      ...(composeError === undefined ? {} : { composeError, }),
      ...(notDrawn === undefined ? {} : { notDrawn, }),
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   Variant failures that come from comparing variants against each other, keyed by variant name.
   */
  const extraFailures = variantFailures({
    slintFile: example.slintDisplayPath,
    drawings: [...drawnVariants.values(),]
      .map(function drawingOf(drawn,) {
        return drawn.drawing;
      },),
  },);
  /* oxlint-disable eslint/no-await-in-loop -- failures print and write their pictures in variant order. */
  for (let index = 0; index < comparisons.length; index += 1) {
    /**
     Comparison being finalized.
     */
    const comparison = comparisons[index];
    if (comparison === undefined) throw new Error(`no comparison at index ${String(index)}`,);
    /**
     Every failure line of this variant, including the cross-variant ones.
     */
    const failures = [
      ...comparison.failures,
      ...(extraFailures.get(comparison.variant,) ?? []),
    ];
    if (comparison.notDrawn !== undefined) {
      console.log(`NOT DRAWN ${comparison.slintFile} variant=${comparison.variant}: ${comparison.notDrawn}`,);
    }
    if (failures.length === 0 && comparison.notDrawn === undefined) {
      console.log(`PASS ${example.name} ${comparison.variant}`,);
    } else {
      for (const line of failures) console.log(line,);
      /**
       Pictures kept for this variant, when both sides drew it.
       */
      const drawn = drawnVariants.get(comparison.variant,);
      if (drawn !== undefined) {
        /**
         Both sides' decoded pictures of this drawn variant.
         */
        const { drawing } = drawn;
        await writeFailurePictures({
          output: options.output,
          example: example.name,
          variant: comparison.variant,
          slintPicturePath: drawn.slintPicturePath,
          composePicturePath: drawn.composePicturePath,
          slintPng: drawn.slintPng,
          slintPicture: drawing.slintPicture,
          composePicture: drawing.composePicture,
        },);
      }
    }
    comparisons[index] = {
      ...comparison,
      failures,
      passed: failures.length === 0 && comparison.notDrawn === undefined,
    };
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   Time spent comparing and writing failure pictures for this example.
   */
  const compareMs = performance.now() - compareStarted;
  return {
    slintMs,
    compareMs,
    composeMs: composeTime.totalMs,
    comparisons,
  };
}
