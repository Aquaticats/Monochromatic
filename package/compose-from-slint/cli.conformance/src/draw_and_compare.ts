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
};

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
   Slint measurements for this example's variants.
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
          .state
          === undefined ? {} : { state: example.caseFile
            .state, }),
      },);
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
  /* oxlint-disable eslint/no-await-in-loop -- variants are compared in fixed order so PASS lines and failure folders follow variant order. */
  for (let index = 0; index < variants.length; index += 1) {
    /**
     Variant being compared.
     */
    const variant = variants[index];
    if (variant === undefined) throw new Error(`no variant at index ${String(index)}`,);
    /**
     Slint's measurement for this variant.
     */
    const slint = slintResults[index];
    if (slint === undefined) throw new Error(`Slint gave no answer for ${example.name} ${variant.name}`,);
    /**
     Compose's result for this variant.
     */
    const composeResult = compose.results
      .get(`${example.name}/${variant.name}`,);
    if (composeResult === undefined) {
      throw new Error(`Compose gave no answer for ${example.name} ${variant.name}`,);
    }
    composeTime.totalMs += composeResult.measurement
      .elapsedMs;
    /**
     Comparison of both sides with its failure lines.
     */
    const comparison = compareVariant({
      slint,
      compose: composeResult.measurement,
      slintFile: example.slintDisplayPath,
    },);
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
     Failure lines collected for this variant, including picture differences.
     */
    const failures = [...comparison.failures,];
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
    if ((slintPicture.width !== composePicture.width) || (slintPicture.height !== composePicture.height)) {
      failures.push(
        `FAIL ${example.slintDisplayPath} element=window variant=${variant.name}: Slint picture is ${String(slintPicture.width)}x${String(slintPicture.height)}; Compose picture is ${String(composePicture.width)}x${String(composePicture.height)}; picture sizes differ`,
      );
    }
    if (failures.length === 0) {
      console.log(`PASS ${example.name} ${variant.name}`,);
    } else {
      for (const line of failures) console.log(line,);
      await writeFailurePictures({
        output: options.output,
        example: example.name,
        variant: variant.name,
        slintPicturePath,
        composePicturePath: composeResult.picturePath,
        slintPng,
        slintPicture,
        composePicture,
      },);
    }
    comparisons.push({
      ...comparison,
      failures,
      passed: failures.length === 0,
    },);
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
