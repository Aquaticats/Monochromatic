/**
 Defaults for pure-Wayland Electron boundary tests.
 
 @example
 ```ts
 console.log(nestedScreenSize);
 ```
 */

import {
  join,
  resolve,
} from 'node:path';

//region Paths -- where a boundary test finds its repository, its staged app and the compositor

/**
 Repository root derived from a package root at `package/<family>/<name>`.
 
 @param packageRoot - Package directory used as task working directory.
 
 @returns Repository root path.
 
 @example
 ```ts
 defaultRepoRoot({ packageRoot: process.cwd() });
 ```
 */
export function defaultRepoRoot({ packageRoot, }: { readonly packageRoot: string; },): string {
  return resolve(
    packageRoot,
    '..',
    '..',
    '..',
  );
}

/**
 Staged app directory loaded by Electron.
 
 @param packageRoot - Package directory used as task working directory.
 
 @returns Default staged app directory.
 
 @example
 ```ts
 defaultAppDir({ packageRoot: process.cwd() });
 ```
 */
export function defaultAppDir({ packageRoot, }: { readonly packageRoot: string; },): string {
  return join(
    packageRoot,
    'dist',
    'app',
  );
}

/**
 Path to this repo's nested Wayland compositor binary.
 
 @param repoRoot - Repository root path.
 
 @returns Default nested Wayland compositor binary path.
 
 @example
 ```ts
 defaultNestedWaylandBinary({ repoRoot: '/repo' });
 ```
 */
export function defaultNestedWaylandBinary(
  { repoRoot, }: { readonly repoRoot: string; },
): string {
  return join(
    repoRoot,
    'package',
    'nested-wayland-session',
    'cli',
    'target',
    'release',
    'monochromatic-nested-wayland-session',
  );
}

//endregion Paths

//region The hosted session -- what the compositor and the app are started with

/**
 Nested test screen size.
 
 @example
 ```ts
 console.log(nestedScreenSize);
 ```
 */
export const nestedScreenSize = '800x600';

/**
 Switches that make the nested compositor draw with no display at all, on Mesa's software rasterizer, with a private
 session bus whose settings portal answers "light". No window of a test appears on anybody's screen, and a host with no
 graphics card and no desktop session draws the same way.

 @example
 ```ts
 spawn(nestedWaylandBinary, [...headlessCompositorSwitches, '--socket', socketPath,]);
 ```
 */
export const headlessCompositorSwitches: readonly string[] = [
  '--headless',
  '--gpu',
  'software',
  '--color-scheme',
  'light',
];

/**
 Chromium switch that sends every request of the hosted app to a closed port of this machine, so a boundary test never
 reaches the network. The apps under test load files of their own.

 @example
 ```ts
 spawn(electron, [offlineProxySwitch, appDir,]);
 ```
 */
export const offlineProxySwitch = '--proxy-server=http://127.0.0.1:9';

//endregion The hosted session

//region What a run leaves -- the line a pass prints and the picture a failure keeps

/**
 What the line a passing boundary test prints starts with. The push checks count a window test as run only when its
 output holds this line (`package/monorepo-task/core-exec/src/ci-push-checks-window-tests-judges.ts`).

 @example
 ```ts
 process.stdout.write(`${windowBoundaryPassedMark}: 2 observed state(s) matched\n`);
 ```
 */
export const windowBoundaryPassedMark = 'Window boundary test passed';

/**
 Where a boundary test that failed leaves a picture of the compositor's screen, from the repository root. The push checks
 upload it from a red run, beside what the window tests of the Rust programs leave there.

 @example
 ```ts
 join(repoRoot, windowEvidenceOfTestsFolder, 'app-counter-123',);
 ```
 */
export const windowEvidenceOfTestsFolder = 'target/window-test-evidence/from-the-tests';

//endregion What a run leaves

//region Deadlines -- how long each wait may take before the test fails

/**
 Deadline for the hosted app to open a window, in milliseconds. On 2026-12-25, with a load average of 220 on 30 threads,
 the counter app reported its first state 74 s after the compositor's socket appeared; an idle run takes some seconds.

 @example
 ```ts
 console.log(windowReadyDeadlineMs);
 ```
 */
export const windowReadyDeadlineMs = 180_000;

/**
 Polling interval for socket and state readiness checks, in milliseconds.
 
 @example
 ```ts
 console.log(pollIntervalMs);
 ```
 */
export const pollIntervalMs = 50;

/**
 Deadline for compositor socket readiness, in milliseconds. Sixty seconds is what the window tests of the Rust programs
 give a step (`STEP_LIMIT` in `package/nested-wayland-session/starting-a-program-in-a-test-rust`). Ten were too few: on
 2026-12-25, with a load average of 249 on 30 threads, the compositor was still making its GL context after ten.
 
 @example
 ```ts
 console.log(socketReadyDeadlineMs);
 ```
 */
