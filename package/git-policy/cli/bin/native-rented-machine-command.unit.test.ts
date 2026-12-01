/**
 What a rented machine is asked to run, held to the local task it repeats and to the shell that reads it.

 Two claims are this file's subject.

 The first is that an action's words are the words of its local task: the three `cargo` lines are copied from
 `mise.toml` into `native-rented-machine-command.ts`, and a copy that drifts is a rented machine that checks something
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
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { environmentAFixtureChildMayInherit, } from './fixture-git-environment-for-tests.ts';
import { guestCommandLine, } from './mvm-guest-command-line.ts';
import { GUEST_BACKENDS, } from './mvm-guest-backend.ts';
import {
  actionScriptOf,
  actionWordsLineOf,
  cargoWordsOf,
  PAGE_END_MARKER,
  peakMemoryOfSamples,
  RENTED_ACTION_WORDS,
  RENTED_CRATE_DIR,
  RENTED_MEMORY_SAMPLES_FILE,
  RENTED_REPOSITORY_DIR,
  RENTED_TARGET_DIR,
  type RentedAction,
  samplesReadWordsOf,
  tailWordsOf,
} from './native-rented-machine-command.ts';
import {
  RENTED_ACCOUNT_HOME,
  RENTED_BTRFS_ROOT,
  RENTED_GIT_PREFIX,
} from './native-rented-machine-prepare.ts';
import type { RentedStep, } from './native-rented-machine.ts';

//region Fixtures

/**
 This package's own `mise.toml`, which the three local tasks and their rented twins live in.
 */
const miseTomlPath = join(
  import.meta.dirname,
  '..',
  'mise.toml',
);

/**
 The file's text, one read for every case of this file.
 */
const miseToml = await readFile(
  miseTomlPath,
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
 The `run` line of one task in `mise.toml`, unquoted into the words the task runs.

 The file is read as text rather than parsed as TOML, because one task's `run` is what this file is about. A basic
 string's verdict on `\"` and `\\` is JSON's, which is what the unquoting is for; a task that ever writes another escape
 fails here rather than passing.

 @param task - the task's own name, without `tasks.`

 @returns the words the task's `run` line holds

 @throws Error when the file holds no such task, when its `run` is not a single-line basic string, or when the string
 escapes something JSON does not

 @example
 ```ts
 taskRunWordsOf({ task: 'native:check' }); // ['cargo', 'check', '--locked', '--offline', '--all-targets']
 ```
 */
function taskRunWordsOf({ task, }: { readonly task: string; },): readonly string[] {
  /**
   The header of the task's own table.
   */
  const header = `[tasks."${task}"]`;
  /**
   Where the task's table starts, which is no place at all for a task the file does not hold.
   */
  const start = miseToml.indexOf(header,);
  if (start === (-1))
    throw new Error(`mise.toml holds no ${header} table`,);
  /**
   The text after the header, cut at the next task table.
   */
  const rest = miseToml.slice(start + header.length,);
  /**
   Where the next task table begins, which is the end of this task's block.
   */
  const next = rest.indexOf('\n[tasks.',);
  /**
   This task's own block.
   */
  const block = (next === (-1)) ? rest : rest.slice(
    0,
    next,
  );
  /**
   The task's `run` line, which every task of this file writes as one basic string.
   */
  const runLine = block.split('\n',)
    .find(function isTheRunLine(line: string,): boolean {
      return line.startsWith('run = ',);
    },);
  if (runLine === undefined)
    throw new Error(`the ${task} task holds no run = line`,);
  /**
   What the line holds, which this reader takes to be one double-quoted basic string.
   */
  const written = runLine.slice('run = '.length,);
  if (!(written.startsWith('"',) && written.endsWith('"',)))
    throw new Error(`the ${task} task's run is not one double-quoted string: ${written}`);
  /**
   The string's own text, which JSON reads the way TOML reads the same escapes.
   */
  const unquoted: unknown = JSON.parse(written,);
  if ((typeof unquoted) !== 'string')
    throw new Error(`the ${task} task's run did not read as one string: ${written}`);
  return unquoted.split(' ',);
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

//region The cases

/**
 The case one rented task gets: its own `run` line names the script and the action word it hands it.

 @param row - the task's name and the action word it hands the script

 @returns the case, which the file's children spread in

 @example
 ```ts
 ...RENTED_TASKS.map(rentedTaskCase);
 ```
 */
function rentedTaskCase(row: { readonly task: string; readonly action: RentedStep },) {
  return it({
    name: `${row.task} runs the script's ${row.action} action`,
    fn: async () => {
      expect(taskRunWordsOf({ task: row.task, },),).toEqual([
        'node',
        'bin/native-rented-machine.ts',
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
          name: 'ends with the action\'s own words line',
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
            },);
            expect(script.trimEnd()
              .split('\n',)
              .at(-1,),).toBe(actionWordsLineOf({ words, },),);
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
            },);
            expect(script,).toContain(`tar --extract --gzip --file '/mnt/shared/subject.tar.gz' --directory ${RENTED_REPOSITORY_DIR}`,);
            expect(script,).toContain(`cd ${RENTED_CRATE_DIR}`,);
            expect(script,).toContain(`export CARGO_TARGET_DIR=${RENTED_TARGET_DIR}`,);
            expect(script,).toContain(`export PATH=${RENTED_GIT_PREFIX}/bin:${RENTED_ACCOUNT_HOME}/.cargo/bin:$PATH`,);
            expect(script,).toContain(`export CLI_GIT_TEST_ROOT=${RENTED_BTRFS_ROOT}`,);
            expect(script,).toContain('ulimit -n "$(ulimit -Hn)"',);
            expect(script,).toContain(`: > ${RENTED_MEMORY_SAMPLES_FILE}`,);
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
          name: 'samples the machine\'s own memory and stops the sampler however the action ends',
          fn: async () => {
            /**
             The script's whole text.
             */
            const script = actionScriptOf({
              words: cargoWordsOf({ action: 'check', },),
              archivePath: '/mnt/shared/subject.tar.gz',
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
      name: samplesReadWordsOf.name,
      children: [
        it({
          name: 'reads the samples with no other right than the account that wrote them has',
          fn: async () => {
            expect(samplesReadWordsOf(),).toEqual([
              'cat',
              `'${RENTED_MEMORY_SAMPLES_FILE}'`,
            ],);
          },
        },),
      ],
    },),

    //endregion Reading the memory the machine reported

    //region Asking for the next page of a log

    describe({
      name: tailWordsOf.name,
      children: [
        it({
          name: 'asks from the first line the caller has not printed',
          fn: async () => {
            expect(tailWordsOf({
              logPath: '/mnt/shared/rented-action.log',
              fromLine: 6,
            },),).toEqual([
              'tail',
              '--lines=+6',
              "'/mnt/shared/rented-action.log'",
              ';',
              'printf',
              "'%s'",
              `'${PAGE_END_MARKER}'`,
            ],);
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
  ],
},);
