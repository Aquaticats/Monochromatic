/**
 Child launcher tests against real sops/age fixtures.

 Every case uses a disposable encrypted store and a synthetic sentinel value.
 The child is the built CLI artifact, so environment construction, redaction,
 exit status, signal propagation, and failure diagnostics are exercised at the
 user boundary.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import {
  existsSync,
} from 'node:fs';
import {
  mkdir,
  readdir,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createSopsFixture,
  createTempRoot,
  readerEnvironment,
} from './fixture.ts';

//region Constants

/**
 Built CLI entry point spawned by every case.
 */
const CLI_PATH = join(
  import.meta.dirname,
  '..',
  'dist',
  'final',
  'node',
  'bin.mjs',
);

/**
 Sentinel value for the first stored key.
 */
const EXA_VALUE = 'sentinel-exec-exa-value';

/**
 Sentinel value for the second stored key.
 */
const LINKUP_VALUE = 'sentinel-exec-linkup-value';

/**
 Sentinel value for a stored key that is never requested.
 */
const UNREQUESTED_VALUE = 'sentinel-exec-unrequested-value';

/**
 Environment value that must win over the stored value.
 */
const OVERRIDE_VALUE = 'sentinel-exec-override-value';

/**
 Marker that must replace the first key's value.
 */
const MASKED_EXA = '[masked secret value of EXA_API_KEY]';

/**
 Marker that must replace the second key's value.
 */
const MASKED_LINKUP = '[masked secret value of LINKUP_API_KEY]';

/**
 Marker that must replace the override value.
 */
const MASKED_OVERRIDE = MASKED_EXA;

/**
 Bound on one CLI process so a broken signal path cannot hang the suite.
 */
const CLI_TIMEOUT_MS = 30_000;

//endregion Constants

//region Fixtures

/**
 Shared disposable store holding three sentinel values.
 */
await using fixture = await createSopsFixture({
  values: {
    EXA_API_KEY: EXA_VALUE,
    LINKUP_API_KEY: LINKUP_VALUE,
    UNREQUESTED_KEY: UNREQUESTED_VALUE,
  },
},);

/**
 Disposable root for empty homes, empty paths, and marker files.
 */
await using temp = await createTempRoot({ prefix: 'env-local-json-exec-', },);

/**
 Log directory for spawned CLI processes so the logger never writes under the
 fixture root.
 */
const logDirectory = join(temp.root, 'cli-logs',);
await mkdir(logDirectory, { recursive: true, },);

//endregion Fixtures

//region Helpers

/**
 Captured CLI process result.
 */
type CliResult = {
  /**
   Numeric exit code, absent when terminated by a signal.
   */
  readonly code?: number;

  /**
   Terminating signal, absent for a normal exit.
   */
  readonly signal?: NodeJS.Signals;

  /**
   Whole captured standard output.
   */
  readonly stdout: string;

  /**
   Whole captured standard error.
   */
  readonly stderr: string;
};

/**
 Environment that can decrypt the shared fixture store.
 */
const fixtureEnvironment = readerEnvironment({
  extra: {
    ENV_LOCAL_JSON_PATH: fixture.storePath,
    MONOCHROMATIC_LOG_DIRECTORY: logDirectory,
    SOPS_AGE_KEY_FILE: fixture.identityPath,
  },
  home: fixture.root,
},);

/**
 Runs the built CLI and captures its streams.

 @param argv - arguments after the CLI script path

 @param env - complete environment for the CLI process

 @param cwd - working directory for the CLI process

 @param onStdout - optional hook called with each standard output chunk

 @returns exit status, signal, and both captured streams

 @throws Error when the CLI process cannot be spawned

 @example
 ```ts
 const result = await runCli({ argv: ['exec'], env, cwd });
 ```
 */
