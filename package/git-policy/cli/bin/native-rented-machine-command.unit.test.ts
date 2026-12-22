/**
 What a rented machine is asked to run, held to the local task it repeats and to the shell that reads it.

 Two claims are this file's subject.

 The first is that an action's words are the words of its local task: the three `cargo` lines are copied from
 `BUILD` into `native-rented-machine-command.ts`, and a copy that drifts is a rented machine that checks something
 the local task does not. So each action is compared with the `run` line of the task it repeats, read out of the file
 itself.

 The second is the boundary `AGENTS.md`'s rule `STB` asks about: every word of a round's command line reaches the
 machine's shell, which reads the line again after `mvm` joined it with spaces
 (`package/mvm/cli/README.md`, "The words after `--` become one command line"). A test filter holding a quote, a space,
 a semicolon, a newline, a glob or a command substitution must arrive at `cargo` as that one word, and each case here
 runs the whole command line `guestCommandLine` builds through a real `sh -c`, with stand-ins for the machine's
 `hostname` and for `cargo`, and reads the arguments `cargo` was given.
 */
import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  rm,
  stat,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { environmentAFixtureChildMayInherit, fixtureGitEnvironment, } from './fixture-git-environment-for-tests.ts';
import { guestCommandLine, } from './mvm-guest-command-line.ts';
import { GUEST_BACKENDS, } from './mvm-guest-backend.ts';
import {
  actionScriptOf,
  actionWordsLineOf,
  cargoWordsOf,
  CHANGED_SOURCES_LINE_START,
  FOLLOW_PAGE_BYTES,
  FOLLOW_PAGE_LINES,
  PAGE_END_MARKER,
  peakMemoryOfSamples,
  RENTED_ACTION_WORDS,
  RENTED_CRATE_DIR,
  RENTED_MEMORY_SAMPLES_FILE,
  RENTED_REPOSITORY_DIR,
  RENTED_TARGET_DIR,
  type RentedAction,
  samplesReadLineOf,
  tailLineOf,
  treeManifestAdoptionLineOf,
  treeManifestFilesOf,
  treeStepsLinesOf,
} from './native-rented-machine-command.ts';
import {
  RENTED_ACCOUNT_HOME,
  RENTED_BTRFS_ROOT,
  RENTED_GIT_PREFIX,
  RENTED_MACHINE_ROOT,
} from './native-rented-machine-prepare.ts';
import type { RentedStep, } from './native-rented-machine.ts';

//region Fixtures

/**
 This package's own committed Pants `BUILD` file, which holds the local and rented targets.
 */
const buildPath = join(
  import.meta.dirname,
  '..',
  'BUILD',
);

/**
 The file's text, one read for every case of this file.
 */
const buildText = await readFile(
  buildPath,
  'utf8',
);

/**
 One row per action: the local task whose words the machine repeats.

 The binary target's own local task is one row, so a rented machine runs that target's words and the local task's words
 in one place: `native:test:binary:host` is the only local task that runs the executable's controls, and no other local
 task repeats its words.
 */
const LOCAL_TASKS: readonly { readonly action: RentedAction; readonly task: string }[] = [
  {
    action: 'check',
    task: 'native:check',
  },
  {
    action: 'clippy',
    task: 'native:clippy',
  },
  {
    action: 'test',
    task: 'native:test:host',
  },
  {
    action: 'test-binary',
    task: 'native:test:binary:host',
  },
];

/**
 Actions that need no virtual machine, which the Rust program runs in a container.
 */
const ACTIONS_OF_THE_RUST_PROGRAM: ReadonlySet<RentedStep> = new Set<RentedStep>(['check', 'clippy',],);

/**
 Words that start the Rust program, before the action's word.
 */
const WORDS_THAT_START_THE_RUST_PROGRAM: readonly string[] = [
  'cargo',
  'run',
  '--locked',
  '--offline',
  '--quiet',
  '--manifest-path',
  '../cli.container-tests/Cargo.toml',
  '--bin',
  'manage_remote_machine',
  '--',
];

/**
 Words that start the TypeScript script, before the action's word.
 */
const WORDS_THAT_START_THE_SCRIPT: readonly string[] = [
  'node',
  'bin/native-rented-machine.ts',
];

/**
 One row per rented task: the task's own name and the action word it hands the script.
 */
const RENTED_TASKS: readonly { readonly task: string; readonly action: RentedStep }[] = [
  {
    task: 'native:rented:check',
    action: 'check',
  },
  {
    task: 'native:rented:clippy',
    action: 'clippy',
  },
  {
    task: 'native:rented:test',
    action: 'test',
  },
  {
    task: 'native:rented:test:binary',
    action: 'test-binary',
  },
  {
    task: 'native:rented:destroy',
    action: 'destroy',
  },
];

/**
 Private scratch parent outside the repository, whose backing device is known.
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The name the stand-in `hostname` answers, which is the machine `guestCommandLine` checks for.

 A name of this file's own rather than a machine's: the check compares two words, and the word only has to match what
 the stand-in prints.
 */
const FIXTURE_MACHINE_NAME = 'rented-machine-fixture';

/**
 The stand-in `hostname`, which prints the name the command line checks for.
 */
const standInHostname = String.raw`#!/bin/sh
printf '%s\n' ${FIXTURE_MACHINE_NAME}
`;

/**
 The stand-in `cargo`, which prints every argument it was given, each one NUL-terminated.

 NUL rather than a newline, because one of the filter words this file plants holds a newline of its own and a reader
 that split the answer by lines would count two words where `cargo` was given one.
 */
const standInCargo = String.raw`#!/bin/sh
printf '%s\000' "$@"
`;

/**
 The time the fixture's own guest `timeout` allows, in milliseconds, which is one whole minute inside the machine.
 */
const FIXTURE_TIMEOUT_MS = 120_000;

/**
 The permission bits that give this account alone access to the fixture's programs.
 */
const OWNER_ONLY_MODE = 0o700;

/**
 The lines of a log a machine wrote, each ended by its own newline, which the page ask is read back against.
 */
const LOG_LINES: readonly string[] = [
  'compiling one\n',
  'compiling two\n',
  'finished\n',
];

/**
 The readings a machine's sampler wrote, one to a line, which the samples read is read back against.
 */
const SAMPLE_LINES: readonly string[] = [
  '1024\n',
  '2048\n',
];

/**
 A folder of a case's own that stands in for a machine's file system, removed as the case ends.

 @returns the folder, whose disposal removes it whatever the case ends with

 @example
 ```ts
 await using machine = await aMachineFolder();
 ```
 */
async function aMachineFolder(): Promise<AsyncDisposable & { readonly path: string; }> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: OWNER_ONLY_MODE,
    },
  );
  return await mkdtempDisposable(join(
    scratchParent,
    'git-policy-rented-machine-line-',
  ),);
}

/**
 Write one file of a machine into the folder that stands in for its file system.

 @param machineFolder - the folder of the case's own that stands in for the machine's root

 @param guestPath - the file's absolute path on the machine

 @param text - what the machine wrote there

 @example
 ```ts
 await writeInTheMachineFolder({ machineFolder: machine.path, guestPath: '/mnt/shared/a.log', text: 'one\n' });
 ```
 */
