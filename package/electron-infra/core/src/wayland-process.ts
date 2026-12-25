/**
 Process helpers for pure-Wayland Electron boundary tests.
 
 @example
 ```ts
 const fixture = await createWaylandFixture();
 ```
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  rm,
} from 'node:fs/promises';
import { createRequire, } from 'node:module';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  appFolderRemovalRetries,
  headlessCompositorSwitches,
  nestedScreenSize,
  offlineProxySwitch,
  pollIntervalMs,
  shutdownDeadlineMs,
  type WaylandBoundaryFixture,
} from './wayland-constants.js';

//region Electron binary lookup

/**
 CommonJS require rooted at this tool so the Electron binary path can be read.
 
 @example
 ```ts
 console.log(typeof require);
 ```
 */
const require = createRequire(import.meta.url,);

/**
 Options required to spawn nested Wayland hosting Electron.
 
 @example
 ```ts
 const options: SpawnNestedWaylandElectronOptions = { appDir: '/tmp/app', fixture, nestedWaylandBinary: '/bin/nws', statePathEnvironmentVariable: 'STATE' };
 ```
 */
export type SpawnNestedWaylandElectronOptions = {
  /**
   Variables the app under test reads, handed to it beside the harness's own, which they cannot replace.
   */
  readonly appEnvironment?: Readonly<Record<string, string>>;
  readonly appDir: string;
  readonly fixture: WaylandBoundaryFixture;
  readonly nestedWaylandBinary: string;
  readonly statePathEnvironmentVariable: string;
};

/**
 Parses value exported by the `electron` launcher package.
 
 @param value - Unknown value returned by `require('electron')`.
 
 @returns Absolute Electron executable path.
 
 @throws Error when package did not return a string path.
 
 @example
 ```ts
 parseElectronBinaryPath({ value: '/path/to/electron' });
 ```
 */
function parseElectronBinaryPath({ value, }: { readonly value: unknown; },): string {
  if ((typeof value) !== 'string')
    throw new Error('The electron package did not resolve to a binary path.',);

  return value;
}

/**
 Returns installed Electron binary path.
 
 @returns Electron executable path from launcher package.
 
 @example
 ```ts
 const electron = electronBinaryPath();
 ```
 */
export function electronBinaryPath(): string {
  return parseElectronBinaryPath({ value: require('electron',) as unknown, },);
}

//endregion Electron binary lookup

//region Fixture temp paths

/**
 Where the runtime folder of one boundary test is made: the session's `XDG_RUNTIME_DIR` when there is one, and
 `~/temp/agent` otherwise, as a hosted runner has no login session. The compositor binds its session bus under the
 folder, and D-Bus refuses a long socket path, which the scratch root of the test harness would give.
 
 @returns Parent folder of the runtime folder.
 
 @example
 ```ts
 runtimeParent(); // '/run/user/1000'
 ```
 */
function runtimeParent(): string {
  /**
   Runtime folder of the session that runs the test, empty when it has none.
   */
  const inherited = process.env
    .XDG_RUNTIME_DIR
    ?? '';
  return inherited === ''
    ? join(
      homedir(),
      'temp',
      'agent',
    )
    : inherited;
}

/**
 Creates temp paths for socket, state file, screenshot output, and the hosted app's own `HOME` and runtime folder.
 
 @returns Boundary-test temp fixture paths.
 
 @example
 ```ts
 const fixture = await createWaylandFixture();
 ```
 */
export async function createWaylandFixture(): Promise<WaylandBoundaryFixture> {
  /**
   Temporary root directory for this test run.
   */
  const directory = await usingTempDirectory({ prefix: 'electron-wayland-', },);
  /**
   Absolute path of the fixture root.
   */
  const { path: root, } = directory;
  /**
   Folder the runtime folder is made in.
   */
  const parent = runtimeParent();
  await mkdir(
    parent,
    { recursive: true, },
  );
  /**
   The runtime folder, which only this account can open.
   */
  const runtime = await usingTempDirectory({
    parent,
    prefix: 'nws-',
  },);
  /**
   The hosted app's home.
   */
  const homePath = join(
    root,
    'home',
  );
  await mkdir(homePath,);

  return {
    root,
    homePath,
    runtimePath: runtime.path,
    socketPath: join(
      runtime.path,
      'control.sock',
    ),
    statePath: join(
      root,
      'state.json',
    ),
    async [Symbol.asyncDispose](): Promise<void> {
      // The app of a test that failed can outlive the compositor for a moment and still write into these two folders.
      for (const written of [
        homePath,
        runtime.path,
      ]) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- one folder after the other; both are small.
        await rm(
          written,
          {
            force: true,
            maxRetries: appFolderRemovalRetries,
            recursive: true,
            retryDelay: pollIntervalMs,
          },
        );
      }
      await directory[Symbol.asyncDispose]();
    },
  };
}

