/**
 The podman hand-over a run's `bin/podman` link starts: with no search path in its environment it still answers `--version` through
 the account's own podman, because the launcher recorded that podman when it made the run's link, and with a record that names the
 hand-over itself it still refuses to call itself.

 Pants fingerprints each candidate of a `system_binary` target with `--version` in an environment with no `PATH`, so a hand-over
 that searched only the `PATH` it was started with exited 1 and Pants passed it over for the distribution's podman, which cannot
 start a container inside the run's confined unit.

 A version question starts no container, so the hand-over answers it both inside a run's unit and outside one, in the account
 session the landing, the push checks and a person's terminal use.

 A machine without an answering user manager or without an account podman fails here with what is missing, and is passed over only
 when the run states that it knows, through that need's variable of `fail-or-skip-a-test-whose-need-is-absent-fixture.ts`. No
 container is started here.

 @module
 */

import { execFile, } from 'node:child_process';
import { randomUUID, } from 'node:crypto';
import {
  access,
  constants as fileSystemConstants,
  mkdir,
  mkdtemp,
  realpath,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  resolve as resolvePath,
} from 'node:path';
import {
  describe,
  expect,
  it,
  type NeedProbe,
  testWithItsNeeds,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type CommandOutput,
  errorCodeOf,
  pathOfARunThatCanStartContainers,
  runCommandWithChildProcess,
} from '../dist/final/node/index.mjs';
import {
  PODMAN_ABSENT_VARIABLE,
  USER_MANAGER_ABSENT_VARIABLE,
  howToGoOnWithoutAnAbsentNeed,
} from './fail-or-skip-a-test-whose-need-is-absent-fixture.ts';

// The empty home gives this process a fresh XDG_RUNTIME_DIR that holds no manager socket, so this test asks the manager
// through the account's standard runtime folder where its private socket lives.
process.env.XDG_RUNTIME_DIR = join('/run/user', String(process.getuid?.() ?? 1_000,),);

/**
 The account's own podman, which the test looks for on the test process's search path, skipping a hand-over link.
 */
const ACCOUNT_PODMAN_NAME = 'podman';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The file the launcher writes beside the run's `podman` link naming the account's own podman.
 */
const ACCOUNT_PODMAN_RECORD_NAME = 'account-podman.json';

/**
 How long a question to this machine's manager or Podman may take, in milliseconds.
 */
const QUESTION_PATIENCE_MILLISECONDS = 60_000;

/**
 How long the hand-over's fingerprint question may take, in milliseconds.
 */
const FINGERPRINT_PATIENCE_MILLISECONDS = 60_000;

/**
 A folder this test may write in, removed when the test ends.
 */
type AThrowawayFolder = {
  /**
   The folder's path, with symbolic links resolved so paths Podman sees match this test's own.
   */
  readonly path: string;

  /**
   Removes the folder and everything under it.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder for this test, under the harness's scratch root.

 @returns the folder, removed when disposed

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<AThrowawayFolder> {
  /**
   The folder's path, with symbolic links resolved.
   */
  const path = await realpath(
    await mkdtemp(join(scratchRoot(), 'podman-hand-over-no-path-',),),
  );
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, {
        recursive: true,
        force: true,
        maxRetries: 5,
        retryDelay: 200,
      },);
    },
  };
}

/**
 Turns one command's answer into the detail a refusal names.

 @param answered - what the command printed and how it ended

 @returns what it printed, what its ending says, or its status
 */
function detailOfManagerAnswer({ answered, }: { readonly answered: CommandOutput },): string {
  /**
   What the answer printed, trimmed.
   */
  const shown = `${answered.stdout}${answered.stderr}`.trim();
  if (shown !== '') {
    return shown;
  }
  return answered.problem ?? `status ${String(answered.status,)}`;
}

/**
 Asks this machine's manager whether it answers at all, with one bounded unit of this probe's own name.

 @param unit - the probe unit's name

 @returns the lack of a manager when it did not answer, and nothing when it did

 @example
 ```ts
 const { lack } = await probeTheManager({ unit: 'probe-manager-1.service' });
 ```
 */
