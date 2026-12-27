/**
 The step of `.github/actions/music-player-windows-tests/action.yml` that runs the tests of every package the desktop
 app is built from on Windows, after the app's own tests and only in the tests-only path.

 @module
 */

import { testAppPathPackages, } from './music-player-app-packages-tests.ts';

/**
 Runs cargo-nextest for every package the desktop app is built from on Windows, one after another in the app's target
 directory, and fails at the end naming every package that failed.

 @throws {@link StepExitError} With status 1 when any package failed

 @example
 ```ts
 await testWindowsAppPackages();
 ```
 */
export async function testWindowsAppPackages(): Promise<void> {
  await testAppPathPackages();
}
