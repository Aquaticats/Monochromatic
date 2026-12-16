/**
 Searching the AVIF settings of one captured PNG: the smallest file that still scores at least the owner's bar
 (`SSIMULACRA2_THRESHOLD`) in SSIMULACRA 2.

 The owner's rule of 2026-12-02 is literal: every candidate is encoded with `avifenc`, decoded back with `avifdec`,
 scored against the PNG capture with `ssimulacra2_rs`, and the settings kept are those of the **smallest** file that
 scores at least the threshold. The four axes searched are the encoder's own: quality (`-q`), speed (`-s`), chroma
 subsampling (`-y`) and the codec's tuning (`-a c:tune=`), plus the lossless setting, because on a capture drawn at
 three device pixels per CSS pixel a lossy setting can stop short of the bar (measured on 2026-12-03, when the bar was
 90: a 3000 by 2400 two-pane capture scored 88.75 at every lossy setting from quality 40 to quality 100, 4:4:4
 included, and exactly 100 when lossless; a JPEG at quality 100 of the same image scores 88.36, so the ceiling belongs
 to the metric on crisp text, not to AVIF).

 The search is bounded and ordered, so one image costs a handful of encodes rather than a full grid:

 1. the quality ladder is walked from the cheap end at one reference cell, and stops at the first quality that scores
    at least the threshold, because bytes grow with quality,
 2. only when a lossy setting qualified does the search widen to the other speeds, subsamplings and tunings at that
    quality, and keep the cell whose file is smallest,
 3. the lossless setting is measured as the fallback that exists when nothing lossy qualifies.

 @example
 ```ts
 import { searchSettings, } from './avif-search.ts';

 const report = await searchSettings({ input: 'capture.png', output: 'capture.avif', workRoot: '/work/avif', },);
 report.chosen.settings; // { kind: 'lossless' }
 ```

 @packageDocumentation
 */

import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import { runCommand, } from '@monochromatic-dev/music-player-desktop-e2e/ts/command.ts';
import { CheckFailureError, } from '@monochromatic-dev/music-player-desktop-e2e/ts/errors.ts';

import {
  AVIFENC_TIMEOUT_MS,
  type AvifTools,
  DEFAULT_AVIF_TOOLS,
  measureCandidate,
} from './avif-measure.ts';
import {
  avifencArguments,
  type AvifSettings,
  type ChromaSubsampling,
  chooseSettings,
  LOSSLESS,
  type Measurement,
  OTHER_CHROMA,
  OTHER_SPEEDS,
  OTHER_TUNINGS,
  QUALITY_LADDER,
  REFERENCE_CELL,
  SSIMULACRA2_THRESHOLD,
  settingsName,
  type Tuning,
} from './avif-settings.ts';

/**
 Every candidate the search measures for one capture, in the order it measures them: the quality ladder at the
 reference cell first, then the lossless fallback.

 The second phase's cells are not in this list: they are measured only for a capture whose reference cell qualified,
 and `searchSettings` decides that.

 @param thresholdReached - whether a lossy candidate has already reached the threshold; when true the ladder stops
 being walked, because a larger quality only writes a larger file

 @returns the candidates, in order

 @example
 ```ts
 firstPhaseCandidates({ thresholdReached: false, },).length; // QUALITY_LADDER.length + 1
 ```
 */
export function firstPhaseCandidates({ thresholdReached, }: { readonly thresholdReached: boolean },): readonly AvifSettings[] {
  return [
    ...thresholdReached
      ? []
      : QUALITY_LADDER.map(function cell(quality,) {
        return {
          kind: 'lossy' as const,
          quality,
          ...REFERENCE_CELL,
        };
      },),
    LOSSLESS,
  ];
}

/**
 The cells the second phase measures at one quality: every combination of the other speeds, subsamplings and tunings,
 less the reference cell itself.

 @param quality - the quality the first phase found

 @returns the candidates, in order

 @example
 ```ts
 secondPhaseCandidates(60,).length; // OTHER_SPEEDS.length * OTHER_CHROMA.length * OTHER_TUNINGS.length - 1
 ```
 */
