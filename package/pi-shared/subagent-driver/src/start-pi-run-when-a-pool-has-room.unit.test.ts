/**
 The pool gate as a program, against stand-in `systemctl`, `git`, `mise`, `systemd-run` and `pi` programs on a `PATH` of the
 test's own. Nothing here reads this machine's units, starts a unit, or makes a worktree of this repository.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { setTimeout as wait, } from 'node:timers/promises';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { startAFlexFloorStandIn, } from './flex-floor-endpoint-standing-in-fixture.ts';
import {
  AGENT_WORK_SLICE,
  ALREADY_RUNNING_EXIT_STATUS,
  BYTES_IN_A_GIBIBYTE,
  FREE_SPACE_FLOOR_BYTES,
  FLEX_FLOOR_ENDPOINT_VARIABLE,
  FLEX_FLOOR_READ_MILLISECONDS_VARIABLE,
  FLEX_LANE_MARGIN,
  LAUNCHER_ENTRY_NAMES,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_KEY_VARIABLE,
  NEURALWATT_KIMI_FLEX,
  NEURALWATT_STANDARD,
  NO_POOL_HAS_ROOM,
  NO_SLOT_EXIT_STATUS,
  OOM_POLICY_OF_A_UNIT,
  OPENCODE_GO,
  POOL_LIMITS_VARIABLE,
  PROVIDER_POOLS,
  type ProviderPool,
  QWEN_PLAN_DEEPSEEK,
  TASK_TIME_LIMIT_NOT_ENFORCED_WORD,
  TURN_CAP_MARGIN,
  UNIT_IO_WEIGHT,
  VIRTUAL_WRITER,
  firstDefaultPoolWithRoom,
  freeSpaceFloorTextOf,
  freeSpaceTextOf,
  isAboveTheTaskTimeLimit,
  poolTakesNoNewRun,
  roomIn,
  runtimeMaxSecondsOf,
  swapCapOf,
  talliesOf,
  wallSecondsOn,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The pool gate's entry, run from source so the test exercises the same file the task runs.
 */
const GATE = new URL('start-pi-run-when-a-pool-has-room.ts', import.meta.url,).pathname;

/**
 The worktree launcher's entry, run from source so a test compares a run started through the gate with one started through the
 launcher itself.
 */
const LAUNCHER = new URL('start-pi-run-in-a-worktree.ts', import.meta.url,).pathname;

/**
 Bytes of a stand-in's record that reach the log in its first append here, read from the two appends the launcher's unit command
 left in `keep/gate-file-alone-2026-11-30T0919.writes` of the round of 2026-11-30: 1,024 bytes, then 173.

 The control below cuts a record where this machine's fixture log cuts one, and at no other place: a record of any length reaches
 the log whole or absent under the lock, so the fixture needs no number of its own.
 */
const FIRST_APPEND_BYTES = 1_024;

/**
 Seconds a stand-in waits between the pieces of a record it writes in more than one append: long enough for the control that plants
 the pieces to see the first one and start another program, which is the window two appends leave a second writer in whenever the
 host's log cuts a record.
 */
const BETWEEN_RECORD_APPENDS_SECONDS = 0.2;

/**
 Milliseconds between two looks at the log for the record the control waits to see begin.
 */
const LOG_LOOK_MILLISECONDS = 5;

/**
 How many looks the control may take before it says the log never showed a record beginning.
 */
const LOG_LOOKS = 400;

/**
 A folder a test throws away, holding its own programs and runs folder.

 */