async function writeInTheMachineFolder({
  machineFolder,
  guestPath,
  text,
}: {
  readonly machineFolder: string;
  readonly guestPath: string;
  readonly text: string;
},): Promise<void> {
  /**
   Where the machine's file is on this host.
   */
  const hostPath = join(
    machineFolder,
    guestPath,
  );
  await mkdir(
    dirname(hostPath,),
    { recursive: true, },
  );
  await writeFile(
    hostPath,
    text,
  );
}

/**
 What one shell answers a line with, the machine's file read from the folder that stands in for its file system.

 The line is handed to `sh -c` whole, which is what `mvm exec` does with the one word after `--`
 (`package/mvm/cli/README.md`, "One word is the whole line; several words are words").

 @param line - the whole shell line, as the driver hands it to `mvm exec`

 @param guestPath - the absolute path on the machine that the line names

 @param machineFolder - the folder of the case's own that stands in for the machine's root

 @returns the shell's status and what it wrote on each stream

 @throws Error when a signal ended the shell, which leaves no status to answer with

 @example
 ```ts
 lineInTheMachineFolder({ line: "cat '/a.log'", guestPath: '/a.log', machineFolder: machine.path });
 ```
 */
function lineInTheMachineFolder({
  line,
  guestPath,
  machineFolder,
}: {
  readonly line: string;
  readonly guestPath: string;
  readonly machineFolder: string;
},): {
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
} {
  /**
   How the shell ended and what it wrote.
   */
  const ran = spawnSync(
    'sh',
    [
      '-c',
      line.replaceAll(
        guestPath,
        join(
          machineFolder,
          guestPath,
        ),
      ),
    ],
    { encoding: 'utf8', },
  );
  if (ran.status === null) {
    throw new Error(`a signal (${String(ran.signal,)}) ended the shell before it answered: ${ran.stderr}`,);
  }
  return {
    status: ran.status,
    stdout: ran.stdout,
    stderr: ran.stderr,
  };
}

/**
 One fixture of stand-ins, and the way it is taken away again.
 */
type StandIns = {
  /**
   The environment a command line runs in, with the stand-ins first on its search path.
   */
  readonly environment: Readonly<Record<string, string>>;
  /**
   Remove the fixture's folder, which a case does as it ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 The words one target of this package's committed `BUILD` runs: its runnable and its arguments, or the command a
 `run_shell_command` target runs.
 The target name is the task name with dots in place of later colons.

 @param task - the task's own name, such as `native:check`

 @returns the words the target runs

 @example
 ```ts
 taskRunWordsOf({ task: 'native:check' }); // ['cargo', 'check', '--locked', '--offline', '--all-targets']
 ```
 */
function taskRunWordsOf({ task, }: { readonly task: string; },): readonly string[] {
  const target = task.replaceAll(':', '.');
  const lines = buildText.split('\n');
  const at = lines.findIndex(function names(line: string,): boolean {
    return line.trim() === `name="${target}",`;
  });
  if (at === (-1))
    throw new Error(`BUILD holds no target named ${target}`);
  const close = lines.findIndex(function ends(line: string, index: number,): boolean {
    return (index > at) && (line === ')');
  });
  const block = lines.slice(at, (close === (-1)) ? lines.length : close);
  const commandLine = block.find(function hasCommand(line: string,): boolean {
    return line.trim().startsWith('command=');
  });
  if (commandLine !== undefined) {
    const rawCommand = commandLine.slice(commandLine.indexOf('command=') + 'command='.length).trim();
    const commandText = rawCommand.endsWith(',') ? rawCommand.slice(0, -1) : rawCommand;
    const command = JSON.parse(commandText,) as string;
    const afterExec = command.startsWith('exec ') ? command.slice('exec '.length) : command;
    const words = afterExec.split(' ');
    if (words.at(-1,) === '"$@"')
      words.pop();
    return words;
  }
  const runnableLine = block.find(function hasRunnable(line: string,): boolean {
    return line.trim().startsWith('runnable=');
  });
  if (runnableLine === undefined)
    throw new Error(`the ${target} target has no runnable or command`);
  const runnable = runnableLine.split('"')[1] ?? '';
  const program = runnable === '//:cargo' ? 'cargo' : runnable === '//:node' ? 'node' : runnable;
  const argsLine = block.find(function hasArgs(line: string,): boolean {
    return line.trim().startsWith('args=');
  });
  if (argsLine === undefined)
    throw new Error(`the ${target} target has no args`);
  const rawArgs = argsLine.slice(argsLine.indexOf('args=') + 'args='.length).trim();
  const argsText = rawArgs.endsWith(',') ? rawArgs.slice(0, -1) : rawArgs;
  const args: unknown = JSON.parse(argsText);
  if (!Array.isArray(args))
    throw new Error(`the ${target} target's args is not a list`);
  if ((runnable === '//:sh') && (args[0] === '-c') && ((typeof args[1]) === 'string'))
    return (args[1] as string).split(' ');
  return [program, ...(args as string[])];
}

/**
 A fixture folder holding the stand-ins, and the environment a command line is run in.

 @returns the environment, with the fixture's own folder removed as the case ends

 @example
 ```ts
 await using fixture = await standIns();
 ```
 */
async function standIns(): Promise<StandIns> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: OWNER_ONLY_MODE,
    },
  );
  /**
   This fixture's own folder, removed by the disposal below whatever the case ends with.
   */
  const tree = await mkdtempDisposable(join(
    scratchParent,
    'git-policy-rented-machine-command-',
  ),);
  /**
   The folder the stand-ins live in, which goes first on the search path.
   */
  const programs = join(
    tree.path,
    'path',
  );
  await mkdir(
    programs,
    { recursive: true, },
  );
  await writeFile(
    join(
      programs,
      'hostname',
    ),
    standInHostname,
    { mode: OWNER_ONLY_MODE, },
  );
  await writeFile(
    join(
      programs,
      'cargo',
    ),
    standInCargo,
    { mode: OWNER_ONLY_MODE, },
  );
  return {
    environment: {
      ...environmentAFixtureChildMayInherit(),
      PATH: `${programs}:${process.env.PATH ?? ''}`,
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await tree[Symbol.asyncDispose]();
    },
  };
}

/**
 The arguments the machine's shell handed `cargo` for one action's words.

 The command line is the one `guestCommandLine` builds, so both layers the words pass are read: the script is quoted
 whole for the machine's shell (`bin/mvm-guest-command-line.ts`), and every word is quoted again inside it
 ({@link actionWordsLineOf}).

 @param words - the words the action runs

 @param environment - the environment the stand-ins are found in

 @returns the arguments `cargo` was given, one entry per argument

 @throws Error when the shell refused the line

 @example
 ```ts
 const received = cargoArgumentsOf({ words: cargoWordsOf({ action: 'check' }), environment });
 ```
 */
function cargoArgumentsOf({
  words,
  environment,
}: {
  readonly words: readonly string[];
  readonly environment: Readonly<Record<string, string>>;
},): readonly string[] {
  /**
   The command line the machine's own shell reads.
   */
  const commandLine = guestCommandLine({
    name: FIXTURE_MACHINE_NAME,
    timeoutMilliseconds: FIXTURE_TIMEOUT_MS,
    script: actionWordsLineOf({ words, },),
    backend: GUEST_BACKENDS.libvirt,
  },);
  /**
   What the line printed, with the search path that finds the two stand-ins.
   */
  const run = spawnSync(
    'sh',
    [
      '-c',
      commandLine,
    ],
    {
      encoding: 'utf8',
      env: environment,
    },
  );
  if (run.status !== 0) {
    throw new Error(`the command line exited ${String(run.status,)}: ${run.stdout}${run.stderr}`);
  }
  /**
   The arguments `cargo` printed, each one NUL-terminated.
   */
  const printed = run.stdout.split('\0',);
  // The last element is the empty text after the final terminator, which is no argument.
  printed.pop();
  return printed;
}

