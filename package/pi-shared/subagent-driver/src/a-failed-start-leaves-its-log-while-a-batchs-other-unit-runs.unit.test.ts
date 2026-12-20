/**
 A batch of two entries where the first start fails while the second entry's unit runs: the failed start's log is written beside the
 runs while the other entry still runs, so the session's watcher finds the reason without waiting for the whole batch to end.

 The batch, the retrying start, the pool gate and the launcher are the real files of this package, run against stand-in `systemctl`,
 `git`, `mise`, `systemd-run` and `pi` programs on a `PATH` of the test's own, so nothing here starts a unit or makes a worktree of
 this repository. The batch staggers its entries by twenty seconds, which is what two entries of this file cost.

 @module
 */

import { spawn, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  BYTES_IN_A_GIBIBYTE,
  FREE_SPACE_FLOOR_BYTES,
} from '../dist/final/node/index.mjs';

/**
 The batch command's entry, run from source so the test exercises the same file the task runs.
 */
const BATCH = new URL('start-pi-runs-from-a-batch-list.ts', import.meta.url,).pathname;

/**
 How long this test's batch may take: its two entries are twenty seconds apart, the second holds its unit until the failure log is
 read, and the launcher's own questions run beside them.
 */
const BATCH_MILLISECONDS = 180_000;

/**
 Milliseconds between looks for a file the stand-ins write, so a fixture that waits for one looks often without spinning.
 */
const LOOK_MILLISECONDS = 20;

/**
 How long the test waits for the second entry's unit to start, and for the batch to end after its unit is released.
 */
const PATIENCE_MILLISECONDS = 90_000;

/**
 A folder a test throws away, holding the programs the batch's chain asks, the runs it starts, and the process folder it counts.
 */
