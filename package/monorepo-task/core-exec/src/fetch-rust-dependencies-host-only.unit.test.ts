/**
 Runs the root `fetch:rust-dependencies` task through real mise in a disposable repository and reads the arguments the
 task hands each `cargo fetch`.

 The task body builds one `cargo fetch --locked [--target host-tuple] --manifest-path <directory>/Cargo.toml` call per
 directory. Several failures leave no trace in the task's own output: the unfiltered default can silently narrow to one
 platform, a named directory list can be replaced by every tracked lock, a directory holding a space can be split into
 two words, and the `--host-only` word can be read as a directory and fetched as `--host-only/Cargo.toml`. A recording
 `cargo` first on `PATH` turns each of those into a recorded argument vector, so the cases below assert what the task
 actually asked cargo for.

 The scheduling cases need more than the argument vector: whether a fetch started while another one still ran, how
 many ran at once, and what the task reports when one fails. The stand-in therefore announces each run with a
 `<pid>.started` file in an in-flight folder and ends it with a `<pid>.ended` one, waits for a set number of peers
 read from those files rather than from a clock, and records the most it saw. A serial loop records no peers and its
 wait bound runs out, so the case fails on that measurement instead of hanging.

 The configuration under test is the root file's own: this file extracts its `[vars]` declarations and its
 `fetch:rust-dependencies` section, so every case runs the shipped usage spec and body rather than a copy. Nothing
 reaches the network, a Rust toolchain or a Cargo registry: the fixture's search path holds no `cargo` but its
 stand-in, the stand-in records its arguments, and the repository, mise state and home directory are disposable.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { spawnSync, } from 'node:child_process';
import { existsSync, realpathSync, } from 'node:fs';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';

import {
  fixtureEnvironment,
  resolveMise,
} from './build-and-test-fixture.ts';
import { writeScript, } from './github-actions-step-fixture-process.ts';

//region The task under test and the fixture that records what it runs

/**
 Name mise knows the task by, as the root task file declares it.
 */
const taskName = 'fetch:rust-dependencies';

/**
 Content of each fixture lock file: a package from crates.io that no cargo home has, so the task's fetch judgment always selects
 every fixture directory and the recording stand-in still sees every fetch.
 */
const fixtureLockText = `version = 4

[[package]]
name = "fetch-rust-dependencies-fixture-crate"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
`;


/**
 Header of the task's table in the root task file.
 */
const fetchTaskHeader = `[tasks."${taskName}"]`;

/**
 Header of the root table that holds the shared task-body scripts.
 */
const varsHeader = '[vars]';

/**
 The root variable the fetch body interpolates to recover the words mise appends after `--`.
 */
const forwardedMarkerVariable = 'forwarded_arguments_marker';

/**
 The root variable the fetch body interpolates to parse the words mise parsed into `usage_*` variables.
 */
const parserVariable = 'parse_usage_args';

/**
 The root variable the fetch body interpolates to dispatch the workspace node module.
 */
const dispatchVariable = 'dispatch_workspace_node';

/**
 Name of the shared parser function the root variable declares, which every parser reader calls.
 */
const parserFunction = 'parseUsageArgs';

/**
 Directory whose `Cargo.lock` is tracked and whose name holds a space, so a split word shows up as a wrong vector.
 */
const spacedDirectory = 'package/two words';

/**
 Directory whose `Cargo.lock` is tracked and which every default case fetches.
 */
const plainDirectory = 'package/single';

/**
 Directory whose `Cargo.lock` is tracked and which the named-directory cases leave out, so a silent fallback to the
 tracked-lock discovery shows up as an extra fetch.
 */
const unrequestedDirectory = 'package/omitted';

/**
 Every directory whose `Cargo.lock` the fixture repository tracks, which is exactly what the task's default discovery
 reads.
 */
const trackedDirectories: readonly string[] = [
  spacedDirectory,
  plainDirectory,
  unrequestedDirectory,
];

/**
 Cargo's own name for the platform it runs on, which `--target` takes from `cargo-fetch(1)`.
 */
const hostTuple = 'host-tuple';

/**
 Flag the task declares, which limits each fetch to the platform this machine runs on.
 */
const hostOnlyFlag = '--host-only';

