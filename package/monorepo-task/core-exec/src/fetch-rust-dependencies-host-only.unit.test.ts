/**
 Runs the root `fetch:rust-dependencies` task through real mise in a disposable repository and reads the arguments the
 task hands each `cargo fetch`.

 The task body builds one `cargo fetch --locked [--target host-tuple] --manifest-path <directory>/Cargo.toml` call per
 directory. Several failures leave no trace in the task's own output: the unfiltered default can silently narrow to one
 platform, a named directory list can be replaced by every tracked lock, a directory holding a space can be split into
 two words, and the `--host-only` word can be read as a directory and fetched as `--host-only/Cargo.toml`. A recording
 `cargo` first on `PATH` turns each of those into a recorded argument vector, so the cases below assert what the task
 actually asked cargo for.

 The configuration under test is the root file's own: this file extracts its `[vars]` declarations and its
 `fetch:rust-dependencies` section, so every case runs the shipped usage spec and body rather than a copy. Nothing
 reaches the network, a Rust toolchain or a Cargo registry: the stand-in records its arguments and exits 0, and the
 repository, mise state and home directory are disposable.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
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
 Name of the environment variable that holds the file the stand-in `cargo` appends its arguments to.
 */
const cargoRecordsVariable = 'FETCH_RUST_DEPENDENCIES_FIXTURE_CARGO_RECORDS';

/**
 Source of the stand-in `cargo`: one JSON line per run holding the argument vector, then success.
 */
const cargoStandInSource = `
const { appendFileSync } = require('node:fs');
appendFileSync(process.env.${cargoRecordsVariable}, JSON.stringify(process.argv.slice(2)) + '\\n');
`;

/**
 Upper bound on one mise run, so a fixture that can no longer start fails the case instead of hanging verification.
 */
const runTimeoutMs = 60_000;

/**
 Upper bound on one mise run's captured output, which the task's own failure text can fill.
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
 One fixture: the paths a run needs and the environment every mise run shares.
 */
type FetchFixture = {
  /**
   Disposable root, which is also the repository mise runs the task in.
   */
  readonly root: string;
  /**
   Resolved mise executable that runs the task.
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
 Start the disposable repository and stage every fixture lock, so the task's default discovery reads exactly them.

 @param options - repository root and the environment whose `PATH` reaches the system Git

 @throws Error when Git cannot start or exits non-zero, carrying its diagnostics
 */
function stageRepository({
  root,
  environment,
}: {
  readonly root: string;
  readonly environment: NodeJS.ProcessEnv;
}): void {
  const locks = trackedDirectories.map((directory) => join(directory, 'Cargo.lock',),);
  const commands: readonly (readonly string[])[] = [
    ['init', '--quiet',],
    ['add', '--', ...locks,],
  ];
  for (const args of commands) {
    const result = spawnSync('git', args, {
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

 @param root - canonical disposable root, which is also the repository

 @returns the fixture's paths and the environment every case runs with

 @throws Error when mise cannot be resolved
 */
async function createFixture(root: string,): Promise<FetchFixture> {
  /**
   Folder that comes first on `PATH` and holds the stand-in `cargo`.
   */
  const programs = join(root, 'programs',);
  /**
   File the stand-in appends one JSON line per run to.
   */
  const records = join(root, 'cargo-calls.jsonl',);
  await mkdir(programs, { recursive: true, },);
  await writeFile(records, '',);
  await writeScript({
    path: join(programs, cargoProgram,),
    source: cargoStandInSource,
  },);
  await writeFile(join(root, 'mise.toml',), fixtureConfiguration(),);
  await Promise.all(trackedDirectories.map(async (directory) => {
    await mkdir(join(root, directory,), { recursive: true, },);
    await writeFile(join(root, directory, 'Cargo.lock',), '',);
  },),);
  const mise = await resolveMise();
  const base = fixtureEnvironment({ root, mise, },);
  const inheritedPath = base.PATH ?? '';
  const environment: NodeJS.ProcessEnv = {
    ...base,
    PATH: inheritedPath === '' ? programs : [programs, inheritedPath,].join(delimiter,),
    [cargoRecordsVariable]: records,
  };
  stageRepository({ root, environment, },);
  return { root, mise, environment, records, };
}

/**
 Run the shipped task through mise with one case's words, then read what the stand-in `cargo` recorded.

 Words before `--` reach the task's usage parser as `usage_*` variables. Words after `--` are parsed the same way
 unless one of them is a help flag: then mise appends the whole list to the inline script instead, and the body recovers
 it from the tail. A case can exercise either path.

 @param options - the fixture and the words to put after the task's name

 @returns one argument vector per `cargo` run, in the order the task made them

 @throws Error when mise or a fetch fails, carrying the exit status and both streams
 */
async function recordedCalls({
  fixture,
  words,
}: {
  readonly fixture: FetchFixture;
  readonly words: readonly string[];
}): Promise<readonly (readonly string[])[]> {
  await writeFile(fixture.records, '',);
  const result = spawnSync(fixture.mise, ['run', taskName, ...words,], {
    cwd: fixture.root,
    env: fixture.environment,
    encoding: 'utf8',
    timeout: runTimeoutMs,
    maxBuffer: runMaxBuffer,
  },);
  const recorded = await readFile(fixture.records, 'utf8',);
  const calls = recorded.split('\n',)
    .filter((line) => line !== '',)
    .map((line) => JSON.parse(line,) as string[]);
  if (result.status !== 0) {
    const exit = result.status === null ? 'on a signal rather than an exit status' : String(result.status,);
    throw new Error(
      `mise run ${taskName} ${words.join(' ',)} exited ${exit}: ${result.stdout}${result.stderr}`,
    );
  }
  return calls;
}

/**
 Run the shipped task once in a fixture of its own, with one case's words.

 Each case gets its own repository, record file and mise state: the harness runs cases concurrently, and a shared
 record file would mix the cargo calls of two cases into one list.

 @param words - the words to put after the task's name

 @returns one argument vector per `cargo` run, in the order the task made them

 @throws Error when mise or a fetch fails, carrying the exit status and both streams
 */
async function runCase(words: readonly string[],): Promise<readonly (readonly string[])[]> {
  /**
   Disposable root that holds the repository, the stand-in `cargo` and mise's own state.
   */
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'fetch-rust-dependencies-',),);
  /**
   Canonical root, because mise compares configuration paths as real paths.
   */
  const root = await realpath(directory.path,);
  const fixture = await createFixture(root,);
  return await recordedCalls({ fixture, words, },);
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
        expect(calls,).toEqual([
          expectedCall({ directory: spacedDirectory, hostOnly: false, },),
          expectedCall({ directory: plainDirectory, hostOnly: false, },),
        ],);
      },
    },),
    it({
      name: 'keeps the host target while fetching only the named directory after --host-only',
      fn: async function flagAndNamedDirectoryTogether() {
        const calls = await runCase([hostOnlyFlag, '--', spacedDirectory,],);
        expect(calls,).toEqual([expectedCall({ directory: spacedDirectory, hostOnly: true, },),],);
      },
    },),
  ],
},);