async function probeTheManager({ unit, }: { readonly unit: string },): Promise<NeedProbe> {
  /**
   What the manager answered to the probe unit.
   */
  const answered = await runCommandWithChildProcess({
    command: 'systemd-run',
    words: [
      '--user',
      '--slice=agent-work.slice',
      '--quiet',
      '--collect',
      '--wait',
      `--unit=${unit}`,
      '--property=RuntimeMaxSec=30',
      '--property=CPUQuota=100%',
      '--property=MemoryMax=256M',
      '--property=TasksMax=64',
      '/bin/true',
    ],
    timeoutMilliseconds: QUESTION_PATIENCE_MILLISECONDS,
  },);
  if (answered.status === 0) {
    return {};
  }
  return {
    lack: {
      reason: `no systemd user manager answered systemd-run --user: ${detailOfManagerAnswer({ answered, },)}`,
      variable: USER_MANAGER_ABSENT_VARIABLE,
    },
  };
}

/**
 Finds the account's own podman on a search path, skipping a link that resolves to the hand-over entry.

 @param path - the search path to look through

 @returns the account podman's path, or empty text when no candidate was found

 @example
 ```ts
 const podman = await accountPodmanOnPath({ path: process.env.PATH ?? '', });
 ```
 */
async function accountPodmanOnPath({ path, }: { readonly path: string },): Promise<string> {
  /**
   What each search path folder found, in the search path's order.
   */
  const candidates = await Promise.all(path.split(':',)
    .map(async function candidateIn(folder,) {
      if (folder === '') {
        return '';
      }
      /**
       A candidate podman in this folder.
       */
      const candidate = join(folder, ACCOUNT_PODMAN_NAME,);
      try {
        await access(
          candidate,
          fileSystemConstants.X_OK,
        );
        /**
         What the candidate resolves to, which is this package's hand-over entry for a run's own podman link.
         */
        const resolved = await realpath(candidate,);
        return resolved.includes('hand-a-podman-command-to-the-manager',) ? '' : candidate;
      }
      catch (error) {
        if (errorCodeOf(error,) !== MISSING_PATH_CODE) {
          throw error;
        }
        return '';
      }
    },),);
  return candidates.find(function isFound(candidate,) {
    return candidate !== '';
  },) ?? '';
}

/**
 Runs the hand-over as Pants fingerprints a candidate: the run's `bin/podman` link, with no `PATH` in its environment.

 @param handOver - the run's `bin/podman` link

 @returns what the hand-over printed and how it ended
 */
async function fingerprintTheHandOver({ handOver, }: { readonly handOver: string },): Promise<CommandOutput> {
  /**
   The empty environment Pants starts a candidate binary with to fingerprint it, which carries no `PATH`, no
   `XDG_RUNTIME_DIR` and no `DBUS_SESSION_BUS_ADDRESS`.
   */
  const environment: Record<string, string> = {};
  return await new Promise(function runFingerprint(resolve,) {
    // execFile keeps the link path as the child's own name, so the hand-over finds the record beside it and Pants sees the same
    // invocation.
    execFile(
      handOver,
      ['--version',],
      {
        encoding: 'utf8',
        env: environment,
        timeout: FINGERPRINT_PATIENCE_MILLISECONDS,
        killSignal: 'SIGKILL',
      },
      function ended(error, stdout, stderr,) {
        if (error === null) {
          resolve({
            status: 0,
            stdout,
            stderr,
          },);
          return;
        }
        /**
         The child's exit status, or minus one when it never ran to an exit.
         */
        const status = ((typeof error.code) === 'number') ? error.code : (-1);
        resolve({
          status,
          stdout: ((typeof stdout) === 'string') ? stdout : '',
          stderr: ((typeof stderr) === 'string') ? stderr : '',
          ...(status === (-1) ? { problem: error.message, } : {}),
        },);
      },
    );
  },);
}

/**
 The account podman on this test process's search path, or empty text when there is none.
 */
const ACCOUNT_PODMAN = await accountPodmanOnPath({ path: process.env.PATH ?? '', },);

