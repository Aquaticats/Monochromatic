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
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  ALREADY_RUNNING_EXIT_STATUS,
  BYTES_IN_A_GIBIBYTE,
  FREE_SPACE_FLOOR_BYTES,
  LAUNCHER_ENTRY_NAMES,
  NEURALWATT_DEEPSEEK_FLEX,
  NEURALWATT_KIMI_FLEX,
  NEURALWATT_STANDARD,
  NO_POOL_HAS_ROOM,
  NO_SLOT_EXIT_STATUS,
  OPENCODE_GO,
  POOL_LIMITS_VARIABLE,
  PROVIDER_POOLS,
  type ProviderPool,
  firstDefaultPoolWithRoom,
  freeSpaceFloorTextOf,
  freeSpaceTextOf,
  poolTakesNoNewRun,
  roomIn,
  talliesOf,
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
 A folder a test throws away, holding its own programs and runs folder.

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
  await mkdir(bins,);
  await mkdir(runs,);
  await mkdir(processes,);
  return {
    path,
    bins,
    runs,
    processes,
    log: join(path, 'commands.log',),
    freeSpaceBytes,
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
 await writeProgram({ folder: bins, name: 'systemctl', body: 'exit 0', });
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
  await writeFile(file, `#!/usr/bin/env bash\nprintf '%s %s\\n' '${name}' "$*" >> "$FAKE_LOG"\n${body}\n`,);
  await chmod(file, 0o700,);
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
      `  *'rev-parse --verify'*) exit 0 ;;`,
      `  *'worktree add'*) mkdir --parents "$FAKE_CHECKOUT/.claude/worktrees/pi-copy-route" ;;`,
      `  *'symbolic-ref'*) printf 'refs/heads/feat/a\\n' ;;`,
      `  *'status --porcelain'*) exit 0 ;;`,
      '  *) exit 0 ;;',
      'esac',
    ].join('\n',),
  },);
  await writeProgram({
    folder,
    name: 'mise',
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
 Runs the pool gate.

 @param folder - the folder whose programs and runs the gate uses

 @param words - the gate's own words

 @param poolLimits - the limits the gate is told to use, when a test sets one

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
}: {
  readonly folder: BareFolder;
  readonly words: readonly string[];
  readonly poolLimits?: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  /**
   The programs the gate may run, then the node that runs it.
   */
  const path = [
    folder.bins,
    dirname(process.execPath,),
    '/usr/bin',
  ].join(delimiter,);
  try {
    /**
     What the gate printed.
     */
    const done = await execFileAsync(process.execPath, [
      GATE,
      ...words,
    ], {
      env: {
        PATH: path,
        HOME: folder.path,
        FAKE_LOG: folder.log,
        FAKE_CHECKOUT: folder.path,
        FAKE_PATH: path,
        FAKE_UNITS: '',
        FAKE_EXEC_START: '',
        PI_RUNS_PROCESS_FOLDER: folder.processes,
        PI_RUNS_FREE_SPACE_BYTES: folder.freeSpaceBytes,
        ...(poolLimits === undefined ? {} : { [POOL_LIMITS_VARIABLE]: poolLimits, }),
      },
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
    // No program ran, which is what a test of the counts asks about.
    if ((error as { readonly code?: string }).code === 'ENOENT') {
      return [];
    }
    throw error;
  }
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
            '--cpu=800',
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
         The unit command the launcher ran.
         */
        const unit = asked.find(function isTheUnit(line,) {
          return line.startsWith('systemd-run --user --wait',);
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
          return line.startsWith('mise ') && line.includes('pnpm install',);
        },),).toBe(false,);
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
            '--cpu=800',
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
              '--cpu=800',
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
              '--cpu=800',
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
          return line.startsWith('systemd-run --user --wait',);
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
  ],
},);
