/**
 High-level pure-Wayland Electron boundary-test runner. It starts the nested compositor itself, headless, so it needs no
 desktop session: it waits for the app to open a window, drives it and compares what it reports.
 
 @example
 ```ts
 await runWaylandElectronBoundaryTest({
   packageRoot: process.cwd(),
   statePathEnvironmentVariable: 'APP_STATE',
   steps: [{ expected: { ready: true } }],
 });
 ```
 */

import { mkdir, } from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import {
  defaultAppDir,
  defaultNestedWaylandBinary,
  defaultRepoRoot,
  socketReadyDeadlineMs,
  type WaylandPlaced,
  valueOrMadeFromPlace,
  windowBoundaryPassedMark,
  windowEvidenceOfTestsFolder,
  windowReadyDeadlineMs,
} from './wayland-constants.js';
import {
  assertPathAccessible,
  expectOkControlCommand,
  sendControlCommand,
  waitForListedWindow,
  waitForPath,
} from './wayland-control.js';
import {
  createWaylandFixture,
  spawnNestedWaylandElectron,
  terminateChild,
  waitForSuccessfulExit,
} from './wayland-process.js';
import {
  waitForObservedState,
  type ExpectedObservedState,
} from './wayland-state.js';

//region Boundary-test vocabulary

/**
 One expected state checkpoint, optionally preceded by compositor commands.
 
 @example
 ```ts
 const step: WaylandBoundaryStep = { commands: ['key tab', 'key space'], expected: { count: 1 } };
 ```
 */
export type WaylandBoundaryStep = {
  readonly commands?: readonly string[];
  readonly expected: ForeignBorrowed<ExpectedObservedState>;
};

/**
 Options for running an Electron app inside the nested Wayland compositor.
 
 @example
 ```ts
 const options: WaylandElectronBoundaryTestOptions = {
   packageRoot: process.cwd(),
   statePathEnvironmentVariable: 'APP_STATE',
   steps: [{ expected: { ready: true } }],
 };
 ```
 */
export type WaylandElectronBoundaryTestOptions = {
  readonly appDir?: string;
  /**
   Variables the app under test reads, or a function of the run's throwaway fixture place that makes them. The app gets
   none of the test process's own beyond `PATH`, so a variable a test sets for itself does not reach it.
   */
  readonly appEnvironment?: WaylandPlaced<Readonly<Record<string, string>>>;
  readonly nestedWaylandBinary?: string;
  readonly packageRoot: string;
  readonly repoRoot?: string;
  readonly screenshotName?: string;
  readonly statePathEnvironmentVariable: string;
  /**
   State checkpoints and optional control commands, or a function of the run's throwaway fixture place that makes
   them after the app's folder there is ready.
   */
  readonly steps: WaylandPlaced<readonly WaylandBoundaryStep[]>;
};

//endregion Boundary-test vocabulary

//region Host precondition

/**
 Asserts that this host can run the boundary test: the nested compositor is a Wayland compositor, which only Linux has.
 
 @throws Error on a system that is not Linux.
 
 @example
 ```ts
 assertLinuxHost();
 ```
 */
function assertLinuxHost(): void {
  if (process.platform !== 'linux')
    throw new Error('Pure Wayland boundary test only runs on Linux.',);
}

//endregion Host precondition

//region Step execution and screenshots

/**
 Runs compositor commands before waiting for expected observed state.
 
 Exported so built-artifact tests reach the command-ordering contract.
 
 @internal
 
 @param socketPath - Nested compositor control socket path.
 
 @param statePath - State file written by Electron main process.
 
 @param step - Boundary-test step to execute.
 
 @example
 ```ts
 await runBoundaryStep({ socketPath: '/tmp/nws.sock', statePath: '/tmp/state.json', step: { expected: { count: 0 } } });
 ```
 */
export async function runBoundaryStep(
  {
    socketPath,
    statePath,
    step,
  }: {
    readonly socketPath: string;
    readonly statePath: string;
    readonly step: WaylandBoundaryStep;
  },
): Promise<void> {
  for (const command of step.commands ?? [])
    // oxlint-disable-next-line eslint/no-await-in-loop -- input events are order-dependent, so each command must be answered before the next is sent.
    await expectOkControlCommand({
      command,
      socketPath,
    },);
  await waitForObservedState({
    expected: step.expected,
    statePath,
  },);
}

/**
 Captures a screenshot after boundary-test steps complete.
 
 @param root - Boundary-test fixture root directory.
 
 @param screenshotName - Screenshot file basename.
 
 @param socketPath - Nested compositor control socket path.
 
 @example
 ```ts
 await captureBoundaryScreenshot({ root: '/tmp/run', screenshotName: 'after.png', socketPath: '/tmp/nws.sock' });
 ```
 */
async function captureBoundaryScreenshot(
  {
    root,
    screenshotName,
    socketPath,
  }: {
    readonly root: string;
    readonly screenshotName: string;
    readonly socketPath: string;
  },
): Promise<void> {
  await expectOkControlCommand({
    socketPath,
    command: `screenshot ${join(
      root,
      screenshotName,
    )}`,
  },);
}

/**
 Keeps a picture of the compositor's screen after a failed test, outside the fixture folder, which is removed with the
 test. The program's and the compositor's lines are in the test's own output.
 
 @param socketPath - Nested compositor control socket path.
 
 @param folder - Folder the picture goes into.
 
 @example
 ```ts
 await keepPictureOfFailure({ socketPath: '/tmp/nws.sock', folder: '/repo/target/window-test-evidence/from-the-tests/app-1' });
 ```
 */