type BareFolder = {
  readonly path: string;
  readonly bins: string;
  readonly runs: string;
  readonly processes: string;
  readonly log: string;
  readonly freeSpaceBytes: string;

  /**
   The stand-in Neuralwatt endpoint this folder's gate reads a flex floor from, which is a server of the test's own so no test
   reaches Neuralwatt, and the key it sends there.
   */
  readonly endpoint: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 The floor the stand-in endpoint publishes, which is the room the flex lane ships at plus the owner's margin: the room the table
 gives the lane is the reading this file's counts expect, so a count of the lane reads as it did before the reading existed.
 */
const FLEX_FLOOR_OF_THE_SHIPPED_ROOM = NEURALWATT_DEEPSEEK_FLEX.limit + FLEX_LANE_MARGIN;

/**
 The bound this file gives a read, in milliseconds: long enough that a stall of a loaded machine is no failed read.
 */
const THE_BOUND_THIS_FILE_GIVES = 60_000;

/**
 The stand-in key the gate reads with, which no real account holds and which nothing may print.
 */
const A_STAND_IN_KEY = 'sk-stand-in-of-this-test-do-not-print';

/**
 The run name both the gate-started and launcher-started runs of the wake test use.
 */
const WAKE_TEST_RUN_NAME = 'copy-route';

/**
 The session file name the fixture's summary names, relative to the fixture folder.
 */
const WAKE_TEST_SESSION_FILE_NAME = 'a-session.jsonl';

/**
 The process number the fixture's own-work process carries.
 */
const WAKE_TEST_OWN_WORK_PID = '9001';

/**
 The boot clock the fixture's process folder reads as now, in seconds.
 */
const WAKE_TEST_BOOT_CLOCK = 1_000;

/**
 Seconds the wake waits for the run's own work before it resumes, short enough to run beside the other cases.
 */
const WAKE_TEST_GRACE_SECONDS = 2;

/**
 Room on the build volume of a test that lets a run start, which is above the floor.

 @returns the room in bytes

 @example
 ```ts
 const room = roomToSpareBytes();
 ```
 */
function roomToSpareBytes(): string {
  return String(FREE_SPACE_FLOOR_BYTES + BYTES_IN_A_GIBIBYTE,);
}

/**
 Room on the build volume of a test that a run does not start in.

 @returns the room in bytes

 @example
 ```ts
 const room = roomUnderTheFloorBytes();
 ```
 */
function roomUnderTheFloorBytes(): string {
  return String(FREE_SPACE_FLOOR_BYTES - 1,);
}

/**
 The pool a run that names no model of its own takes while every pool is empty, read from the pool table rather than written
 down here.

 @returns the pool

 @throws Error when the table takes no default run at all, so the expectation built from it could not hold

 @example
 ```ts
 const pool = theFirstDefaultPool();
 ```
 */
function theFirstDefaultPool(): ProviderPool {
  /**
   What the pool table answers about a machine on which nothing is going.
   */
  const pool = firstDefaultPoolWithRoom({ tallies: talliesOf({ runs: [], },), },);
  if (pool === NO_POOL_HAS_ROOM) {
    throw new Error('no pool takes a default run, so this test cannot expect a pool to take one',);
  }
  return pool;
}

/**
 Every pool a run that names no model of its own may take, which is every pool that takes default runs and is open.

 @returns the pools, in the order such a run takes them

 @example
 ```ts
 const pools = openDefaultPools();
 ```
 */
function openDefaultPools(): readonly ProviderPool[] {
  return PROVIDER_POOLS.filter(function takesDefaultRunsAndIsOpen(pool,) {
    return pool.takesDefaultRuns && (!poolTakesNoNewRun({ pool, },));
  },);
}

/**
 Says the counts line names every pool the table ships, in the table's order, each with the count this test expects and its own
 limit, and ends with the room the build volume has.

 @param line - what the gate printed

 @param counts - the count each pool is at, by the pool's name

 @param freeSpaceBytes - the room the test gave the build volume

 @param volume - the build volume the gate names, which is the home folder the test gave it, because the gate reads the volume
 through the home folder of whoever runs it

 @example
 ```ts
 expectCountsLine({ line: ran.stdout.trim(), counts: new Map([[NEURALWATT_STANDARD.name, 1]]), freeSpaceBytes: roomToSpareBytes(), volume: folder.path });
 ```
 */
function expectCountsLine({
  line,
  counts,
  freeSpaceBytes,
  volume,
}: {
  readonly line: string;
  readonly counts: ReadonlyMap<string, number>;
  readonly freeSpaceBytes: string;
  readonly volume: string;
},): void {
  /**
   The pools, and the room the volume has, which the line names after a semicolon.
   */
  const [summary, room,] = line.split('; ',);
  /**
   One entry per pool, in the order the line prints them.
   */
  const entries = (summary ?? '').split(', ',);
  expect(entries.length,).toBe(PROVIDER_POOLS.length,);
  for (const [index, pool,] of PROVIDER_POOLS.entries()) {
    expect(entries[index],).toBe(`${pool.name} ${String(counts.get(pool.name,) ?? 0,)}/${String(roomIn(pool,),)}`,);
  }
  expect(room,).toBe(freeSpaceTextOf({
    volume,
    freeBytes: Number(freeSpaceBytes,),
  },),);
}

/**
 Makes a folder with a program folder, a runs folder and a log the stand-ins write to.

 @returns the folder

 @example
 ```ts
 await using folder = await makeBareFolder();
 ```
 */
async function makeBareFolder({
  freeSpaceBytes = roomToSpareBytes(),
}: {
  readonly freeSpaceBytes?: string;
} = {},): Promise<BareFolder> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-pool-gate-',),);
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
  // The stand-in git names the folder's own `.git`, which is where a real checkout keeps its Git directory, so the launcher's
  // canonical reading of these folders finds it.
  await mkdir(join(path, '.git',),);
  await mkdir(bins,);
  await mkdir(runs,);
  await mkdir(processes,);
  /**
   The stand-in endpoint, which publishes the floor that gives the flex lane the room the table ships, so a count in this file
   reads the lane at that room.
   */
  const standIn = await startAFlexFloorStandIn({ floor: FLEX_FLOOR_OF_THE_SHIPPED_ROOM, },);
  return {
    path,
    bins,
    runs,
    processes,
    log: join(path, 'commands.log',),
    freeSpaceBytes,
    endpoint: standIn.url,
    async [Symbol.asyncDispose]() {
      await standIn.close();
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one stand-in program, whose record of its own call is one whole line of the folder's log.

 A record that reaches the log as more than one append has a moment between those appends, and the gate, the launcher and the
 launcher's wait start several stand-ins in that moment: an append of another program's record inside it cuts the first one in two,
 so the words after the cut are missing from the log while the words before it are there. How many appends a record takes is the
 file system's answer and not this fixture's: on 2026-11-30 the same stand-in wrote a 26,262-byte record as 8,192-byte appends in a
 folder under `${HOME}/temp/agent`, where that log answered a block size of 26,624 bytes, and the launcher's own unit command as
 1,024 bytes and then 173 more in this suite's fixture folder, where the log answered 512. So a record is one append on one
 host and several on another, and a case about a pool reads a cut record on the second while the pool never moved. The lock makes
 the record whole or absent, whatever the append size is.

 @param folder - the folder the programs live in

 @param name - the program's name

 @param body - what it does, as a bash body

 @example
 ```ts
 await writeProgram({ folder: bins, name: 'systemctl', body: 'exit 0', });
 ```
 */
async function writeProgram({
  folder,
  name,
  body,
  recordAppends = 1,
}: {
  readonly folder: string;
  readonly name: string;
  readonly body: string;

  /**
   How many appends the record reaches the log as. One is what a log whose append size is longer than the record gives, and two are
   the pieces a log that cuts the record leaves; the control of the lock plants two, so that a writer which does not wait for the lock
   meets the first piece's record with its own.
   */
  readonly recordAppends?: number;
}): Promise<void> {
  /**
   What the stand-in records, which is the program's name and the words it was called with.
   */
  const record = `printf '%s %s' '${name}' "$*"`;
  /**
   How the record reaches the log: one line, or the first piece and then the rest after a pause.
   */
  const written = (recordAppends === 1)
    ? `printf '%s %s\\n' '${name}' "$*" >&9`
    : [
      `record="$(${record})"`,
      `printf '%s' "\${record:0:${String(FIRST_APPEND_BYTES,)}}" >&9`,
      `sleep ${String(BETWEEN_RECORD_APPENDS_SECONDS,)}`,
      `printf '%s\\n' "\${record:${String(FIRST_APPEND_BYTES,)}}" >&9`,
    ].join('\n',);
  /**
   The program's file.

   The record goes to the log through a descriptor of its own, so what the body prints is still the answer the caller reads, and the
   lock is given up as soon as the record is written: closing the descriptor flushes the line before it drops the lock.
   */
  const file = join(folder, name,);
  await writeFile(file, `#!/usr/bin/env bash\nexec 9>>"$FAKE_LOG"\nflock 9\n${written}\nexec 9>&-\n${body}\n`,);
  await chmod(file, 0o700,);
}

/**
 The program name each stand-in of a folder writes its record under, as `writeProgram` writes it: every record of a folder's log
 starts with one of these and a space, so a line that holds two of them holds two programs' records.

 @param folder - the folder whose programs are named

 @returns the names, one per program the folder holds

 @example
 ```ts
 const names = recordStartsIn({ folder: bins, });
 ```
 */
async function recordStartsIn({ folder, }: { readonly folder: string },): Promise<readonly string[]> {
  return (await readdir(folder,)).map(function asARecordStart(name,) {
    return `${name} `;
  },);
}

/**
 Writes the stand-ins the gate and the launcher ask, each recording what it was asked.

 @param folder - the folder the programs live in

 @param units - what `systemctl list-units` prints

 @param execStart - what `systemctl show --property=ExecStart --value` prints

 @example
 ```ts
 await writeStandIns({ folder: bins, units: '', execStart: '' });
 ```
 */
async function writeStandIns({
  folder,
  units,
  execStart,
  execStartFails = false,
}: {
  readonly folder: string;
  readonly units: string;
  readonly execStart: string;
  readonly execStartFails?: boolean;
}): Promise<void> {
  await writeProgram({
    folder,
    name: 'systemctl',
    body: [
      'case "$*" in',
      `  *--property=Version*) printf '%s\\n' '255' ;;`,
      `  *--property=ExecStart*) ${execStartFails ? String.raw`printf '%s\n' 'No such unit' >&2; exit 1` : `printf '%s\\n' "${execStart}"`} ;;`,
      `  *list-units*) printf '%s' "${units}" ;;`,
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
 Writes one launcher process into the test's process folder.

 @param folder - the process folder

 @param pid - the process's number

 @param words - the words the kernel split its command line into

 @example
 ```ts
 await writeProcess({ folder: processes, pid: '101', words: ['node', 'launcher.ts', '--name=a'], });
 ```
 */
async function writeProcess({
  folder,
  pid,
  words,
}: {
  readonly folder: string;
  readonly pid: string;
  readonly words: readonly string[];
}): Promise<void> {
  await mkdir(join(folder, pid,), { recursive: true, },);
  await writeFile(join(folder, pid, 'cmdline',), `${words.join('\0',)}\0`,);
}

/**
 The `PATH` a folder's stand-in programs are found on: the folder itself, then the node that runs the gate, then the machine's own
 programs.

 @param folder - the folder the programs live in

 @returns the path, in the order a lookup takes it

 @example
 ```ts
 const path = programsPathOf({ folder, });
 ```
 */
function programsPathOf({ folder, }: { readonly folder: BareFolder },): string {
  return [
    folder.bins,
    dirname(process.execPath,),
    '/usr/bin',
  ].join(delimiter,);
}

/**
 The unit command the gate's launch asked the manager for, built as its producer `unit-command-of-a-run.ts` builds it from the
 recorded command of a gate-placed run before the gate called the launch's own start sequence.

 @param request - the run and its placement, and the pool limits the fixture gave the gate

 @returns the words in the order the unit command carries them

 @example
 ```ts
 const words = recordedGateUnitWords({ folder, chosen, wallSeconds: 600, poolLimits: '' });
 ```
 */
function recordedGateUnitWords({
  folder,
  chosen,
  wallSeconds,
  poolLimits,
}: {
  readonly folder: BareFolder;
  readonly chosen: ProviderPool;
  readonly wallSeconds: number;
  readonly poolLimits: string;
},): readonly string[] {
  /**
   The run name and folder number the gate test's start uses.
   */
  const runName = 'copy-route';
  const runFolder = join(
    folder.runs,
    `${runName}-2`,
  );
  /**
   The worktree of that run, which its unit may write.
   */
  const worktree = join(
    folder.path,
    '.claude',
    'worktrees',
    `pi-${runName}`,
  );
  /**
   The stretched wall clock the chosen pool gives the run.
   */
  const stretchedWall = wallSecondsOn({
    wallSeconds,
    wallFactor: chosen.wallFactor,
  },);
  /**
   The session `PATH` every unit of the run is given.
   */
  const runPath = [
    join(runFolder, 'bin',),
    folder.bins,
    dirname(process.execPath,),
    '/usr/bin',
  ].join(delimiter,);
  return [
    'systemd-run',
    '--user',
    `--slice=${AGENT_WORK_SLICE}`,
    '--wait',
    `--unit=pi-${runName}.service`,
    '--collect',
    '--expand-environment=no',
    `--property=RuntimeMaxSec=${String(runtimeMaxSecondsOf({ wallSeconds: stretchedWall, }),)}`,
    `--property=MemoryMax=1G`,
    `--property=MemorySwapMax=${swapCapOf({ memory: '1G', })}`,
    `--property=CPUQuota=800%`,
    `--property=TasksMax=100`,
    `--property=IOWeight=${String(UNIT_IO_WEIGHT,)}`,
    `--property=OOMPolicy=${OOM_POLICY_OF_A_UNIT}`,
    `--property=ReadOnlyPaths="${folder.path}"`,
    `--property=ReadOnlyPaths=-"${join(folder.path, '.git', 'HEAD',)}"`,
    `--property=ReadOnlyPaths=-"${join(folder.path, '.git', 'index',)}"`,
    `--property=ReadOnlyPaths=-"${join(folder.path, '.git', 'config.worktree',)}"`,
    `--property=ReadOnlyPaths=-"${join(folder.path, '.git', 'hooks',)}"`,
    `--property=ReadOnlyPaths=-"${join(folder.path, '.git', 'info',)}"`,
    `--property=ReadOnlyPaths=-"${join(folder.path, '.git', 'worktrees',)}"`,
    `--property=ReadWritePaths="${worktree}"`,
    `--property=ReadWritePaths="${join(folder.path, '.git',)}"`,
    `--property=ReadWritePaths="${join(folder.path, '.cache',)}"`,
    `--property=ReadWritePaths="${runFolder}"`,
    `--setenv=PATH=${runPath}`,
    `--setenv=HOME=${folder.path}`,
    ...(poolLimits === '' ? [] : [`--setenv=${POOL_LIMITS_VARIABLE}=${poolLimits}`]),
    process.execPath,
    new URL('drive-pi-subagent.ts', import.meta.url,).pathname,
    `--run-folder=${runFolder}`,
    `--working-folder=${worktree}`,
    `--prompt-file=${join(folder.path, 'prompt.md',)}`,
    `--scratch-folder=${join(folder.path, 'temp', 'agent', `${runName}-scratch`,)}`,
    `--provider=${chosen.provider}`,
    `--model=${chosen.model}`,
    `--wall-seconds=${String(stretchedWall,)}`,
    ...(isAboveTheTaskTimeLimit(stretchedWall,) ? [TASK_TIME_LIMIT_NOT_ENFORCED_WORD,] : []),
    '--idle-seconds=0',
    `--turn-cap=${String(Math.ceil(40 * TURN_CAP_MARGIN,),)}`,
  ];
}

/**
 Runs one of a folder's stand-in programs with its own words, without waiting for it.

 @param folder - the folder the program lives in

 @param name - the program's name

 @param words - the words it is called with

 @returns what it printed and how it exited, as a promise

 @example
 ```ts
 const done = runAStandIn({ folder, name: 'systemctl', words: ['--user', 'show',], });
 ```
 */
function runAStandIn({
  folder,
  name,
  words,
}: {
  readonly folder: BareFolder;
  readonly name: string;
  readonly words: readonly string[];
}): Promise<{
  readonly stdout: string;
}> {
  return execFileAsync(join(folder.bins, name,), [...words,], {
    env: {
      PATH: programsPathOf({ folder, },),
      FAKE_LOG: folder.log,
    },
    encoding: 'utf8',
  },);
}

/**
 The environment one fixture command runs with, so the gate and the launcher read the same stand-ins and answers.

 @param request - the fixture folder, the limits a test sets and the extra variables a case adds

 @returns the environment

 @example
 ```ts
 const environment = fixtureEnvironmentOf({ folder, });
 ```
 */
function fixtureEnvironmentOf({
  folder,
  poolLimits,
  environment = {},
}: {
  readonly folder: BareFolder;
  readonly poolLimits?: string;
  readonly environment?: Readonly<Record<string, string>>;
},): Record<string, string> {
  /**
   The programs the command may run, then the node that runs it.
   */
  const path = programsPathOf({ folder, },);
  return {
    PATH: path,
    HOME: folder.path,
    FAKE_LOG: folder.log,
    FAKE_CHECKOUT: folder.path,
    FAKE_PATH: path,
    FAKE_UNITS: '',
    FAKE_EXEC_START: '',
    PI_RUNS_PROCESS_FOLDER: folder.processes,
    PI_RUNS_FREE_SPACE_BYTES: folder.freeSpaceBytes,
    [FLEX_FLOOR_ENDPOINT_VARIABLE]: folder.endpoint,
    // The read's bound is widened for this file, which checks the wiring of a start: a scheduler stall of a loaded machine is
    // the machine's and not the wiring's. The shipped bound is asserted in `flex-floor-of-a-lane.unit.test.ts`.
    [FLEX_FLOOR_READ_MILLISECONDS_VARIABLE]: String(THE_BOUND_THIS_FILE_GIVES,),
    [NEURALWATT_KEY_VARIABLE]: A_STAND_IN_KEY,
    ...(poolLimits === undefined ? {} : { [POOL_LIMITS_VARIABLE]: poolLimits, }),
    ...environment,
  };
}

/**
 Runs one command as a program in a fixture folder.

 @param request - the program, the folder, its words, the limits a test sets and extra variables

 @returns the status and both streams

 @example
 ```ts
 const ran = await runInFixture({ command: GATE, folder, words: ['--counts-only',], });
 ```
 */
async function runInFixture({
  command,
  folder,
  words,
  poolLimits,
  environment,
}: {
  readonly command: string;
  readonly folder: BareFolder;
  readonly words: readonly string[];
  readonly poolLimits?: string;
  readonly environment?: Readonly<Record<string, string>>;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      command,
      ...words,
    ], {
      env: fixtureEnvironmentOf({
        folder,
        ...(poolLimits === undefined ? {} : { poolLimits, }),
        ...(environment === undefined ? {} : { environment, }),
      },),
      encoding: 'utf8',
      timeout: 60_000,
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
 Runs the pool gate.

 @param request - the folder whose programs and runs the gate uses, the gate's own words, its limits and extra variables

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheGate({ folder, words: ['--counts-only',], });
 ```
 */
async function runTheGate({
  folder,
  words,
  poolLimits,
  environment,
}: {
  readonly folder: BareFolder;
  readonly words: readonly string[];
  readonly poolLimits?: string;
  readonly environment?: Readonly<Record<string, string>>;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await runInFixture({
    command: GATE,
    folder,
    words,
    ...(poolLimits === undefined ? {} : { poolLimits, }),
    ...(environment === undefined ? {} : { environment, }),
  },);
}

/**
 Runs the worktree launcher.

 @param request - the folder whose programs and runs the launcher uses, its words, its limits and extra variables

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheLauncher({ folder, words: ['--name=a',], });
 ```
 */
async function runTheLauncher({
  folder,
  words,
  poolLimits,
  environment,
}: {
  readonly folder: BareFolder;
  readonly words: readonly string[];
  readonly poolLimits?: string;
  readonly environment?: Readonly<Record<string, string>>;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  return await runInFixture({
    command: LAUNCHER,
    folder,
    words,
    ...(poolLimits === undefined ? {} : { poolLimits, }),
    ...(environment === undefined ? {} : { environment, }),
  },);
}

/**
 Reads what the stand-in programs were asked.

 @param folder - the folder whose log is read and whose programs name their own records

 @returns one line per program run, in the order the programs wrote them

 @example
 ```ts
 const asked = await programsAsked(folder);
 ```
 */
async function programsAsked(folder: BareFolder,): Promise<readonly string[]> {
  try {
    return recordsAskedOf({
      folder: folder.path,
      shown: await readFile(folder.log, 'utf8',),
      starts: await recordStartsIn({ folder: folder.bins, },),
    },);
  }
  catch (error) {
    // No program ran, which is what a test of the counts asks about.
    if ((error as { readonly code?: string }).code === 'ENOENT') {
      return [];
    }
    throw error;
  }
}

/**
 Reads the records of the calls a folder's stand-in programs wrote into its log.

 @param folder - the folder's own path, whose random end may spell a program's name

 @param shown - the log's whole text

 @param starts - the program name each record starts with, which is `recordStartsIn`'s answer

 @returns one line per call, in the order the calls were written

 @throws Error when a line is no program's record, or holds a second program's record inside it, which is the log being written by
 more than one program at once
 */
function recordsAskedOf({
  folder,
  shown,
  starts,
}: {
  readonly folder: string;
  readonly shown: string;
  readonly starts: readonly string[];
},): readonly string[] {
  /**
   The log's lines, each one call while the stand-ins take the log's lock.
   */
  const asked = shown.split('\n',)
    .filter(function isLine(line,) {
      return line !== '';
    },);
  for (const [index, line,] of asked.entries()) {
    /**
     The program whose record this line begins with.
     */
    const begins = starts.find(function beginsTheRecord(start,) {
      return line.startsWith(start,);
    },);
    /**
     The line without the folder's own path: a folder whose random name ends in `pi` would otherwise read as a record of the
     stand-in `pi` wherever a space follows the path, as on 2026-12-26 on GitHub.
     */
    const withoutTheFolder = line.replaceAll(folder, '/',);
    /**
     Every other program whose record this line carries, which is a record appended inside this one. A record appended after a cut
     may begin at the middle of a word, so the name is looked for anywhere after the start and not only after a space.
     */
    const inside = starts.filter(function isInsideTheLine(start,) {
      return (start !== begins) && withoutTheFolder.includes(start,);
    },);
    if ((begins === undefined) || (inside.length > 0)) {
      throw new Error([
        `the record of what the stand-ins were asked holds no whole line at line ${String(index + 1,)} of ${String(asked.length,)}:`,
        `  it is ${String(line.length,)} bytes long,`,
        (begins === undefined)
          ? '  and begins with no program of this folder, so it is the rest of a record another program\'s write cut in two,'
          : `  begins with ${begins.trim()}, and carries ${inside.map(function withoutItsSpace(start,) {
            return start.trim();
          },).join(', ')} after its own words, so two programs wrote into this log at once and the words after the cut are missing from it,`,
        '  which is a fixture that let two writers into one log and not a word the pool gate left out:',
        `  the line starts ${JSON.stringify(line.slice(0, 160,),)}`,
        `  and ends ${JSON.stringify(line.slice(-160,),)}`,
      ].join('\n',),);
    }
  }
  return asked;
}

/**
 Writes the stand-ins and the session file a gate-started or launcher-started run needs to wake: the unit records its words and
 writes a summary whose session names an ordinary file, and the process folder holds one process the run left working.

 @param folder - the fixture folder

 @example
 ```ts
 await writeWakeStandIns({ folder });
 ```
 */
async function writeWakeStandIns({ folder, }: { readonly folder: BareFolder },): Promise<void> {
  await writeStandIns({
    folder: folder.bins,
    units: '',
    execStart: '',
  },);
  /**
   The session file the summary names, which a resumed run continues.
   */
  const sessionFile = join(
    folder.path,
    WAKE_TEST_SESSION_FILE_NAME,
  );
  await writeFile(
    sessionFile,
    `${JSON.stringify({ type: 'session', version: 3, id: 'a-stand-in', cwd: folder.path, },)}\n`,
  );
  /**
   The summary every unit write leaves, which names the session file.
   */
  const summary = JSON.stringify({ endReason: 'idle', sessionStats: { sessionFile, }, },);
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
      `printf '%s\\n' '${summary}' > "$runFolder/summary.json"`,
      `printf '%s\\n' 'the run finished its work' > "$runFolder/stderr.log"`,
      'exit 0',
    ].join('\n',),
  },);
}

/**
 Clears the runs, processes and worktree of the previous run, so the next start claims the same folders and sees the same own
 work.

 @param folder - the fixture folder

 @example
 ```ts
 await resetWakeFixture({ folder });
 ```
 */
async function resetWakeFixture({ folder, }: { readonly folder: BareFolder },): Promise<void> {
  await rm(
    folder.runs,
    { recursive: true, force: true, },
  );
  await mkdir(folder.runs, { recursive: true, },);
  await rm(
    folder.processes,
    { recursive: true, force: true, },
  );
  await mkdir(folder.processes, { recursive: true, },);
  await rm(
    join(
      folder.path,
      '.claude',
    ),
    { recursive: true, force: true, },
  );
  await writeFile(folder.log, '',);
  await writeFile(
    join(
      folder.processes,
      'uptime',
    ),
    `${String(WAKE_TEST_BOOT_CLOCK,)}.00 4000.00\n`,
  );
  /**
   The folder of the run's own process.
   */
  const processFolder = join(
    folder.processes,
    WAKE_TEST_OWN_WORK_PID,
  );
  await mkdir(processFolder, { recursive: true, },);
  await writeFile(join(processFolder, 'comm',), 'bash\n',);
  await symlink(
    join(
      folder.runs,
      `${WAKE_TEST_RUN_NAME}-1`,
    ),
    join(processFolder, 'cwd',),
  );
  await writeFile(
    join(processFolder, 'stat',),
    `9001 (${WAKE_TEST_RUN_NAME}) S 1 9001 9001 0 -1 4194560 100 0 0 0 1 0 0 0 20 0 1 0 ${String(
      WAKE_TEST_BOOT_CLOCK * 100,
    )} 20000 1000 18446744073709551615\n`,
  );
  await writeFile(
    join(processFolder, 'cgroup',),
    `0::/user.slice/user-1000.slice/user@1000.service/app.slice/agent-work.slice/pi-${WAKE_TEST_RUN_NAME}.service\n`,
  );
  await writeFile(
    join(processFolder, 'cmdline',),
    'node\0--input-type=commonjs\0-e\0setInterval(() => {}, 1000)\0',
  );
}

/**
 Starts a run through the gate or the launcher, lets it wake, and answers the unit words of its second start.

 @param request - the fixture folder and which command starts the run

 @returns the words the second start's unit was given

 @example
 ```ts
 const words = await secondStartUnitWords({ folder, via: 'gate' });
 ```
 */
async function secondStartUnitWords({
  folder,
  via,
}: {
  readonly folder: BareFolder;
  readonly via: 'gate' | 'launcher';
},): Promise<string> {
  await resetWakeFixture({ folder, },);
  /**
   The words both commands are given, on the virtual writer so a pool factor stretches the wall above the task time limit.
   */
  const words = [
    `--name=${WAKE_TEST_RUN_NAME}`,
    `--runs-folder=${folder.runs}`,
    '--branch=feat/copy-route',
    `--prompt=${join(
      folder.path,
      'prompt.md',
    )}`,
    '--cpu-percent=800',
    '--memory=1G',
    '--tasks=100',
    '--wall=3000',
    '--turn-cap=10',
    `--checkout-folder=${folder.path}`,
    `--provider=${VIRTUAL_WRITER.provider}`,
    `--model=${VIRTUAL_WRITER.model}`,
  ];
  await writeFile(
    join(
      folder.path,
      'prompt.md',
    ),
    'Answer with one line.\n',
  );
  /**
   What the command answered.
   */
  const ran = (via === 'gate')
    ? await runTheGate({
      folder,
      words,
      environment: { PI_RUNS_OWN_WORK_GRACE_SECONDS: String(WAKE_TEST_GRACE_SECONDS,), },
    },)
    : await runTheLauncher({
      folder,
      words,
      environment: { PI_RUNS_OWN_WORK_GRACE_SECONDS: String(WAKE_TEST_GRACE_SECONDS,), },
    },);
  expect(ran.status,).toBe(0,);
  /**
   The unit commands the fixture's manager was asked for, first start and second start.
   */
  const units = (await programsAsked(folder,)).filter(function isTheRunUnit(line,) {
    return line.startsWith('systemd-run --user --slice=agent-work.slice --wait',)
      && line.includes(`--unit=pi-${WAKE_TEST_RUN_NAME}.service`,);
  },);
  expect(units,).toHaveLength(2,);
  return units.at(-1) ?? '';
}

await describe({
  name: 'start-pi-run-when-a-pool-has-room',
  children: [
    it({
      name: 'prints the counts with the room the build volume has, and starts nothing, on a command line that names no run',
      fn: async () => {
        await using folder = await makeBareFolder();
        /**
         A unit whose own command line names the standard pool.
         */
        const units = `pi-copy-route.service x\n`;
        /**
         What that unit's command line says.
         */
        const execStart = `{ argv[]=node drive.ts --provider=${NEURALWATT_STANDARD.provider} --model=${NEURALWATT_STANDARD.model} ; }`;
        await writeStandIns({
          folder: folder.bins,
          units,
          execStart,
        },);
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
        },);
        expect(ran.status,).toBe(0,);
        expectCountsLine({
          line: ran.stdout.trim(),
          counts: new Map([[NEURALWATT_STANDARD.name, 1,],],),
          freeSpaceBytes: folder.freeSpaceBytes,
          volume: folder.path,
        },);
        expect(await programsAsked(folder,),).toEqual([
          'systemctl --user list-units --state=active,activating --no-legend --plain pi-*.service',
          'systemctl --user show pi-copy-route.service --property=ExecStart --value',
        ],);
      },
    },),
    it({
      name: 'answers that the run is already going, and starts nothing',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: 'pi-copy-route.service x\n',
          execStart: `{ argv[]=node drive.ts --provider=${NEURALWATT_STANDARD.provider} --model=${NEURALWATT_STANDARD.model} ; }`,
        },);
        /**
         What the gate answered about a name that is already going.
         */
        const ran = await runTheGate({
          folder,
          words: ['--name=copy-route', '--runs-folder=/nowhere',],
        },);
        expect(ran.status,).toBe(ALREADY_RUNNING_EXIT_STATUS,);
        expect(ran.stdout.trim(),).toBe('ALREADY RUNNING: copy-route',);
        expect((await programsAsked(folder,)).some(function ranTheLauncher(line,) {
          return line.startsWith('systemd-run',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'answers no slot while every pool that takes the run is full, with the status the retrying start reads',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        /**
         Every pool a run that names a default model could take, which is every pool that takes default runs and is open.
         */
        const pools = openDefaultPools();
        expect(pools.length,).toBeGreaterThan(0,);
        /**
         The process number the launchers are written under.
         */
        let pid = 100;
        for (const filled of pools) {
          for (let index = 0; index < filled.limit; index += 1) {
            pid += 1;
            // oxlint-disable-next-line eslint/no-await-in-loop -- one launcher process after another, each a file of its own; see doc/lint/sequential-awaits.md
            await writeProcess({
              folder: folder.processes,
              pid: String(pid,),
              words: [
                '/usr/bin/node',
                join(folder.path, LAUNCHER_ENTRY_NAMES[0] ?? '',),
                `--name=run-${String(pid,)}`,
                `--provider=${filled.provider}`,
                `--model=${filled.model}`,
              ],
            },);
          }
        }
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: ['--name=new-run', '--runs-folder=/nowhere',],
        },);
        expect(ran.status,).toBe(NO_SLOT_EXIT_STATUS,);
        expect(ran.stdout,).toContain('NO SLOT:',);
        expect(ran.stdout,).toContain('not started: new-run',);
      },
    },),
    it({
      name: 'starts the run through the launcher, whose unit names the pool the gate chose, and whose folder is a new number',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        /**
         A finished run of the same name, so the turn cap is sized instead of refused.
         */
        await mkdir(join(folder.runs, 'copy-route-1',), { recursive: true, },);
        await writeFile(join(folder.runs, 'copy-route-1', 'summary.json',), JSON.stringify({
          endReason: 'idle',
          turns: 40,
        },),);
        /**
         The prompt file a start needs before it makes anything.
         */
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: [
            '--name=copy-route',
            `--runs-folder=${folder.runs}`,
            '--branch=feat/copy-route',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=600',
            `--checkout-folder=${folder.path}`,
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('slot free:',);
        /**
         The pool the gate's own order picks while nothing is going.
         */
        const chosen = theFirstDefaultPool();
        expect(ran.stdout,).toContain(`copy-route goes on ${chosen.name}`,);
        /**
         What the stand-in programs were asked.
         */
        const asked = await programsAsked(folder,);
        /**
         The driver's unit command the launcher ran.
         */
        const unit = asked.find(function isTheUnit(line,) {
          return line.startsWith('systemd-run --user --slice=agent-work.slice --wait',) && line.includes('--unit=pi-copy-route.service',);
        },);
        expect(unit,).toContain('--unit=pi-copy-route.service',);
        expect(unit,).toContain(`--run-folder=${join(folder.runs, 'copy-route-2',)}`,);
        expect(unit,).toContain(`--provider=${chosen.provider}`,);
        expect(unit,).toContain(`--model=${chosen.model}`,);
        expect(unit,).toContain('--turn-cap=50',);
        expect(asked.some(function addedAWorktree(line,) {
          return line.startsWith('git worktree add',);
        },),).toBe(true,);
        // The wrapper's worktree add copies node_modules and relinks it, so the launcher installs nothing: a second install in
        // the window where that copy and its relink run is what left two worktrees whose copy could never finish (issue 6339).
        expect(asked.some(function installedDependencies(line,) {
          return line.includes('pnpm install',);
        },),).toBe(false,);
        // The launcher closes the checkout to a run and opens its worktree: `gh` keeps its login inside such a unit (issue 6998),
        // and the wrapper removes another worktree while the unit holds its own copy of that mount (issue 7037).
        expect({ what: 'the run unit', closesAFolder: unit?.includes('--property=ReadOnlyPaths=',), },).toEqual({ what: 'the run unit', closesAFolder: true, },);
      },
    },),
    it({
      name: 'gives the recorded unit command for a run it placed on a pool, with no launcher started as a program',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        await mkdir(join(folder.runs, 'copy-route-1',), { recursive: true, },);
        await writeFile(join(folder.runs, 'copy-route-1', 'summary.json',), JSON.stringify({
          endReason: 'idle',
          turns: 40,
        },),);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         The pool limits the recorded command ran with.
         */
        const poolLimits = `${OPENCODE_GO.name}=4`;
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          poolLimits,
          words: [
            '--name=copy-route',
            `--runs-folder=${folder.runs}`,
            '--branch=feat/copy-route',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=600',
            `--checkout-folder=${folder.path}`,
          ],
        },);
        expect(ran.status,).toBe(0,);
        /**
         The pool the gate's own order picks while nothing is going.
         */
        const chosen = theFirstDefaultPool();
        /**
         The driver's unit command the gate asked the manager for.
         */
        const unit = (await programsAsked(folder,)).find(function isTheUnit(line,) {
          return line.startsWith('systemd-run --user --slice=agent-work.slice --wait',) && line.includes('--unit=pi-copy-route.service',);
        },);
        expect(unit,).toBe(recordedGateUnitWords({
          folder,
          chosen,
          wallSeconds: 600,
          poolLimits,
        },).join(' ',),);
      },
    },),
    it({
      name: 'carries the wall a flex pool stretched above the task limit with its exception into the recorded unit command',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        await mkdir(join(folder.runs, 'copy-route-1',), { recursive: true, },);
        await writeFile(join(folder.runs, 'copy-route-1', 'summary.json',), JSON.stringify({
          endReason: 'idle',
          turns: 40,
        },),);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         The close of the two pools before the flex pool, which makes the flex pool the first one with room.
         */
        const poolLimits = `${QWEN_PLAN_DEEPSEEK.name}=0,${OPENCODE_GO.name}=0`;
        /**
         What the gate answered for a wall clock the flex pool stretches above the task limit.
         */
        const ran = await runTheGate({
          folder,
          poolLimits,
          words: [
            '--name=copy-route',
            `--runs-folder=${folder.runs}`,
            '--branch=feat/copy-route',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=3000',
            `--checkout-folder=${folder.path}`,
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain(`copy-route goes on ${NEURALWATT_DEEPSEEK_FLEX.name}`,);
        /**
         The driver's unit command the gate asked the manager for.
         */
        const unit = (await programsAsked(folder,)).find(function isTheUnit(line,) {
          return line.startsWith('systemd-run --user --slice=agent-work.slice --wait',) && line.includes('--unit=pi-copy-route.service',);
        },);
        expect(unit,).toBe(recordedGateUnitWords({
          folder,
          chosen: NEURALWATT_DEEPSEEK_FLEX,
          wallSeconds: 3_000,
          poolLimits,
        },).join(' ',),);
      },
    },),
    it({
      name: 'wakes a run it started with the same second start words as a run started through the launcher, keeping its placement, session and time-limit exception',
      timeout: 120_000,
      fn: async () => {
        await using gateFolder = await makeBareFolder();
        await writeWakeStandIns({ folder: gateFolder, },);
        await using launcherFolder = await makeBareFolder();
        await writeWakeStandIns({ folder: launcherFolder, },);
        /**
         The unit words of the second start each command made.
         */
        const fromTheGate = await secondStartUnitWords({
          folder: gateFolder,
          via: 'gate',
        },);
        /**
         The unit words of the second start of a run started through the launcher itself.
         */
        const fromTheLauncher = await secondStartUnitWords({
          folder: launcherFolder,
          via: 'launcher',
        },);
        /**
         The second start words with each fixture's own folder replaced, so the two starts are compared as the same words.
         */
        const normalizedGate = fromTheGate.replaceAll(gateFolder.path, '<fixture>',);
        const normalizedLauncher = fromTheLauncher.replaceAll(launcherFolder.path, '<fixture>',);
        expect(normalizedGate,).toBe(normalizedLauncher,);
        expect(fromTheGate,).toContain(`--provider=${VIRTUAL_WRITER.provider}`,);
        expect(fromTheGate,).toContain(`--model=${VIRTUAL_WRITER.model}`,);
        expect(fromTheGate,).toContain(`--session=${join(
          gateFolder.path,
          WAKE_TEST_SESSION_FILE_NAME,
        )}`,);
        expect(fromTheGate,).toContain('--wall-seconds=6000',);
        expect(fromTheGate,).toContain(TASK_TIME_LIMIT_NOT_ENFORCED_WORD,);
        expect(fromTheGate,).toContain('--run-folder=',);
        expect(fromTheGate,).toContain(`${WAKE_TEST_RUN_NAME}-2`,);
      },
    },),
    it({
      name: 'counts the pools once and prints the virtual selection line once for a run it placed on a virtual selection',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        await mkdir(join(folder.runs, 'copy-route-1',), { recursive: true, },);
        await writeFile(join(folder.runs, 'copy-route-1', 'summary.json',), JSON.stringify({
          endReason: 'idle',
          turns: 40,
        },),);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         What the gate answered for a run on the virtual writer.
         */
        const ran = await runTheGate({
          folder,
          words: [
            '--name=copy-route',
            `--runs-folder=${folder.runs}`,
            '--branch=none',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=600',
            `--checkout-folder=${folder.path}`,
            `--provider=${VIRTUAL_WRITER.provider}`,
            `--model=${VIRTUAL_WRITER.model}`,
          ],
        },);
        expect(ran.status,).toBe(0,);
        /**
         What the stand-in programs were asked.
         */
        const asked = await programsAsked(folder,);
        expect(asked.filter(function listsUnits(line,) {
          return line.startsWith('systemctl --user list-units',);
        },),).toHaveLength(1,);
        expect(ran.stdout.split(`pool: ${VIRTUAL_WRITER.provider}/${VIRTUAL_WRITER.model}`,),).toHaveLength(2,);
      },
    },),
    it({
      name: 'refuses to start a run while the build volume is under the floor, saying how much room there is and how much a run needs',
      fn: async () => {
        await using folder = await makeBareFolder({ freeSpaceBytes: roomUnderTheFloorBytes(), },);
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        /**
         What the gate answered while the volume was under the floor.
         */
        const ran = await runTheGate({
          folder,
          words: ['--name=copy-route', '--runs-folder=/nowhere',],
        },);
        expect(ran.status,).toBe(NO_SLOT_EXIT_STATUS,);
        expect(ran.stdout.trim(),).toBe(
          `NO SLOT: ${freeSpaceTextOf({
            volume: folder.path,
            freeBytes: Number(roomUnderTheFloorBytes(),),
          },)}, under the floor of ${freeSpaceFloorTextOf()}; not started: copy-route`,
        );
        expect((await programsAsked(folder,)).some(function ranTheLauncher(line,) {
          return line.startsWith('systemd-run',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'refuses to size a turn cap from nothing, naming the option that would',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        /**
         The prompt file a start needs before it makes anything.
         */
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         What the gate answered for a runs folder with no finished run.
         */
        const ran = await runTheGate({
          folder,
          words: [
            '--name=copy-route',
            `--runs-folder=${folder.runs}`,
            '--branch=feat/copy-route',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=600',
            `--checkout-folder=${folder.path}`,
          ],
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stderr,).toContain('--turn-cap is required',);
      },
    },),
    it({
      name: 'refuses a session-of value that names no run folder of the runs folder in one line, before it counts a pool or runs the launcher',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         The values that name no run folder of the runs folder: a folder beside it, a name holding a separator, and nothing at
         all.
         */
        const refused: readonly string[] = [
          join(folder.path, 'elsewhere', 'earlier-run-1',),
          join('elsewhere', 'earlier-run-1',),
          '',
        ];
        for (const value of refused) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- one gate run after another, each refused before it counts anything; see doc/lint/sequential-awaits.md
          const ran = await runTheGate({
            folder,
            words: [
              '--name=new-run',
              `--runs-folder=${folder.runs}`,
              '--branch=feat/new-run',
              `--prompt=${join(folder.path, 'prompt.md',)}`,
              '--cpu-percent=800',
              '--memory=1G',
              '--tasks=100',
              '--wall=600',
              `--checkout-folder=${folder.path}`,
              `--session-of=${value}`,
            ],
          },);
          expect(ran.status,).toBe(1,);
          expect(ran.stdout,).toBe('',);
          expect(ran.stderr,).toBe(
            `--session-of=${JSON.stringify(value,)} names no run folder, so the run new-run was not started: give a run folder's name, or a path inside ${folder.runs}.\n`,
          );
        }
        // The value is refused as it is read, so nothing of this machine is counted and no launcher is run: the one line is the
        // whole of what the gate answers, and no program of this machine was asked anything.
        expect(await programsAsked(folder,),).toEqual([],);
      },
    },),
    it({
      name: 'starts the run a session-of value names, by the folder it names, whichever spelling of that folder the value uses',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         The session file of the run the values resume.
         */
        const resumed = join(folder.path, 'resumed-session.jsonl',);
        /**
         The session file of another finished run, which no value of this test names.
         */
        const another = join(folder.path, 'another-session.jsonl',);
        await writeFile(resumed, '{"type":"session"}\n',);
        await writeFile(another, '{"type":"session"}\n',);
        for (const [runFolder, sessionFile,] of [['earlier-run-1', resumed,], ['another-run-1', another,],] as const) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- the finished runs are written one after the other; see doc/lint/sequential-awaits.md
          await mkdir(join(folder.runs, runFolder,), { recursive: true, },);
          // oxlint-disable-next-line eslint/no-await-in-loop -- as above
          await writeFile(join(folder.runs, runFolder, 'summary.json',), JSON.stringify({
            endReason: 'idle',
            turns: 40,
            sessionStats: { sessionFile, },
          },),);
        }
        /**
         A finished run of the new run's own name, which is what a launch sizes the run's turn cap from.
         */
        await mkdir(join(folder.runs, 'new-run-1',), { recursive: true, },);
        await writeFile(join(folder.runs, 'new-run-1', 'summary.json',), JSON.stringify({
          endReason: 'idle',
          turns: 40,
        },),);
        /**
         The spellings of the one folder the resumed run holds, each of which names it.
         */
        const theSameFolder: readonly string[] = [
          join(folder.runs, 'earlier-run-1',),
          `${join(folder.runs, 'earlier-run-1',)}/`,
          'earlier-run-1',
        ];
        for (const value of theSameFolder) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- one gate run after another, each starting one run of its own; see doc/lint/sequential-awaits.md
          const ran = await runTheGate({
            folder,
            words: [
              '--name=new-run',
              `--runs-folder=${folder.runs}`,
              '--branch=feat/new-run',
              `--prompt=${join(folder.path, 'prompt.md',)}`,
              '--cpu-percent=800',
              '--memory=1G',
              '--tasks=100',
              '--wall=600',
              `--checkout-folder=${folder.path}`,
              `--session-of=${value}`,
            ],
          },);
          expect(ran.status,).toBe(0,);
          expect(ran.stdout,).toContain('slot free:');
        }
        /**
         The words the launcher's units were started with, which is where the run each value named shows.
         */
        const units = (await programsAsked(folder,)).filter(function isAUnit(line,) {
          return line.startsWith('systemd-run --user --slice=agent-work.slice --wait',);
        },);
        expect(units,).toHaveLength(theSameFolder.length,);
        for (const unit of units) {
          expect(unit,).toContain(`--session=${resumed}`,);
          // The other finished run's session file names a folder no value of this test named, so a run that carried it would have
          // resumed a run the value does not name.
          expect(unit,).not.toContain(another,);
        }
      },
    },),
    it({
      name: 'continues the run a killed run folder names, from the record of its session file, when no summary stands',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         A finished run of the new run's own name, which is what a launch sizes the run's turn cap from.
         */
        await mkdir(join(folder.runs, 'new-run-1',), { recursive: true, },);
        await writeFile(join(folder.runs, 'new-run-1', 'summary.json',), JSON.stringify({
          endReason: 'idle',
          turns: 40,
        },),);
        /**
         The run folder of the run whose unit the out-of-memory daemon killed: what that run left as it went, and no summary.
         */
        const killedRun = join(folder.runs, 'earlier-run-1',);
        await mkdir(join(killedRun, 'inbox',), { recursive: true, },);
        await writeFile(join(killedRun, 'feed.jsonl',), `${JSON.stringify({ t: 0, kind: 'state', },)}\n`,);
        await writeFile(join(killedRun, 'stderr.log',), '',);
        /**
         The session file that run's Pi kept, which is still there.
         */
        const sessionFile = join(folder.path, 'the-killed-runs-session.jsonl',);
        await writeFile(sessionFile, `${JSON.stringify({ type: 'session', version: 3, id: 'a-stand-in', cwd: folder.path, },)}\n`,);
        // The record a run writes as soon as Pi names its session file, which is what this start reads because no summary stands
        // (`the-record-of-a-runs-session-file.ts` holds its name and its shape).
        await writeFile(
          join(killedRun, 'session.json',),
          `${JSON.stringify({ sessionFile, },)}\n`,
        );
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: [
            '--name=new-run',
            `--runs-folder=${folder.runs}`,
            '--branch=feat/new-run',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=600',
            '--turn-cap=10',
            `--checkout-folder=${folder.path}`,
            '--session-of=earlier-run-1',
          ],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('slot free:',);
        /**
         The words the launcher's unit was started with, which is where the run it continues shows.
         */
        const units = (await programsAsked(folder,)).filter(function isAUnit(line,) {
          return line.startsWith('systemd-run --user --slice=agent-work.slice --wait',);
        },);
        expect(units,).toHaveLength(1,);
        expect(units[0],).toContain(`--session=${sessionFile}`,);
      },
    },),
    it({
      name: 'refuses a run it cannot continue in one sentence naming the run and the files it looked at, with no trace and a failing status',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         A run folder holding what a killed run leaves and neither a summary nor a record of its session file.
         */
        const killedRun = join(folder.runs, 'earlier-run-1',);
        await mkdir(join(killedRun, 'inbox',), { recursive: true, },);
        await writeFile(join(killedRun, 'feed.jsonl',), `${JSON.stringify({ t: 0, kind: 'state', },)}\n`,);
        await writeFile(join(killedRun, 'stderr.log',), '',);
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: [
            '--name=new-run',
            `--runs-folder=${folder.runs}`,
            '--branch=feat/new-run',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=600',
            '--turn-cap=10',
            `--checkout-folder=${folder.path}`,
            '--session-of=earlier-run-1',
          ],
        },);
        expect(ran.status,).toBe(1,);
        expect(ran.stdout,).toBe('',);
        // One line, which names the run and both paths the start looked at.
        const said = ran.stderr.trimEnd();
        expect(said.split('\n',),).toHaveLength(1,);
        expect(said,).toContain('earlier-run-1',);
        expect(said,).toContain(join(killedRun, 'summary.json',),);
        expect(said,).toContain(join(killedRun, 'session.json',),);
        // And it says what the person reading it can do, which the one line of a start has room for.
        expect(said,).toContain('start the round again without --session-of',);
        expect(said,).toContain('in a new conversation',);
        // No stack: the state the session met on 2026-12-08 at 13:43 and 13:44 was this error's trace, not a sentence.
        expect(said,).not.toContain('    at ',);
        expect(said,).not.toContain('SessionFileUnreadableError',);
        expect(said,).not.toContain('ENOENT',);
        // Nothing was started: no unit of this run's name, and no launcher either.
        expect((await programsAsked(folder,)).some(function ranTheLauncher(line,) {
          return line.startsWith('systemd-run',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'refuses to continue a run whose unit still runs, naming the unit, so no second process writes one session file',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: 'pi-earlier-run.service x\n',
          execStart: '',
        },);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         The run folder a start would continue if the unit still running were no reason to refuse.
         */
        const runningRun = join(folder.runs, 'earlier-run-1',);
        await mkdir(runningRun, { recursive: true, },);
        /**
         The session file that run's Pi keeps, which a second process would write beside it.
         */
        const sessionFile = join(folder.path, 'the-running-runs-session.jsonl',);
        await writeFile(sessionFile, `${JSON.stringify({ type: 'session', version: 3, id: 'a-stand-in', cwd: folder.path, },)}\n`,);
        await writeFile(
          join(runningRun, 'session.json',),
          `${JSON.stringify({ sessionFile, },)}\n`,
        );
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: [
            '--name=new-run',
            `--runs-folder=${folder.runs}`,
            '--branch=feat/new-run',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=600',
            '--turn-cap=10',
            `--checkout-folder=${folder.path}`,
            '--session-of=earlier-run-1',
          ],
        },);
        expect(ran.status,).toBe(ALREADY_RUNNING_EXIT_STATUS,);
        expect(ran.stdout.trim(),).toBe(
          'ALREADY RUNNING: pi-earlier-run.service, the unit of earlier-run-1, is still going, so that run is not continued while it runs: two processes never write one session file.',
        );
        // Nothing was started: the run whose session this one would continue is still writing that session.
        expect((await programsAsked(folder,)).some(function ranTheLauncher(line,) {
          return line.startsWith('systemd-run',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'refuses to continue a run whose unit still runs when the round\'s name begins pi- and its launcher has gone',
      fn: async () => {
        await using folder = await makeBareFolder();
        // A round named `pi-earlier-run` runs as `pi-earlier-run.service`, so the listed unit is that name and the gate's own
        // reading of the unit list gives `earlier-run` for it: the name a launcher would have given is `pi-earlier-run`, and only
        // the unit's own name says which round it is.
        await writeStandIns({
          folder: folder.bins,
          units: 'pi-earlier-run.service x\n',
          execStart: '',
        },);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         The run folder of a round whose name begins `pi-`, which is every round of this package and of the Pi plugins.
         */
        const runningRun = join(folder.runs, 'pi-earlier-run-1',);
        await mkdir(runningRun, { recursive: true, },);
        /**
         The session file that round's Pi keeps, which a second process would write beside it.
         */
        const sessionFile = join(folder.path, 'the-running-runs-session.jsonl',);
        await writeFile(sessionFile, `${JSON.stringify({ type: 'session', version: 3, id: 'a-stand-in', cwd: folder.path, },)}\n`,);
        await writeFile(
          join(runningRun, 'session.json',),
          `${JSON.stringify({ sessionFile, },)}\n`,
        );
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: [
            '--name=new-run',
            `--runs-folder=${folder.runs}`,
            '--branch=feat/new-run',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=600',
            '--turn-cap=10',
            `--checkout-folder=${folder.path}`,
            '--session-of=pi-earlier-run-1',
          ],
        },);
        expect(ran.status,).toBe(ALREADY_RUNNING_EXIT_STATUS,);
        expect(ran.stdout.trim(),).toBe(
          'ALREADY RUNNING: pi-earlier-run.service, the unit of pi-earlier-run-1, is still going, so that run is not continued while it runs: two processes never write one session file.',
        );
        // Nothing was started: the round whose session this one would continue is still writing that session.
        expect((await programsAsked(folder,)).some(function ranTheLauncher(line,) {
          return line.startsWith('systemd-run',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'refuses to continue a pi- round whose launcher still lives, which the launcher\'s own name already says',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         The launcher of a round whose name begins `pi-`, which is counted by its own `--name=` until its unit exists.
         */
        await writeProcess({
          folder: folder.processes,
          pid: '101',
          words: [
            '/usr/bin/node',
            join(folder.path, LAUNCHER_ENTRY_NAMES[0] ?? '',),
            '--name=pi-earlier-run',
          ],
        },);
        /**
         The run folder a start would continue if the launcher still running were no reason to refuse.
         */
        const runningRun = join(folder.runs, 'pi-earlier-run-1',);
        await mkdir(runningRun, { recursive: true, },);
        /**
         The session file that round's Pi keeps.
         */
        const sessionFile = join(folder.path, 'the-running-runs-session.jsonl',);
        await writeFile(sessionFile, `${JSON.stringify({ type: 'session', version: 3, id: 'a-stand-in', cwd: folder.path, },)}\n`,);
        await writeFile(
          join(runningRun, 'session.json',),
          `${JSON.stringify({ sessionFile, },)}\n`,
        );
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: [
            '--name=new-run',
            `--runs-folder=${folder.runs}`,
            '--branch=feat/new-run',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=600',
            '--turn-cap=10',
            `--checkout-folder=${folder.path}`,
            '--session-of=pi-earlier-run-1',
          ],
        },);
        expect(ran.status,).toBe(ALREADY_RUNNING_EXIT_STATUS,);
        expect(ran.stdout.trim(),).toBe(
          'ALREADY RUNNING: pi-earlier-run.service, the unit of pi-earlier-run-1, is still going, so that run is not continued while it runs: two processes never write one session file.',
        );
      },
    },),
    it({
      name: 'refuses a second run of a pi- name whose unit still runs and whose launcher has gone',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: 'pi-new-run.service x\n',
          execStart: '',
        },);
        await writeFile(join(folder.path, 'prompt.md',), 'Answer with one line.\n',);
        /**
         What the gate answered about a name that is already going, counted from the unit list alone.
         */
        const ran = await runTheGate({
          folder,
          words: [
            '--name=pi-new-run',
            `--runs-folder=${folder.runs}`,
            '--branch=feat/new-run',
            `--prompt=${join(folder.path, 'prompt.md',)}`,
            '--cpu-percent=800',
            '--memory=1G',
            '--tasks=100',
            '--wall=600',
            '--turn-cap=10',
            `--checkout-folder=${folder.path}`,
          ],
        },);
        expect(ran.status,).toBe(ALREADY_RUNNING_EXIT_STATUS,);
        expect(ran.stdout.trim(),).toBe('ALREADY RUNNING: pi-new-run',);
        // Nothing was started: a run of that name already holds the unit.
        expect((await programsAsked(folder,)).some(function ranTheLauncher(line,) {
          return line.startsWith('systemd-run',);
        },),).toBe(false,);
      },
    },),
    it({
      name: 'closes and reopens a pool from the environment alone, which is how a spent weekly quota is set aside',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: '',
          execStart: '',
        },);
        /**
         The counts as the gate ships them, with the pool the owner closed at no room.
         */
        const closed = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
        },);
        expect(closed.status,).toBe(0,);
        expectCountsLine({
          line: closed.stdout.trim(),
          counts: new Map(),
          freeSpaceBytes: folder.freeSpaceBytes,
          volume: folder.path,
        },);
        expect(closed.stdout.trim(),).toContain(`${NEURALWATT_KIMI_FLEX.name} 0/0`,);
        expect(closed.stdout.trim(),).toContain(`${OPENCODE_GO.name} 0/${String(OPENCODE_GO.limit,)}`,);
        /**
         The room a caller gives the closed pool, which is another open pool's own limit rather than a number of the test's.
         */
        const reopenedRoom = NEURALWATT_DEEPSEEK_FLEX.limit;
        /**
         The counts with that pool reopened by the caller, and the pool with a weekly limit closed as a caller closes it when its
         week is spent.
         */
        const reopened = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
          poolLimits: `${NEURALWATT_KIMI_FLEX.name}=${String(reopenedRoom,)},${OPENCODE_GO.name}=0`,
        },);
        expect(reopened.status,).toBe(0,);
        expect(reopened.stdout.trim(),).toContain(`${NEURALWATT_KIMI_FLEX.name} 0/${String(reopenedRoom,)}`,);
        expect(reopened.stdout.trim(),).toContain(`${OPENCODE_GO.name} 0/0`,);
        /**
         What a limits setting the gate cannot read answers with, so a mistyped pool name is never counted as a closed pool.
         */
        const refused = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
          poolLimits: 'no-such-pool=1',
        },);
        expect(refused.status,).not.toBe(0,);
        expect(refused.stderr,).toContain('no-such-pool',);
        // The gate counts every pool, so it cannot answer from a setting it cannot read: the setting is named with its fault and
        // the gate ends without counting the shipped table as though the caller had said nothing.
        expect(refused.stderr,).toContain(POOL_LIMITS_VARIABLE,);
        expect(refused.stderr,).not.toContain('\n    at ',);
        expect(refused.stdout,).toBe('',);
      },
    },),
    it({
      name: 'counts a unit whose own command line could not be read in every pool it could be running on, saying which it could not read',
      fn: async () => {
        await using folder = await makeBareFolder();
        await writeStandIns({
          folder: folder.bins,
          units: 'pi-copy-route.service x\n',
          execStart: '',
          execStartFails: true,
        },);
        /**
         What the gate answered.
         */
        const ran = await runTheGate({
          folder,
          words: ['--counts-only', '--runs-folder=/nowhere',],
        },);
        expect(ran.status,).toBe(0,);
        expectCountsLine({
          line: ran.stdout.trim(),
          counts: new Map(PROVIDER_POOLS.map(function heldOnce(pool,) {
            return [pool.name, 1,] as const;
          },),),
          freeSpaceBytes: folder.freeSpaceBytes,
          volume: folder.path,
        },);
        expect(ran.stderr,).toContain('pool of unit pi-copy-route.service not read',);
      },
    },),
    it({
      name: 'keeps two programs\' records apart when the second one writes while the first is still appending its own',
      fn: async () => {
        await using folder = await makeBareFolder();
        /**
         The unit command's stand-in, whose record reaches the log in the two pieces a log of this machine's append size leaves, with
         the pause between them standing in for the moment a second writer meets.
         */
        await writeProgram({
          folder: folder.bins,
          name: 'systemd-run',
          recordAppends: 2,
          body: 'exit 0',
        },);
        await writeProgram({
          folder: folder.bins,
          name: 'systemctl',
          body: 'exit 0',
        },);
        /**
         What one option of the unit command holds, so the record is longer than the first append a log of this machine makes.
         */
        const option = '--property=MemoryMax=mmmmmmmmmmmmmmmmmmmmmmmmmmmmmm';
        /**
         The unit command the launcher writes.
         */
        const record = `--user --wait --unit=pi-copy-route.service ${Array.from({ length: 60, }, function anOption() {
          return option;
        },).join(' ',)}`;
        /**
         The question the launcher's wait asks of the manager while its unit runs, which is what meets the unit command's record
         when the two stand-ins do not wait for the log's lock.
         */
        const whileItWaits = '--user show pi-copy-route.service --property=ActiveState --value';
        // The log is there before the first stand-in writes to it, so a look at it reads nothing rather than failing on a file that
        // is not there yet.
        await writeFile(folder.log, '',);
        /**
         The unit command's stand-in, which the test leaves running.
         */
        const unit = runAStandIn({
          folder,
          name: 'systemd-run',
          words: [record,],
        },);
        /**
         Whether the log has shown the first piece of that record, which is the moment the second program is started in.
         */
        let begun = false;
        for (let look = 0; look < LOG_LOOKS; look += 1) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- one look at the log, then a wait, then the next look: the look is what says the record began, and two looks must not be taken at once
          if ((await readFile(folder.log, 'utf8',)).length > 0) {
            begun = true;
            break;
          }
          // oxlint-disable-next-line eslint/no-await-in-loop -- the same wait between two looks, see the look above
          await wait(LOG_LOOK_MILLISECONDS,);
        }
        expect(begun,).toBe(true,);
        /**
         What the wait's stand-in answered, which it could only answer once the record was whole.
         */
        const [,] = await Promise.all([
          unit,
          runAStandIn({
            folder,
            name: 'systemctl',
            words: [whileItWaits,],
          },),
        ],);
        /**
         What the log holds, which is one whole line per call and no rest of a record on a line of its own.
         */
        const asked = await programsAsked(folder,);
        expect(asked,).toEqual([
          `systemd-run ${record}`,
          `systemctl ${whileItWaits}`,
        ],);
      },
    },),
    describe({
      name: recordsAskedOf.name,
      children: [
        it({
          name: 'reads one call per line, and names the state rather than the missing word when another program\'s write cut a record in two',
          fn: async () => {
            await using folder = await makeBareFolder();
            await writeStandIns({
              folder: folder.bins,
              units: '',
              execStart: '',
            },);
            /**
             What one option of the unit command holds, so the record is longer than the first append of a log on this machine.
             */
            const option = '--property=MemoryMax=mmmmmmmmmmmmmmmmmmmmmmmmmmmmmm';
            /**
             The unit command the launcher writes, which is one record of the log.
             */
            const record = `systemd-run --user --wait --unit=pi-copy-route.service ${Array.from({ length: 60, }, function anOption() {
              return option;
            },).join(' ',)} --provider=${theFirstDefaultPool().provider}`;
            /**
             The record the launcher's wait writes a moment after the unit command, which is what cuts the unit command when the
             two stand-ins write at once.
             */
            const whileItWaits = 'systemctl --user show pi-copy-route.service --property=ActiveState --value';
            await writeFile(folder.log, `${record}\n${whileItWaits}\n`,);
            /**
             What the log answered while every record in it is whole.
             */
            const asked = await programsAsked(folder,);
            expect(asked,).toEqual([
              record,
              whileItWaits,
            ],);
            await writeFile(
              folder.log,
              `${record.slice(0, FIRST_APPEND_BYTES,)}${whileItWaits}\n${record.slice(FIRST_APPEND_BYTES,)}\n`,
            );
            /**
             What the cut log answered, or the failure it ended with.
             */
            let caught: unknown;
            try {
              await programsAsked(folder,);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            /**
             What the case is told, which is the state and the log rather than the word that went missing.
             */
            const { message, } = caught as Error;
            expect(message,).toContain('holds no whole line at line 1 of 2',);
            expect(message,).toContain('begins with systemd-run, and carries systemctl after its own words',);
            expect(message,).toContain(`it is ${String(FIRST_APPEND_BYTES + whileItWaits.length,)} bytes long`,);
            expect(message,).toContain('two programs wrote into this log at once',);
            expect(message,).toContain('which is a fixture that let two writers into one log and not a word the pool gate left out',);
            /**
             A record whose second append lands on a line of its own, which is the same cut read the other way.
             */
            await writeFile(folder.log, `${record}\n${record.slice(FIRST_APPEND_BYTES,)}\n`,);
            let rest: unknown;
            try {
              await programsAsked(folder,);
            }
            catch (error) {
              rest = error;
            }
            expect((rest as Error).message,).toContain('holds no whole line at line 2 of 2',);
            expect((rest as Error).message,).toContain('begins with no program of this folder, so it is the rest of a record another program\'s write cut in two',);
          },
        },),
        it({
          name: 'takes a folder whose random name ends in a program\'s name for no record of that program',
          fn: async () => {
            /**
             A folder as `mkdtemp` may name it.
             */
            const folder = join(scratchRoot(), 'pi-pool-gate-a2ulpi',);
            /**
             The one record of the log, which names the folder before a space.
             */
            const record = `systemd-run --user --setenv=HOME=${folder} --wait`;
            expect(recordsAskedOf({
              folder,
              shown: `${record}\n`,
              starts: ['pi ', 'systemd-run ',],
            },),).toEqual([record,],);
          },
        },),
      ],
    },),
  ],
},);