/**
 The help flag mise appends with every word after `--`, and the only word that makes it append any of them instead of
 setting a `usage_*` variable: with one among the words, the whole list arrives as the paste the body recovers.
 */
const helpFlag = '--help';

/**
 Name of the stand-in program that records every fetch instead of downloading anything.
 */
const cargoProgram = 'cargo';

/**
 Name of the environment variable that holds the file the stand-in `cargo` appends its run records to.
 */
const cargoRecordsVariable = 'FETCH_RUST_DEPENDENCIES_FIXTURE_CARGO_RECORDS';

/**
 Name of the environment variable that holds the per-directory settings the stand-in reads.
 */
const cargoSettingsVariable = 'FETCH_RUST_DEPENDENCIES_FIXTURE_CARGO_SETTINGS';

/**
 Name of the environment variable that holds the folder the stand-in announces each run in.
 */
const inFlightDirectoryVariable = 'FETCH_RUST_DEPENDENCIES_FIXTURE_IN_FLIGHT';

/**
 Name of the Git program the fixture keeps on its own search path, because the reduced path no longer reaches a system
 one.
 */
const gitProgram = 'git';

/**
 How long the stand-in waits between reads of the in-flight folder, short enough that a run sees its peers start and long
 enough not to spin.
 */
const peerPollMs = 10;

/**
 Number of fetches the root task allows at once, from the record of the measured overlap: four packages were the widest
 set measured, at 0.519 of the serial elapsed time. The cases below hold the task to that number.
 */
const fetchesAtOnce = 4;

/**
 Wait bound of the overlap case, generous enough for four Node processes to start under load and short enough that a
 serial loop fails the case instead of hanging it.
 */
const overlapWaitBoundMs = 2_000;

/**
 Wait bound of the bound case, long enough for the four first fetches to announce themselves and short enough that the
 two queued ones do not hold the case.
 */
const queuedWaitBoundMs = 750;

/**
 How long a stand-in stays in flight after seeing its peers, so every peer reads it before it ends.
 */
const holdMs = 200;

/**
 How long the failing fetch of the selection holds, so it finishes after a later selected fetch and a report of
 completion order would name them the wrong way round.
 */
const outlivedFailureHoldMs = 400;

/**
 Directories the bound case tracks: two more than the number of fetches allowed at once, so the last two have to wait
 for a running fetch to end.
 */
const queuedDirectories: readonly string[] = Array.from(
  { length: fetchesAtOnce + 2, },
  function numbered(_, index,): string {
    return `package/queued-${String(index,)}`;
  },
);

/**
 Source of the stand-in `cargo`: one JSON line per run holding the argument vector, the most other fetches it saw in
 flight, and whether its wait bound ran out before it saw that many, then the exit status its settings name.

 The peer count is read from the in-flight folder rather than from a clock, so a case decides on what happened, not on
 how fast it happened. The wait bound only ends a wait that no correct task can need, which is what turns a serial loop
 into a failed case rather than a hanging one.
 */
const cargoStandInSource = `
const { appendFileSync, mkdirSync, readdirSync, writeFileSync } = require('node:fs');
const { join } = require('node:path');
const sleeper = new Int32Array(new SharedArrayBuffer(4));
const sleep = (milliseconds) => { Atomics.wait(sleeper, 0, 0, milliseconds); };
const requested = process.argv.slice(2);
const directory = requested[requested.indexOf('--manifest-path') + 1].slice(0, -'/Cargo.toml'.length);
const settings = JSON.parse(process.env.${cargoSettingsVariable} ?? '{}')[directory] ?? {};
const peersWanted = settings.peers ?? 0;
const waitBoundMs = settings.waitBoundMs ?? 0;
const inFlightDirectory = process.env.${inFlightDirectoryVariable};
const startedFile = join(inFlightDirectory, process.pid + '.started');
const endedFile = join(inFlightDirectory, process.pid + '.ended');
const liveFetches = () => {
  const names = readdirSync(inFlightDirectory);
  const started = names.filter((name) => name.endsWith('.started')).length;
  const ended = names.filter((name) => name.endsWith('.ended')).length;
  return started - ended;
};
mkdirSync(inFlightDirectory, { recursive: true });
writeFileSync(startedFile, '');
const deadline = Date.now() + waitBoundMs;
let peersSeen = 0;
while ((peersSeen < peersWanted) && (Date.now() < deadline)) {
  peersSeen = Math.max(peersSeen, liveFetches() - 1);
  if (peersSeen < peersWanted) sleep(${peerPollMs});
}
if ((settings.holdMs ?? 0) > 0) sleep(settings.holdMs);
writeFileSync(endedFile, '');
appendFileSync(process.env.${cargoRecordsVariable}, JSON.stringify({
  args: requested,
  peers: peersSeen,
  waitedOut: peersSeen < peersWanted,
}) + '\\n');
process.exitCode = settings.exitCode ?? 0;
`;

