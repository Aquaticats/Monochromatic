/**
 No job on a macOS or Windows runner starts a Pants task that runs the sandbox setup.

 The setup links a sandboxed step's packages from the checkout's own install, and finds that checkout through Linux's
 `/proc`, so on another system the step is refused (`package/monorepo-task/pants-build/README.md`). A release job
 would learn that only when it runs. So this reads what the workflows start instead: the jobs that may run off Linux,
 the programs their steps start, what those import or start with Node, the Pants tasks named there, and everything each
 task's `BUILD` target runs after or starts.

 A program starts Pants with arguments `pantsExportCodegenArgsOf` makes from a task written out, or with `pants` and
 the task's address on one line. A start this cannot read fails the test, so it is never passed as one without the setup.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  glob,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import { parse, } from 'yaml';

import {
  addressOf,
  type BuildTarget,
  importClosureOf,
  pantsTargetAddressOf,
  programsStartedBy,
  targetsIn,
  targetsReachedFrom,
} from '../dist/final/node/ci-push-checks-package-testing.mjs';
import {
  labelOfWrittenMachine,
  machinesChosenBy,
  matrixKeysChosenBetween,
} from './machines-a-runs-on-expression-chooses-from-fixture.ts';

//region Reading the repository

/**
 Root of the checkout this test runs in.
 */
const REPOSITORY_ROOT = fileURLToPath(new URL('../../../../', import.meta.url,),);

/**
 Reads the files a checkout holds among some paths.

 @param paths - paths from the repository root

 @returns text of each path that is there
 */
async function textsOf(paths: readonly string[],): Promise<ReadonlyMap<string, string>> {
  const read = await Promise.all(paths.map(async function textOf(path,): Promise<readonly [
    string,
    string,
  ][]> {
    const file = join(
      REPOSITORY_ROOT,
      path,
    );
    try {
      return [[
        path,
        await readFile(
          file,
          'utf8',
        ),
      ],];
    }
    catch (error) {
      if ((error as NodeJS.ErrnoException).code !== 'ENOENT')
        throw error;
      return [];
    }
  },),);
  return new Map(read.flat(),);
}

/**
 The texts of the files some patterns name.

 @param patterns - path patterns from the repository root

 @returns text of each file
 */
async function textsMatching(patterns: readonly string[],): Promise<ReadonlyMap<string, string>> {
  const paths = await Array.fromAsync(glob(
    patterns,
    { cwd: REPOSITORY_ROOT, },
  ),);
  return await textsOf(paths,);
}

/**
 The text of every `BUILD` file. No pattern descends freely, because the Rust packages' `uses/` folders are links that a
 free descent would follow in circles.
 */
const BUILD_TEXTS = await textsMatching([
  'BUILD',
  'package/*/*/BUILD',
  'package/*/*/*/BUILD',
],);

/**
 Every `BUILD` file's targets by its folder, the root's under the empty folder.
 */
const TARGETS_BY_FOLDER: ReadonlyMap<string, ReadonlyMap<string, BuildTarget>> = new Map(
  [...BUILD_TEXTS,].map(function targetsOfFile([path, text,],): readonly [
    string,
    ReadonlyMap<string, BuildTarget>,
  ] {
    return [
      path === 'BUILD' ? '' : dirname(path,),
      targetsIn(text,),
    ];
  },),
);

/**
 The targets that run the sandbox setup among a task and everything it runs after or starts.

 @param task - task as a program names it, such as `//package/a/b:check:config`

 @returns their folders and names

 @throws Error when the task or something it runs after names no target
 */
function setupRunsOf(task: string,): readonly string[] {
  return targetsReachedFrom({
    starts: [addressOf({
      from: '',
      address: pantsTargetAddressOf({ task, },),
    },),],
    targetsOf: function targetsOf(folder,): ReadonlyMap<string, BuildTarget> {
      return TARGETS_BY_FOLDER.get(folder,) ?? new Map();
    },
    followsInvoked: true,
  },)
    .filter(function runsSetup({ target, },): boolean {
      return target.args
        .some(function isSetup(word,): boolean {
          return word.endsWith('/pants-build/src/sandbox-setup.ts',);
        },);
    },)
    .map(function named({
      folder,
      target,
    },): string {
      return `//${folder} ${target.text.split('name="',)[1]?.split('"',)[0] ?? ''}`;
    },);
}

//endregion Reading the repository

//region Jobs that may run off Linux

type Step = {
  readonly uses?: string;
  readonly run?: string;
};

type Job = {
  readonly 'runs-on'?: unknown;
  readonly steps?: readonly Step[];
  readonly strategy?: { readonly matrix?: unknown; };
};

/**
 The machines a crate's test job in `cargo-publish.yml` can get, read from the one file its plan takes them from without
 adding a workspace dependency for one check.
 */