//endregion Fixtures

//region The word that decides whether a test run stops

/**
 The word a test run carries unless its caller asks it to stop, which both test tasks of this package add.

 The runner stops at the first failure without a word, and such a run reports a whole that is not one: a run of
 `main`'s tip on 2026-12-04 stopped at its 2,643rd test and showed nothing of the two failures after it. So the
 default is the word that reports every failure, and a caller who wants the stop gives {@link FAIL_FAST_WORD}.
 */
const NO_FAIL_FAST_WORD = '--no-fail-fast';

/**
 The word a caller gives to stop at the first failure instead, which stands in place of the default and never beside it.
 */
const FAIL_FAST_WORD = '--fail-fast';

/**
 Every word that decides whether a test run stops at its first failure, which no line may hold twice and no line may
 hold both of.
 */
const FAIL_MODE_WORDS: ReadonlySet<string> = new Set([
  NO_FAIL_FAST_WORD,
  FAIL_FAST_WORD,
],);

/**
 The actions whose line runs the test runner, which are the crate's two test targets; a check or a clippy line carries no
 fail mode.
 */
const TEST_ACTIONS: readonly RentedAction[] = ['test', 'test-binary',];

/**
 The words of a line that decide whether a test run stops at its first failure, in the order it gives them.

 @param words - the arguments a runner was handed

 @returns every fail-mode word among them, which a correct line gives exactly one of

 @example
 ```ts
 failModeWordsOf({ words: ['cargo', 'nextest', 'run', '--no-fail-fast'] }); // ['--no-fail-fast']
 ```
 */
function failModeWordsOf({ words, }: { readonly words: readonly string[]; },): readonly string[] {
  return words.filter(function isAFailMode(word: string,): boolean {
    return FAIL_MODE_WORDS.has(word,);
  },);
}

//endregion The word that decides whether a test run stops

//region The targets a cargo line selects

/**
 The flags a `cargo` line uses to choose which targets it builds and runs.

 `cargo nextest` takes one flag for each kind of target and `--all-targets` for every kind, which is the selection the
 btrfs host task runs. A guest archive that carries a narrower selection leaves the executable's own controls out of the
 guest while `native:test:host:btrfs` runs them, which is the gap the guest page's "What was not verified" recorded
 (`doc/btrfs-controls-in-a-guest-2026-11-30.md`).

 The one question asked of the list is whether a word is in it, so it is held as a set.
 */
const TARGET_SELECTION_FLAGS: ReadonlySet<string> = new Set([
  '--all-targets',
  '--bench',
  '--benches',
  '--bin',
  '--bins',
  '--example',
  '--examples',
  '--lib',
  '--test',
  '--tests',
]);

/**
 The target-selection flags that take the name of one target as the word after them, held as a set for the one question
 asked of them: whether a word is one.
 */
const SELECTION_FLAGS_THAT_NAME_A_TARGET: ReadonlySet<string> = new Set([
  '--bench',
  '--bin',
  '--example',
  '--test',
]);

/**
 The command a `cargo run` line hands to the program it starts.

 The btrfs host task starts a Rust runner that runs the `cargo` line written after `--`, and `--bin` before it names
 that runner, not a target under test.

 @param words - a task's `run` words, as `taskRunWordsOf` reads them out of `BUILD`

 @returns the words after the first `--`

 @throws Error when the line hands nothing on

 @example
 ```ts
 commandAfterTheRunner(['cargo', 'run', '--bin', 'runner', '--', 'cargo', 'nextest', 'run']); // ['cargo', 'nextest', 'run']
 ```
 */
function commandAfterTheRunner(words: readonly string[],): readonly string[] {
  /**
   Where the runner's own words end.
   */
  const separator = words.indexOf('--',);
  if (separator === (-1))
    throw new Error(`the line starts no program with a command after --: ${words.join(' ',)}`,);
  return words.slice(separator + 1,);
}

/**
 The words of a `cargo` line that choose the targets it builds and runs, each with the name it gives when it takes one.

 Two lines whose answers agree here build and run one population, whatever order their other flags stand in, so the
 archive a guest runs is held to the btrfs host task by this view of their words.

 @param words - a task's `run` words, as `taskRunWordsOf` reads them out of `BUILD`

 @returns the target-selection words in the order the line writes them

 @example
 ```ts
 targetSelectionOf({ words: ['cargo', 'nextest', 'run', '--all-targets'] }); // ['--all-targets']
 ```
 */
function targetSelectionOf({ words, }: { readonly words: readonly string[]; },): readonly string[] {
  /**
   The selection words read so far.
   */
  const selection: string[] = [];
  for (const [index, word,] of words.entries()) {
    if (!TARGET_SELECTION_FLAGS.has(word,))
      continue;
    selection.push(word,);
    if (!SELECTION_FLAGS_THAT_NAME_A_TARGET.has(word,))
      continue;
    /**
     The name of the one target the flag selects.
     */
    const name = words[index + 1];
    if (name !== undefined)
      selection.push(name,);
  }
  return selection;
}

//endregion The targets a cargo line selects

//region The times a call's unpack gives the files

/**
 How long one run of a call's tree steps may take here, in milliseconds.

 Every case runs `tar`, `find`, `sha256sum`, `awk` and `touch` over a tree of three files, which answers in
 milliseconds, so this is a deadline and not a measurement (`AGENTS.md`'s rule that nothing waits forever).
 */
const TREE_STEPS_TIMEOUT_MS = 60_000;

/**
 How far before this run a case sets the time of a source the round changed while an earlier build was running.

 An hour is far older than the build a case plants before the call, and no case waits for a clock to move, so nothing
 about the times under test depends on how fast this machine is.
 */
const CHANGED_LONG_BEFORE_THE_BUILD_MS = 3_600_000;

/**
 One fixture machine root, the worktree an archive is made from, and the archive a call would unpack.

 The machine root is an argument of `treeStepsLinesOf`, so the flow's own lines run against a folder this file may write
 instead of the machine's own `~`.
 */