export function secondPhaseCandidates(quality: number,): readonly AvifSettings[] {
  /**
   Every speed the phase measures, starting with the reference cell's.
   */
  const speeds: readonly number[] = [
    REFERENCE_CELL.speed,
    ...OTHER_SPEEDS,
  ];
  /**
   Every subsampling the phase measures, starting with the reference cell's.
   */
  const chromas: readonly ChromaSubsampling[] = [
    REFERENCE_CELL.chroma,
    ...OTHER_CHROMA,
  ];
  /**
   Every tuning the phase measures, starting with the reference cell's.
   */
  const tunings: readonly Tuning[] = [
    REFERENCE_CELL.tuning,
    ...OTHER_TUNINGS,
  ];
  /**
   The name of the reference cell, which this phase does not measure again.
   */
  const referenceName = settingsName({
    kind: 'lossy',
    quality,
    ...REFERENCE_CELL,
  },);
  /**
   Every cell, in a fixed order.
   */
  const cells: readonly AvifSettings[] = speeds.flatMap(function ofSpeed(speed,) {
    return chromas.flatMap(function ofChroma(chroma,) {
      return tunings.map(function ofTuning(tuning,): AvifSettings {
        return {
          chroma,
          kind: 'lossy',
          quality,
          speed,
          tuning,
        };
      },);
    },);
  },);
  return cells.filter(function isNotReference(cell,): boolean {
    return settingsName(cell,) !== referenceName;
  },);
}

/**
 What one capture's search found: every candidate measured, and the one kept.
 */
export type SearchReport = {
  readonly chosen: Measurement;
  readonly measurements: readonly Measurement[];
};

/**
 Searches the AVIF settings of one capture and writes the chosen file.

 @param input - PNG capture to encode

 @param output - AVIF file the chosen settings are written to

 @param workRoot - directory the candidates of this search are written in, and removed from when the search ends; the
 caller owns it, because no scratch of this package may go in a folder the run does not own

 @param tools - the programs to run

 @param threshold - the score a candidate must reach

 @returns every candidate measured and the one kept

 @throws CheckFailureError when no candidate reaches the threshold or a program fails

 @example
 ```ts
 const report = await searchSettings({ input: 'two-pane.png', output: 'two-pane.avif', workRoot: '/work/avif', },);
 ```
 */
export async function searchSettings(
  {
    input,
    output,
    workRoot,
    tools = DEFAULT_AVIF_TOOLS,
    threshold = SSIMULACRA2_THRESHOLD,
  }: {
    readonly input: string;
    readonly output: string;
    readonly threshold?: number;
    readonly tools?: AvifTools;
    readonly workRoot: string;
  },
): Promise<SearchReport> {
  /**
   Tagged logger naming the search.
   */
  const rl = tagged({
    tag: searchSettings.name,
    l: logger,
  },);

  await mkdir(
    workRoot,
    { recursive: true, },
  );
  /**
   The directory this search's candidates are written in, removed when the search ends.
   */
  const workDirectory = await mkdtemp(join(
    workRoot,
    'candidates-',
  ),);
  /**
   What the search measured, and the candidate it keeps.
   */
  const outcome = await searchInWorkDirectory({
    input,
    measurementPrompt: {
      output,
      rl,
    },
    threshold,
    tools,
    workDirectory,
  },);
  rl.info(`${input}: ${settingsName(outcome.chosen
    .settings,)} at ${String(outcome.chosen
      .bytes,)} bytes, ${
    outcome.chosen
      .score
      .toFixed(2,)
  }`,);
  return outcome;
}

/**
 Measures every candidate one capture needs inside a work directory, and removes the directory whatever the outcome.

 @param input - PNG capture to encode

 @param measurementPrompt - the file the chosen settings are written to, and the logger of the search

 @param threshold - the score a candidate must reach

 @param tools - the programs to run

 @param workDirectory - directory the candidates are written in

 @returns every candidate measured and the one kept

 @throws CheckFailureError when no candidate reaches the threshold or a program fails

 @example
 ```ts
 await searchInWorkDirectory({ input, measurementPrompt, threshold, tools, workDirectory, },);
 ```
 */
async function searchInWorkDirectory(
  {
    input,
    measurementPrompt,
    threshold,
    tools,
    workDirectory,
  }: {
    readonly input: string;
    readonly measurementPrompt: {
      readonly output: string;
      readonly rl: ReturnType<typeof tagged>;
    };
    readonly threshold: number;
    readonly tools: AvifTools;
    readonly workDirectory: string;
  },
): Promise<SearchReport> {
  try {
    /**
     What the walk measured and kept.
     */
    const outcome = await measureAllCandidates({
      input,
      output: measurementPrompt.output,
      threshold,
      tools,
      workDirectory,
    },);
    await removeWorkDirectory({
      logger: measurementPrompt.rl,
      workDirectory,
    },);
    return outcome;
  }
  catch (error: unknown) {
    await removeWorkDirectory({
      logger: measurementPrompt.rl,
      workDirectory,
    },);
    throw error;
  }
}