//endregion Fixture temp paths

//region Nested compositor spawn

/**
 Spawns a headless nested Wayland session hosting an Electron app. The session gets none of the desktop's variables: no
 `DISPLAY`, no `WAYLAND_DISPLAY` and no session bus of the account.
 
 @param appDir - Staged Electron app directory.
 
 @param appEnvironment - Variables the app under test reads.
 
 @param fixture - Temp paths shared with control client.
 
 @param nestedWaylandBinary - Nested compositor binary path.
 
 @param statePathEnvironmentVariable - Environment variable receiving state path.
 
 @returns Spawned nested compositor process.
 
 @example
 ```ts
 const child = spawnNestedWaylandElectron({ appDir: '/tmp/app', fixture, nestedWaylandBinary: '/bin/nws', statePathEnvironmentVariable: 'STATE' });
 ```
 */
export function spawnNestedWaylandElectron(
  {
    appDir,
    appEnvironment = {},
    fixture,
    nestedWaylandBinary,
    statePathEnvironmentVariable,
  }: SpawnNestedWaylandElectronOptions,
): ChildProcess {
  /**
   Electron executable provided by the installed Electron package.
   */
  const electron = electronBinaryPath();

  return spawn(
    nestedWaylandBinary,
    [
      ...headlessCompositorSwitches,
      '--socket',
      fixture.socketPath,
      '--size',
      nestedScreenSize,
      '--',
      electron,
      offlineProxySwitch,
      appDir,
    ],
    {
      env: {
        ...appEnvironment,
        PATH: process.env
          .PATH
          ?? '',
        HOME: fixture.homePath,
        XDG_RUNTIME_DIR: fixture.runtimePath,
        XDG_SESSION_TYPE: 'wayland',
        LANG: 'C.UTF-8',
        NO_COLOR: '1',
        [statePathEnvironmentVariable]: fixture.statePath,
      },
      stdio: 'inherit',
    },
  );
}

//endregion Nested compositor spawn

//region Exit observation

/**
 Formats a Node child-process exit event payload for diagnostics.
 
 @param code - Raw exit code payload.
 
 @param signal - Raw exit signal payload.
 
 @returns Human-readable exit status.
 
 @example
 ```ts
 formatExitStatus({ code: 0, signal: 'SIGTERM' });
 ```
 */
function formatExitStatus(
  {
    code,
    signal,
  }: {
    readonly code: number | string;
    readonly signal: string;
  },
): string {
  return `code ${code} signal ${signal}`;
}

/**
 Checks whether a value is an indexable unknown array.
 
 @param value - Value to check.
 
 @returns Whether value is an array of unknown entries.
 
 @example
 ```ts
 isReadonlyUnknownArray([0]);
 ```
 */
function isReadonlyUnknownArray(value: unknown,): value is readonly unknown[] {
  return Array.isArray(value,);
}

/**
 Parses Node's child-process `exit` event payload.
 
 @param value - Raw payload returned by `events.once`.
 
 @returns Raw exit status values.
 
 @throws Error when event payload is unexpectedly shaped.
 
 @example
 ```ts
 parseExitEvent({ value: [0, null] });
 ```
 */
function parseExitEvent(
  { value, }: { readonly value: unknown; },
): {
  readonly code: number | string;
  readonly signal: string;
} {
  if (!isReadonlyUnknownArray(value,))
    throw new Error('Child-process exit event payload was not an array.',);

  /**
   Raw exit code and signal payloads from Node's `exit` event.
   */
  const [code, signal,] = value;
  if ((code !== null) && ((typeof code) !== 'number'))
    throw new Error('Child-process exit code was neither a number nor null.',);
  if ((signal !== null) && ((typeof signal) !== 'string'))
    throw new Error('Child-process exit signal was neither a string nor null.',);

  return {
    code: code ?? 'null',
    signal: signal ?? 'null',
  };
}

/**
 Throws when a parsed exit status is not a successful exit.
 
 @param value - Raw exit event payload from a child process.
 
 @throws Error when the exit code is not zero.
 
 @example
 ```ts
 assertSuccessfulExit({ value: [0, null] });
 ```
 */
