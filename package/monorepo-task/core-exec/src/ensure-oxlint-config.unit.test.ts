/**
 Regression controls for the shared Oxlint configuration startup helper.

 Every fixture is a disposable checkout under the test harness scratch root. A stand-in `rolldown` on the fixture's `PATH`
 records each invocation, can fail, and can hold its build open on a watched release file, so the cases exercise the real
 script with no repository cache and no repository output.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import {
  chmodSync,
  existsSync,
  mkdirSync,
  readFileSync,
  rmSync,
  watch,
  writeFileSync,
} from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region Paths and stand-ins

/**
 Startup helper under test, run by Node as the Pants tasks run it.
 */
const ensureOxlintConfigPath = fileURLToPath(new URL('ensure-oxlint-config.ts', import.meta.url,),);

/**
 Environment variable that starts the helper in its internal lock-holder mode.
 */
const LOCKED_MODE_ENVIRONMENT_VARIABLE = 'MONOCHROMATIC_OXLINT_CONFIG_LOCKED';

/**
 Exit status the stand-in `rolldown` reports when asked to fail.
 */
const STAND_IN_FAILURE_STATUS = 9;

/**
 Text the stand-in `rolldown` prints on standard error when asked to fail.
 */
const STAND_IN_FAILURE_MESSAGE = 'fake rolldown: requested failure';

/**
 Prefix of the stand-in `rolldown` start line the test waits for.
 */
const STAND_IN_STARTED_PREFIX = 'started ';

/**
 Environment variable holding the fixture's stand-in invocation log path.
 */
const ROLLDOWN_LOG_VARIABLE = 'FAKE_ROLLDOWN_LOG';

/**
 Environment variable holding the fixture's release watcher directory.
 */
const ROLLDOWN_GATE_VARIABLE = 'FAKE_ROLLDOWN_GATE_DIRECTORY';

/**
 Environment variable asking the stand-in `rolldown` to fail.
 */
const ROLLDOWN_FAIL_VARIABLE = 'FAKE_ROLLDOWN_FAIL';

/**
 Name of the file whose appearance releases a gated stand-in `rolldown`.
 */
const GATE_RELEASE_FILE = 'release';

/**
 Exit status standing for a process that did not exit with a status.
 */
const NO_EXIT_CODE: unique symbol = Symbol('process did not exit with a status',);

/**
 Signal standing for a process that did not end from a signal.
 */
const NO_END_SIGNAL: unique symbol = Symbol('process did not end from a signal',);

/**
 Stand-in `rolldown`, run from the config package directory with inherited standard streams like the real build.
 */
const STAND_IN_ROLLDOWN_COMMONJS = String.raw`
const { appendFileSync, existsSync, mkdirSync, readdirSync, watch, writeFileSync } = require('node:fs');
const { join } = require('node:path');

async function main() {
  const logPath = process.env[${JSON.stringify(ROLLDOWN_LOG_VARIABLE,)}];
  if (logPath) {
    appendFileSync(logPath, 'run ' + String(process.pid) + '\n');
  }
  if (process.env[${JSON.stringify(ROLLDOWN_FAIL_VARIABLE,)}] === '1') {
    process.stderr.write(${JSON.stringify(`${STAND_IN_FAILURE_MESSAGE}\n`,)});
    process.exit(${String(STAND_IN_FAILURE_STATUS,)});
  }
  process.stdout.write(${JSON.stringify(STAND_IN_STARTED_PREFIX,)} + String(process.pid) + '\n');
  const gateDirectory = process.env[${JSON.stringify(ROLLDOWN_GATE_VARIABLE,)}];
  if (gateDirectory && gateDirectory !== '') {
    const releasePath = join(gateDirectory, ${JSON.stringify(GATE_RELEASE_FILE,)});
    await new Promise(function waitForRelease(resolve, reject) {
      if (existsSync(releasePath)) {
        resolve();
        return;
      }
      const watcher = watch(gateDirectory, function onEvent() {
        if (existsSync(releasePath)) {
          watcher.close();
          resolve();
        }
      });
      watcher.on('error', function onError(error) {
        watcher.close();
        reject(error);
      });
      if (existsSync(releasePath)) {
        watcher.close();
        resolve();
      }
    });
  }
  const outputDirectory = join(process.cwd(), 'dist', 'final', 'node');
  mkdirSync(outputDirectory, { recursive: true });
  writeFileSync(join(outputDirectory, 'index.mjs'), 'export default {};\n');
  for (const name of readdirSync(join(process.cwd(), 'src'))) {
    if (name.startsWith('plugin-') && name.endsWith('.ts')) {
      writeFileSync(join(outputDirectory, name.slice(0, -3) + '.mjs'), 'export default {};\n');
    }
  }
}

main().catch(function onFailure(error) {
  process.stderr.write(String(error) + '\n');
  process.exitCode = 1;
});
`;