/**
 Upper bound on one task-runner run, so a fixture that can no longer start fails the case instead of hanging
 verification.
 */
const runTimeoutMs = 60_000;

/**
 Upper bound on one task-runner run's captured output, which the task's own failure text can fill.
 */
const runMaxBuffer = 8_000_000;

//endregion

//region Reading the root task file

/**
 Contents of the root task file, which holds the task and the shared scripts its body interpolates.
 */
const taskFile = await readFile(new URL('../../../../mise.toml', import.meta.url,), 'utf8',);

/**
 The text of one top-level table of the root task file, its header included.

 @param header - the table's header line

 @returns the table's text up to the next top-level table, or an empty text when the file has none
 */
function tableText(header: string,): string {
  const start = taskFile.indexOf(`${header}\n`,);
  if (start === (-1)) return '';
  const rest = taskFile.slice(start + header.length,);
  const end = rest.indexOf('\n[',);
  return header + (end === (-1) ? rest : rest.slice(0, end,));
}

/**
 The root `[vars]` table, whose declarations the fixture configuration must interpolate.
 */
const varsTable = tableText(varsHeader,);

/**
 The shipped fetch task: its usage spec, shell and body, copied out of the root file without a rewrite.
 */
const fetchTask = tableText(fetchTaskHeader,);

/**
 The lines of one `[vars]` declaration, as the root file writes them.

 A fixture configuration must interpolate exactly what mise renders, so this copies the declaration including any
 closing delimiter rather than the unescaped body.

 @param name - the variable whose declaration is wanted

 @returns the declaration's lines, or an empty text when the table has none
 */
function variableDeclaration(name: string,): string {
  const lines = varsTable.split('\n',);
  const first = lines.findIndex((line) => line.startsWith(`${name} = `,),);
  if (first === (-1)) return '';
  const opening = lines[first] ?? '';
  if (!opening.endsWith('"""',)) return opening;
  const last = lines.findIndex((line, index) => (index > first) && (line === '"""'),);
  return last === (-1) ? '' : lines.slice(first, last + 1,).join('\n',);
}

/**
 The disposable configuration: the two root declarations the fetch body interpolates, then the shipped task.

 The marker is declared before the parser because the parser interpolates it, as the root file orders them.

 @returns TOML for the fixture repository root
 */
function fixtureConfiguration(): string {
  return [
    varsHeader,
    variableDeclaration(forwardedMarkerVariable,),
    variableDeclaration(parserVariable,),
    variableDeclaration(dispatchVariable,),
    '',
    fetchTask,
    '',
  ].join('\n',);
}

//endregion

//region The fixture and its runs

/**
 One argument vector the task asked cargo for, and whether the case limits the fetch to the host platform.

 @param options - the directory to fetch and whether the call must carry the host target

 @returns the vector the task must hand cargo for that directory
 */
function expectedCall({
  directory,
  hostOnly,
}: {
  readonly directory: string;
  readonly hostOnly: boolean;
}): readonly string[] {
  const targetFlags = hostOnly ? ['--target', hostTuple,] : [];
  return [
    'fetch',
    '--locked',
    ...targetFlags,
    '--manifest-path',
    `${directory}/Cargo.toml`,
  ];
}

/**
 Cargo calls as one JSON text each, so a case compares which directories were fetched without depending on the order
 `git ls-files` writes them in.

 @param calls - recorded or expected argument vectors

 @returns one JSON text per vector, sorted
 */
function asSortedText(calls: readonly (readonly string[])[]): readonly string[] {
  return calls.map((call) => JSON.stringify(call,),).toSorted();
}

/**
 One recorded stand-in run: the vector the task handed it, and what it saw of the other fetches.
 */