type BareFolder = {
  readonly path: string;
  readonly bins: string;
  readonly runs: string;
  readonly processes: string;
  readonly freeSpaceBytes: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder with a program folder, a runs folder and a process folder holding no process.

 @returns the folder

 @example
 ```ts
 await using folder = await makeBareFolder();
 ```
 */
async function makeBareFolder(): Promise<BareFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-batch-failure-log-',),);
  /**
   Where the stand-in programs live.
   */
  const bins = join(path, 'bin',);
  /**
   Where the runs live.
   */
  const runs = join(path, 'runs',);
  /**
   The process folder, holding no process at all.
   */
  const processes = join(path, 'proc',);
  await mkdir(bins,);
  await mkdir(runs,);
  await mkdir(processes,);
  // The folder marks itself as a checkout, so the launcher reads its checkout folder from the marker rather than walking up to this
  // machine's own checkout.
  await mkdir(join(path, '.git',),);
  return {
    path,
    bins,
    runs,
    processes,
    freeSpaceBytes: String(FREE_SPACE_FLOOR_BYTES + BYTES_IN_A_GIBIBYTE,),
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one stand-in program.

 @param folder - the folder the programs live in

 @param name - the program's name

 @param body - what it does, as a bash body

 @example
 ```ts
 await writeProgram({ folder: bins, name: 'systemd-run', body: 'exit 0', });
 ```
 */
async function writeProgram({
  folder,
  name,
  body,
}: {
  readonly folder: string;
  readonly name: string;
  readonly body: string;
}): Promise<void> {
  /**
   The program's file.
   */
  const file = join(folder, name,);
  await writeFile(file, `#!/usr/bin/env bash\n${body}\n`,);
  await chmod(file, 0o700,);
}

/**
 Writes the stand-ins the batch's chain asks, with a `systemd-run` that marks the second entry's unit as running and holds it until
 the test releases it.

 @param folder - the folder whose programs and runs the batch uses

 @param unitRunning - the file `systemd-run` writes when the second entry's unit starts

 @param releaseUnit - the file whose arrival lets the second entry's unit end

 @example
 ```ts
 await writeStandIns({ folder, unitRunning: '/folder/unit-running', releaseUnit: '/folder/release-unit' });
 ```
 */
async function writeStandIns({
  folder,
  unitRunning,
  releaseUnit,
}: {
  readonly folder: BareFolder;
  readonly unitRunning: string;
  readonly releaseUnit: string;
}): Promise<void> {
  await writeProgram({
    folder: folder.bins,
    name: 'systemctl',
    body: [
      'case "$*" in',
      `  *--property=ExecStart*) printf '%s\\n' 'No such unit' >&2; exit 1 ;;`,
      `  *list-units*) printf '%s' '' ;;`,
      '  *) exit 0 ;;',
      'esac',
    ].join('\n',),
  },);
  await writeProgram({
    folder: folder.bins,
    name: 'git',
    body: [
      'case "$*" in',
      `  *'monochromatic-git-policy-cli --help'*) printf '%s\\n' 'Usage: git monochromatic-git-policy-cli <command> [options]' ;;`,
      `  *'rev-parse --show-toplevel'*) printf '%s\\n' "$FAKE_CHECKOUT" ;;`,
      `  *'rev-parse --path-format=absolute --absolute-git-dir'*) printf '%s\\n' "$FAKE_CHECKOUT/.git" ;;`,
      `  *'rev-parse --path-format=absolute --git-common-dir'*) printf '%s\\n' "$FAKE_CHECKOUT/.git" ;;`,
      `  *'rev-parse --verify'*) exit 0 ;;`,
      `  *'worktree add'*) for word in "$@"; do case "$word" in "$FAKE_CHECKOUT"/*) mkdir --parents "$word" ;; esac; done ;;`,
      `  *'symbolic-ref'*) printf 'refs/heads/feat/a\\n' ;;`,
      `  *'status --porcelain'*) exit 0 ;;`,
      '  *) exit 0 ;;',
      'esac',
    ].join('\n',),
  },);
  await writeProgram({
    folder: folder.bins,
    name: 'launcher',
    body: [
      'case "$*" in',
      `  *'printenv PATH'*) printf '%s\\n' "$FAKE_PATH" ;;`,
      `  *'command -v node'*) printf '%s\\n' "$(command -v node)" ;;`,
      '  *) exit 0 ;;',
      'esac',
    ].join('\n',),
  },);
  await writeProgram({
    folder: folder.bins,
    name: 'systemd-run',
    body: [
      'case "$*" in',
      '  *-manager-check*) exit 0 ;;',
      'esac',
      'runFolder=""',
      'for word in "$@"; do',
      '  case "$word" in',
      `    --run-folder=*) runFolder="\${word#--run-folder=}" ;;`,
      '  esac',
      'done',
      `printf '%s\\n' 'running' > '${unitRunning}'`,
      `while [ ! -f '${releaseUnit}' ]; do sleep 0.02; done`,
      `printf '%s\\n' '{"endReason":"idle"}' > "$runFolder/summary.json"`,
      `printf '%s\\n' 'the run finished its work' > "$runFolder/stderr.log"`,
      'exit 0',
    ].join('\n',),
  },);
  await writeProgram({
    folder: folder.bins,
    name: 'pi',
    body: 'exit 0',
  },);
}

/**
 Writes one finished run of the runs folder, which a launcher sizes its turn cap from.

 @param folder - the folder whose runs folder holds it

 @param name - the run folder's name

 @example
 ```ts
 await writeFinishedRun({ folder, name: 'a-1' });
 ```
 */
async function writeFinishedRun({
  folder,
  name,
}: {
  readonly folder: BareFolder;
  readonly name: string;
}): Promise<void> {
  /**
   The run's own folder.
   */
  const runFolder = join(folder.runs, name,);
  await mkdir(runFolder, { recursive: true, },);
  await writeFile(join(runFolder, 'summary.json',), JSON.stringify({
    endReason: 'idle',
    turns: 40,
  },),);
}

/**
 Waits until a file is there, bounded by the test's patience.

 @param path - the file to look for

 @throws Error when the file is not there inside the bound

 @example
 ```ts
 await waitForFile(unitRunning);
 ```
 */
async function waitForFile(path: string,): Promise<void> {
  /**
   When the wait gives up.
   */
  const deadline = Date.now() + PATIENCE_MILLISECONDS;
  while (Date.now() < deadline) {
    try {
      /* oxlint-disable-next-line eslint/no-await-in-loop -- the file is written by another process on its own schedule, so this test looks again after waiting; see doc/lint/sequential-awaits.md */
      await readFile(path,);
      return;
    }
    catch (error) {
      // The file is not there yet, which is what this wait is for; any other answer is a fault to carry out.
      if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
        throw error;
      }
    }
    /* oxlint-disable-next-line eslint/no-await-in-loop -- the pause between two looks at a file another process writes; see doc/lint/sequential-awaits.md */
    await new Promise(function tick(resolve,) {
      setTimeout(resolve, LOOK_MILLISECONDS,);
    },);
  }
  throw new Error(`the file ${path} was not written inside ${String(PATIENCE_MILLISECONDS,)} ms`,);
}

/**
 What the batch printed and how it ended.

 @param file - the file the running batch writes to, or nothing when the batch has not ended

 @returns whether the log is there and what it holds

 @example
 ```ts
 const log = await logOrNothing(path);
 ```
 */
async function logOrNothing(file: string,): Promise<{ readonly there: boolean; readonly text: string }> {
  try {
    return {
      there: true,
      text: await readFile(
        file,
        'utf8',
      ),
    };
  }
  catch (error) {
    // A log that is not there yet is the state this control checks for; any other failure would hide what the batch wrote.
    if ((error as NodeJS.ErrnoException).code === 'ENOENT') {
      return {
        there: false,
        text: '',
      };
    }
    throw error;
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: 'a failed start beside a running entry',
      children: [
        it({
          name: 'leaves its failure log before the other entry\'s unit ends, so a watcher finds the reason while the batch still runs',
          timeout: BATCH_MILLISECONDS,
          fn: async () => {
            await using folder = await makeBareFolder();
            /**
             The file the stand-in `systemd-run` writes when the second entry's unit starts.
             */
            const unitRunning = join(folder.path, 'unit-running',);
            /**
             The file whose arrival releases the second entry's unit.
             */
            const releaseUnit = join(folder.path, 'release-unit',);
            /**
             The failed entry's log, which the session's watcher reads beside the runs.
             */
            const failureLog = join(folder.runs, 'failed-round-start-failure.log',);
            await writeStandIns({
              folder,
              unitRunning,
              releaseUnit,
            },);
            await Promise.all(['failed-round', 'running-round',].map(async function finishedRunOf(name,) {
              return await writeFinishedRun({
                folder,
                name: `${name}-1`,
              },);
            },),);
            /**
             The prompt of the entry whose start succeeds.
             */
            const runningPrompt = join(folder.path, 'running-prompt.md',);
            await writeFile(runningPrompt, 'Answer with one line.\n',);
            /**
             The batch list: the first entry names a prompt that is not there, so its start fails before its unit, and the second
             entry starts a unit the stand-in holds running.
             */
            const batchFile = join(folder.path, 'batch.json',);
            await writeFile(batchFile, `${JSON.stringify([
              {
                name: 'failed-round',
                branch: 'feat/failed-round',
                prompt: join(folder.path, 'a-prompt-that-is-not-there.md',),
                cpuPercent: 800,
                memory: '1G',
                tasks: 100,
                wall: 600,
              },
              {
                name: 'running-round',
                branch: 'feat/running-round',
                prompt: runningPrompt,
                cpuPercent: 800,
                memory: '1G',
                tasks: 100,
                wall: 600,
              },
            ], null, 2,)}\n`,);
            /**
             The programs the batch's chain may run, then the node that runs it.
             */
            const path = [
              folder.bins,
              dirname(process.execPath,),
              '/usr/bin',
            ].join(delimiter,);
            /**
             The batch's child process.
             */
            const child = spawn(process.execPath, [
              BATCH,
              `--batch-file=${batchFile}`,
              `--runs-folder=${folder.runs}`,
              '--deadline-seconds=60',
            ], {
              cwd: folder.path,
              env: {
                PATH: path,
                HOME: folder.path,
                FAKE_CHECKOUT: folder.path,
                FAKE_PATH: path,
                PI_RUNS_PROCESS_FOLDER: folder.processes,
                PI_RUNS_FREE_SPACE_BYTES: folder.freeSpaceBytes,
              },
              stdio: ['ignore', 'pipe', 'pipe',],
            },);
            /**
             Both of the batch's streams.
             */
            const printed = { stdout: '', stderr: '', };
            child.stdout
              .on('data', function keepStdout(chunk: Buffer,) {
                printed.stdout += chunk.toString();
              },);
            child.stderr
              .on('data', function keepStderr(chunk: Buffer,) {
                printed.stderr += chunk.toString();
              },);
            /**
             What the batch ended with.
             */
            const ended = new Promise<number>(function whenClosed(resolve,) {
              child.on('close', function closed(status,) {
                resolve(status ?? 1,);
              },);
            },);
            /**
             The failure log as the watcher saw it while the second entry's unit was still running.
             */
            const whileRunning = { there: false, text: '', };
            try {
              await waitForFile(unitRunning,);
              const log = await logOrNothing(failureLog,);
              whileRunning.there = log.there;
              whileRunning.text = log.text;
            }
            catch (error) {
              await writeFile(releaseUnit, '',);
              await ended;
              throw error;
            }
            await writeFile(releaseUnit, '',);
            /**
             The status the batch ended with.
             */
            const status = await ended;
            expect(whileRunning.there,).toBe(true,);
            expect(whileRunning.text,).toContain('a-prompt-that-is-not-there.md',);
            expect(status,).toBe(1,);
            expect(printed.stderr,).toContain('1 of 2 entries failed: failed-round',);
            expect(printed.stdout,).toContain('failed-round: status 1',);
            expect(printed.stdout,).toContain('running-round: status 0',);
            expect(await readFile(failureLog, 'utf8',),).toContain('a-prompt-that-is-not-there.md',);
          },
        },),
      ],
    },),
  ],
},);