type TreeStepsFixture = {
  /**
   The folder the machine keeps the tree, the manifests and the changed list in.
   */
  readonly machineRoot: string;
  /**
   The action whose own comparison the fixture's tree steps read and adopt.
   */
  readonly action: RentedAction;
  /**
   The folder the archive is made from, which is the round's worktree on a real call.
   */
  readonly worktree: string;
  /**
   The archive a call unpacks, which a case makes again after it changes the worktree.
   */
  readonly archivePath: string;
  /**
   Remove the fixture's whole folder, which a case does as it ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 The program name the fixture's `tar` and `sh` are started by, which is the standing one and never a wrapper.
 */
function fixtureEnvironment(): NodeJS.ProcessEnv {
  return fixtureGitEnvironment();
}

/**
 One fixture of a machine root and a worktree holding two sources.

 @returns the fixture, whose folder is removed as the case ends

 @example
 ```ts
 await using fixture = await treeStepsFixture();
 ```
 */
async function treeStepsFixture(): Promise<TreeStepsFixture> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: OWNER_ONLY_MODE,
    },
  );
  /**
   This case's own folder, removed by the disposal below whatever the case ends with.
   */
  const tree = await mkdtempDisposable(join(
    scratchParent,
    'git-policy-rented-machine-tree-steps-',
  ),);
  /**
   The folder the machine's own paths are joined under.
   */
  const machineRoot = join(
    tree.path,
    'machine',
  );
  /**
   The folder the archive is made from.
   */
  const worktree = join(
    tree.path,
    'worktree',
  );
  await mkdir(
    machineRoot,
    { recursive: true, },
  );
  await mkdir(
    join(
      worktree,
      'src',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      worktree,
      'src',
      'a.rs',
    ),
    'one\n',
  );
  await writeFile(
    join(
      worktree,
      'src',
      'b.rs',
    ),
    'two\n',
  );
  return {
    machineRoot,
    action: 'check',
    worktree,
    archivePath: join(
      tree.path,
      'subject.tar.gz',
    ),
    async [Symbol.asyncDispose](): Promise<void> {
      await tree[Symbol.asyncDispose]();
    },
  };
}

/**
 Run one shell program in the fixture's environment, bounded.

 @param program - the shell program to run

 @returns the exit status and every line it printed, on both streams

 @throws Error when the program could not be started at all, or ended by a signal rather than by exiting

 @example
 ```ts
 theShellProgramRun({ program: 'printf one' });
 ```
 */
function theShellProgramRun({ program, }: { readonly program: string; },): { readonly status: number; readonly output: string } {
  /**
   The run, which the bound above ends however the program ends.
   */
  const run = spawnSync(
    'sh',
    [
      '-c',
      program,
    ],
    {
      encoding: 'utf8',
      env: fixtureEnvironment(),
      timeout: TREE_STEPS_TIMEOUT_MS,
    },
  );
  if (run.error !== undefined)
    throw run.error;
  // A program this harness runs exits: one that ends by a signal is no answer to any case here, so it fails loud
  // rather than arriving as a status the case would read as an ordinary ending.
  if (run.status === null)
    throw new Error(`the shell program ended by a signal: ${run.stdout}${run.stderr}`);
  return {
    status: run.status,
    output: `${run.stdout}${run.stderr}`,
  };
}

/**
 Make the archive a call would unpack out of the fixture's worktree, as the call's own push does.

 The names are given to `tar` rather than a folder being handed whole, so the archive holds the entries the real one
 holds: each file below the folder, with its own time.

 @param fixture - the fixture whose worktree the archive is made from
 */
function archiveTheWorktree(fixture: TreeStepsFixture,): void {
  /**
   The archive's own run, which must end zero or every case after it means nothing.
   */
  const run = spawnSync(
    'tar',
    [
      '--create',
      '--gzip',
      '--file',
      fixture.archivePath,
      '--directory',
      fixture.worktree,
      'src',
    ],
    {
      encoding: 'utf8',
      env: fixtureEnvironment(),
      timeout: TREE_STEPS_TIMEOUT_MS,
    },
  );
  if (run.status !== 0)
    throw new Error(`the fixture's tar exited ${String(run.status,)}: ${run.stdout}${run.stderr}`);
}

/**
 Run the flow's own tree steps, as the machine's shell reads them.

 @param fixture - the fixture whose machine root and archive the lines are given

 @returns the exit status and every line the steps printed

 @example
 ```ts
 runTheTreeSteps(fixture);
 ```
 */
function runTheTreeSteps({
  fixture,
  action = fixture.action,
  adoptTheComparison = true,
}: {
  readonly fixture: TreeStepsFixture;
  readonly action?: RentedAction;
  readonly adoptTheComparison?: boolean;
},): { readonly status: number; readonly output: string } {
  return theShellProgramRun({
    program: [
      'set -eu',
      ...treeStepsLinesOf({
        machineRoot: fixture.machineRoot,
        archivePath: fixture.archivePath,
        action,
      },),
      ...(adoptTheComparison
        ? [
          treeManifestAdoptionLineOf({
            machineRoot: fixture.machineRoot,
            action,
          },),
        ]
        : []),
    ].join('\n',),
  },);
}

/**
 The line a call prints about the sources whose content changed, or that none did.

 @param output - every line the tree steps printed

 @returns the line

 @throws Error when the steps printed no such line, which is what a call that says nothing about its unpack does

 @example
 ```ts
 changedSourcesLineOf({ output: 'RENTED-MACHINE: sources changed since the last unpack: none' });
 ```
 */
function changedSourcesLineOf({ output, }: { readonly output: string; },): string {
  /**
   The line, which a call that says nothing about the times it gave printed none of.
   */
  const found = output.split('\n',)
    .find(function startsTheLine(line: string,): boolean {
      return line.startsWith(CHANGED_SOURCES_LINE_START,);
    },);
  if (found === undefined)
    throw new Error(`no line starts '${CHANGED_SOURCES_LINE_START}':\n${output}`);
  return found;
}

/**
 The time of a file in milliseconds since the epoch.

 @param path - the file to read

 @returns its modification time

 @example
 ```ts
 await modifiedMillisecondsOf('/a/b.rs');
 ```
 */
async function modifiedMillisecondsOf(path: string,): Promise<number> {
  return (await stat(path,)).mtimeMs;
}

/**
 Set a file's time to a whole number of seconds ago, which is the precision an archive keeps.

 @param path - the file to set

 @param millisecondsAgo - how long before this moment the file was last changed

 @example
 ```ts
 await setTheTimeOf({ path: '/a/b.rs', millisecondsAgo: 3_600_000 });
 ```
 */
async function setTheTimeOf({
  path,
  millisecondsAgo,
}: {
  readonly path: string;
  readonly millisecondsAgo: number;
},): Promise<void> {
  /**
   How many milliseconds a second holds, which is the precision an archive keeps of a file's time.
   */
  const millisecondsInASecond = 1_000;
  /**
   The moment the file is declared to have changed at, in whole seconds.
   */
  const changedAt = new Date(
    Math.floor((Date.now() - millisecondsAgo) / millisecondsInASecond,) * millisecondsInASecond,
  );
  await utimes(
    path,
    changedAt,
    changedAt,
  );
}

//endregion The times a call's unpack gives the files

//region The cases

/**
 The case one rented task gets: its own `run` line names the program that has the action and the action's word.

 @param row - the task's name and the action word it hands the program

 @returns the case, which the file's children spread in

 @example
 ```ts
 ...RENTED_TASKS.map(rentedTaskCase);
 ```
 */
function rentedTaskCase(row: { readonly task: string; readonly action: RentedStep },) {
  /**
   Whether the action has moved to the Rust program, which runs it in a container.
   */
  const runsTheRustProgram = ACTIONS_OF_THE_RUST_PROGRAM.has(row.action,);
  return it({
    name: `${row.task} runs the ${row.action} action of the ${runsTheRustProgram ? 'Rust program' : 'TypeScript script'}`,
    fn: async () => {
      expect(taskRunWordsOf({ task: row.task, },),).toEqual([
        ...(runsTheRustProgram ? WORDS_THAT_START_THE_RUST_PROGRAM : WORDS_THAT_START_THE_SCRIPT),
        row.action,
      ],);
    },
  },);
}

//endregion The cases