/**
 The walk itself: the quality ladder at the reference cell, the widening cells of the quality that qualified, and the
 chosen file.

 @param input - PNG capture to encode

 @param output - the file the chosen settings are written to

 @param threshold - the score a candidate must reach

 @param tools - the programs to run

 @param workDirectory - directory the candidates are written in

 @returns every candidate measured and the one kept

 @throws CheckFailureError when no candidate reaches the threshold or a program fails

 @example
 ```ts
 await measureAllCandidates({ input, output, threshold, tools, workDirectory, },);
 ```
 */
async function measureAllCandidates(
  {
    input,
    output,
    threshold,
    tools,
    workDirectory,
  }: {
    readonly input: string;
    readonly output: string;
    readonly threshold: number;
    readonly tools: AvifTools;
    readonly workDirectory: string;
  },
): Promise<SearchReport> {
  /**
   Every candidate measured so far.
   */
  const measurements: Measurement[] = [];
  for (const settings of firstPhaseCandidates({ thresholdReached: false, },)) {
    /**
     What this candidate measured.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- a search is sequential so one image holds one capped job
    const measured = await measureCandidate({
      input,
      settings,
      tools,
      workDirectory,
    },);
    measurements.push(measured,);
    /**
     Whether a lossy candidate has reached the threshold, which ends the ladder walk.
     */
    const lossyQualified = (settings.kind === 'lossy') && (measured.score >= threshold);
    if (!lossyQualified)
      continue;
    // oxlint-disable-next-line eslint/no-await-in-loop -- the widening cells of one quality are measured in turn
    measurements.push(...await measureWidening({
      input,
      quality: settings.quality,
      tools,
      workDirectory,
    },),);
    break;
  }
  /**
   The candidate the search keeps.
   */
  const chosen = chooseSettings({
    measurements,
    threshold,
  },);
  /**
   The encoder's own run of the chosen settings, so the file that is kept is the settings that were measured.
   */
  const written = await runCommand({
    command: tools.avifenc,
    args: avifencArguments({
      settings: chosen.settings,
      input,
      output,
    },),
    timeoutMs: AVIFENC_TIMEOUT_MS,
  },);
  if (written.status !== 0)
    throw new CheckFailureError(
      `${tools.avifenc} failed with status ${String(written.status,)} writing ${output}: ${written.stderr}`,
    );
  return {
    chosen,
    measurements,
  };
}

/**
 Removes one search's work directory, and says so when it could not.

 @param logger - the search's logger

 @param workDirectory - the directory to remove

 @example
 ```ts
 await removeWorkDirectory({ logger: rl, workDirectory, },);
 ```
 */
async function removeWorkDirectory(
  {
    logger: searchLogger,
    workDirectory,
  }: {
    readonly logger: ReturnType<typeof tagged>;
    readonly workDirectory: string;
  },
): Promise<void> {
  try {
    await rm(
      workDirectory,
      {
        force: true,
        recursive: true,
      },
    );
  }
  catch (error: unknown) {
    searchLogger.warn(`could not remove ${workDirectory}: ${caughtValueText(error,)}`,);
  }
}

/**
 Measures the second phase's cells at one quality: every speed, subsampling and tuning other than the reference cell.

 @param input - PNG capture

 @param quality - the quality the first phase found

 @param tools - the programs to run

 @param workDirectory - directory the candidates are written in

 @returns the cells measured

 @example
 ```ts
 await measureWidening({ input, quality: 70, tools, workDirectory, },);
 ```
 */
async function measureWidening(
  {
    input,
    quality,
    tools,
    workDirectory,
  }: {
    readonly input: string;
    readonly quality: number;
    readonly tools: AvifTools;
    readonly workDirectory: string;
  },
): Promise<readonly Measurement[]> {
  /**
   Cells measured, in order.
   */
  const measured: Measurement[] = [];
  for (const settings of secondPhaseCandidates(quality,)) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- a search is sequential so one image holds one capped job
    measured.push(await measureCandidate({
      input,
      settings,
      tools,
      workDirectory,
    },),);
  }
  return measured;
}