/**
 What the first test needs: a manager that answers, then an account podman for the hand-over to reach.

 @returns the first of the two that is missing, or nothing when both are there

 @example
 ```ts
 const { lack, } = await probeWhatTheHandOverNeeds();
 ```
 */
async function probeWhatTheHandOverNeeds(): Promise<NeedProbe> {
  /**
   What the manager answered to the availability probe.
   */
  const manager = await probeTheManager({
    unit: `probe-handover-manager-${String(process.pid,)}-${randomUUID()
      .slice(
        0,
        8,
      )}.service`,
  },);
  if (manager.lack !== undefined) {
    return manager;
  }
  if (ACCOUNT_PODMAN === '') {
    return {
      lack: {
        reason: 'no podman program other than a hand-over link is in any folder of this test process\'s PATH',
        variable: PODMAN_ABSENT_VARIABLE,
      },
    };
  }
  return {};
}

/**
 Whether the first test has what it needs, asked before the tests are named.
 */
const WHAT_THE_HAND_OVER_NEEDS = await probeWhatTheHandOverNeeds();

await describe({
  name: '',
  children: [
    describe({
      name: 'a podman hand-over with no search path',
      children: [
        it({
          name: 'answers --version through the account podman that the launcher recorded beside the link',
          timeout: 120_000,
          ...testWithItsNeeds({ ...WHAT_THE_HAND_OVER_NEEDS, howToGoOn: howToGoOnWithoutAnAbsentNeed, fn: async () => {
            await using folder = await makeFolder();
            /**
             The run folder whose `bin/` the launcher makes.
             */
            const runFolder = join(
              folder.path,
              'run',
            );
            /**
             The folder holding the package's hand-over entry, which the run's link names.
             */
            const packageFolder = resolvePath(
              import.meta.dirname,
              '..',
              'dist',
              'final',
              'node',
            );
            /**
             The search path the launcher resolves the account podman from, without any run's own link.
             */
            const sessionPath = `${dirname(ACCOUNT_PODMAN,)}:/usr/bin:/bin`;
            /**
             The `PATH` the launcher hands the run's unit, with the run's own `bin` folder first.
             */
            const pathOfTheRun = await pathOfARunThatCanStartContainers({
              runFolder,
              packageFolder,
              path: sessionPath,
            },);
            /**
             The run's `bin/podman` link, which is the folder that path puts first.
             */
            const handOver = join(
              pathOfTheRun.split(':',)[0] ?? '',
              ACCOUNT_PODMAN_NAME,
            );
            /**
             What the hand-over answered with no `PATH` at all.
             */
            const answered = await fingerprintTheHandOver({ handOver, },);
            expect({
              status: answered.status,
              stderr: answered.problem === undefined
                ? answered.stderr
                : `${answered.stderr} (${answered.problem})`,
            },).toMatchObject({ status: 0, },);
            expect(answered.stdout,).toContain('podman version ',);
          }, },),
        },),
        it({
          name: 'refuses a record that names the hand-over itself and answers no version',
          timeout: 120_000,
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The run folder whose `bin/` holds a link and a record that points back at that link.
             */
            const runFolder = join(
              folder.path,
              'run',
            );
            /**
             The folder the run's `bin/` goes in.
             */
            const binFolder = join(
              runFolder,
              'bin',
            );
            await mkdir(
              binFolder,
              { recursive: true, },
            );
            /**
             The run's `bin/podman` link, pointing at this package's hand-over entry.
             */
            const handOver = join(
              binFolder,
              ACCOUNT_PODMAN_NAME,
            );
            await symlink(
              resolvePath(
                import.meta.dirname,
                '..',
                'dist',
                'final',
                'node',
                'hand-a-podman-command-to-the-manager.mjs',
              ),
              handOver,
            );
            await writeFile(
              join(
                binFolder,
                ACCOUNT_PODMAN_RECORD_NAME,
              ),
              `${JSON.stringify({ podman: handOver, },)}\n`,
            );
            /**
             What the hand-over answered with no `PATH` at all.
             */
            const answered = await fingerprintTheHandOver({ handOver, },);
            expect(answered.status,).not.toBe(0,);
            expect(answered.stdout,).not.toContain('podman version ',);
          },
        },),
      ],
    },),
  ],
},);
