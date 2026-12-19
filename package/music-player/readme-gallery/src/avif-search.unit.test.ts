/**
 Tests for the AVIF settings search: the command line each candidate is encoded with, the score line read back, which
 candidate is kept, and the two phases of the walk.

 The search's own file work runs against stand-in programs (`src/fixtures/stand-in-tools.ts`); the real encoder is
 exercised by this package's `avif` task, and the round's report records what it wrote.

 @module
 */

import { writeFile,mkdtempDisposable } from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { measureCandidate, parseScore, } from './avif-measure.ts';
import { firstPhaseCandidates, secondPhaseCandidates, searchSettings, } from './avif-search.ts';
import {
  avifencArguments,
  avifFileName,
  chooseSettings,
  describeMeasurement,
  LOSSLESS,
  QUALITY_LADDER,
  REFERENCE_CELL,
  settingsName,
  SSIMULACRA2_THRESHOLD,
  WIDENING_CELLS,
  type AvifSettings,
} from './avif-settings.ts';
import { writeStandInTools, } from './fixtures/stand-in-tools.ts';

/**
 A candidate named by every axis, so a test can read one back out of a name.
 */
const LOSSY_SAMPLE: AvifSettings = {
  chroma: '444',
  kind: 'lossy',
  quality: 80,
  speed: 6,
  tuning: 'ssim',
};

/**
 Writes a PNG-shaped input file of a few bytes, which the stand-ins never read as pixels.

 @param path - the file to write

 @example
 ```ts
 await writeFakePng('/work/capture.png',);
 ```
 */
async function writeFakePng(path: string,): Promise<void> {
  await writeFile(
    path,
    Buffer.alloc(64, 1,),
  );
}