const { githubTestRunner, namespaceTestRunnerLabels, } = await import(
  new URL('../../../crate-release/cli/src/test-runner-labels.ts', import.meta.url,).href
) as {
  readonly githubTestRunner: string;
  readonly namespaceTestRunnerLabels: readonly string[];
};

/**
 The matrix rows a program makes whose machines are known here, by the expression that takes them in.
 */
const RUNNERS_A_PROGRAM_CHOOSES: ReadonlyMap<string, readonly unknown[]> = new Map([
  [
    `\${{ fromJSON(needs.detect.outputs.crate_tests) }}`,
    [
      githubTestRunner,
      namespaceTestRunnerLabels,
    ],
  ],
  [
    `\${{ fromJSON(needs.detect.outputs.crate_speed_tests) }}`,
    [
      githubTestRunner,
      namespaceTestRunnerLabels,
    ],
  ],
],);

/**
 The values a job's matrix writes out for one key, or the machines a program is known to choose from; none when a
 program makes the matrix and nothing here says from what.

 @param job - the job

 @param key - matrix key

 @returns the written values
 */
function writtenMatrixValues({
  job,
  key,
}: {
  readonly job: Job;
  readonly key: string;
},): readonly unknown[] {
  const matrix = job.strategy
    ?.matrix;
  if (((typeof matrix) !== 'object') || (matrix === null))
    return [];
  const {
    include,
    [key]: listed,
  } = matrix as Readonly<Record<string, unknown>>;
  if (((typeof include) === 'string') && (key === 'runner'))
    return RUNNERS_A_PROGRAM_CHOOSES.get(include,) ?? [];
  return [
    ...(Array.isArray(listed,) ? listed as readonly unknown[] : []),
    ...(Array.isArray(include,)
      ? include.map(function valueOf(leg: unknown,): unknown {
        return (leg as Readonly<Record<string, unknown>>)[key];
      },)
      : []),
  ];
}

/**
 Says whether a label names a Linux machine, GitHub's own or one of Namespace's.

 @param label - the label

 @returns whether it does
 */
function isLinuxMachine(label: string,): boolean {
  return label.startsWith('ubuntu',) || label.startsWith('nscloud-ubuntu',);
}

/**
 Says whether a job may run on macOS or Windows: its label says so, or comes from a matrix that is not written out as
 Linux runners alone.

 @param job - the job

 @returns whether it may
 */
function mayRunOffLinux(job: Job,): boolean {
  const label = job['runs-on'];
  if ((typeof label) !== 'string')
    return label !== undefined;
  if (!label.includes('${{',))
    return label.includes('macos',) || label.includes('windows',);
  const chosen = machinesChosenBy(label,);
  if (chosen.length > 0)
    return !chosen.every(isLinuxMachine,);
  const eitherKey = matrixKeysChosenBetween(label,);
  if (eitherKey.length > 0) {
    return !eitherKey.every(function isWrittenAsLinux(key,): boolean {
      const written = writtenMatrixValues({
        job,
        key,
      },);
      return (written.length > 0) && written.every(function isLinux(value,): boolean {
        return isLinuxMachine(
          labelOfWrittenMachine(String(value,),),
        );
      },);
    },);
  }
  const key = label.split('matrix.',)[1]
    ?.split('}',)[0]
    ?.trim();
  const values = key === undefined
    ? []
    : writtenMatrixValues({
      job,
      key,
    },);
  return (values.length === 0) || values.some(function isNotLinux(value,): boolean {
    return !isLinuxMachine(String(value,),);
  },);
}

/**
 The commands of a job's steps, the steps of the local composite actions it uses among them.

 @param steps - the job's steps

 @returns every `run` text
 */
