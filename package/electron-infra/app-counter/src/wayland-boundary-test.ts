/**
 End-user boundary test for the Electron counter under pure Wayland.
 
 The test hosts Electron inside this repo's nested Wayland compositor,
 launches the app with `DISPLAY` unset, activates the rendered button through
 compositor keyboard input, and waits for the main process to mirror renderer
 state into a JSON file. Then it times how soon the window has drawn and
 answered its first input against an empty Electron window in the same
 compositor.
 
 @example
 ```ts
 await runElectronCounterWaylandBoundaryTest();
 ```
 */

import { expectFirstUseWithinTimesOfAnEmptyWindow, } from '@monochromatic-dev/electron-infra-core/ts/wayland-first-use-time-against-control.ts';
import { runWaylandElectronBoundaryTest, } from '@monochromatic-dev/electron-infra-core/ts/wayland-test.ts';

/**
 Environment variable consumed by the Electron app's main process.
 
 @example
 ```ts
 console.log(statePathEnvironmentVariable);
 ```
 */
const statePathEnvironmentVariable = 'MONOCHROMATIC_ELECTRON_COUNTER_STATE_PATH';

/**
 Most the app's processor time until its window has drawn and answered its first input may take, as a multiple of an
 empty Electron window's: one and a half times the highest ratio of five measured runs of unchanged code.

 Measured 2026-12-25 on Google Cloud n4-highcpu-4 (4 vCPUs, 8 GiB) in asia-south2-a: ratios 1.14, 1.12, 1.10, 1.10
 and 1.13; rounds within runs from 1.03 to 1.19 times; fastest turns 311.2 to 326.0 ms against 278.8 to 291.3 ms.
 */
const MOST_TIMES_AN_EMPTY_WINDOW = 1.71;

/**
 Runs the complete pure-Wayland interaction test.
 
 @example
 ```ts
 await runElectronCounterWaylandBoundaryTest();
 ```
 */
async function runElectronCounterWaylandBoundaryTest(): Promise<void> {
  await runWaylandElectronBoundaryTest({
    packageRoot: process.cwd(),
    statePathEnvironmentVariable,
    screenshotName: 'after-click.png',
    steps: [
      { expected: { count: 0, }, },
      {
        commands: [
          'key tab',
          'key space',
        ],
        expected: { count: 1, },
      },
    ],
  },);
  await expectFirstUseWithinTimesOfAnEmptyWindow({
    what: 'the counter app',
    packageRoot: process.cwd(),
    mostTimes: MOST_TIMES_AN_EMPTY_WINDOW,
    statePathEnvironmentVariable,
    firstUse: {
      shownBefore: { count: 0, },
      commands: [
        'key tab',
        'key space',
      ],
      expected: { count: 1, },
    },
  },);
}

await runElectronCounterWaylandBoundaryTest();
