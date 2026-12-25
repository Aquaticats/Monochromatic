/**
 End-user boundary test for the sticky-flow file manager under pure Wayland.
 
 The test builds a throwaway fixture directory tree, hosts Electron inside
 this repo's nested Wayland compositor with `DISPLAY` unset, drives the strip
 with compositor keyboard input, and asserts the renderer-observed state:
 spawn, dedup, close, and, decisively, that the root pane pins to the
 scroller top while the strip is scrolled (`rootPinned`) with zero pane
 overlaps (`overlapCount`), the behavior CSS sticky flow must provide.
 
 @example
 ```ts
 await runFileManagerWaylandBoundaryTest();
 ```
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import { expectFirstWindowWithinTimesOfSmallest, } from '@monochromatic-dev/electron-infra-core/ts/wayland-first-window.ts';
import { runWaylandElectronBoundaryTest, } from '@monochromatic-dev/electron-infra-core/ts/wayland-test.ts';

import {
  DEBUG_TINT_ENVIRONMENT_VARIABLE,
  ROOT_DIRECTORY_ENVIRONMENT_VARIABLE,
  STATE_PATH_ENVIRONMENT_VARIABLE,
} from './constants.js';

//region Fixture tree

/**
 Fixture directory tree of known contents the app browses during the test.
 
 @example
 ```ts
 const fixture = await createFixtureTree();
 ```
 */
type FixtureTree = {
  /**
   Path of the `alpha` subdirectory (first entry, dirs sort first).
   */
  readonly alphaPath: string;

  /**
   Path of the `beta` subdirectory (second entry).
   */
  readonly betaPath: string;

  /**
   Fixture root the first pane lists.
   */
  readonly rootPath: string;

  /**
   Removes the fixture tree at end of scope.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Creates the throwaway fixture tree: `alpha/` (with one nested directory and
 one file), `beta/` (empty), and one root-level file, so the sorted root
 listing is deterministic: alpha, beta, readme.txt.
 
 @returns Fixture paths plus async disposal.
 
 @example
 ```ts
 await using fixture = await createFixtureTree();
 ```
 */
async function createFixtureTree(): Promise<FixtureTree> {
  /**
   Temporary fixture root for this run, owned from creation so failed setup
   still removes it.
   */
  const directory = await usingTempDirectory({ prefix: 'file-manager-electron-fixture-', },);
  /**
   Absolute path of the fixture root.
   */
  const { path: rootPath, } = directory;
  /**
   Disposables transferred to the returned fixture.
   */
  await using cleanup = new AsyncDisposableStack();
  cleanup.use(directory,);

  /**
   First subdirectory, aligned to the root's row when descended into.
   */
  const alphaPath = join(
    rootPath,
    'alpha',
  );

  /**
   Second subdirectory, stacked one row below when descended into.
   */
  const betaPath = join(
    rootPath,
    'beta',
  );

  await mkdir(
    join(
      alphaPath,
      'nested-one',
    ),
    { recursive: true, },
  );
  await mkdir(
    betaPath,
    { recursive: true, },
  );
  await writeFile(
    join(
      alphaPath,
      'note.txt',
    ),
    'fixture note\n',
    'utf8',
  );
  await writeFile(
    join(
      rootPath,
      'readme.txt',
    ),
    'fixture readme\n',
    'utf8',
  );

  /**
   Disposables restored by the returned fixture scope.
   */
  const owned = cleanup.move();
  return {
    alphaPath,
    betaPath,
    rootPath,
    async [Symbol.asyncDispose](): Promise<void> {
      await owned.disposeAsync();
    },
  };
}

//endregion Fixture tree

//region Boundary-test steps

/**
 Most the fastest first window of the Electron file manager may take, as a multiple of the smallest Electron window's: the ratio measured,
 with a third more. On 2026-12-25 on GitHub's runner (run 51759180334 of `push-checks.yml`) its fastest of ten turns took
 373.3 ms against 360.5 ms, 1.04 times, and the turns of one round gave 0.98 to 1.16 times.
 */
const MOST_TIMES_THE_SMALLEST_WINDOW = 1.35;

/**
 Runs the complete pure-Wayland interaction test.
 
 @example
 ```ts
 await runFileManagerWaylandBoundaryTest();
 ```
 */
async function runFileManagerWaylandBoundaryTest(): Promise<void> {
  /**
   Throwaway fixture tree removed when the test scope ends.
   */
  await using fixture = await createFixtureTree();

  await runWaylandElectronBoundaryTest({
    // The fixture root and the debug tint, which the Electron main process reads.
    appEnvironment: {
      [ROOT_DIRECTORY_ENVIRONMENT_VARIABLE]: fixture.rootPath,
      [DEBUG_TINT_ENVIRONMENT_VARIABLE]: '1',
    },
    packageRoot: process.cwd(),
    screenshotName: 'sticky-rails.png',
    statePathEnvironmentVariable: STATE_PATH_ENVIRONMENT_VARIABLE,
    steps: [
      {
        expected: {
          activePath: fixture.rootPath,
          columnCount: 1,
          overlapCount: 0,
          paneCount: 1,
          ready: true,
        },
      },
      {
        commands: ['key enter',],
        expected: {
          activePath: fixture.alphaPath,
          columnCount: 2,
          overlapCount: 0,
          paneCount: 2,
        },
      },
      {
        commands: ['key left',],
        expected: {
          activePath: fixture.rootPath,
          paneCount: 2,
        },
      },
      {
        commands: ['key enter',],
        expected: {
          activePath: fixture.alphaPath,
          paneCount: 2,
        },
      },
      {
        commands: ['key left',],
        expected: { activePath: fixture.rootPath, },
      },
      {
        commands: [
          'key down',
          'key enter',
        ],
        expected: {
          activePath: fixture.betaPath,
          overlapCount: 0,
          paneCount: 3,
          rootPinned: true,
          scrolledDown: true,
        },
      },
      {
        commands: ['key backspace',],
        expected: {
          activePath: '',
          paneCount: 2,
        },
      },
    ],
  },);
  await expectFirstWindowWithinTimesOfSmallest({
    what: 'the Electron file manager',
    appEnvironment: {
      [ROOT_DIRECTORY_ENVIRONMENT_VARIABLE]: fixture.rootPath,
      [DEBUG_TINT_ENVIRONMENT_VARIABLE]: '1',
    },
    packageRoot: process.cwd(),
    mostTimes: MOST_TIMES_THE_SMALLEST_WINDOW,
  },);
}

await runFileManagerWaylandBoundaryTest();

//endregion Boundary-test steps
