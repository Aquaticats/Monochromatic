/**
 Two runs of the generated module's write, at the same time, on one target.

 The package's `lint` starts `lint:types` and `lint:oxlint`, and `lint:oxlint` runs the step that
 writes the module through its `depends`, so two runs of it at once are ordinary rather than rare:
 two `lint` runs, or one beside a `build`. The first case here holds both
 runs open at the seam between the partial file and the rename, so the two meet every time the case
 runs rather than in a race that shows up twice a month. What is asserted is what a lint run needs:
 both runs end without an error, and the target holds one of the two whole modules, never half of
 either.
 @module
 */

import {
  mkdir,
  mkdtempDisposable,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';
import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import {
  renderGeneratedModule,
  writeGeneratedModule,
} from '../dist/final/node/index.mjs';

//region What is under control

/**
 This package's folder, where the control's fixture folders are made.
 */
const PACKAGE_ROOT = fileURLToPath(new URL(
  '..',
  import.meta.url,
),);

/**
 How many runs one case starts on one target.

 Two, because that is what the package's `lint` started: a type check and a linter, each running the
 step that writes the module.
 */
const RUNS_AT_ONCE = 2;

/**
 The pair the first run renders.

 Made up: any two distinct pairs would do, because the case is that the two runs' texts differ in
 their numbers, which is what makes a target holding half of each visible.
 */
const FIRST_RUN_LIMITS = {
  contextWindow: 128_000,
  maxTokens: 16_384,
} as const;

/**
 The pair the second run renders, distinct from the first in both numbers.
 */
const SECOND_RUN_LIMITS = {
  contextWindow: 131_072,
  maxTokens: 32_768,
} as const;

/**
 Release the rendered modules name in their header.

 Made up: the header states a release, and this case makes no claim about one. Any version string
 would do, because the numbers are what tell the two texts apart.
 */
const STAND_IN_VERSION = '0.0.0-two-writes-at-once';

/**
 Package the rendered modules name as the one they were read from, made up for the same reason.
 */
const STAND_IN_PACKAGE = '@monochromatic-dev/no-such-pi-release';

//endregion What is under control

//region The fixture and the meeting point

/**
 A folder of this case's own, removed when the case's own scope ends.
 
 @returns the folder the case writes its target in
 */
async function fixtureFolderForOneCase() {
  await mkdir(
    join(PACKAGE_ROOT, '.cache',),
    { recursive: true, },
  );
  return mkdtempDisposable(join(
    PACKAGE_ROOT,
    '.cache',
    'two-writes-at-once-',
  ),);
}

/**
 A meeting point every run reaches before any of them renames, released when the last one arrives.
 
 Nothing about the runs' timing is left to luck: each run writes its partial file and then waits
 here, so every partial write is on disk before the first rename is issued.
 
 The list is the count: a run adds its own release to it and waits, and the run that finds every run
 there releases them all.
 
 @returns the hook one run awaits at the seam, for one case's runs
 */
function meetingPoint(): () => Promise<void> {
  /**
   One release per run that has arrived, which is how many runs have.
   */
  const releases: (() => void)[] = [];
  return async function arriveAtTheMeetingPoint(): Promise<void> {
    /**
     This run's own wait.
     */
    const held = Promise.withResolvers<void>();
    releases.push(held.resolve,);
    if (releases.length === RUNS_AT_ONCE) {
      for (const release of releases)
        release();
    }
    await held.promise;
  };
}

/**
 What one run of the write ended as: no error, or the error it ended with.
 
 The line is the case's actual value, because an assertion's own message never reaches the log: this
 way a failing run's error text is in the diff a reader sees.
 
 @param results - the settled results of the runs a case started
 
 @returns one line per run
 */
function runOutcomes(results: readonly PromiseSettledResult<unknown>[],): string[] {
  return results.map(function describeOneRun(result,): string {
    if (result.status === 'fulfilled')
      return 'no error';
    return `error: ${String(result.reason,)}`;
  },);
}

//endregion The fixture and the meeting point

//region The runs

await describe({
  name: 'two runs of the generated module\'s write at once',
  concurrency: 1,
  children: [
    it({
      name: 'both end without an error and leave one whole module, never half of either',
      fn: async () => {
        await using fixture = await fixtureFolderForOneCase();
        /**
         The one file both runs write.
         */
        const outputPath = join(
          fixture.path,
          'written-by-two-runs.generated.ts',
        );
        /**
         The whole module the first run writes.
         */
        const firstText = renderGeneratedModule({
          limits: FIRST_RUN_LIMITS,
          piPackage: STAND_IN_PACKAGE,
          piVersion: STAND_IN_VERSION,
        },);
        /**
         The whole module the second run writes, different from the first in both numbers.
         */
        const secondText = renderGeneratedModule({
          limits: SECOND_RUN_LIMITS,
          piPackage: STAND_IN_PACKAGE,
          piVersion: STAND_IN_VERSION,
        },);
        expect(firstText,).not.toBe(secondText,);
        /**
         The seam both runs are held at before either renames.
         */
        const arriveAtTheMeetingPoint = meetingPoint();
        /**
         What the two runs ended as, waited for together so a rejection in one keeps the other's.
         */
        const settled = await Promise.allSettled([
          writeGeneratedModule({
            text: firstText,
            outputPath,
            beforeTheRename: arriveAtTheMeetingPoint,
          },),
          writeGeneratedModule({
            text: secondText,
            outputPath,
            beforeTheRename: arriveAtTheMeetingPoint,
          },),
        ],);
        expect(runOutcomes(settled,),).toStrictEqual(Array.from(
          { length: RUNS_AT_ONCE, },
          () => 'no error',
        ),);
        /**
         What the target holds after both runs, which is one run's whole module.
         */
        const written = await readFile(
          outputPath,
          'utf8',
        );
        expect([firstText, secondText,],).toContain(written,);
        // Nothing is left beside the target: a partial file is renamed away by the run that wrote it,
        // and neither run leaves one behind for the next checkout or the next reader.
        expect(await readdir(fixture.path,),).toStrictEqual(['written-by-two-runs.generated.ts',],);
      },
    },),
    it({
      name: 'leaves a partial another run left behind where it is and reads it for nothing',
      fn: async () => {
        await using fixture = await fixtureFolderForOneCase();
        /**
         The one file this case's run writes.
         */
        const outputPath = join(
          fixture.path,
          'written-after-a-killed-run.generated.ts',
        );
        /**
         Marker the planted partial holds, which no run may read or repeat.
         */
        const leftoverMarker = 'this partial belongs to a run that was killed\n';
        /**
         A partial named as a run that is not this one would name it, standing in for the file a
         killed run left behind.
         */
        const leftoverName = 'written-after-a-killed-run.generated.ts.999999.00000000-0000-4000-8000-000000000000.partial';
        /**
         That partial's own path.
         */
        const leftoverPath = join(
          fixture.path,
          leftoverName,
        );
        await writeFile(leftoverPath, leftoverMarker,);
        /**
         The whole module this case's run writes.
         */
        const text = renderGeneratedModule({
          limits: FIRST_RUN_LIMITS,
          piPackage: STAND_IN_PACKAGE,
          piVersion: STAND_IN_VERSION,
        },);
        await writeGeneratedModule({
          text,
          outputPath,
        },);
        expect(await readFile(
          outputPath,
          'utf8',
        ),).toBe(text,);
        // The leftover is nobody's to read and nobody's to remove: the next run names its own partial
        // and leaves this one alone, so the file a killed run owned stays where it is.
        expect(await readFile(
          leftoverPath,
          'utf8',
        ),).toBe(leftoverMarker,);
        expect((await readdir(fixture.path,)).toSorted(),).toStrictEqual([
          'written-after-a-killed-run.generated.ts',
          leftoverName,
        ],);
      },
    },),
    it({
      name: 'removes the partial it wrote when it cannot publish, and only that one',
      fn: async () => {
        await using fixture = await fixtureFolderForOneCase();
        /**
         A target no rename can replace, because a folder stands where the file would be.
         */
        const outputPath = join(
          fixture.path,
          'written-nowhere.generated.ts',
        );
        await mkdir(outputPath,);
        /**
         Marker a partial of another run holds, which this failing run must not touch.
         */
        const leftoverMarker = 'another run owns this partial\n';
        /**
         A partial named as a run that is not this one would name it.
         */
        const leftoverName = 'written-nowhere.generated.ts.999999.00000000-0000-4000-8000-000000000000.partial';
        /**
         That partial's own path.
         */
        const leftoverPath = join(
          fixture.path,
          leftoverName,
        );
        await writeFile(leftoverPath, leftoverMarker,);
        /**
         The whole module this case's run cannot publish.
         */
        const text = renderGeneratedModule({
          limits: FIRST_RUN_LIMITS,
          piPackage: STAND_IN_PACKAGE,
          piVersion: STAND_IN_VERSION,
        },);
        /**
         What the run ended as, caught so the fixture's own state is read next.
         */
        let caught: unknown;
        try {
          await writeGeneratedModule({
            text,
            outputPath,
          },);
        }
        catch (error) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        // The run cleans up after itself: the partial it wrote is gone, and the one another run owns
        // is still there.
        expect((await readdir(fixture.path,)).toSorted(),).toStrictEqual([
          'written-nowhere.generated.ts',
          leftoverName,
        ],);
        expect(await readFile(
          leftoverPath,
          'utf8',
        ),).toBe(leftoverMarker,);
      },
    },),
  ],
},);

//endregion The runs