type FetchObservation = {
  /**
   Argument vector the task handed cargo for this directory.
   */
  readonly args: readonly string[];
  /**
   Most other fetches this one saw in flight at the same time, which is zero for a serial loop.
   */
  readonly peers: number;
  /**
   Whether the wait bound ran out before that many peers were in flight.
   */
  readonly waitedOut: boolean;
};

/**
 What one directory's stand-in does: how many peers it waits for, how long it may wait, how long it holds once it has
 them, and the status it exits with.
 */
type FetchSettings = {
  readonly peers?: number;
  readonly waitBoundMs?: number;
  readonly holdMs?: number;
  readonly exitCode?: number;
};

/**
 What a fixture puts on the search path as `cargo`: the recording stand-in, nothing at all, or a symbolic link to itself,
 which the kernel refuses with `ELOOP` before any process starts.
 */
type StandIn = 'recording' | 'absent' | 'symlink-loop';

/**
 The first directory of a search path that holds a file named `name`.

 @param options - the search path and the program name

 @returns absolute path of the first candidate

 @throws Error when no directory of the search path holds it
 */
function programOnPath({
  path,
  name,
}: {
  readonly path: string;
  readonly name: string;
}): string {
  for (const directory of path.split(delimiter,)) {
    const candidate = join(directory, name,);
    if (existsSync(candidate,)) return candidate;
  }
  throw new Error(`no directory of the fixture search path holds ${name}`,);
}

/**
 The task's own failure text, as the line Node prints for the error the task threw.

 The fixture's task body is part of mise's echo of the command it ran, so only the `Error:` line names a failure; the
 echoed source quotes the same sentence.

 @param output - both of mise's streams

 @returns the failure list the task threw, or an empty text when it reported none
 */
function failureList(output: string,): string {
  const marker = 'Error: cargo fetch --locked failed in: ';
  const lines = output.split('\n',);
  const line = lines.find((candidate) => candidate.includes(marker,),);
  return line === undefined ? '' : line.slice(line.indexOf(marker,) + marker.length,).trim();
}

/**
 The directories a failure list names, in the order it names them, without the reason each may carry.

 @param list - the task's failure list

 @returns one directory per named failure
 */
function namedDirectories(list: string,): readonly string[] {
  return list.split(', ',).map((entry) => entry.split(' (',)[0] ?? '',);
}

/**
 One fixture: the paths a run needs and the environment every task-runner run shares.
 */
type FetchFixture = {
  /**
   Disposable root, which is also the repository the task runner runs the task in.
   */
  readonly root: string;
  /**
   Resolved task-runner executable that runs the task.
   */
  readonly mise: string;
  /**
   Environment with the stand-in `cargo` first on `PATH` and fixture-owned mise state.
   */
  readonly environment: NodeJS.ProcessEnv;
  /**
   File the stand-in `cargo` appends one JSON line per run to.
   */
  readonly records: string;
};

/**
/**
 Start the disposable repository and stage every fixture lock, so the task's default discovery reads exactly them.

 @param options - repository root, the locks to track, and the environment whose `PATH` reaches the fixture's Git

 @throws Error when Git cannot start or exits non-zero, carrying its diagnostics
 */
function stageRepository({
  root,
  directories,
  environment,
}: {
  readonly root: string;
  readonly directories: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
}): void {
  const locks = directories.map((directory) => join(directory, 'Cargo.lock',),);
  const commands: readonly (readonly string[])[] = [
    ['init', '--quiet',],
    ['add', '--', ...locks,],
  ];
  for (const args of commands) {
    const result = spawnSync(standingGitProgram, args, {
      cwd: root,
      env: environment,
      encoding: 'utf8',
    },);
    if (result.status !== 0)
      throw new Error(`git ${args.join(' ',)} failed: ${result.stderr}`,);
  }
}

/**
 Build the disposable repository, its stand-in `cargo`, and the fixture-owned mise environment.

 The inherited fixture search path reaches this machine's system `cargo`, and a case that leaves the stand-in out has to
 fail as a spawn error instead of starting a real fetch, so the fixture drops every directory holding a `cargo` and
 keeps the Git it needs in a folder of its own.

 @param options - canonical disposable root, the locks to track, what each stand-in does, and what the folder holds

 @returns the fixture's paths and the environment every case runs with

 @throws Error when mise or the fixture's Git cannot be resolved
 */