async function keepPictureOfFailure(
  {
    socketPath,
    folder,
  }: {
    readonly socketPath: string;
    readonly folder: string;
  },
): Promise<void> {
  /**
   The picture's path.
   */
  const picture = join(
    folder,
    'window.png',
  );
  try {
    await mkdir(
      folder,
      { recursive: true, },
    );
    /**
     What the compositor answered.
     */
    const reply = await sendControlCommand({
      command: `screenshot ${picture}`,
      socketPath,
    },);
    process.stdout
      .write(reply.startsWith('ok',)
        ? `the picture of the window: ${picture}\n`
        : `no picture of the window could be kept: the compositor answered ${reply}\n`,);
  }
  catch (error: unknown) {
    // The test already failed, and a compositor that has ended can make no picture.
    process.stdout
      .write(`no picture of the window could be kept: ${String(error,)}\n`,);
  }
}

//endregion Step execution and screenshots

//region Boundary-test driver

/**
 Runs a staged Electron app through this repo's pure-Wayland boundary harness.
 
 @param appDir - Optional staged app directory, defaulting to `dist/app`.
 
 @param nestedWaylandBinary - Optional nested compositor binary path.
 
 @param packageRoot - Package directory used as task working directory.
 
 @param repoRoot - Optional repository root, defaulting from package root.
 
 @param screenshotName - Optional screenshot basename captured after steps.
 
 @param statePathEnvironmentVariable - Environment variable receiving test state path.
 
 @param steps - State checkpoints and optional control commands.
 
 @example
 ```ts
 await runWaylandElectronBoundaryTest({ packageRoot: process.cwd(), statePathEnvironmentVariable: 'APP_STATE', steps: [{ expected: { count: 0 } }] });
 ```
 */
export async function runWaylandElectronBoundaryTest(
  {
    appDir,
    appEnvironment = {},
    nestedWaylandBinary,
    packageRoot,
    repoRoot,
    screenshotName = 'after-boundary-test.png',
    statePathEnvironmentVariable,
    steps,
  }: WaylandElectronBoundaryTestOptions,
): Promise<void> {
  assertLinuxHost();

  /**
   Repository root used to locate the nested compositor binary.
   */
  const resolvedRepoRoot = repoRoot ?? defaultRepoRoot({ packageRoot, },);

  /**
   Staged app directory loaded by Electron.
   */
  const resolvedAppDir = appDir ?? defaultAppDir({ packageRoot, },);

  /**
   Nested compositor binary path.
   */
  const resolvedNestedWaylandBinary = nestedWaylandBinary ?? defaultNestedWaylandBinary({
    repoRoot: resolvedRepoRoot,
  },);

  await assertPathAccessible({
    path: resolvedAppDir,
    label: 'staged Electron app',
  },);
  await assertPathAccessible({
    path: resolvedNestedWaylandBinary,
    label: 'nested Wayland compositor binary',
  },);

  /**
   Where a failed run leaves its picture, a folder of this run's own.
   */
  const evidenceFolder = join(
    resolvedRepoRoot,
    windowEvidenceOfTestsFolder,
    `${basename(packageRoot,)}-${String(process.pid,)}`,
  );

  /**
   Temp fixture shared by nested compositor and control client.
   */
  await using fixture = await createWaylandFixture();
  /**
   Throwaway folder pair the caller may fill before the app starts.
   */
  const place = {
    homePath: fixture.homePath,
    root: fixture.root,
  };
  /**
   Variables the app gets, made from the fixture when the caller gave a function.
   */
  const resolvedAppEnvironment = await valueOrMadeFromPlace({
    place,
    value: appEnvironment,
  },);
  /**
   Steps after the caller made them from the fixture.
   */
  const resolvedSteps = await valueOrMadeFromPlace({
    place,
    value: steps,
  },);

  /**
   Nested compositor process hosting Electron.
   */
  const child = spawnNestedWaylandElectron({
    appDir: resolvedAppDir,
    appEnvironment: resolvedAppEnvironment,
    fixture,
    nestedWaylandBinary: resolvedNestedWaylandBinary,
    statePathEnvironmentVariable,
  },);

  try {
    await waitForPath({
      path: fixture.socketPath,
      deadlineMs: socketReadyDeadlineMs,
    },);
    await expectOkControlCommand({
      socketPath: fixture.socketPath,
      command: 'ping',
    },);
    await waitForListedWindow({
      child,
      socketPath: fixture.socketPath,
      deadlineMs: windowReadyDeadlineMs,
    },);

    for (const step of resolvedSteps)
      // oxlint-disable-next-line eslint/no-await-in-loop -- steps intentionally observe state after each command group.
      await runBoundaryStep({
        socketPath: fixture.socketPath,
        statePath: fixture.statePath,
        step,
      },);

    await captureBoundaryScreenshot({
      root: fixture.root,
      screenshotName,
      socketPath: fixture.socketPath,
    },);
    await expectOkControlCommand({
      socketPath: fixture.socketPath,
      command: 'quit',
    },);
  }
  catch (error: unknown) {
    await keepPictureOfFailure({
      socketPath: fixture.socketPath,
      folder: evidenceFolder,
    },);
    await terminateChild({ child, },);
    throw error;
  }

  await waitForSuccessfulExit({ child, },);
  process.stdout
    .write(`${windowBoundaryPassedMark}: ${String(resolvedSteps.length,)} observed state(s) matched in the nested compositor.\n`,);
}

//endregion Boundary-test driver