export const socketReadyDeadlineMs = 60_000;

/**
 Deadline for renderer state observation, in milliseconds. A step's time, as for the socket, since the app is drawn and
 runs on the same busy machine.
 
 @example
 ```ts
 console.log(stateReadyDeadlineMs);
 ```
 */
export const stateReadyDeadlineMs = 60_000;

/**
 Deadline for one compositor control-socket command, in milliseconds. A step's time, as for the socket.
 
 @example
 ```ts
 console.log(controlResponseDeadlineMs);
 ```
 */
export const controlResponseDeadlineMs = 60_000;

/**
 Deadline for hosted app shutdown after `quit`, in milliseconds.
 
 @example
 ```ts
 console.log(shutdownDeadlineMs);
 ```
 */
export const shutdownDeadlineMs = 10_000;

/**
 How often the removal of a folder the hosted app writes into is tried again, each time waiting one poll interval longer,
 about ten seconds in all. A stopped compositor's app lives on for a moment and writes: in run 51743102140 of
 `push-checks.yml` the removal of its home failed with `ENOTEMPTY`, and that error stood in front of the test's own.

 @example
 ```ts
 await rm(homePath, { recursive: true, maxRetries: appFolderRemovalRetries, retryDelay: pollIntervalMs, },);
 ```
 */
export const appFolderRemovalRetries = 20;

//endregion Deadlines

//region Fixture -- the paths one run of a boundary test owns

/**
 Runtime values allocated for a single boundary test run.
 
 @example
 ```ts
 const fixture: WaylandBoundaryFixture = {
   root: '/tmp/x',
   homePath: '/tmp/x/home',
   runtimePath: '/run/user/1000/nws-abc',
   socketPath: '/run/user/1000/nws-abc/control.sock',
   statePath: '/tmp/x/state.json',
   [Symbol.asyncDispose]: async () => {},
 };
 ```
 */
export type WaylandBoundaryFixture = {
  readonly root: string;
  /**
   The hosted app's `HOME`, so it reads and writes nothing of the account's own.
   */
  readonly homePath: string;
  /**
   The compositor's and the app's `XDG_RUNTIME_DIR`, short enough for the sockets under it.
   */
  readonly runtimePath: string;
  readonly socketPath: string;
  readonly statePath: string;

  /**
   Removes temporary fixture files at end of boundary-test scope.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

//region The fixture place a caller fills

/**
 A folder inside one test run's throwaway fixture, handed to a caller that fills the app's folder there before the app
 starts.

 @example
 ```ts
 const place: WaylandFixturePlace = { homePath: '/run/x/home', root: '/run/x' };
 ```
 */
export type WaylandFixturePlace = {
  /**
   The fixture's root folder, removed when the test run ends.
   */
  readonly root: string;
  /**
   The app's own home folder, set as HOME, empty when the run starts and removed when the run ends.
   */
  readonly homePath: string;
};

/**
 A value a caller gives either as it stands or as a function of the run's throwaway fixture place, so a test can create
 the folder its app browses inside that place with the app's own throwaway HOME.

 @example
 ```ts
 const appEnvironment: WaylandPlaced<Readonly<Record<string, string>>> = ({ homePath, }) => ({ APP_ROOT: homePath });
 ```
 */
export type WaylandPlaced<T> = T | ((place: WaylandFixturePlace,) => Promise<T> | T);

/**
 Whether a placed value is a function that makes it from the run's fixture place.

 @param value - the value to check

 @returns whether the value is that function

 @example
 ```ts
 isFunctionOfPlace({ value: ({ homePath, }) => ({ APP_ROOT: homePath }) }); // true
 ```
 */
function isFunctionOfPlace<T>({ value, }: { readonly value: WaylandPlaced<T>; },): value is (place: WaylandFixturePlace,) => Promise<T> | T {
  return (typeof value) === 'function';
}

/**
 Answers a placed value as it stands, or made by its function from the run's fixture place.

 @param value - the value, or a function that makes it from the fixture place

 @param place - the throwaway folder pair of this run

 @returns the value

 @example
 ```ts
 const env = await valueOrMadeFromPlace({ value: ({ homePath, }) => ({ APP_ROOT: homePath }), place });
 ```
 */
export async function valueOrMadeFromPlace<T>({
  value,
  place,
}: {
  readonly value: WaylandPlaced<T>;
  readonly place: WaylandFixturePlace;
},): Promise<T> {
  if (isFunctionOfPlace({ value, },))
    return await value(place,);
  return value;
}

//endregion The fixture place a caller fills

//endregion Fixture