async function createFixture({
  root,
  directories,
  settings = {},
  standIn = 'recording',
}: {
  readonly root: string;
  readonly directories: readonly string[];
  readonly settings?: Readonly<Record<string, FetchSettings>>;
  readonly standIn?: StandIn;
},): Promise<FetchFixture> {
  /**
   Folder that comes first on `PATH` and holds the stand-in `cargo` and the fixture's Git.
   */
  const programs = join(root, 'programs',);
  /**
   File the stand-in appends one JSON line per run to.
   */
  const records = join(root, 'cargo-calls.jsonl',);
  /**
   Folder the stand-in announces each run in, which is how a run sees its peers.
   */
  const inFlight = join(root, 'fetches-in-flight',);
  await mkdir(programs, { recursive: true, },);
  await mkdir(inFlight, { recursive: true, },);
  await writeFile(records, '',);
  if (standIn === 'recording') {
    await writeScript({
      path: join(programs, cargoProgram,),
      source: cargoStandInSource,
    },);
  }
  if (standIn === 'symlink-loop') await symlink(cargoProgram, join(programs, cargoProgram,),);
  await writeFile(join(root, 'mise.toml',), fixtureConfiguration(),);
  await Promise.all(directories.map(async (directory) => {
    await mkdir(join(root, directory,), { recursive: true, },);
    await writeFile(join(root, directory, 'Cargo.lock',), fixtureLockText,);
  },),);
  const mise = await resolveMise();
  const base = fixtureEnvironment({ root, mise, },);
  await symlink(programOnPath({ path: base.PATH ?? '', name: gitProgram, },), join(programs, gitProgram,),);
  const environment: NodeJS.ProcessEnv = {
    ...base,
    PATH: [programs, dirname(process.execPath,),].join(delimiter,),
    [['MISE', 'MONOREPO_ROOT',].join('_',)]: realpathSync(new URL('../../../..', import.meta.url),),
    CARGO_HOME: join(root, 'cargo-home',),
    [cargoRecordsVariable]: records,
    [cargoSettingsVariable]: JSON.stringify(settings,),
    [inFlightDirectoryVariable]: inFlight,
  };
  stageRepository({
    root,
    directories,
    environment: {
      ...environment,
      ...fixtureGitEnvironment({ leadingSearchDirectories: [programs,], }),
    },
  },);
  return { root, mise, environment, records, };
}

/**
 One fixture run: what the task asked cargo for, what the stand-ins saw, and how mise ended.
 */
type FixtureRun = {
  readonly calls: readonly (readonly string[])[];
  readonly observations: readonly FetchObservation[];
  /**
   Whether mise ended with a status other than zero, or without one at all, which is how it reports a task it could not
   finish.
   */
  readonly failed: boolean;
  readonly output: string;
};

/**
 Run the shipped task once in a fixture of its own, with one case's words and stand-in.

 Each case gets its own repository, record file and mise state: the harness runs cases concurrently, and a shared
 record file would mix the cargo calls of two cases into one list.

 @param options - words to put after the task's name, the locks to track, what each stand-in does, and what the folder
   holds

 @returns one recorded run per `cargo` invocation, in the order the stand-ins finished, with mise's streams and whether
   it failed

 @throws Error when mise cannot start or its output passes the capture bound
 */
async function runFixture({
  words,
  directories = trackedDirectories,
  settings = {},
  standIn = 'recording',
}: {
  readonly words: readonly string[];
  readonly directories?: readonly string[];
  readonly settings?: Readonly<Record<string, FetchSettings>>;
  readonly standIn?: StandIn;
},): Promise<FixtureRun> {
  /**
   Disposable root that holds the repository, the stand-in `cargo` and mise's own state.
   */
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'fetch-rust-dependencies-',),);
  /**
   Canonical root, because mise compares configuration paths as real paths.
   */
  const root = await realpath(directory.path,);
  const fixture = await createFixture({ root, directories, settings, standIn, },);
  const result = spawnSync(fixture.mise, ['run', taskName, ...words,], {
    cwd: fixture.root,
    env: fixture.environment,
    encoding: 'utf8',
    timeout: runTimeoutMs,
    maxBuffer: runMaxBuffer,
  },);
  const recorded = await readFile(fixture.records, 'utf8',);
  const observations = recorded.split('\n',)
    .filter((line) => line !== '',)
    .map((line) => JSON.parse(line,) as FetchObservation);
  return {
    calls: observations.map((observation) => observation.args,),
    observations,
    failed: result.status !== 0,
    output: `${result.stdout}${result.stderr}`,
  };
}

