/**
 End-user boundary test for the Electron counter under pure Wayland.
 
 The test hosts Electron inside this repo's nested Wayland compositor,
 launches the app with `DISPLAY` unset, activates the rendered button through
 compositor keyboard input, and waits for the main process to mirror renderer
 state into a JSON file.
 
 @example
 ```ts
 await runElectronCounterWaylandBoundaryTest();
 ```
 */

import { expectFirstWindowWithinTimesOfSmallest, } from '@monochromatic-dev/electron-infra-core/ts/wayland-first-window.ts';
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
 Most the fastest first window of the counter app may take, as a multiple of the smallest Electron window's: the ratio measured,
 with a third more. On 2026-12-25 on GitHub's runner (run 51759180334 of `push-checks.yml`) its fastest of ten turns took 362.6 ms
 against 349.2 ms, 1.04 times, and the turns of one round gave 0.92 to 1.18 times.
 */
const MOST_TIMES_THE_SMALLEST_WINDOW = 1.35;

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
  await expectFirstWindowWithinTimesOfSmallest({
    what: 'the counter app',
    packageRoot: process.cwd(),
    mostTimes: MOST_TIMES_THE_SMALLEST_WINDOW,
  },);
}

await runElectronCounterWaylandBoundaryTest();