//endregion Paths and stand-ins

//region Fixture

/**
 One disposable checkout with a stand-in `rolldown` first on `PATH`.
 */
type Fixture = {
  readonly root: string;
  readonly binDirectory: string;
  readonly logPath: string;
  readonly flockLogPath: string;
  readonly gateDirectory: string;
  readonly releasePath: string;
  readonly lockPath: string;
  readonly configPackageDirectory: string;
  readonly outputIndexPath: string;
};

/**
 Write one fixture file, creating its directories first.

 @param root - fixture checkout root
 @param path - repository-relative file path
 @param text - file content
 */
async function writeFixtureFile({
  root,
  path,
  text,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(join(root, path, '..',), { recursive: true, },);
  await writeFile(join(root, path,), text,);
}

/**
 Create one disposable checkout fixture with sources newer or older than outputs as each case needs.

 @param base - disposable directory for this case
 @returns the fixture checkout and its stand-in build paths
 */
async function createFixture(base: string,): Promise<Fixture> {
  const root = join(base, 'checkout',);
  const binDirectory = join(base, 'bin',);
  const gateDirectory = join(base, 'gate',);
  const logPath = join(base, 'rolldown.log',);
  const flockLogPath = join(binDirectory, 'flock.log',);
  const lockPath = join(root, '.cache', 'oxlint-config-build.lock',);
  const configPackageDirectory = join(root, 'package', 'config', 'oxlint',);
  mkdirSync(binDirectory, { recursive: true, },);
  mkdirSync(gateDirectory, { recursive: true, },);
  writeFixtureSync(join(binDirectory, 'rolldown',), `#!${process.execPath}\n${STAND_IN_ROLLDOWN_COMMONJS}`,);
  chmodSync(join(binDirectory, 'rolldown',), 0o755,);
  writeFixtureSync(
    join(binDirectory, 'flock',),
    String.raw`#!${process.execPath}
const { appendFileSync } = require('node:fs');
const { spawnSync } = require('node:child_process');
appendFileSync(${JSON.stringify(flockLogPath,)}, JSON.stringify(process.argv.slice(2)) + '\n');
const result = spawnSync('/usr/bin/flock', process.argv.slice(2), { stdio: 'inherit' });
process.exit(result.status ?? 1);
`,
  );
  chmodSync(join(binDirectory, 'flock',), 0o755,);
  await Promise.all([
    writeFixtureFile({ root, path: 'pants.toml', text: '', },),
    writeFixtureFile({ root, path: 'pnpm-lock.yaml', text: '', },),
    writeFixtureFile({ root, path: 'pnpm-workspace.yaml', text: '', },),
    writeFixtureFile({ root, path: 'package/config/oxlint/package.json', text: '{"type":"module"}\n', },),
    writeFixtureFile({ root, path: 'package/config/oxlint/tsconfig.json', text: '{}\n', },),
    writeFixtureFile({ root, path: 'package/config/oxlint/rolldown.node.config.ts', text: 'export default {};\n', },),
    writeFixtureFile({ root, path: 'package/config/oxlint/src/index.node.ts', text: 'export default {};\n', },),
    writeFixtureFile({ root, path: 'package/config/oxlint/src/plugin-alpha.ts', text: 'export default {};\n', },),
    writeFixtureFile({ root, path: 'package/config/oxlint/src/plugin-beta.ts', text: 'export default {};\n', },),
    writeFixtureFile({ root, path: 'package/oxlint-plugin/sample/package.json', text: '{"type":"module"}\n', },),
    writeFixtureFile({ root, path: 'package/oxlint-plugin/sample/src/index.ts', text: 'export default {};\n', },),
  ],);
  return {
    root,
    binDirectory,
    logPath,
    flockLogPath,
    gateDirectory,
    releasePath: join(gateDirectory, GATE_RELEASE_FILE,),
    lockPath,
    configPackageDirectory,
    outputIndexPath: join(configPackageDirectory, 'dist', 'final', 'node', 'index.mjs',),
  };
}

/**
 Write one small fixture file synchronously before any child starts.

 @param path - file path to write
 @param text - file content
 */
function writeFixtureSync(path: string, text: string,): void {
  writeFileSync(path, text,);
}

//endregion Fixture

//region Running the helper

/**
 One started helper process and what it printed.
 */
type StartedEnsure = {
  readonly child: ChildProcess;
  readonly result: Promise<EnsureRun>;
  readonly waitForStarted: () => Promise<void>;
  readonly output: () => string;
};

/**
 Outcome of one helper invocation.
 */
type EnsureRun = {
  readonly code: number | typeof NO_EXIT_CODE;
  readonly signal: string | typeof NO_END_SIGNAL;
  readonly stdout: string;
  readonly stderr: string;
};

/**
 Build the environment one helper child sees.

 @param fixture - fixture checkout the helper runs in
 @param overrides - extra environment values for this run
 @returns child environment with the fixture's stand-ins first on `PATH`
 */
function childEnvironment({
  fixture,
  overrides = {},
}: {
  readonly fixture: Fixture;
  readonly overrides?: Readonly<Record<string, string>>;
},): NodeJS.ProcessEnv {
  return {
    ...process.env,
    PATH: `${fixture.binDirectory}:/usr/bin:/bin`,
    [ROLLDOWN_LOG_VARIABLE]: fixture.logPath,
    [LOCKED_MODE_ENVIRONMENT_VARIABLE]: '',
    ...overrides,
  };
}

/**
 Start the helper in one fixture.

 @param fixture - fixture checkout the helper runs in
 @param overrides - extra environment values for this run
 @param timeoutMs - longest the case waits for the helper to end
 @returns the started helper and its outcome promise
 */
function startEnsure({
  fixture,
  overrides = {},
  timeoutMs = 20_000,
}: {
  readonly fixture: Fixture;
  readonly overrides?: Readonly<Record<string, string>>;
  readonly timeoutMs?: number;
},): StartedEnsure {
  const child = spawn(
    process.execPath,
    [ensureOxlintConfigPath,],
    {
      cwd: fixture.root,
      env: childEnvironment({
        fixture,
        overrides,
      },),
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Standard streams collected so far.
   */
  const captured = { stdout: '', stderr: '', };
  /**
   Callbacks waiting for the stand-in build to announce its start.
   */
  const startedWaiters: (() => void)[] = [];
  function checkStarted(): void {
    if (!(`${captured.stdout}${captured.stderr}`).includes(STAND_IN_STARTED_PREFIX,)) {
      return;
    }
    for (const waiter of startedWaiters.splice(0,)) {
      waiter();
    }
  }
  child.stdout?.setEncoding('utf8',);
  child.stderr?.setEncoding('utf8',);
  child.stdout?.on('data', function onStdout(chunk: string): void {
    captured.stdout += chunk;
    checkStarted();
  },);
  child.stderr?.on('data', function onStderr(chunk: string): void {
    captured.stderr += chunk;
    checkStarted();
  },);
  /**
   Promise that resolves with the run's outcome, never rejecting so an early case failure leaves no rejection.
   */
  const outcome = Promise.withResolvers<EnsureRun>();
  /**
   Timer that ends a helper that hangs past the case bound.
   */
  const timer = setTimeout(function onTimeout(): void {
    child.kill('SIGKILL',);
    outcome.resolve({
      code: NO_EXIT_CODE,
      signal: NO_END_SIGNAL,
      stdout: captured.stdout,
      stderr: `${captured.stderr}ensure-oxlint-config did not finish in ${String(timeoutMs,)} ms`,
    },);
  }, timeoutMs,);
  child.once('error', function onError(error: Error): void {
    clearTimeout(timer,);
    for (const waiter of startedWaiters.splice(0,)) {
      waiter();
    }
    outcome.resolve({
      code: NO_EXIT_CODE,
      signal: NO_END_SIGNAL,
      stdout: captured.stdout,
      stderr: `${captured.stderr}${String(error,)}`,
    },);
  },);
  child.once('close', function onClose(code: unknown, signal: unknown,): void {
    clearTimeout(timer,);
    for (const waiter of startedWaiters.splice(0,)) {
      waiter();
    }
    outcome.resolve({
      code: (typeof code) === 'number' ? code : NO_EXIT_CODE,
      signal: (typeof signal) === 'string' ? signal : NO_END_SIGNAL,
      stdout: captured.stdout,
      stderr: captured.stderr,
    },);
  },);
  function waitForStarted(): Promise<void> {
    if (`${captured.stdout}${captured.stderr}`.includes(STAND_IN_STARTED_PREFIX,)) {
      return Promise.resolve();
    }
    return new Promise<void>(function waitForStart(resolve, reject,) {
      const waitTimer = setTimeout(function onWaitTimeout(): void {
        reject(new Error(`stand-in rolldown did not start\n${captured.stdout}${captured.stderr}`,),);
      }, timeoutMs,);
      startedWaiters.push(function onStarted(): void {
        clearTimeout(waitTimer,);
        if (`${captured.stdout}${captured.stderr}`.includes(STAND_IN_STARTED_PREFIX,)) {
          resolve();
          return;
        }
        reject(new Error(`stand-in rolldown did not start\n${captured.stdout}${captured.stderr}`,),);
      },);
    },);
  }
  return {
    child,
    result: outcome.promise,
    waitForStarted,
    output: function capturedOutput(): string {
      return `${captured.stdout}${captured.stderr}`;
    },
  };
}

/**
 Run the helper to completion.

 @param fixture - fixture checkout the helper runs in
 @param overrides - extra environment values for this run
 @returns the finished run
 */
async function runEnsure({
  fixture,
  overrides = {},
}: {
  readonly fixture: Fixture;
  readonly overrides?: Readonly<Record<string, string>>;
},): Promise<EnsureRun> {
  return await startEnsure({
    fixture,
    overrides,
  },).result;
}

/**
 Count the stand-in build invocations recorded in a fixture.

 @param fixture - fixture whose stand-in log to read
 @returns invocation count
 */
function buildCount(fixture: Fixture,): number {
  if (!existsSync(fixture.logPath,)) {
    return 0;
  }
  return readFileSync(fixture.logPath, 'utf8',)
    .split('\n',)
    .filter(function isRun(line: string,): boolean {
      return line !== '';
    },)
    .length;
}

/**
 Wait until a fixture's helper reaches its next `flock` invocation.

 @param fixture - fixture whose lock wrapper log to watch
 @param invocation - one-based invocation number to wait for
 @returns arguments of the waited invocation
 */
function waitForFlockCall({ fixture, invocation, }: {
  readonly fixture: Fixture;
  readonly invocation: number;
},): Promise<readonly string[]> {
  function readCalls(): readonly (readonly string[])[] {
    if (!existsSync(fixture.flockLogPath,)) {
      return [];
    }
    return readFileSync(fixture.flockLogPath, 'utf8',)
      .split('\n',)
      .filter(function isRun(line: string,): boolean {
        return line !== '';
      },)
      .map(function parsed(line: string,): readonly string[] {
        return JSON.parse(line,) as readonly string[];
      },);
  }
  return new Promise<readonly string[]>(function wait(resolve, reject,) {
    const watcher = watch(fixture.binDirectory, function changed(): void {
      const calls = readCalls();
      if (calls.length >= invocation) {
        watcher.close();
        resolve(calls[invocation - 1] ?? [],);
      }
    },);
    watcher.on('error', function failed(error: Error): void {
      watcher.close();
      reject(error,);
    },);
  },);
}

//endregion Running the helper

//region Cases

await describe({
  name: 'ensure-oxlint-config',
  children: [
    it({
      name: 'builds missing and stale outputs once, then takes the warm path without touching the lock',
      timeout: 30_000,
      fn: async () => {
        await using disposable = await mkdtempDisposable(join(scratchRoot(), 'ensure-oxlint-warm-',),);
        const fixture = await createFixture(disposable.path,);
        const cold = await runEnsure({ fixture, },);
        expect(cold.code,).toBe(0,);
        expect(cold.stderr,).toBe('',);
        expect(buildCount(fixture,),).toBe(1,);
        expect(existsSync(fixture.outputIndexPath,),).toBe(true,);
        rmSync(fixture.lockPath, { force: true, },);
        writeFileSync(fixture.logPath, '',);
        const warm = await runEnsure({ fixture, },);
        expect(warm.code,).toBe(0,);
        expect(buildCount(fixture,),).toBe(0,);
        expect(existsSync(fixture.lockPath,),).toBe(false,);
        await utimes(fixture.outputIndexPath, new Date(1_000,), new Date(1_000,),);
        const stale = await runEnsure({ fixture, },);
        expect(stale.code,).toBe(0,);
        expect(buildCount(fixture,),).toBe(1,);
      },
    },),
    it({
      name: 'serializes an overlapping cold pair and lets the waiter skip building after the owner finishes',
      timeout: 30_000,
      fn: async () => {
        await using disposable = await mkdtempDisposable(join(scratchRoot(), 'ensure-oxlint-pair-',),);
        const fixture = await createFixture(disposable.path,);
        const first = startEnsure({
          fixture,
          overrides: { [ROLLDOWN_GATE_VARIABLE]: fixture.gateDirectory, },
        },);
        await first.waitForStarted();
        const secondFlockCall = waitForFlockCall({ fixture, invocation: 2, },);
        const second = startEnsure({ fixture, },);
        const secondFlockArgs = await secondFlockCall;
        expect(secondFlockArgs,).toContain(fixture.lockPath,);
        expect(second.output(),).not.toContain(STAND_IN_STARTED_PREFIX,);
        writeFileSync(fixture.releasePath, '',);
        const [firstRun, secondRun,] = await Promise.all([first.result, second.result,],);
        expect(firstRun.code,).toBe(0,);
        expect(secondRun.code,).toBe(0,);
        expect(buildCount(fixture,),).toBe(1,);
      },
    },),
    it({
      name: 'keeps a failed build visible and builds again on a later retry',
      timeout: 30_000,
      fn: async () => {
        await using disposable = await mkdtempDisposable(join(scratchRoot(), 'ensure-oxlint-failure-',),);
        const fixture = await createFixture(disposable.path,);
        const failed = await runEnsure({
          fixture,
          overrides: { [ROLLDOWN_FAIL_VARIABLE]: '1', },
        },);
        expect(failed.code,).toBe(STAND_IN_FAILURE_STATUS,);
        expect(failed.stderr,).toContain(STAND_IN_FAILURE_MESSAGE,);
        expect(existsSync(fixture.outputIndexPath,),).toBe(false,);
        expect(buildCount(fixture,),).toBe(1,);
        const retry = await runEnsure({ fixture, },);
        expect(retry.code,).toBe(0,);
        expect(buildCount(fixture,),).toBe(2,);
        expect(existsSync(fixture.outputIndexPath,),).toBe(true,);
      },
    },),
    it({
      name: 'recovers from an interrupted writer and builds on the next invocation',
      timeout: 30_000,
      fn: async () => {
        await using disposable = await mkdtempDisposable(join(scratchRoot(), 'ensure-oxlint-stopped-',),);
        const fixture = await createFixture(disposable.path,);
        const interrupted = startEnsure({
          fixture,
          overrides: { [ROLLDOWN_GATE_VARIABLE]: fixture.gateDirectory, },
        },);
        await interrupted.waitForStarted();
        interrupted.child.kill('SIGKILL',);
        const interruptedRun = await interrupted.result;
        expect(interruptedRun.signal,).toBe('SIGKILL',);
        const retry = await runEnsure({ fixture, },);
        expect(retry.code,).toBe(0,);
        expect(buildCount(fixture,),).toBe(2,);
        expect(existsSync(fixture.outputIndexPath,),).toBe(true,);
      },
    },),
    it({
      name: 'keeps separate checkouts from blocking each other',
      timeout: 30_000,
      fn: async () => {
        await using firstDisposable = await mkdtempDisposable(join(scratchRoot(), 'ensure-oxlint-checkout-a-',),);
        await using secondDisposable = await mkdtempDisposable(join(scratchRoot(), 'ensure-oxlint-checkout-b-',),);
        const firstFixture = await createFixture(firstDisposable.path,);
        const secondFixture = await createFixture(secondDisposable.path,);
        const first = startEnsure({
          fixture: firstFixture,
          overrides: { [ROLLDOWN_GATE_VARIABLE]: firstFixture.gateDirectory, },
        },);
        await first.waitForStarted();
        const second = await runEnsure({ fixture: secondFixture, },);
        expect(second.code,).toBe(0,);
        expect(existsSync(secondFixture.outputIndexPath,),).toBe(true,);
        writeFileSync(firstFixture.releasePath, '',);
        const firstRun = await first.result;
        expect(firstRun.code,).toBe(0,);
      },
    },),
  ],
},);

//endregion Cases