async function runCli({
  argv,
  env,
  cwd,
  onStdout,
}: {
  readonly argv: readonly string[];
  readonly env: Readonly<Record<string, string>>;
  readonly cwd: string;
  readonly onStdout?: (child: ChildProcess, chunk: string,) => void;
},): Promise<CliResult> {
  /**
   CLI child process.
   */
  const child = spawn(
    process.execPath,
    [
      CLI_PATH,
      ...argv,
    ],
    {
      cwd,
      env: { ...env, },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  child.stdout?.setEncoding('utf8',);
  child.stderr?.setEncoding('utf8',);
  /**
   Captured standard output chunks.
   */
  const stdout: string[] = [];
  /**
   Captured standard error chunks.
   */
  const stderr: string[] = [];
  /**
   Deadline guard that kills a stuck CLI process.
   */
  const timer = setTimeout(
    function stopHungCli(): void {
      child.kill('SIGKILL',);
    },
    CLI_TIMEOUT_MS,
  );
  timer.unref();
  child.stdout?.on(
    'data',
    function collectStdout(chunk: string,): void {
      stdout.push(chunk,);
      onStdout?.(child, chunk,);
    },
  );
  child.stderr?.on(
    'data',
    function collectStderr(chunk: string,): void {
      stderr.push(chunk,);
    },
  );
  /**
   Exit status or signal reported by the CLI process.
   */
  const outcome = await new Promise<{
    readonly code?: number;
    readonly signal?: NodeJS.Signals;
  }>(function waitForCli(
    resolve,
    reject,
  ): void {
    child.once(
      'error',
      function onSpawnError(error: Error,): void {
        clearTimeout(timer,);
        reject(error,);
      },
    );
    child.once(
      'close',
      function onClose(
        code,
        signal,
      ): void {
        clearTimeout(timer,);
        if ((typeof code) === 'number') {
          resolve({ code, },);
          return;
        }
        if ((typeof signal) === 'string') {
          resolve({ signal, },);
          return;
        }
        resolve({ code: 1, },);
      },
    );
  },);
  return {
    ...outcome,
    stderr: stderr.join('',),
    stdout: stdout.join('',),
  };
}

//endregion Helpers

await describe({
  name: 'env-local-json exec',
  children: [
    it({
      name: 'adds only requested store keys and masks stdout and stderr',
      fn: async () => {
        /**
         Child prints both requested values and whether the unrequested key exists.
         */
        const script = `
          const unrequested = process.env.UNREQUESTED_KEY ?? 'absent';
          process.stdout.write('out:' + process.env.EXA_API_KEY + ':' + unrequested + '\\n');
          process.stderr.write('err:' + process.env.LINKUP_API_KEY + '\\n');
        `;
        const result = await runCli({
          argv: [
            'exec',
            '--keys',
            'EXA_API_KEY',
            'LINKUP_API_KEY',
            '--',
            process.execPath,
            '-e',
            script,
          ],
          cwd: fixture.root,
          env: fixtureEnvironment,
        },);
        expect(result.code,).toBe(0,);
        expect(result.signal,).toBeUndefined();
        expect(result.stdout,).toBe(`out:${MASKED_EXA}:absent\n`,);
        expect(result.stderr,).toBe(`err:${MASKED_LINKUP}\n`,);
        expect(result.stdout,).not.toContain(EXA_VALUE,);
        expect(result.stdout,).not.toContain(UNREQUESTED_VALUE,);
        expect(result.stderr,).not.toContain(LINKUP_VALUE,);
      },
    },),
    it({
      name: 'keeps an environment value over the store and redacts it without reading the store',
      fn: async () => {
        /**
         Child prints the overridden value.
         */
        const script = `process.stdout.write('value:' + process.env.EXA_API_KEY);`;
        const result = await runCli({
          argv: [
            'exec',
            '--keys',
            'EXA_API_KEY',
            '--',
            process.execPath,
            '-e',
            script,
          ],
          cwd: fixture.root,
          env: {
            EXA_API_KEY: OVERRIDE_VALUE,
            HOME: fixture.root,
            MONOCHROMATIC_LOG_DIRECTORY: logDirectory,
          },
        },);
        expect(result.code,).toBe(0,);
        expect(result.stdout,).toBe(`value:${MASKED_OVERRIDE}`,);
        expect(result.stdout,).not.toContain(OVERRIDE_VALUE,);
        expect(result.stdout,).not.toContain(EXA_VALUE,);
      },
    },),
    it({
      name: 'masks a value split across delayed output writes on both streams',
      fn: async () => {
        /**
         Child writes one value in two delayed pieces to stdout and to stderr.
         */
        const script = `
          const value = process.env.EXA_API_KEY;
          process.stdout.write(value.slice(0, 7));
          setTimeout(function finishOut() {
            process.stdout.write(value.slice(7) + '\\n');
            process.stderr.write('err:' + value.slice(0, 5));
            setTimeout(function finishErr() {
              process.stderr.write(value.slice(5) + '\\n');
            }, 20);
          }, 20);
        `;
        const result = await runCli({
          argv: [
            'exec',
            '--keys',
            'EXA_API_KEY',
            '--',
            process.execPath,
            '-e',
            script,
          ],
          cwd: fixture.root,
          env: fixtureEnvironment,
        },);
        expect(result.code,).toBe(0,);
        expect(result.stdout,).toBe(`${MASKED_EXA}\n`,);
        expect(result.stderr,).toBe(`err:${MASKED_EXA}\n`,);
        expect(result.stdout,).not.toContain(EXA_VALUE,);
        expect(result.stderr,).not.toContain(EXA_VALUE,);
      },
    },),
    it({
      name: 'passes the child exit status through and masks its failing output',
      fn: async () => {
        /**
         Child writes both streams and exits with a non-zero status.
         */
        const script = `
          process.stdout.write('out:' + process.env.EXA_API_KEY);
          process.stderr.write('err:' + process.env.EXA_API_KEY);
          process.exitCode = 7;
        `;
        const result = await runCli({
          argv: [
            'exec',
            '--keys',
            'EXA_API_KEY',
            '--',
            process.execPath,
            '-e',
            script,
          ],
          cwd: fixture.root,
          env: fixtureEnvironment,
        },);
        expect(result.code,).toBe(7,);
        expect(result.signal,).toBeUndefined();
        expect(result.stdout,).toBe(`out:${MASKED_EXA}`,);
        expect(result.stderr,).toBe(`err:${MASKED_EXA}`,);
      },
    },),
    it({
      name: 'masks a spawn failure message that names the secret-bearing program path',
      fn: async () => {
        /**
         Missing program path that contains the first secret value.
         */
        const missingProgram = join(
          fixture.root,
          `missing-${EXA_VALUE}`,
        );
        const result = await runCli({
          argv: [
            'exec',
            '--keys',
            'EXA_API_KEY',
            '--',
            missingProgram,
          ],
          cwd: fixture.root,
          env: fixtureEnvironment,
        },);
        expect(result.code,).toBe(1,);
        expect(result.stdout,).toBe('',);
        expect(result.stderr,).toContain('could not start',);
        expect(result.stderr,).toContain(MASKED_EXA,);
        expect(result.stderr,).not.toContain(EXA_VALUE,);
      },
    },),
    it({
      name: 'propagates a signal that terminated the child after flushing redacted output',
      fn: async () => {
        /**
         Child writes its redacted line and then kills itself with SIGTERM.
         */
        const script = `
          const value = process.env.EXA_API_KEY;
          process.stdout.write('bye:' + value, function afterWrite() {
            process.kill(process.pid, 'SIGTERM');
          });
        `;
        const result = await runCli({
          argv: [
            'exec',
            '--keys',
            'EXA_API_KEY',
            '--',
            process.execPath,
            '-e',
            script,
          ],
          cwd: fixture.root,
          env: fixtureEnvironment,
        },);
        expect(result.code,).toBeUndefined();
        expect(result.signal,).toBe('SIGTERM',);
        expect(result.stdout,).toBe(`bye:${MASKED_EXA}`,);
        expect(result.stdout,).not.toContain(EXA_VALUE,);
      },
    },),
    it({
      name: 'forwards a parent SIGTERM to the child and waits for its exit',
      fn: async () => {
        /**
         Child traps SIGTERM, writes a marker, and exits normally.
         */
        const script = `
          process.on('SIGTERM', function onTerm() {
            process.stdout.write('child-term:' + process.env.EXA_API_KEY + '\\n');
            process.exit(0);
          });
          process.stdout.write('ready:' + process.env.EXA_API_KEY + '\\n');
          setInterval(function keepAlive() {}, 1000);
        `;
        /**
         Keeps the hook from signalling more than once.
         */
        const signalState = {
          sent: false,
          seen: '',
        };
        const result = await runCli({
          argv: [
            'exec',
            '--keys',
            'EXA_API_KEY',
            '--',
            process.execPath,
            '-e',
            script,
          ],
          cwd: fixture.root,
          env: fixtureEnvironment,
          onStdout: function onStdout(child: ChildProcess, chunk: string,): void {
            signalState.seen += chunk;
            if ((!signalState.sent) && signalState.seen.includes('ready:',)) {
              signalState.sent = true;
              child.kill('SIGTERM',);
            }
          },
        },);
        expect(result.code,).toBe(0,);
        expect(result.signal,).toBeUndefined();
        expect(result.stdout,).toBe(
          `ready:${MASKED_EXA}\nchild-term:${MASKED_EXA}\n`,
        );
        expect(result.stdout,).not.toContain(EXA_VALUE,);
      },
    },),
    it({
      name: 'fails before starting the child when no identity is usable',
      fn: async () => {
        /**
         Empty home with no identity candidate.
         */
        const emptyHome = join(temp.root, 'empty-home',);
        await mkdir(emptyHome, { recursive: true, },);
        /**
         Marker the child would write if it started.
         */
        const marker = join(temp.root, 'identity-marker',);
        const result = await runCli({
          argv: [
            'exec',
            '--keys',
            'EXA_API_KEY',
            '--',
            process.execPath,
            '-e',
            `require('node:fs').writeFileSync(${JSON.stringify(marker, )}, 'started');`,
          ],
          cwd: fixture.root,
          env: {
            ENV_LOCAL_JSON_PATH: fixture.storePath,
            HOME: emptyHome,
            MONOCHROMATIC_LOG_DIRECTORY: logDirectory,
            PATH: fixtureEnvironment.PATH ?? '',
          },
        },);
        expect(result.code,).toBe(1,);
        expect(result.stdout,).toBe('',);
        expect(result.stderr,).toContain('no usable sops/age identity',);
        expect(result.stderr,).not.toContain(EXA_VALUE,);
        expect(result.stderr,).not.toContain(LINKUP_VALUE,);
        expect(existsSync(marker,),).toBe(false,);
      },
    },),
    it({
      name: 'fails before starting the child when sops is missing from the curated path',
      fn: async () => {
        /**
         Directory with no executable on it.
         */
        const emptyPath = join(temp.root, 'empty-bin',);
        await mkdir(emptyPath, { recursive: true, },);
        /**
         Marker the child would write if it started.
         */
        const marker = join(temp.root, 'sops-marker',);
        const result = await runCli({
          argv: [
            'exec',
            '--keys',
            'EXA_API_KEY',
            '--',
            process.execPath,
            '-e',
            `require('node:fs').writeFileSync(${JSON.stringify(marker, )}, 'started');`,
          ],
          cwd: fixture.root,
          env: {
            ENV_LOCAL_JSON_PATH: fixture.storePath,
            HOME: temp.root,
            MONOCHROMATIC_LOG_DIRECTORY: logDirectory,
            PATH: emptyPath,
            SOPS_AGE_KEY_FILE: fixture.identityPath,
          },
        },);
        expect(result.code,).toBe(1,);
        expect(result.stdout,).toBe('',);
        expect(result.stderr,).toContain('sops executable not found on PATH',);
        expect(result.stderr,).not.toContain(EXA_VALUE,);
        expect(existsSync(marker,),).toBe(false,);
      },
    },),
    it({
      name: 'leaves no plaintext file in the fixture after a redacted child run',
      fn: async () => {
        /**
         Fixture entries before running the child.
         */
        const before = (await readdir(fixture.root,)).toSorted();
        /**
         Child prints one requested value.
         */
        const script = `process.stdout.write(String(process.env.EXA_API_KEY));`;
        const result = await runCli({
          argv: [
            'exec',
            '--keys',
            'EXA_API_KEY',
            '--',
            process.execPath,
            '-e',
            script,
          ],
          cwd: fixture.root,
          env: fixtureEnvironment,
        },);
        expect(result.code,).toBe(0,);
        expect(result.stdout,).toBe(MASKED_EXA,);
        expect((await readdir(fixture.root,)).toSorted(),).toEqual(before,);
        /**
         File contents read to prove no plaintext secret was written.
         */
        const contents = await Promise.all(before.map(
          function readFixtureFile(name: string,): Promise<string> {
            return readFile(
              join(
                fixture.root,
                name,
              ),
              'utf8',
            );
          },
        ),);
        for (const content of contents) {
          expect(content,).not.toContain(EXA_VALUE,);
          expect(content,).not.toContain(LINKUP_VALUE,);
          expect(content,).not.toContain(UNREQUESTED_VALUE,);
        }
      },
    },),
    it({
      name: 'rejects malformed exec usage with exit status 2',
      fn: async () => {
        /**
         Argument vectors missing the separator, a program, or a valid key.
         */
        const cases = [
          ['exec', '--keys', 'EXA_API_KEY', process.execPath,],
          ['exec', '--keys', 'BAD KEY', '--', process.execPath,],
          ['exec', '--keys', 'EXA_API_KEY', '--',],
        ];
        /**
         Results of every malformed invocation.
         */
        const results = await Promise.all(cases.map(
          function runCase(argv: readonly string[]): Promise<CliResult> {
            return runCli({
              argv,
              cwd: fixture.root,
              env: fixtureEnvironment,
            },);
          },
        ),);
        for (const result of results) {
          expect(result.code,).toBe(2,);
          expect(result.stdout,).toBe('',);
          expect(result.stderr,).toContain('usage: env-local-json',);
        }
      },
    },),
  ],
},);