await describe({
  name: '',
  children: [
    describe({
      name: avifencArguments.name,
      children: [
        it({
          name: 'names the quality, speed, subsampling and tuning of a lossy candidate',
          fn: async () => {
            expect(avifencArguments({ settings: LOSSY_SAMPLE, input: 'in.png', output: 'out.avif', },),)
              .toEqual([
                '--ignore-exif',
                '--ignore-xmp',
                '--ignore-icc',
                '--speed',
                '6',
                '--qcolor',
                '80',
                '--yuv',
                '444',
                '--advanced',
                'c:tune=ssim',
                'in.png',
                'out.avif',
              ],);
          },
        },),
        it({
          name: 'asks for the lossless setting alone for the lossless candidate',
          fn: async () => {
            const args = avifencArguments({ settings: LOSSLESS, input: 'in.png', output: 'out.avif', },);
            expect(args,).toContain('--lossless',);
            expect(args,).not.toContain('--qcolor',);
            expect(args,).not.toContain('--speed',);
          },
        },),
        it({
          name: 'never carries the capture\'s metadata into a published file',
          fn: async () => {
            for (const settings of [LOSSY_SAMPLE, LOSSLESS,])
              for (const option of ['--ignore-exif', '--ignore-xmp', '--ignore-icc',])
                expect(avifencArguments({ settings, input: 'i.png', output: 'o.avif', },),).toContain(option,);
          },
        },),
      ],
    },),
    describe({
      name: settingsName.name,
      children: [
        it({
          name: 'names every axis of a lossy candidate and the lossless one plainly',
          fn: async () => {
            expect(settingsName(LOSSY_SAMPLE,),).toBe('q80 s6 444 ssim',);
            expect(settingsName(LOSSLESS,),).toBe('lossless',);
          },
        },),
      ],
    },),
    describe({
      name: parseScore.name,
      children: [
        it({
          name: 'reads the score line the scorer ends with',
          fn: async () => {
            expect(parseScore('Score: 88.75211238\n',),).toBeCloseTo(88.75211238,);
            expect(parseScore('some progress line\nScore: 100.00000000\n',),).toBe(100,);
          },
        },),
        it({
          name: 'refuses output that holds no score line',
          fn: async () => {
            let caught: unknown;
            try {
              parseScore('nothing here\n',);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('no score line',);
          },
        },),
        it({
          name: 'refuses a score line whose number does not read',
          fn: async () => {
            let caught: unknown;
            try {
              parseScore('Score: not-a-number\n',);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('unreadable score',);
          },
        },),
      ],
    },),
    describe({
      name: chooseSettings.name,
      children: [
        it({
          name: 'keeps the smallest candidate that holds the threshold',
          fn: async () => {
            const kept = chooseSettings({
              measurements: [
                { bytes: 100, score: 80, settings: { ...LOSSY_SAMPLE, quality: 50, }, },
                { bytes: 300, score: 92, settings: LOSSY_SAMPLE, },
                { bytes: 200, score: 91, settings: { ...LOSSY_SAMPLE, quality: 70, }, },
              ],
            },);
            expect(kept.bytes,).toBe(200,);
          },
        },),
        it({
          name: 'keeps a candidate exactly at the threshold',
          fn: async () => {
            const kept = chooseSettings({
              threshold: SSIMULACRA2_THRESHOLD,
              measurements: [{ bytes: 5, score: SSIMULACRA2_THRESHOLD, settings: LOSSY_SAMPLE, },],
            },);
            expect(kept.score,).toBe(SSIMULACRA2_THRESHOLD,);
          },
        },),
        it({
          name: 'refuses when nothing holds the threshold, naming the closest score',
          fn: async () => {
            /**
             The best score measured, just short of the bar, as the bright captures of 2026-12-03 stopped short of 90.
             */
            const closestScore = SSIMULACRA2_THRESHOLD - 1.25;
            let caught: unknown;
            try {
              chooseSettings({
                measurements: [
                  { bytes: 1, score: closestScore, settings: LOSSY_SAMPLE, },
                  { bytes: 2, score: SSIMULACRA2_THRESHOLD / 2, settings: LOSSLESS, },
                ],
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain(closestScore.toFixed(2,),);
            expect(SSIMULACRA2_THRESHOLD,).toBe(85,);
          },
        },),
      ],
    },),
    describe({
      name: firstPhaseCandidates.name,
      children: [
        it({
          name: 'walks the quality ladder at one cell and always measures the lossless setting last',
          fn: async () => {
            const candidates = firstPhaseCandidates({ thresholdReached: false, },);
            expect(candidates,).toHaveLength(QUALITY_LADDER.length + 1,);
            expect(candidates.at(-1,),).toEqual(LOSSLESS,);
            const [first,] = candidates;
            expect(first?.kind,).toBe('lossy',);
            if (first?.kind === 'lossy') {
              expect(first.chroma,).toBe(REFERENCE_CELL.chroma,);
              expect(first.speed,).toBe(REFERENCE_CELL.speed,);
              expect(first.tuning,).toBe(REFERENCE_CELL.tuning,);
            }
          },
        },),
        it({
          name: 'measures only the lossless setting when the ladder is not walked',
          fn: async () => {
            expect(firstPhaseCandidates({ thresholdReached: true, },),).toEqual([LOSSLESS,],);
          },
        },),
      ],
    },),
    describe({
      name: secondPhaseCandidates.name,
      children: [
        it({
          name: 'gives only the surviving winning cells at the requested quality, never the reference cell',
          fn: async () => {
            const cells = secondPhaseCandidates(70,);
            expect(cells,).toEqual([
              { chroma: '422', kind: 'lossy', quality: 70, speed: 6, tuning: 'ssim', },
              { chroma: '420', kind: 'lossy', quality: 70, speed: 6, tuning: 'ssim', },
              { chroma: '420', kind: 'lossy', quality: 70, speed: 6, tuning: 'iq', },
            ],);
            expect(cells.length,).toBe(WIDENING_CELLS.length,);
            expect(cells.some(function isReference(cell,) {
              return (cell.kind === 'lossy')
                && (cell.speed === REFERENCE_CELL.speed)
                && (cell.chroma === REFERENCE_CELL.chroma)
                && (cell.tuning === REFERENCE_CELL.tuning);
            },),).toBe(false,);
          },
        },),
        it({
          name: 'permanently excludes speed 10, psnr, s6 422 iq and s6 444 iq',
          fn: async () => {
            const cells = secondPhaseCandidates(70,);
            for (const cell of cells) {
              expect(cell.kind,).toBe('lossy',);
              if (cell.kind !== 'lossy')
                continue;
              expect(cell.speed,).toBe(6,);
              expect(cell.tuning,).not.toBe('psnr',);
              if (cell.tuning === 'iq')
                expect(cell.chroma,).toBe('420',);
            }
          },
        },),
      ],
    },),
    describe({
      name: measureCandidate.name,
      children: [
        it({
          name: 'reads a candidate\'s size and score from the programs it runs',
          fn: async () => {
            await using scratch = await mkdtempDisposable(join(scratchRoot(), 'avif-measure-',),);
            /**
             The stand-in programs, whose sizes and scores a test can predict.
             */
            const tools = await writeStandInTools({ directory: join(scratch.path, 'tools',), },);
            const input = join(scratch.path, 'capture.png',);
            await writeFakePng(input,);
            const measured = await measureCandidate({
              input,
              settings: LOSSY_SAMPLE,
              tools,
              workDirectory: scratch.path,
            },);
            expect(measured.bytes,).toBe(800,);
            expect(measured.score,).toBe(80,);
          },
        },),
        it({
          name: 'refuses when the encoder fails, naming the settings',
          fn: async () => {
            await using scratch = await mkdtempDisposable(join(scratchRoot(), 'avif-fail-',),);
            const input = join(scratch.path, 'capture.png',);
            await writeFakePng(input,);
            let caught: unknown;
            try {
              await measureCandidate({
                input,
                settings: LOSSY_SAMPLE,
                tools: {
                  avifdec: 'false',
                  avifenc: 'false',
                  ssimulacra2: 'false',
                },
                workDirectory: scratch.path,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain('q80 s6 444 ssim',);
            expect((caught as Error).message,).toContain('failed with status',);
          },
        },),
      ],
    },),
    describe({
      name: searchSettings.name,
      children: [
        it({
          name: 'stops the ladder at the first quality that holds the threshold and keeps the smallest file',
          fn: async () => {
            await using scratch = await mkdtempDisposable(join(scratchRoot(), 'avif-search-',),);
            const tools = await writeStandInTools({ directory: join(scratch.path, 'tools',), },);
            const input = join(scratch.path, 'capture.png',);
            await writeFakePng(input,);
            const output = join(scratch.path, 'result.avif',);
            const report = await searchSettings({
              input,
              output,
              tools,
              workRoot: scratch.path,
            },);
            expect(report.chosen.settings.kind,).toBe('lossy',);
            expect(report.chosen.score,).toBeGreaterThanOrEqual(SSIMULACRA2_THRESHOLD,);
            /**
             The stand-in encoder writes ten bytes per point of quality, and the walk keeps the lowest rung of the ladder
             that holds the bar.
             */
            const expectedBytes = Math.min(...QUALITY_LADDER.filter(function holdsTheBar(quality,) {
              return quality >= SSIMULACRA2_THRESHOLD;
            },),) * 10;
            expect(report.chosen.bytes,).toBe(expectedBytes,);
            expect(report.measurements.some(function isLossless(measurement,) {
              return measurement.settings.kind === 'lossless';
            },),).toBe(false,);
            /**
             The qualities the walk measured, which stop at the first one that holds the threshold.
             */
            const qualities = report.measurements.flatMap(function qualityOf(measurement,) {
              return measurement.settings.kind === 'lossy' ? [measurement.settings.quality,] : [];
            },);
            expect(report.chosen.settings.kind === 'lossy' ? report.chosen.settings.quality : 0,)
              .toBe(Math.min(...qualities.filter(function isKept(quality,) {
                return quality >= SSIMULACRA2_THRESHOLD;
              },),),);
            expect(QUALITY_LADDER.some(function isHigher(quality,) {
              return (quality > (report.chosen.settings.kind === 'lossy' ? report.chosen.settings.quality : 0))
                && (!qualities.includes(quality,));
            },),).toBe(true,);
          },
        },),
        it({
          name: 'keeps the lossless setting when nothing lossy holds the threshold',
          fn: async () => {
            await using scratch = await mkdtempDisposable(join(scratchRoot(), 'avif-lossless-',),);
            const tools = await writeStandInTools({ directory: join(scratch.path, 'tools',), },);
            const input = join(scratch.path, 'capture.png',);
            await writeFakePng(input,);
            const report = await searchSettings({
              input,
              output: join(scratch.path, 'result.avif',),
              threshold: 100,
              tools,
              workRoot: scratch.path,
            },);
            expect(report.chosen.settings,).toEqual(LOSSLESS,);
          },
        },),
        it({
          name: 'runs the widening cells concurrently through the caller\'s concurrency runner',
          fn: async () => {
            await using scratch = await mkdtempDisposable(join(scratchRoot(), 'avif-parallel-',),);
            const tools = await writeStandInTools({ directory: join(scratch.path, 'tools',), },);
            const input = join(scratch.path, 'capture.png',);
            await writeFakePng(input,);
            let active = 0;
            let peak = 0;
            const report = await searchSettings({
              input,
              output: join(scratch.path, 'result.avif',),
              runLimited: async function tracked(task,) {
                active += 1;
                peak = Math.max(peak, active,);
                using _slot = {
                  [Symbol.dispose](): void {
                    active -= 1;
                  },
                };
                return await task();
              },
              tools,
              workRoot: scratch.path,
            },);
            expect(report.chosen.settings.kind,).toBe('lossy',);
            expect(peak,).toBe(WIDENING_CELLS.length,);
          },
        },),
      ],
    },),
    describe({
      name: avifFileName.name,
      children: [
        it({
          name: 'gives a capture the same name with the AVIF extension',
          fn: async () => {
            expect(avifFileName('desktop-library-two-pane-light',),).toBe('desktop-library-two-pane-light.avif',);
          },
        },),
      ],
    },),
    describe({
      name: describeMeasurement.name,
      children: [
        it({
          name: 'names the settings, the size and the score on one line',
          fn: async () => {
            expect(describeMeasurement({ bytes: 576_022, score: 100, settings: LOSSLESS, },),)
              .toBe('lossless: 576022 bytes, SSIMULACRA 2 100.00',);
          },
        },),
      ],
    },),
  ],
},);
