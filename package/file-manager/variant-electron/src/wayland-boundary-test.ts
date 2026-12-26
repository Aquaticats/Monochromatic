/**
 End-user boundary test for the sticky-flow file manager under pure Wayland.
 
 The test builds a throwaway fixture directory tree, hosts Electron inside
 this repo's nested Wayland compositor with `DISPLAY` unset, drives the strip
 with compositor keyboard input, and asserts the renderer-observed state:
 spawn, dedup, close, and, decisively, that the root pane pins to the
 scroller top while the strip is scrolled (`rootPinned`) with zero pane
 overlaps (`overlapCount`), the behavior CSS sticky flow must provide. Then it
 times how soon the window has drawn and answered its first input against an
 empty Electron window in the same compositor.
 
 @example
 ```ts
 await runFileManagerWaylandBoundaryTest();
 ```
 */

import {
  expectFirstUseWithinTimesOfAnEmptyWindow,
  type WaylandFirstUse,
} from '@monochromatic-dev/electron-infra-core/ts/wayland-first-use-time-against-control.ts';
import {
  runWaylandElectronBoundaryTest,
  type WaylandBoundaryStep,
} from '@monochromatic-dev/electron-infra-core/ts/wayland-test.ts';

import {
  DEBUG_TINT_ENVIRONMENT_VARIABLE,
  ROOT_DIRECTORY_ENVIRONMENT_VARIABLE,
  STATE_PATH_ENVIRONMENT_VARIABLE,
} from './constants.js';
import { createFixtureTree, } from './file-manager-fixture-tree.js';

//region Fixture place callbacks

/**
 Makes the fixture tree in the run's throwaway home folder and answers the variables the app reads.
 
 @param homePath - throwaway home folder of the run, removed with its fixture scope.
 
 @returns variables naming the fixture root and the debug tint.
 
 @example
 ```ts
 const env = await appEnvironmentForFixture({ homePath });
 ```
 */
async function appEnvironmentForFixture({ homePath, }: { readonly homePath: string; },): Promise<Record<string, string>> {
  /**
   Fixture tree in this test run's throwaway home folder.
   */
  const made = await createFixtureTree({ parentPath: homePath, },);
  return {
    [ROOT_DIRECTORY_ENVIRONMENT_VARIABLE]: made.rootPath,
    [DEBUG_TINT_ENVIRONMENT_VARIABLE]: '1',
  };
}

/**
 Makes the fixture tree in the run's throwaway home folder and answers the boundary test's steps.
 
 @param homePath - throwaway home folder of the run, removed with its fixture scope.
 
 @returns state checkpoints of the boundary test.
 
 @example
 ```ts
 const steps = await stepsForFixture({ homePath });
 ```
 */
async function stepsForFixture({ homePath, }: { readonly homePath: string; },): Promise<WaylandBoundaryStep[]> {
  /**
   Fixture tree in this test run's throwaway home folder.
   */
  const made = await createFixtureTree({ parentPath: homePath, },);
  /**
   Path of the first subdirectory.
   */
  const { alphaPath, } = made;
  /**
   Path of the second subdirectory.
   */
  const { betaPath, } = made;
  /**
   Fixture root the first pane lists.
   */
  const { rootPath, } = made;
  return [
    {
      expected: {
        activePath: rootPath,
        columnCount: 1,
        overlapCount: 0,
        paneCount: 1,
        ready: true,
      },
    },
    {
      commands: ['key enter',],
      expected: {
        activePath: alphaPath,
        columnCount: 2,
        overlapCount: 0,
        paneCount: 2,
      },
    },
    {
      commands: ['key left',],
      expected: {
        activePath: rootPath,
        paneCount: 2,
      },
    },
    {
      commands: ['key enter',],
      expected: {
        activePath: alphaPath,
        paneCount: 2,
      },
    },
    {
      commands: ['key left',],
      expected: { activePath: rootPath, },
    },
    {
      commands: [
        'key down',
        'key enter',
      ],
      expected: {
        activePath: betaPath,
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
  ];
}

/**
 Makes the fixture tree in the run's throwaway home folder and answers the first use of the speed test.
 
 @param homePath - throwaway home folder of the run, removed with its fixture scope.
 
 @returns the state shown before the first use and the state proving it was answered.
 
 @example
 ```ts
 const firstUse = await firstUseForFixture({ homePath });
 ```
 */
async function firstUseForFixture({ homePath, }: { readonly homePath: string; },): Promise<WaylandFirstUse> {
  /**
   Fixture tree in this test run's throwaway home folder.
   */
  const made = await createFixtureTree({ parentPath: homePath, },);
  /**
   Path of the first subdirectory.
   */
  const { alphaPath, } = made;
  /**
   Fixture root the first pane lists.
   */
  const { rootPath, } = made;
  return {
    shownBefore: {
      activePath: rootPath,
      columnCount: 1,
      overlapCount: 0,
      paneCount: 1,
      ready: true,
    },
    commands: ['key enter',],
    expected: {
      activePath: alphaPath,
      columnCount: 2,
      overlapCount: 0,
      paneCount: 2,
    },
  };
}

//endregion Fixture place callbacks

//region Boundary-test steps

/**
 Most the app's processor time until its window has drawn and answered its first input may take, as a multiple of an
 empty Electron window's: one and a half times the highest ratio of five measured runs of unchanged code (1.21).

 Measured 2026-12-26 on Google Cloud c3-highcpu-4 (4 vCPUs, 8 GiB) in asia-south2-a: ratios 1.21, 1.20, 1.21, 1.18
 and 1.20; rounds within runs from 1.13 to 1.26 times; fastest turns 435.7 to 462.5 ms against 368.5 to 380.8 ms.
 */
const MOST_TIMES_AN_EMPTY_WINDOW = 1.815;

/**
 Runs the complete pure-Wayland interaction test.
 
 @example
 ```ts
 await runFileManagerWaylandBoundaryTest();
 ```
 */
async function runFileManagerWaylandBoundaryTest(): Promise<void> {
  await runWaylandElectronBoundaryTest({
    // The fixture root and the debug tint, which the Electron main process reads.
    appEnvironment: appEnvironmentForFixture,
    packageRoot: process.cwd(),
    screenshotName: 'sticky-rails.png',
    statePathEnvironmentVariable: STATE_PATH_ENVIRONMENT_VARIABLE,
    steps: stepsForFixture,
  },);
  await expectFirstUseWithinTimesOfAnEmptyWindow({
    appEnvironment: appEnvironmentForFixture,
    firstUse: firstUseForFixture,
    packageRoot: process.cwd(),
    mostTimes: MOST_TIMES_AN_EMPTY_WINDOW,
    statePathEnvironmentVariable: STATE_PATH_ENVIRONMENT_VARIABLE,
    what: 'the Electron file manager',
  },);
}

await runFileManagerWaylandBoundaryTest();

//endregion Boundary-test steps