await describe({
  name: '',
  children: [
    //region An action's words are its local task's words

    describe({
      name: cargoWordsOf.name,
      children: [
        ...LOCAL_TASKS.map(function mapped(row,) {
          return it({
            name: `${row.action} repeats the ${row.task} task's own cargo line`,
            fn: async () => {
              /**
               The words the local task runs, whose first one is the program's own name.
               */
              const local = taskRunWordsOf({ task: row.task, },);
              expect(local[0],).toBe('cargo',);
              expect(cargoWordsOf({ action: row.action, },),).toEqual(local,);
            },
          },);
        },),
        it({
          name: 'a test run adds its filter words after the task\'s own',
          fn: async () => {
            expect(cargoWordsOf({
              action: 'test',
              filterWords: [
                'worktree_clone',
                '-E test(a)',
              ],
            },),).toEqual([
              ...RENTED_ACTION_WORDS.test,
              'worktree_clone',
              '-E test(a)',
            ],);
          },
        },),
        it({
          name: 'an action with no filter words runs the task\'s own line alone',
          fn: async () => {
            expect(cargoWordsOf({ action: 'check', },),).toEqual(RENTED_ACTION_WORDS.check,);
          },
        },),
      ],
    },),

    //endregion An action's words are its local task's words

    //region The word that decides whether a test run stops at its first failure

    describe({
      name: 'a test run\'s fail mode',
      children: [
        ...TEST_ACTIONS.map(function mapped(action,) {
          return it({
            name: `${action} reports every failure when its caller names no fail mode`,
            fn: async () => {
              /**
               The stand-ins this case runs its command line with.
               */
              await using fixture = await standIns();
              /**
               The arguments `cargo` was handed, one entry per word.
               */
              const received = cargoArgumentsOf({
                words: cargoWordsOf({ action, },),
                environment: fixture.environment,
              },);
              expect(failModeWordsOf({ words: received, },),).toEqual([NO_FAIL_FAST_WORD,],);
              // The word stands among the line's own options, which is where the runner reads an option: a filter word
              // ahead of it would be read as a positional filter.
              expect(received.indexOf(NO_FAIL_FAST_WORD,),).toBeLessThan(RENTED_ACTION_WORDS[action].length - 1,);
            },
          },);
        },),
        ...TEST_ACTIONS.map(function mapped(action,) {
          return it({
            name: `${action} holds the caller's --fail-fast in place of the default`,
            fn: async () => {
              /**
               The stand-ins this case runs its command line with.
               */
              await using fixture = await standIns();
              /**
               The arguments `cargo` was handed for a caller who asked the run to stop at its first failure.
               */
              const received = cargoArgumentsOf({
                words: cargoWordsOf({
                  action,
                  filterWords: [FAIL_FAST_WORD,],
                },),
                environment: fixture.environment,
              },);
              // One fail mode and never both: the word the caller gave stands alone, where the default would have.
              expect(failModeWordsOf({ words: received, },),).toEqual([FAIL_FAST_WORD,],);
              expect(received.indexOf(FAIL_FAST_WORD,),).toBeLessThan(RENTED_ACTION_WORDS[action].length - 1,);
            },
          },);
        },),
        it({
          name: 'a caller\'s own --no-fail-fast stands once, and the words after it stay filter words',
          fn: async () => {
            /**
             The stand-ins this case runs its command line with.
             */
            await using fixture = await standIns();
            /**
             The arguments `cargo` was handed for a caller who named the default and then a filter.
             */
            const received = cargoArgumentsOf({
              words: cargoWordsOf({
                action: 'test',
                filterWords: [NO_FAIL_FAST_WORD, 'worktree_clone',],
              },),
              environment: fixture.environment,
            },);
            expect(failModeWordsOf({ words: received, },),).toEqual([NO_FAIL_FAST_WORD,],);
            expect(received.slice(-1,),).toEqual(['worktree_clone',],);
          },
        },),
        it({
          name: 'a check and a clippy line carry no fail mode at all',
          fn: async () => {
            expect(failModeWordsOf({ words: cargoWordsOf({ action: 'check', },), },),).toEqual([],);
            expect(failModeWordsOf({ words: cargoWordsOf({ action: 'clippy', },), },),).toEqual([],);
          },
        },),
      ],
    },),

    //endregion The word that decides whether a test run stops at its first failure

    //region Each rented task hands the script its action

    describe({
      name: 'rented tasks',
      children: RENTED_TASKS.map(rentedTaskCase,),
    },),

    //endregion Each rented task hands the script its action

    //region A word reaches cargo as one word

    describe({
      name: actionWordsLineOf.name,
      children: [
        ...([
          {
            why: 'a single quote',
            word: "a'b",
          },
          {
            why: 'a space',
            word: 'worktree::clone a b',
          },
          {
            why: 'a semicolon and a second command',
            word: 'a; touch /tmp/rented-machine-planted',
          },
          {
            why: 'a newline',
            word: 'first\nsecond',
          },
          {
            why: 'a glob',
            word: 'worktree_*',
          },
          {
            why: 'a command substitution',
            word: '$(touch /tmp/rented-machine-planted)',
          },
          {
            why: 'a dollar sign and braces',
            word: `\${HOME}`,
          },
          {
            why: 'a backslash',
            word: String.raw`a\b`,
          },
          {
            why: 'a double quote',
            word: '"a"',
          },
        ] as const).map(function mapped(planted,) {
          return it({
            name: `a filter holding ${planted.why} reaches cargo as one word`,
            fn: async () => {
              /**
               The stand-ins this case runs its command line with.
               */
              await using fixture = await standIns();
              /**
               The words the action runs, with the planted word as its only filter.
               */
              const words = cargoWordsOf({
                action: 'test',
                filterWords: [planted.word,],
              },);
              /**
               The arguments cargo was handed, one entry per word.
               */
              const received = cargoArgumentsOf({
                words,
                environment: fixture.environment,
              },);
              // `cargo` is the program the line starts, so the arguments the stand-in was given are the words after it.
              expect(received,).toHaveLength(words.length - 1,);
              expect(received.at(-1,),).toBe(planted.word,);
              expect(received.slice(
                0,
                -1,
              ),).toEqual(RENTED_ACTION_WORDS.test.slice(1,),);
            },
          },);
        },),
        it({
          name: 'two filter words with spaces stay two words',
          fn: async () => {
            /**
             The stand-ins this case runs its command line with.
             */
            await using fixture = await standIns();
            /**
             The two filters, each holding a space of its own.
             */
            const filters = [
              'one two',
              'three four',
            ] as const;
            /**
             The arguments cargo was handed.
             */
            const received = cargoArgumentsOf({
              words: cargoWordsOf({
                action: 'test',
                filterWords: filters,
              },),
              environment: fixture.environment,
            },);
            expect(received.slice(-2,),).toEqual(filters,);
          },
        },),
      ],
    },),

    //endregion A word reaches cargo as one word

    //region The script around the words

    describe({
      name: actionScriptOf.name,
      children: [
        it({
          name: 'ends with the action\'s own words line and then this call\'s comparison being adopted',
          fn: async () => {
            /**
             The words this case's script runs.
             */
            const words = cargoWordsOf({ action: 'clippy', },);
            /**
             The script's whole text.
             */
            const script = actionScriptOf({
              words,
              archivePath: '/mnt/shared/subject.tar.gz',
              action: 'clippy',
            },);
            /**
             The script's lines, whose last two are the action's own words and then the line that adopts this call's
             comparison.
             */
            const lines = script.trimEnd()
              .split('\n',);
            expect(lines.at(-2,),).toBe(actionWordsLineOf({ words, },),);
            expect(lines.at(-1,),).toBe(treeManifestAdoptionLineOf({
              machineRoot: RENTED_MACHINE_ROOT,
              action: 'clippy',
            },),);
          },
        },),
        it({
          name: 'unpacks the pushed archive into the replaced repository folder',
          fn: async () => {
            /**
             The script's whole text.
             */
            const script = actionScriptOf({
              words: cargoWordsOf({ action: 'check', },),
              archivePath: '/mnt/shared/subject.tar.gz',
              action: 'check',
            },);
            expect(script,).toContain(`tar --extract --gzip --file '/mnt/shared/subject.tar.gz' --directory ${RENTED_REPOSITORY_DIR}`,);
            expect(script,).toContain(`cd ${RENTED_CRATE_DIR}`,);
            expect(script,).toContain(`export CARGO_TARGET_DIR=${RENTED_TARGET_DIR}`,);
            expect(script,).toContain(`export PATH=${RENTED_GIT_PREFIX}/bin:${RENTED_ACCOUNT_HOME}/.cargo/bin:$PATH`,);
            expect(script,).toContain(`export CLI_GIT_TEST_ROOT=${RENTED_BTRFS_ROOT}`,);
            expect(script,).toContain('ulimit -n "$(ulimit -Hn)"',);
            expect(script,).toContain(`: > ${RENTED_MEMORY_SAMPLES_FILE}`,);
            expect(script,).toContain(CHANGED_SOURCES_LINE_START,);
            expect(script,).toContain(RENTED_REPOSITORY_DIR,);
          },
        },),
        it({
          name: 'fetches the lockfile\'s crates before the offline action runs',
          fn: async () => {
            /**
             The script's whole text.
             */
            const script = actionScriptOf({
              words: cargoWordsOf({ action: 'check', },),
              archivePath: '/mnt/shared/subject.tar.gz',
              action: 'check',
            },);
            /**
             Where the fetch stands, and where the action's own line begins.
             */
            const fetchAt = script.indexOf('cargo fetch --locked',);
            /**
             Where the action's own words line begins.
             */
            const actionAt = script.indexOf(actionWordsLineOf({ words: RENTED_ACTION_WORDS.check, },),);
            expect(fetchAt,).toBeLessThan(actionAt,);
          },
        },),
        it({
          name: 'writes every deletion and every folder it makes as a literal path',
          fn: async () => {
            /**
             The script's lines that delete or make something.
             */
            const lines = actionScriptOf({
              words: cargoWordsOf({ action: 'check', },),
              archivePath: '/mnt/shared/subject.tar.gz',
              action: 'check',
            },)
              .split('\n',)
              .filter(function deletesOrMakes(line: string,): boolean {
                return line.startsWith('rm ',) || line.startsWith('mkdir ',);
              },);
            expect(lines.length,).toBeGreaterThan(0,);
            for (const line of lines)
              expect(line,).not.toContain('$',);
          },
        },),
        it({
          name: 'asks nextest to show a passing test\'s output for a test action, so a control that did not run is named',
          fn: async () => {
            /**
             Each action's script, keyed by the action.
             */
            const scripts = {
              check: actionScriptOf({ words: cargoWordsOf({ action: 'check', },), archivePath: '/mnt/shared/subject.tar.gz', action: 'check', },),
              test: actionScriptOf({ words: cargoWordsOf({ action: 'test', },), archivePath: '/mnt/shared/subject.tar.gz', action: 'test', },),
              testBinary: actionScriptOf({ words: cargoWordsOf({ action: 'test-binary', },), archivePath: '/mnt/shared/subject.tar.gz', action: 'test-binary', },),
            };
            expect(scripts.test,).toContain('export NEXTEST_SUCCESS_OUTPUT=final',);
            expect(scripts.testBinary,).toContain('export NEXTEST_SUCCESS_OUTPUT=final',);
            expect(scripts.check,).not.toContain('NEXTEST_SUCCESS_OUTPUT',);
          },
        },),
        it({
          name: 'samples the machine\'s own memory and stops the sampler however the action ends',
          fn: async () => {
            /**
             The script's whole text.
             */
            const script = actionScriptOf({
              words: cargoWordsOf({ action: 'check', },),
              archivePath: '/mnt/shared/subject.tar.gz',
              action: 'check',
            },);
            expect(script,).toContain('MemAvailable',);
            expect(script,).toContain('/proc/meminfo',);
            // procfs reports kibibytes and the file the reading lands in is MiB, so the reading is divided once.
            expect(script,).toContain('/1024',);
            expect(script,).toContain('trap \'kill "$sampler_process" 2>/dev/null || true\' EXIT',);
          },
        },),
      ],
    },),

    //endregion The script around the words

    //region Reading the memory the machine reported

    describe({
      name: samplesReadLineOf.name,
      children: [
        it({
          name: 'reads the samples with no other right than the account that wrote them has',
          fn: async () => {
            expect(samplesReadLineOf(),).toBe(`cat '${RENTED_MEMORY_SAMPLES_FILE}'`,);
          },
        },),
        it({
          name: 'is one line a shell reads the samples file with',
          fn: async () => {
            await using machine = await aMachineFolder();
            /**
             The samples a machine wrote, at the place the line names once the machine's root is this case's folder.
             */
            const samples = SAMPLE_LINES.join('',);
            await writeInTheMachineFolder({
              machineFolder: machine.path,
              guestPath: RENTED_MEMORY_SAMPLES_FILE,
              text: samples,
            },);
            /**
             What one shell printed for the line, read as `mvm exec` hands one word to the machine's shell.
             */
            const ran = lineInTheMachineFolder({
              line: samplesReadLineOf(),
              guestPath: RENTED_MEMORY_SAMPLES_FILE,
              machineFolder: machine.path,
            },);
            expect(ran.stderr,).toBe('',);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(samples,);
          },
        },),
      ],
    },),

    //endregion Reading the memory the machine reported

    //region Asking for the next page of a log

    describe({
      name: tailLineOf.name,
      children: [
        it({
          name: 'asks from the first line the caller has not printed',
          fn: async () => {
            expect(tailLineOf({
              logPath: '/mnt/shared/rented-action-clippy-9f2c1d0e5b7a4c3f.log',
              fromLine: 6,
            },),).toBe(
              `tail --lines=+6 '/mnt/shared/rented-action-clippy-9f2c1d0e5b7a4c3f.log' | head --lines=${String(FOLLOW_PAGE_LINES,)} | head --bytes=${String(FOLLOW_PAGE_BYTES,)} ; printf '%s' '${PAGE_END_MARKER}'`,
            );
          },
        },),
        it({
          name: 'is one line a shell answers with the unprinted lines and then the marker',
          fn: async () => {
            await using machine = await aMachineFolder();
            /**
             The log's path on the machine.
             */
            const logPath = '/mnt/shared/rented-action-clippy-9f2c1d0e5b7a4c3f.log';
            await writeInTheMachineFolder({
              machineFolder: machine.path,
              guestPath: logPath,
              text: LOG_LINES.join('',),
            },);
            /**
             How many of the log's lines the caller has printed already, which the ask leaves out.
             */
            const printedAlready = 1;
            /**
             What one shell printed for the line.
             */
            const ran = lineInTheMachineFolder({
              line: tailLineOf({
                logPath,
                fromLine: printedAlready + 1,
              },),
              guestPath: logPath,
              machineFolder: machine.path,
            },);
            expect(ran.stderr,).toBe('',);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toBe(`${LOG_LINES.slice(printedAlready,).join('',)}${PAGE_END_MARKER}`,);
          },
        },),
      ],
    },),

    //endregion Asking for the next page of a log

    //region The memory the machine reported

    describe({
      name: peakMemoryOfSamples.name,
      children: [
        it({
          name: 'answers the highest reading of the samples',
          fn: async () => {
            expect(peakMemoryOfSamples({ text: '4100\n4906\n4702\n', },),).toEqual({
              found: true,
              peakMib: 4_906,
            },);
          },
        },),
        it({
          name: 'answers nothing for a file with no reading',
          fn: async () => {
            expect(peakMemoryOfSamples({ text: '', },),).toEqual({ found: false, },);
            expect(peakMemoryOfSamples({ text: '\n\n', },),).toEqual({ found: false, },);
          },
        },),
        it({
          name: 'ignores a line that holds no number',
          fn: async () => {
            expect(peakMemoryOfSamples({ text: '4100\nawk: not found\n4200\n', },),).toEqual({
              found: true,
              peakMib: 4_200,
            },);
          },
        },),
      ],
    },),

    //endregion The memory the machine reported

    //region The times the unpack gives the files

    describe({
      name: treeStepsLinesOf.name,
      children: [
        it({
          name: 'gives a source changed while an earlier build ran a time newer than that build\'s output',
          fn: async () => {
            /**
             One machine root, one worktree and the archive the first call unpacks.
             */
            await using fixture = await treeStepsFixture();
            archiveTheWorktree(fixture,);
            expect(runTheTreeSteps({ fixture, },).status,).toBe(0,);
            /**
             The stand-in for the file Cargo writes as it compiles a crate: the dep-info file whose own time every
             source's time is compared with, as `find_stale_file` compares them
             (`src/compiler/fingerprint/mod.rs` at the toolchain this repository pins).
             */
            const buildOutput = join(
              fixture.machineRoot,
              'dep-info-of-the-build',
            );
            await writeFile(
              buildOutput,
              '',
            );
            /**
             The source the round changed while that build was running, with a time the build already passed.
             */
            const changedSource = join(
              fixture.worktree,
              'src',
              'a.rs',
            );
            await writeFile(
              changedSource,
              'one, changed while the build ran\n',
            );
            await setTheTimeOf({
              path: changedSource,
              millisecondsAgo: CHANGED_LONG_BEFORE_THE_BUILD_MS,
            },);
            archiveTheWorktree(fixture,);
            expect(runTheTreeSteps({ fixture, },).status,).toBe(0,);
            /**
             The time the changed source arrived with on the machine.
             */
            const arrivedAt = await modifiedMillisecondsOf(join(
              fixture.machineRoot,
              'repository',
              'src',
              'a.rs',
            ),);
            /**
             The time the build that must compile it wrote its own output at.
             */
            const buildWroteAt = await modifiedMillisecondsOf(buildOutput,);
            expect(arrivedAt,).toBeGreaterThan(buildWroteAt,);
          },
          timeout: TREE_STEPS_TIMEOUT_MS,
        },),
        it({
          name: 'names the changed source in one line, and says nothing changed when it did not',
          fn: async () => {
            /**
             One machine root, one worktree and the archive the first call unpacks.
             */
            await using fixture = await treeStepsFixture();
            archiveTheWorktree(fixture,);
            expect(runTheTreeSteps({ fixture, },).status,).toBe(0,);
            /**
             The source this case changes.
             */
            const changedSource = join(
              fixture.worktree,
              'src',
              'a.rs',
            );
            await writeFile(
              changedSource,
              'one, changed\n',
            );
            archiveTheWorktree(fixture,);
            /**
             What the call that unpacks the changed tree printed.
             */
            const changedCall = runTheTreeSteps({ fixture, },);
            expect(changedCall.status,).toBe(0,);
            /**
             The line that call printed about the sources it gave a time to.
             */
            const changedLine = changedSourcesLineOf({ output: changedCall.output, },);
            expect(changedLine,).toContain('src/a.rs',);
            expect(changedLine,).not.toContain('src/b.rs',);
            /**
             What a call that unpacks the tree the one before it unpacked printed, which changed nothing.
             */
            const unchangedCall = runTheTreeSteps({ fixture, },);
            expect(unchangedCall.status,).toBe(0,);
            /**
             The line that call printed.
             */
            const unchangedLine = changedSourcesLineOf({ output: unchangedCall.output, },);
            expect(unchangedLine,).toContain('none',);
          },
          timeout: TREE_STEPS_TIMEOUT_MS,
        },),
        it({
          name: 'keeps a file no round changed at the time the last unpack gave it',
          fn: async () => {
            /**
             One machine root, one worktree and the archive the first call unpacks.
             */
            await using fixture = await treeStepsFixture();
            archiveTheWorktree(fixture,);
            expect(runTheTreeSteps({ fixture, },).status,).toBe(0,);
            /**
             The stand-in for the build's own output, planted after the first unpack and before the second.
             */
            const buildOutput = join(
              fixture.machineRoot,
              'dep-info-of-the-build',
            );
            await writeFile(
              buildOutput,
              '',
            );
            expect(runTheTreeSteps({ fixture, },).status,).toBe(0,);
            /**
             The tree's copy of the source nobody touched.
             */
            const untouched = join(
              fixture.machineRoot,
              'repository',
              'src',
              'b.rs',
            );
            /**
             The time the machine's copy of the source carries, and the time the worktree's copy carries.
             */
            const arrivedAt = await modifiedMillisecondsOf(untouched,);
            const writtenInTheWorktreeAt = await modifiedMillisecondsOf(join(
              fixture.worktree,
              'src',
              'b.rs',
            ),);
            /**
             How many milliseconds a second holds, so the two times are compared where an archive keeps them.
             */
            const millisecondsInASecond = 1_000;
            expect(arrivedAt,).toBeLessThan(await modifiedMillisecondsOf(buildOutput,),);
            expect(Math.floor(arrivedAt / millisecondsInASecond,),)
              .toBe(Math.floor(writtenInTheWorktreeAt / millisecondsInASecond,),);
          },
          timeout: TREE_STEPS_TIMEOUT_MS,
        },),
        it({
          name: 'gives a file the round added the time of this unpack',
          fn: async () => {
            /**
             One machine root, one worktree and the archive the first call unpacks.
             */
            await using fixture = await treeStepsFixture();
            archiveTheWorktree(fixture,);
            expect(runTheTreeSteps({ fixture, },).status,).toBe(0,);
            /**
             The stand-in for the build's own output, planted after the first unpack and before the second.
             */
            const buildOutput = join(
              fixture.machineRoot,
              'dep-info-of-the-build',
            );
            await writeFile(
              buildOutput,
              '',
            );
            /**
             The file the round added, with a time older than the build it arrived after.
             */
            const addedSource = join(
              fixture.worktree,
              'src',
              'added.rs',
            );
            await writeFile(
              addedSource,
              'three\n',
            );
            await setTheTimeOf({
              path: addedSource,
              millisecondsAgo: CHANGED_LONG_BEFORE_THE_BUILD_MS,
            },);
            archiveTheWorktree(fixture,);
            /**
             What the call that unpacks the added file printed.
             */
            const call = runTheTreeSteps({ fixture, },);
            expect(call.status,).toBe(0,);
            expect(changedSourcesLineOf({ output: call.output, },),).toContain('src/added.rs',);
            /**
             The time the added file arrived with on the machine.
             */
            const arrivedAt = await modifiedMillisecondsOf(join(
              fixture.machineRoot,
              'repository',
              'src',
              'added.rs',
            ),);
            expect(arrivedAt,).toBeGreaterThan(await modifiedMillisecondsOf(buildOutput,),);
          },
          timeout: TREE_STEPS_TIMEOUT_MS,
        },),
        it({
          name: 'ends zero when the round deleted a file, and names no source as changed',
          fn: async () => {
            /**
             One machine root, one worktree and the archive the first call unpacks.
             */
            await using fixture = await treeStepsFixture();
            archiveTheWorktree(fixture,);
            expect(runTheTreeSteps({ fixture, },).status,).toBe(0,);
            /**
             The archive of the tree the round deleted a file from.
             */
            await rm(join(
              fixture.worktree,
              'src',
              'a.rs',
            ),);
            archiveTheWorktree(fixture,);
            /**
             What the call that unpacks the tree without that file printed.
             */
            const call = runTheTreeSteps({ fixture, },);
            expect(call.status,).toBe(0,);
            expect(changedSourcesLineOf({ output: call.output, },),).toContain('none',);
          },
          timeout: TREE_STEPS_TIMEOUT_MS,
        },),
        it({
          name: 'gives a source the time of this unpack again for an action that has not built this tree',
          fn: async () => {
            /**
             One machine root, one worktree and the archive the first call unpacks.
             */
            await using fixture = await treeStepsFixture();
            archiveTheWorktree(fixture,);
            expect(runTheTreeSteps({ fixture, },).status,).toBe(0,);
            /**
             The stand-in for the build's own output, planted after the first unpack and before the second.
             */
            const buildOutput = join(
              fixture.machineRoot,
              'dep-info-of-the-build',
            );
            await writeFile(
              buildOutput,
              '',
            );
            /**
             A source the round changed while the `test` action's build was running, with a time that build passed.
             */
            const changedSource = join(
              fixture.worktree,
              'src',
              'a.rs',
            );
            await writeFile(
              changedSource,
              'one, changed before the test action built\n',
            );
            await setTheTimeOf({
              path: changedSource,
              millisecondsAgo: CHANGED_LONG_BEFORE_THE_BUILD_MS,
            },);
            archiveTheWorktree(fixture,);
            expect(runTheTreeSteps({
              fixture,
              action: 'test',
            },).status,).toBe(0,);
            /**
             What a `check` call of the same unchanged tree printed, whose own units have never seen this source.
             */
            const otherAction = runTheTreeSteps({
              fixture,
              action: 'check',
            },);
            expect(otherAction.status,).toBe(0,);
            expect(changedSourcesLineOf({ output: otherAction.output, },),).toContain('src/a.rs',);
            /**
             The time the changed source arrived with on this action's own call.
             */
            const arrivedAt = await modifiedMillisecondsOf(join(
              fixture.machineRoot,
              'repository',
              'src',
              'a.rs',
            ),);
            expect(arrivedAt,).toBeGreaterThan(await modifiedMillisecondsOf(buildOutput,),);
          },
          timeout: TREE_STEPS_TIMEOUT_MS,
        },),
        it({
          name: 'keeps the comparison in the last unpack for an action that ends before its build',
          fn: async () => {
            /**
             One machine root, one worktree and the archive the first call unpacks.
             */
            await using fixture = await treeStepsFixture();
            archiveTheWorktree(fixture,);
            expect(runTheTreeSteps({ fixture, },).status,).toBe(0,);
            /**
             The source whose change the failing call must leave for the next call to compile.
             */
            const changedSource = join(
              fixture.worktree,
              'src',
              'a.rs',
            );
            await writeFile(
              changedSource,
              'one, changed while the action failed\n',
            );
            archiveTheWorktree(fixture,);
            /**
             A call whose tree steps ran and whose action never adopted the comparison, which is what a failed or
             interrupted build leaves behind.
             */
            expect(runTheTreeSteps({
              fixture,
              adoptTheComparison: false,
            },).status,).toBe(0,);
            /**
             What the next call of the same action printed: the changed file is given a time again.
             */
            const nextCall = runTheTreeSteps({ fixture, },);
            expect(nextCall.status,).toBe(0,);
            expect(changedSourcesLineOf({ output: nextCall.output, },),).toContain('src/a.rs',);
          },
          timeout: TREE_STEPS_TIMEOUT_MS,
        },),
        it({
          name: 'gives every file the time of this unpack when a name is one sha256sum writes escaped',
          fn: async () => {
            /**
             One machine root, one worktree and the archive the first call unpacks.
             */
            await using fixture = await treeStepsFixture();
            /**
             A name holding a backslash, which `sha256sum` writes with an escape and a leading marker.
             */
            await writeFile(
              join(
                fixture.worktree,
                'src',
                String.raw`a\b.rs`,
              ),
              'one\n',
            );
            archiveTheWorktree(fixture,);
            /**
             What the call printed: it refuses before comparing anything, and names the reason.
             */
            const call = runTheTreeSteps({ fixture, },);
            expect(call.status,).toBe(1,);
            expect(call.output,).toContain('sha256sum writes escaped',);
          },
          timeout: TREE_STEPS_TIMEOUT_MS,
        },),
        it({
          name: 'says every file is new on the call that first unpacks a tree here',
          fn: async () => {
            /**
             One machine root, one worktree and the archive the first call unpacks.
             */
            await using fixture = await treeStepsFixture();
            archiveTheWorktree(fixture,);
            /**
             The moment the first call started, which every file it unpacked is given a time after.
             */
            const startedAt = Date.now();
            /**
             What the first call on this machine printed.
             */
            const call = runTheTreeSteps({ fixture, },);
            expect(call.status,).toBe(0,);
            expect(changedSourcesLineOf({ output: call.output, },),).toContain('every file',);
            /**
             The time every file a machine holding no earlier tree unpacked is given.
             */
            const arrivedAt = await modifiedMillisecondsOf(join(
              fixture.machineRoot,
              'repository',
              'src',
              'a.rs',
            ),);
            expect(arrivedAt,).toBeGreaterThanOrEqual(startedAt,);
          },
          timeout: TREE_STEPS_TIMEOUT_MS,
        },),
      ],
    },),

    //endregion The times the unpack gives the files

    //region The archive a guest runs holds the btrfs host task's targets

    describe({
      name: 'native:test:archive',
      children: [
        it({
          name: 'carries every target native:test:host:btrfs runs',
          fn: async () => {
            // The btrfs host task runs every target, so a guest archive holding only the library builds and runs a
            // narrower population than the host, and the executable's controls are the ones it leaves out.
            expect(targetSelectionOf({ words: taskRunWordsOf({ task: 'native:test:archive', },), },),)
              .toEqual(targetSelectionOf({ words: commandAfterTheRunner(taskRunWordsOf({ task: 'native:test:host:btrfs', },),), },),);
          },
        },),
      ],
    },),

    //endregion The archive a guest runs holds the btrfs host task's targets
  ],
},);