/**
 Run the shipped task once for one case that must succeed, through mise, and read what the stand-in recorded.

 Words before `--` reach the task's usage parser as `usage_*` variables. Words after `--` are parsed the same way
 unless one of them is a help flag: then mise appends the whole list to the inline script instead, and the body recovers
 it from the tail. A case can exercise either path.

 @param words - the words to put after the task's name

 @returns one argument vector per `cargo` run

 @throws Error when mise or a fetch fails, carrying the exit status and both streams
 */
async function runCase(words: readonly string[],): Promise<readonly (readonly string[])[]> {
  const run = await runFixture({ words, },);
  if (run.failed) throw new Error(`task ${taskName} ${words.join(' ',)} failed: ${run.output}`,);
  return run.calls;
}

//endregion

await describe({
  name: 'root fetch:rust-dependencies hands cargo the platform arguments',
  children: [
    it({
      name: 'runs the task and the shared declarations the root file ships, so no case below is vacuous',
      fn: async function findsItsSubject() {
        expect(varsTable,).not.toBe('',);
        expect(fetchTask,).toContain(fetchTaskHeader,);
        expect(fetchTask,).toContain(parserFunction,);
        expect(variableDeclaration(parserVariable,),).not.toBe('',);
        expect(variableDeclaration(forwardedMarkerVariable,),).not.toBe('',);
      },
    },),
    it({
      name: 'fetches every tracked lock for every target when given no words',
      fn: async function defaultFetchesEveryTarget() {
        const calls = await runCase([],);
        const expected = trackedDirectories.map((directory) => expectedCall({
          directory,
          hostOnly: false,
        },),);
        expect(calls.length,).toBe(expected.length,);
        expect(asSortedText(calls,),).toEqual(asSortedText(expected,),);
      },
    },),
    it({
      name: 'adds the host target to every tracked fetch when mise parses --host-only',
      fn: async function parsedFlagAddsTheHostTarget() {
        const calls = await runCase([hostOnlyFlag,],);
        const expected = trackedDirectories.map((directory) => expectedCall({
          directory,
          hostOnly: true,
        },),);
        expect(calls.length,).toBe(expected.length,);
        expect(asSortedText(calls,),).toEqual(asSortedText(expected,),);
      },
    },),
    it({
      name: 'strikes a pasted --host-only out of the requested directories and keeps the host target',
      fn: async function pastedFlagIsNotADirectory() {
        const calls = await runCase(['--', hostOnlyFlag, helpFlag,],);
        const requested = [hostOnlyFlag, helpFlag,].filter((word) => word !== hostOnlyFlag,);
        expect(calls,).toEqual(requested.map((directory) => expectedCall({
          directory,
          hostOnly: true,
        },),),);
        const wordsNamingTheFlag = calls.flat().filter((word) => word.includes(hostOnlyFlag,),);
        expect(wordsNamingTheFlag,).toEqual([],);
      },
    },),
    it({
      name: 'fetches only the named directories, keeping the space, when mise parses them',
      fn: async function parsedDirectoriesKeepTheirWords() {
        const calls = await runCase([spacedDirectory,],);
        expect(calls,).toEqual([expectedCall({ directory: spacedDirectory, hostOnly: false, },),],);
      },
    },),
    it({
      name: 'fetches only the named directories, keeping the space, when they follow --',
      fn: async function directoriesAfterTheSeparatorKeepTheirWords() {
        const calls = await runCase(['--', spacedDirectory, plainDirectory,],);
        const expected = [spacedDirectory, plainDirectory,].map((directory) => expectedCall({
          directory,
          hostOnly: false,
        },),);
        // The task starts them in the order it was given, but the stand-ins record as they finish, so which one ran
        // first is not part of what the task promises.
        expect(asSortedText(calls,),).toEqual(asSortedText(expected,),);
      },
    },),
    it({
      name: 'keeps the host target while fetching only the named directory after --host-only',
      fn: async function flagAndNamedDirectoryTogether() {
        const calls = await runCase([hostOnlyFlag, '--', spacedDirectory,],);
        expect(calls,).toEqual([expectedCall({ directory: spacedDirectory, hostOnly: true, },),],);
      },
    },),
    it({
      name: 'starts a fetch for another package while one still runs, and asks for the same vectors',
      fn: async function fetchesOverlapOnTheSharedHome() {
        const run = await runFixture({
          words: [],
          settings: Object.fromEntries(trackedDirectories.map((directory) => [directory, {
            peers: trackedDirectories.length - 1,
            waitBoundMs: overlapWaitBoundMs,
            holdMs,
          },],),),
        },);
        const expected = trackedDirectories.map((directory) => expectedCall({
          directory,
          hostOnly: false,
        },),);
        expect(run.failed,).toBe(false,);
        expect(asSortedText(run.calls,),).toEqual(asSortedText(expected,),);
        // Every fetch has to have seen every other one in flight, so a loop that starts the next only after the
        // previous ended records zeroes here rather than passing on a coincidence of speed.
        expect(run.observations.map((observation) => observation.peers,),)
          .toEqual(trackedDirectories.map(() => trackedDirectories.length - 1,),);
      },
    },),
    it({
      name: 'holds at most four fetches at once, and does reach four of them',
      fn: async function capsFetchesAtOnce() {
        const run = await runFixture({
          words: [],
          directories: queuedDirectories,
          settings: Object.fromEntries(queuedDirectories.map((directory) => [directory, {
            peers: fetchesAtOnce - 1,
            waitBoundMs: queuedWaitBoundMs,
            holdMs,
          },],),),
        },);
        const expected = queuedDirectories.map((directory) => expectedCall({
          directory,
          hostOnly: false,
        },),);
        const peersSeen = run.observations.map((observation) => observation.peers,);
        expect(run.failed,).toBe(false,);
        expect(run.calls.length,).toBe(queuedDirectories.length,);
        expect(asSortedText(run.calls,),).toEqual(asSortedText(expected,),);
        expect(peersSeen.filter((peers) => peers > (fetchesAtOnce - 1),),).toEqual([],);
        expect(Math.max(...peersSeen,),).toBe(fetchesAtOnce - 1,);
      },
    },),
    it({
      name: 'finishes every selected fetch and names the failures in the order they were selected',
      fn: async function reportsFailuresInSelectionOrder() {
        const requested = [spacedDirectory, plainDirectory, unrequestedDirectory,];
        const failing = [plainDirectory, unrequestedDirectory,];
        const run = await runFixture({
          words: ['--', ...requested,],
          settings: {
            [plainDirectory]: { exitCode: 1, holdMs: outlivedFailureHoldMs, },
            [unrequestedDirectory]: { exitCode: 1, },
          },
        },);
        // The selected fetch before the first failure and the one between the two failures both ran, so the last
        // fetch is never the only one attempted.
        expect(run.observations.length,).toBe(requested.length,);
        expect(run.failed,).toBe(true,);
        // `outlivedFailureHoldMs` makes the earlier selected failure finish last, so a report built as fetches end
        // would name these two the other way round.
        const failures = namedDirectories(failureList(run.output,),);
        expect(failures,).toEqual(failing,);
      },
    },),
    it({
      name: 'names cargo for every selected directory when the program cannot be found',
      fn: async function namesTheSpawnError() {
        const requested = [spacedDirectory, plainDirectory,];
        const run = await runFixture({ words: ['--', ...requested,], standIn: 'absent', },);
        expect(run.failed,).toBe(true,);
        const failures = namedDirectories(failureList(run.output,),);
        expect(failures,).toEqual(requested,);
        expect(failureList(run.output,),).toContain('ENOENT',);
      },
    },),
    it({
      name: 'keeps every selected directory when starting cargo fails before it runs',
      fn: async function namesTheFailedStart() {
        const requested = [spacedDirectory, plainDirectory,];
        const run = await runFixture({ words: ['--', ...requested,], standIn: 'symlink-loop', },);
        expect(run.failed,).toBe(true,);
        const failures = namedDirectories(failureList(run.output,),);
        expect(failures,).toEqual(requested,);
        expect(failureList(run.output,),).toContain('ELOOP',);
      },
    },),
  ],
},);