function assertSuccessfulExit(
  { value, }: { readonly value: unknown; },
): void {
  /**
   Parsed exit status values.
   */
  const {
    code,
    signal,
  } = parseExitEvent({ value, },);

  if (code !== 0)
    throw new Error(`Nested Wayland session exited with ${formatExitStatus({
      code,
      signal,
    },)}`,
    );
}

/**
 Waits for a child process to exit, escalating to SIGKILL after the deadline.
 
 @param child - Process to observe.
 
 @param deadlineMs - Milliseconds before SIGTERM, with SIGKILL at twice that and
 a timeout failure at four times that.
 
 @mutates child through child.kill timeout termination and once exit-listener registration
 
 @returns Raw exit event payload from the child process.
 
 @throws Error when the child does not exit after SIGKILL.
 
 @example
 ```ts
 await waitForChildExit({ child });
 ```
 */
async function waitForChildExit(
  {
    child,
    deadlineMs = shutdownDeadlineMs,
  }: {
    readonly child: ChildProcess;
    readonly deadlineMs?: number;
  },
): Promise<unknown> {
  if ((child.exitCode !== null) || (child.signalCode !== null))
    return [
      child.exitCode,
      child.signalCode,
    ];

  /**
   Abort signal rejecting the pending exit wait when the final deadline elapses.
   */
  const abort = new AbortController();
  /**
   Milliseconds at which SIGKILL ends a child that ignored SIGTERM.
   */
  const killDeadlineMs = deadlineMs * 2;
  /**
   Milliseconds at which the sleep-after-SIGKILL wait fails with a timeout.
   */
  const failDeadlineMs = killDeadlineMs * 2;
  /**
   Timers sending SIGTERM, sending SIGKILL, and aborting the final wait.
   */
  const deadlineTimers = [
    setTimeout(
      function terminateHungChild(): void {
        child.kill('SIGTERM',);
      },
      deadlineMs,
    ),
    setTimeout(
      function killHungChild(): void {
        child.kill('SIGKILL',);
      },
      killDeadlineMs,
    ),
    setTimeout(
      function failUnendedChild(): void {
        abort.abort(new Error('Nested Wayland session did not exit after SIGKILL',),);
      },
      failDeadlineMs,
    ),
  ];
  /**
   Cleanup guard clearing every deadline timer when the wait settles.
   */
  await using _timerGuard = {
    [Symbol.asyncDispose](): Promise<void> {
      for (const timer of deadlineTimers)
        clearTimeout(timer,);
      return Promise.resolve();
    },
  };

  try {
    /**
     Raw exit event payload from the child process.
     */
    const exit: unknown = await once(
      child,
      'exit',
      { signal: abort.signal, },
    );
    return exit;
  }
  catch (error: unknown) {
    /**
     Signal state carried by the timeout abort.
     */
    const abortSignal = abort.signal;
    /**
     Error the timeout timer passed to the abort call.
     */
    const abortReason: unknown = abortSignal.reason;
    if (
      abortSignal.aborted
        && Error.isError(abortReason,)
    )
      throw abortReason;
    throw error;
  }
}

/**
 Waits for a child process to exit successfully.
 
 @param child - Process to observe.
 
 @param deadlineMs - Milliseconds before SIGTERM, with SIGKILL at twice that and
 a timeout failure at four times that.
 
 @mutates child through child.kill timeout termination and once exit-listener registration
 
 @example
 ```ts
 await waitForSuccessfulExit({ child });
 ```
 */
export async function waitForSuccessfulExit(
  {
    child,
    deadlineMs = shutdownDeadlineMs,
  }: {
    readonly child: ChildProcess;
    readonly deadlineMs?: number;
  },
): Promise<void> {
  assertSuccessfulExit({
    value: await waitForChildExit({
      child,
      deadlineMs,
    },),
  },);
}

/**
 Terminates a child process and waits for it to exit before returning.
 
 @param child - Process to terminate.
 
 @param deadlineMs - Milliseconds before SIGTERM, with SIGKILL at twice that and
 a timeout failure at four times that.
 
 @mutates child through child.kill and once exit-listener registration
 
 @example
 ```ts
 await terminateChild({ child });
 ```
 */
export async function terminateChild(
  {
    child,
    deadlineMs = shutdownDeadlineMs,
  }: {
    readonly child: ChildProcess;
    readonly deadlineMs?: number;
  },
): Promise<void> {
  if ((child.exitCode !== null) || (child.signalCode !== null))
    return;

  child.kill('SIGTERM',);
  await waitForChildExit({
    child,
    deadlineMs,
  },);
}

//endregion Exit observation
