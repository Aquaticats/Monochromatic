/**
 A batch entry's `sessionOf`, run through the batch command as a program: the value that names a finished run's folder starts the
 run it names, and the value that names none is refused in one line that names the entry, the value and the forms the field reads,
 with nothing started and the batch's own failing status.

 The batch, the retrying start, the pool gate and the launcher are the real files of this package, run against stand-in `systemctl`,
 `git`, `mise`, `systemd-run` and `pi` programs on a `PATH` of the test's own, so nothing here starts a unit, reads this machine's
 process table, or makes a worktree of this repository. The batch staggers its entries by twenty seconds, which is what two entries
 of this file cost.

 @module
 */

import { execFile, } from 'node:child_process';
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
import { promisify, } from 'node:util';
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
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The batch command's entry, run from source so the test exercises the same file the task runs.
 */
const BATCH = new URL('start-pi-runs-from-a-batch-list.ts', import.meta.url,).pathname;

/**
 How long the batch of this file may take: its two entries are twenty seconds apart, and each one's start runs the retrying start,
 the gate and the launcher.
 */
const BATCH_MILLISECONDS = 180_000;

/**
 A folder a test throws away, holding the programs the batch's chain asks, the runs it starts, and the process folder it counts.
 */
type BareFolder = {
  readonly path: string;
  readonly bins: string;
  readonly runs: string;
  readonly processes: string;
  readonly log: string;
  readonly freeSpaceBytes: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Makes a folder with a program folder, a runs folder, a process folder and a log the stand-ins write to.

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
  const path = await mkdtemp(join(scratchRoot(), 'pi-batch-session-of-',),);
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
  // machine's own checkout: every worktree the stand-in `git worktree add` makes lands inside the folder this test throws away.
  await mkdir(join(path, '.git',),);
  return {
    path,
    bins,
    runs,
    processes,
    log: join(path, 'commands.log',),
    freeSpaceBytes: String(FREE_SPACE_FLOOR_BYTES + BYTES_IN_A_GIBIBYTE,),
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one stand-in program, which records its own name and words before it does anything.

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
  // One line at a time, under a lock: programs of one start append to this log together, and `printf` of bash writes a line past
  // its buffer in pieces, so another program's line could stand in the middle of a long start command.
  await writeFile(file, `#!/usr/bin/env bash\nexec 9>>"$FAKE_LOG"\nflock 9\nprintf '%s %s\\n' '${name}' "$*" >&9\nexec 9>&-\n${body}\n`,);
  await chmod(file, 0o700,);
}

/**
 Writes the stand-ins the batch's chain asks, each recording what it was asked.

 @param folder - the folder the programs live in

 @example
 ```ts
 await writeStandIns({ folder: bins });
 ```
 */
async function writeStandIns({ folder }: { readonly folder: string }): Promise<void> {
  await writeProgram({
    folder,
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
    folder,
    name: 'git',
    body: [
      'case "$*" in',
      // The policy namespace help is what the launcher asks for before it starts a session, and only the wrapper answers it.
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
    folder,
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
    folder,
    name: 'systemd-run',
    body: 'exit 0',
  },);
  await writeProgram({
    folder,
    name: 'pi',
    body: 'exit 0',
  },);
}

/**
 Writes one finished run of the runs folder.

 @param folder - the folder whose runs folder holds it

 @param name - the run folder's name

 @param sessionFile - the session file its summary names, when it names one

 @example
 ```ts
 await writeFinishedRun({ folder, name: 'earlier-run-1', sessionFile: '/s/1.jsonl' });
 ```
 */
async function writeFinishedRun({
  folder,
  name,
  sessionFile,
}: {
  readonly folder: BareFolder;
  readonly name: string;
  readonly sessionFile?: string;
}): Promise<void> {
  /**
   The run's own folder.
   */
  const runFolder = join(folder.runs, name,);
  await mkdir(runFolder, { recursive: true, },);
  await writeFile(join(runFolder, 'summary.json',), JSON.stringify({
    endReason: 'idle',
    turns: 40,
    ...(sessionFile === undefined ? {} : { sessionStats: { sessionFile, }, }),
  },),);
}

/**
 Runs the batch command over one list, in the folder the test made.

 @param folder - the folder whose programs and runs the batch uses

 @param batchFile - the list to start

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheBatch({ folder, batchFile: '/fixture/batch.json' });
 ```
 */
async function runTheBatch({
  folder,
  batchFile,
}: {
  readonly folder: BareFolder;
  readonly batchFile: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The programs the batch's chain may run, then the node that runs it.
   */
  const path = [
    folder.bins,
    dirname(process.execPath,),
    '/usr/bin',
  ].join(delimiter,);
  try {
    /**
     What the batch printed.
     */
    const done = await execFileAsync(process.execPath, [
      BATCH,
      `--batch-file=${batchFile}`,
      `--runs-folder=${folder.runs}`,
      '--deadline-seconds=60',
    ], {
      cwd: folder.path,
      env: {
        PATH: path,
        HOME: folder.path,
        FAKE_LOG: folder.log,
        FAKE_CHECKOUT: folder.path,
        FAKE_PATH: path,
        PI_RUNS_PROCESS_FOLDER: folder.processes,
        PI_RUNS_FREE_SPACE_BYTES: folder.freeSpaceBytes,
      },
      encoding: 'utf8',
      timeout: BATCH_MILLISECONDS,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

/**
 Reads what the stand-in programs were asked.

 @param folder - the folder whose log is read

 @returns one line per program run

 @example
 ```ts
 const asked = await programsAsked(folder);
 ```
 */
async function programsAsked(folder: BareFolder,): Promise<readonly string[]> {
  try {
    return (await readFile(folder.log, 'utf8',)).split('\n',)
      .filter(function isLine(line,) {
        return line !== '';
      },);
  }
  catch (error) {
    // No program ran, which is what a list whose every entry was refused asks about.
    if ((error as { readonly code?: string }).code === 'ENOENT') {
      return [];
    }
    throw error;
  }
}

await describe({
  name: '',
  children: [
    describe({
      name: 'a batch entry\'s sessionOf',
      children: [
        it({
          name: 'starts the run a finished run\'s folder path names, and refuses a path outside the runs folder in one line naming the entry, the value and the forms the field reads, with nothing started',
          timeout: BATCH_MILLISECONDS,
          fn: async () => {
            await using folder = await makeBareFolder();
            await writeStandIns({ folder: folder.bins, },);
            /**
             The session file of the run whose folder the first entry names, which is what a run of that entry must be handed.
             */
            const resumed = join(folder.path, 'earlier-session.jsonl',);
            await writeFile(resumed, '{"type":"session"}\n',);
            /**
             The finished run whose folder the first entry names.
             */
            const resumedRun = 'earlier-run-1';
            await writeFinishedRun({
              folder,
              name: resumedRun,
              sessionFile: resumed,
            },);
            /**
             The prompt file both entries read.
             */
            const prompt = join(folder.path, 'prompt.md',);
            await writeFile(prompt, 'Answer with one line.\n',);
            // The launcher sizes a run's turn cap from the longest finished run of the same name, and a runs folder with no such
            // run refuses the launch rather than guess a cap.
            await Promise.all(['named-by-its-path', 'named-by-nothing',].map(async function finishedRunOf(name,) {
              return await writeFinishedRun({
                folder,
                name: `${name}-1`,
              },);
            },),);
            /**
             The folder path the first entry gives `sessionOf`, which is the spelling the issue reported: the whole path of a
             finished run's folder.
             */
            const namedByItsPath = join(folder.runs, resumedRun,);
            /**
             The folder path the second entry gives `sessionOf`, which lies outside the runs folder.
             */
            const namedByNothing = join(folder.path, 'elsewhere', resumedRun,);
            /**
             The batch list.
             */
            const batchFile = join(folder.path, 'batch.json',);
            await writeFile(batchFile, `${JSON.stringify([
              {
                name: 'named-by-its-path',
                branch: 'feat/named-by-its-path',
                prompt,
                cpuPercent: 800,
                memory: '1G',
                tasks: 100,
                wall: 600,
                sessionOf: namedByItsPath,
              },
              {
                name: 'named-by-nothing',
                branch: 'feat/named-by-nothing',
                prompt,
                cpuPercent: 800,
                memory: '1G',
                tasks: 100,
                wall: 600,
                sessionOf: namedByNothing,
              },
            ], null, 2,)}\n`,);
            /**
             What the batch answered.
             */
            const ran = await runTheBatch({
              folder,
              batchFile,
            },);
            expect(ran.status,).toBe(1,);
            /**
             The refusal the gate answers for the second entry's value, which is what the entry's line carries.
             */
            const refusal = `--session-of=${JSON.stringify(namedByNothing,)} names no run folder, so the run named-by-nothing was not started: give a run folder's name, or a path inside ${folder.runs}.`;
            /**
             The lines the batch printed, which are the lines its entries' starts passed on followed by one line per entry.
             */
            const printed = ran.stdout.split('\n',)
              .filter(function isLine(line,) {
                return line !== '';
              },);
            /**
             The one line per entry, in the list's order, which the batch prints last because it waits for every start it made.
             */
            const entryLines = printed.slice(-2,);
            expect(entryLines[0],).toBe('named-by-its-path: status 0',);
            expect(entryLines[1],).toContain('named-by-nothing: status 1',);
            expect(entryLines[1],).toContain(`--session-of=${JSON.stringify(namedByNothing,)}`,);
            expect(entryLines[1],).toContain('names no run folder',);
            expect(ran.stderr,).toBe('1 of 2 entries failed: named-by-nothing\n',);
            // The line cuts the reason to the room it has, so the whole refusal is read from the file it names.
            expect(await readFile(join(folder.runs, 'named-by-nothing-start-failure.log',), 'utf8',),).toContain(refusal,);
            /**
             What the stand-in programs were asked.
             */
            const asked = await programsAsked(folder,);
            /**
             The words the launcher's unit was started with, which is where the run the first entry named shows.
             */
            const unit = asked.find(function isTheUnit(line,) {
              return line.startsWith('systemd-run --user --slice=agent-work.slice --wait',);
            },);
            expect(unit,).toContain('--unit=pi-named-by-its-path.service',);
            expect(unit,).toContain(`--session=${resumed}`,);
            // Nothing was made for the refused entry: no unit of its name, and no worktree either.
            expect(asked.some(function namesTheRefusedEntry(line,) {
              return line.includes('named-by-nothing',);
            },),).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