async function commandsOf(steps: readonly Step[],): Promise<readonly string[]> {
  const commands: string[] = [];
  const waiting = [...steps,];
  const read = new Set<string>();
  /* oxlint-disable eslint/no-await-in-loop -- each action names the next ones. */
  while (waiting.length > 0) {
    const step = waiting.pop();
    if (step?.run !== undefined)
      commands.push(step.run,);
    const used = step?.uses;
    if ((used === undefined) || (!used.startsWith('./',)) || read.has(used,))
      continue;
    read.add(used,);
    const path = `${used.slice('./'.length,)}/action.yml`;
    const text = (await textsOf([path,],)).get(path,);
    if (text !== undefined) {
      const action = parse(text,) as { readonly runs?: { readonly steps?: readonly Step[]; }; };
      waiting.push(...(action.runs
        ?.steps
        ?? []),);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return commands;
}

//endregion Jobs that may run off Linux

//region What the programs start

/**
 Words of a text, split at blanks, line breaks and quotes.

 @param text - the text

 @returns the words
 */
function wordsOf(text: string,): readonly string[] {
  return text.replaceAll('\n', ' ',)
    .replaceAll('\'', ' ',)
    .replaceAll('"', ' ',)
    .replaceAll('`', ' ',)
    .replaceAll(',', ' ',)
    .split(' ',)
    .filter(function isWord(word,): boolean {
      return word !== '';
    },);
}

/**
 A program's lines without its comments, which show how a function is called without calling it. A block comment is
 followed to its end, because the lines inside one carry no mark of their own.

 @param text - program text

 @returns the other lines
 */
function codeLinesOf(text: string,): readonly string[] {
  const code: string[] = [];
  let inBlock = false;
  for (const raw of text.split('\n',)) {
    const line = raw.trim();
    if (inBlock) {
      inBlock = !line.includes('*/',);
      continue;
    }
    if (line.startsWith('/*',)) {
      inBlock = !line.includes('*/',);
      continue;
    }
    if (!line.startsWith('//',))
      code.push(line,);
  }
  return code;
}

/**
 The programs and everything they import or start with Node by a path from the repository root.

 @param entries - programs the steps start

 @returns text of each program
 */
async function programsFrom(entries: readonly string[],): Promise<ReadonlyMap<string, string>> {
  const texts = new Map<string, string>();
  let wave = entries;
  /* oxlint-disable eslint/no-await-in-loop -- each wave of programs is named by the one before it. */
  while (wave.length > 0) {
    const imported = await importClosureOf({
      entries: wave,
      textsOf,
      folderOfName: new Map(),
    },);
    const found = await textsOf(imported.filter(function isUnread(path,): boolean {
      return !texts.has(path,);
    },),);
    for (const [path, text,] of found)
      texts.set(
        path,
        text,
      );
    wave = [...found.values(),].flatMap(function startedByPath(text,): readonly string[] {
      return text.includes('process.execPath',)
        ? wordsOf(codeLinesOf(text,)
          .join('\n',),)
          .filter(function isProgramPath(word,): boolean {
            return word.startsWith('package/',) && word.endsWith('.ts',) && (!texts.has(word,));
          },)
        : [];
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return texts;
}

/**
 Opening of the call that makes a program's arguments for one Pants task.
 */
const ARGUMENTS_CALL = 'pantsExportCodegenArgsOf(';

/**
 The file that declares that call, which holds no start of its own.
 */
const DECLARING_FILE = 'package/pants-task-invocation/core/src/pants-task-invocation.ts';

/**
 The Pants tasks one program starts, and the starts whose task cannot be read.

 @param path - program

 @param text - its text

 @returns both
 */
function startsOf({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): {
  readonly tasks: readonly string[];
  readonly unread: readonly string[];
} {
  if (path === DECLARING_FILE)
    return {
      tasks: [],
      unread: [],
    };
  const code = codeLinesOf(text,);
  const calls = code.join(' ',)
    .split(ARGUMENTS_CALL,)
    .slice(1,)
    .map(function taskOfCall(rest,): {
      readonly task: string;
      readonly read: boolean;
    } {
      const afterKey = rest.split('task:',)[1]
        ?.trim()
        ?? '';
      const quote = afterKey.charAt(0,);
      const task = afterKey.split(quote,)[1] ?? '';
      return {
        task: task === '' ? rest.slice(
          0,
          afterKey.length,
        ) : task,
        read: rest.trim()
          .startsWith('{ task:',)
          && ((quote === '\'') || (quote === '`'))
          && task.startsWith('//',)
          && (!task.includes('${',)),
      };
    },);
  const bare = code.filter(function startsPantsByName(line,): boolean {
    return line.includes('file: \'pants\'',);
  },)
    .map(function addressesOfLine(line,): {
      readonly line: string;
      readonly tasks: readonly string[];
    } {
      return {
        line,
        tasks: wordsOf(line,)
          .filter(function isAddress(word,): boolean {
            return word.startsWith('//',) && word.includes(':',);
          },),
      };
    },);
  return {
    tasks: [
      ...calls.filter(function isRead({ read, },): boolean {
        return read;
      },)
        .map(function taskOf({ task, },): string {
          return task;
        },),
      ...bare.flatMap(function tasksOf({ tasks, },): readonly string[] {
        return tasks;
      },),
    ],
    unread: [
      ...calls.filter(function isUnread({ read, },): boolean {
        return !read;
      },)
        .map(function callOf({ task, },): string {
          return `${path}: ${ARGUMENTS_CALL}... ${task}`;
        },),
      ...bare.filter(function namesNoTask({ tasks, },): boolean {
        return tasks.length === 0;
      },)
        .map(function lineOf({ line, },): string {
          return `${path}: ${line}`;
        },),
    ],
  };
}

/**
 What one job that may run off Linux starts.
 */
type Started = {
  readonly job: string;
  readonly programs: readonly string[];
  readonly tasks: readonly string[];
  readonly unread: readonly string[];
};

/**
 What one job starts through its steps' programs and commands.

 @param name - workflow and job

 @param job - the job

 @returns programs, tasks, and starts that cannot be read
 */
async function startedByJob({
  name,
  job,
}: {
  readonly name: string;
  readonly job: Job;
},): Promise<Started> {
  const commands = await commandsOf(job.steps ?? [],);
  const entries = commands.flatMap(function programsOfCommand(command,): readonly string[] {
    return programsStartedBy(command,);
  },);
  const programs = await programsFrom(entries,);
  const starts = [...programs,].map(function startsOfProgram([path, text,],) {
    return startsOf({
      path,
      text,
    },);
  },);
  const typed = commands.filter(function runsPants(command,): boolean {
    return wordsOf(command,)
      .includes('pants',);
  },)
    .flatMap(function addressesOfCommand(command,): readonly string[] {
      return wordsOf(command,)
        .filter(function isAddress(word,): boolean {
          return word.startsWith('//',) && word.includes(':',);
        },);
    },);
  return {
    job: name,
    programs: [...programs.keys(),],
    tasks: [
      ...typed,
      ...starts.flatMap(function tasksOf({ tasks, },): readonly string[] {
        return tasks;
      },),
    ],
    unread: starts.flatMap(function unreadOf({ unread, },): readonly string[] {
      return unread;
    },),
  };
}

/**
 Every job of every workflow that may run off Linux, with what it starts.
 */
const OFF_LINUX: readonly Started[] = await Promise.all(
  [...await textsMatching(['.github/workflows/*.{yml,yaml}',],),].flatMap(function jobsOfWorkflow([path, text,],) {
    const workflow = parse(text,) as { readonly jobs?: Readonly<Record<string, Job>>; };
    return Object.entries(workflow.jobs ?? {},)
      .filter(function isOffLinux([, job,],): boolean {
        return mayRunOffLinux(job,);
      },)
      .map(async function started([id, job,],): Promise<Started> {
        return await startedByJob({
          name: `${path.slice('.github/workflows/'.length,)} ${id}`,
          job,
        },);
      },);
  },),
);

/**
 What the jobs of one name start.

 @param job - workflow and job

 @returns it, or an empty answer for a job that is not among them
 */
function startedBy(job: string,): Started {
  return OFF_LINUX.find(function isJob(started,): boolean {
    return started.job === job;
  },) ?? {
    job,
    programs: [],
    tasks: [],
    unread: [],
  };
}

//endregion What the programs start

await describe({
  name: 'sandboxed Pants steps stay on Linux',
  children: [
    it({
      name: 'the walk reaches what the Mac and Windows jobs start',
      fn: async function reachesTheJobs() {
        expect(startedBy('music-player-release.yml build-desktop',).tasks,)
          .toContain('//package/music-player/desktop-app:bundle:macos',);
        expect(startedBy('push-checks.yml fs-id-macos',).programs,)
          .toContain('package/fs-id/core/src/host-evidence.ts',);
        expect(startedBy('push-checks.yml windows-firewall-tests',).programs,)
          .toContain('package/monorepo-task/core-exec/src/windows-nextest-setup.ts',);
        expect(startedBy('push-checks.yml windows-crate-tests',).programs,)
          .toContain('package/monorepo-task/core-exec/src/windows-nextest-setup.ts',);
      },
    },),
    it({
      name: 'the walk sees the setup in a task that runs it',
      fn: async function seesTheSetup() {
        expect(setupRunsOf('//package/config/pnpr:check:config',).length,).toBeGreaterThan(0,);
      },
    },),
    it({
      name: 'a task it cannot read is reported, not passed',
      fn: async function reportsUnread() {
        const starts = startsOf({
          path: 'package/a/b/src/c.ts',
          text: [
            'run({ file: PANTS_PROGRAM, args: pantsExportCodegenArgsOf({ task, },), },);',
            'run({ file: \'pants\', args: words, },);',
          ].join('\n',),
        },);
        expect(starts.tasks,).toStrictEqual([],);
        expect(starts.unread.length,).toBe(2,);
      },
    },),
    it({
      name: 'no job that may run on macOS or Windows starts a task that runs the sandbox setup',
      fn: async function noSetupOffLinux() {
        expect(OFF_LINUX.flatMap(function unreadOf({ unread, },) {
          return unread;
        },),).toStrictEqual([],);
        expect(OFF_LINUX.flatMap(function offences({
          job,
          tasks,
        },) {
          return tasks.flatMap(function setupsOf(task,) {
            return setupRunsOf(task,)
              .map(function offence(target,) {
                return `${job}: ${task} runs the setup in ${target}`;
              },);
          },);
        },),).toStrictEqual([],);
      },
    },),
  ],
},);
