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

import { expectFirstUseWithinTimesOfAnEmptyWindow, } from '@monochromatic-dev/electron-infra-core/ts/wayland-first-use-time-against-control.ts';
import { runWaylandElectronBoundaryTest, } from '@monochromatic-dev/electron-infra-core/ts/wayland-test.ts';

import {
  DEBUG_TINT_ENVIRONMENT_VARIABLE,
  ROOT_DIRECTORY_ENVIRONMENT_VARIABLE,
  STATE_PATH_ENVIRONMENT_VARIABLE,
} from './constants.js';
import { createFixtureTree, } from './file-manager-fixture-tree.js';

//region Boundary-test steps

/**
 Most the app's processor time until its window has drawn and answered its first input may take, as a multiple of an
 empty Electron window's: provisional until five measured runs on the rented machine set it.
 */
const MOST_TIMES_AN_EMPTY_WINDOW = 5;

/**
 Runs the complete pure-Wayland interaction test.
 
 @example
 ```ts
 await runFileManagerWaylandBoundaryTest();
 ```
 */
async function runFileManagerWaylandBoundaryTest(): Promise<void> {
  /**
   Makes the fixture tree in the run's throwaway home folder and answers the variables the app reads.
   
   @param place - the run's throwaway fixture place.
   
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

  await runWaylandElectronBoundaryTest({
    // The fixture root and the debug tint, which the Electron main process reads.
    appEnvironment: appEnvironmentForFixture,
    packageRoot: process.cwd(),
    screenshotName: 'sticky-rails.png',
    statePathEnvironmentVariable: STATE_PATH_ENVIRONMENT_VARIABLE,
    steps: async function stepsForFixture({ homePath, },) {
      /**
       Fixture tree made for this test run.
       */
      const { alphaPath, betaPath, rootPath, } = await createFixtureTree({ parentPath: homePath, },);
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
    },
  },);
  await expectFirstUseWithinTimesOfAnEmptyWindow({
    appEnvironment: appEnvironmentForFixture,
    firstUse: async function firstUseForFixture({ homePath, },) {
      /**
       Fixture tree made for this test run.
       */
      const { alphaPath, rootPath, } = await createFixtureTree({ parentPath: homePath, },);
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
    },
    packageRoot: process.cwd(),
    mostTimes: MOST_TIMES_AN_EMPTY_WINDOW,
    statePathEnvironmentVariable: STATE_PATH_ENVIRONMENT_VARIABLE,
    what: 'the Electron file manager',
  },);
}

await runFileManagerWaylandBoundaryTest();

//endregion Boundary-test steps
