/**
 Disposable process boundary for the combined build-then-type-check task's regression tests.

 The fixture renders the repository's own `[task_templates."buildAndLint:types"]` into a throwaway repository instead of
 writing the shape again, so the control reads the file the packages inherit from: a template that stops running the
 build first, or that lets a failed build reach the type check, fails the control rather than passing a copy of it.

 The task runner's job count is left at its default here. `fixtureEnvironment` pins its jobs variable to one, which
 runs one task at a time and would let a template that starts both tasks at once record the build's steps first:
 measured on the task runner 2026.11.14, `run = [{ tasks = ["build", "lint:types"] }]` records both tasks' starts
 within a millisecond with the default job count, and records them one after the other under one job.
 @module
 */

import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  realpath,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { text, } from 'node:stream/consumers';

import { configurationSpan, } from './build-and-test-fixture-config.ts';
import {
  fixtureEnvironment,
  resolveMise,
} from './build-and-test-fixture.ts';

/**
 Name of the root task template a package reaches to build and then type check itself.
 */
export const COMBINED_TASK_NAME = 'buildAndLint:types';

/**
 Name of the task the combined one runs second, which builds nothing.
 */
export const TYPE_CHECK_TASK_NAME = 'lint:types';

/**
 Name of the task the combined one runs first.
 */
export const BUILD_TASK_NAME = 'build';

/**
 Prefix mise task names here give a step that writes a source file the package's own sources import, such as
 `generate:pi-fallback-limits`.

 A step named this way writes before a check exactly as a build does, so the guard reads it as one.
 */
export const GENERATING_TASK_NAME = 'generate';

/**
 The exit status the fixture build ends with when a case asks for a failing build.

 A status no successful task run shares, so a template that swallows the build's failure cannot look like a build that
 succeeded.
 */
export const BUILD_FAILURE_STATUS = 3;

/**
 Repository-relative path of the fixture's only package.
 */
const FIXTURE_PACKAGE = 'package/fixture/demo';

/**
 Upper bound keeps a broken fixture from hanging the suite.
 */
const CHILD_TIMEOUT_MS = 60_000;

/**
 Work the fixture build does, long enough that a template starting both tasks at once records the type check's start
 before the build's end.
 */
const BUILD_WORK_MS = 400;

/**
 The fixture package's step program: it records its own two instants and nothing else.

 Written into the disposable repository, so it is a stand-in for a package's build and type check rather than a claim
 about either.
 */
const STEP_PROGRAM = `import { appendFile, } from 'node:fs/promises';

const [
  step,
] = process.argv.slice(2,);
const events = process.env.FIXTURE_EVENTS ?? '';
await appendFile(events, \`\${step} start\\n\`,);
if ((step === 'build') && (process.env.FIXTURE_BUILD_WORK_MS !== undefined))
  await new Promise((resolve,) => setTimeout(resolve, Number(process.env.FIXTURE_BUILD_WORK_MS,),),);
await appendFile(events, \`\${step} end\\n\`,);
if ((step === 'build') && (process.env.FIXTURE_BUILD_STATUS !== undefined))
  process.exitCode = Number(process.env.FIXTURE_BUILD_STATUS,);
`;

/**
 What one task run recorded: its steps in order, its exit status, and what mise printed.
 */
export type TaskRun = {
  /**
   The step names each program appended, in the order the runs wrote them.
   */
  readonly events: readonly string[];
  /**
   mise's own exit status, absent only when a signal ended it, which the fixture refuses.
   */
  readonly exitCode: number;
  /**
   Both streams of the run, so a failure names what mise said.
   */
  readonly output: string;
  /**
   The stream mise writes its own answer to, which is what a task listing is read from.
   */
  readonly stdout: string;
};

/**
 Everything one fixture repository answered.
 */
export type BuildAndLintTypesResult = {
  /**
   Task names the disposable repository listed, which is how the package task is shown to exist.
   */
  readonly taskNames: readonly string[];
  /**
   The combined task's run.
   */
  readonly combined: TaskRun;
  /**
   The package's own type check, run without the combined task.
   */
  readonly typeCheck: TaskRun;
};

/**
 The build-then-type-check template, verbatim from the repository's root task file.

 @returns the template section, without the header of the table that follows it

 @throws Error when the root task file holds no such template

 @example
 ```ts
 combinedTypeCheckTemplate().startsWith('[task_templates."buildAndLint:types"]');
 ```
 */
export function combinedTypeCheckTemplate(): string {
  return configurationSpan({
    start: `[task_templates."${COMBINED_TASK_NAME}"]\n`,
    end: '\n[task_templates.',
  },);
}

/**
 The disposable repository's root configuration: a monorepo root holding the copied template.

 @returns TOML for the fixture repository's `mise.toml`

 @throws Error when the root task file holds no such template
 */
function rootConfiguration(): string {
  return `monorepo_root = true

[monorepo]
config_roots = ["package/*/*"]

[settings]
experimental = true
task.disable_spec_from_run_scripts = true

${combinedTypeCheckTemplate()}
`;
}

/**
 The fixture package's task file: a build, a type check, and the declaration reaching the template.

 @returns TOML for the fixture package's `mise.toml`
 */
function packageConfiguration(): string {
  return `[tasks.${BUILD_TASK_NAME}]
run = "node step.ts ${BUILD_TASK_NAME}"

[tasks."${TYPE_CHECK_TASK_NAME}"]
run = "node step.ts ${TYPE_CHECK_TASK_NAME}"

[tasks."${COMBINED_TASK_NAME}"]
extends = "${COMBINED_TASK_NAME}"
`;
}

/**
 The name a task listing entry carries, empty when it carries none.

 @param entry - one entry of mise's `tasks ls --all --json` answer, already parsed and of unknown shape

 @returns the entry's task name, or an empty text when the entry is not an object or names nothing

 @example
 ```ts
 nameOfListingEntry({ name: '//package/a/b:build', }); // '//package/a/b:build'
 ```
 */
function nameOfListingEntry(entry: unknown,): string {
  if (((typeof entry) !== 'object') || (entry === null)) return '';
  if (!('name' in entry)) return '';
  /**
   The entry's own name, of unknown type because another program wrote it.
   */
  const name: unknown = entry.name;
  return (typeof name) === 'string' ? name : '';
}

/**
 Whether a listing entry named a task.

 @param name - the name one entry carried, empty when it carried none

 @returns true when the entry named a task

 @example
 ```ts
 isNamed('//package/a/b:build'); // true
 ```
 */
function isNamed(name: string,): boolean {
  return name !== '';
}

/**
 The steps a run's programs appended, read after the run ended.

 @param eventsPath - file the step programs append to

 @returns the lines it holds, in order

 @example
 ```ts
 await readEvents('/scratch/events'); // ['build start', 'build end']
 ```
 */
async function readEvents(eventsPath: string,): Promise<readonly string[]> {
  /**
   The file's whole text, written by the step programs this run started.
   */
  const recorded = await readFile(
    eventsPath,
    'utf8',
  );
  return recorded === '' ? [] : recorded.trimEnd()
    .split('\n',);
}

/**
 Run one mise command in the fixture repository and read back the steps it recorded.

 @param args - mise's own arguments, the task name included

 @param environment - the fixture's home, state and trust

 @param eventsPath - file the step programs append to, emptied before this run starts

 @param mise - the executable running the command

 @param root - the disposable repository's own directory

 @returns the steps in the order they were written, mise's exit status, and what it printed

 @throws Error when a signal ended mise rather than an exit status

 @example
 ```ts
 await runMise({ root, mise, environment, args: ['tasks', 'ls', '--all', '--json'], eventsPath });
 ```
 */
async function runMise({
  args,
  environment,
  eventsPath,
  mise,
  root,
}: {
  readonly args: readonly string[];
  readonly environment: NodeJS.ProcessEnv;
  readonly eventsPath: string;
  readonly mise: string;
  readonly root: string;
},): Promise<TaskRun> {
  /**
   Each run starts from an empty record, so one run's steps cannot be read as another's.
   */
  await writeFile(
    eventsPath,
    '',
  );
  /**
   The child runs in the fixture's own home and state, so no outer configuration is read.
   */
  const child = spawn(
    mise,
    [...args,],
    {
      cwd: root,
      timeout: CHILD_TIMEOUT_MS,
      env: environment,
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Both streams are drained while the child runs, so a failing run cannot block on a full pipe.
   */
  const [stdout, stderr,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(
      child,
      'close',
    ),
  ],);
  /**
   A signal death would read as a status the fixture did not ask for, so it is refused here.
   */
  const { exitCode, } = child;
  if (exitCode === null)
    throw new Error(`mise did not exit normally (${String(child.signalCode,)}): ${stderr}`,);
  /**
   The steps are read once the child closed, so every one of them is already written.
   */
  const events = await readEvents(eventsPath,);
  return {
    events,
    exitCode,
    output: `${stdout}\n${stderr}`,
    stdout,
  };
}

/**
 Build a throwaway repository holding the root template, run the combined task, then run the package's type check alone.

 @param buildFails - whether the fixture build ends with {@link BUILD_FAILURE_STATUS}

 @returns the task names the repository lists and both runs

 @throws Error when mise is unavailable, when a fixture run does not exit normally, or when the root task file holds no
 build-then-type-check template

 @example
 ```ts
 await runBuildAndLintTypesFixture({ buildFails: true, });
 ```
 */
export async function runBuildAndLintTypesFixture({
  buildFails,
}: {
  readonly buildFails: boolean;
},): Promise<BuildAndLintTypesResult> {
  /**
   The disposable directory removes the fixture repository and its state when the call returns.
   */
  await using directory = await mkdtempDisposable(join(
    scratchRoot(),
    'mise-build-and-lint-types-',
  ),);
  /**
   Canonical paths keep mise's own directory ceiling effective on a home folder reached through a link.
   */
  const root = await realpath(directory.path,);
  /**
   The task-runner executable both the listing and the runs use, resolved once.
   */
  const mise = await resolveMise();
  /**
   The one package the fixture declares its tasks in.
   */
  const packageRoot = join(
    root,
    'package',
    'fixture',
    'demo',
  );
  /**
   The file both step programs append to.
   */
  const eventsPath = join(
    root,
    'events',
  );
  await mkdir(
    packageRoot,
    { recursive: true, },
  );
  await writeFile(
    eventsPath,
    '',
  );
  await Promise.all([
    writeFile(
      join(
        root,
        'mise.toml',
      ),
      rootConfiguration(),
    ),
    writeFile(
      join(
        packageRoot,
        'mise.toml',
      ),
      packageConfiguration(),
    ),
    writeFile(
      join(
        packageRoot,
        'step.ts',
      ),
      STEP_PROGRAM,
    ),
  ],);
  /**
   The environment keeps mise's state, home and trust inside the fixture, so no outer configuration is read.
   */
  /**
   The environment keeps the task runner's state inside the fixture, without pins on its job count: the default job
   count is what a caller gets, and one job runs the runs one after the other and would hide a template that starts
   both tasks at once.
   */
  const environment = fixtureEnvironment({
    root,
    mise,
    pinRunnerJobs: false,
  },);
  environment.FIXTURE_BUILD_WORK_MS = String(BUILD_WORK_MS,);
  if (buildFails) environment.FIXTURE_BUILD_STATUS = String(BUILD_FAILURE_STATUS,);
  /**
   The task listing, which is mise's own answer for what the package declares.
   */
  const listing = await runMise({
    args: [
      'tasks',
      'ls',
      '--all',
      '--json',
    ],
    environment,
    eventsPath,
    mise,
    root,
  },);
  /**
   mise's JSON answer, read as an unknown shape because a listing entry is another program's output.
   */
  const listingValue: unknown = JSON.parse(listing.stdout,);
  /**
   Task names only, so the assertion reads mise's own answer rather than this fixture's copy of one.
   */
  const taskNames = Array.isArray(listingValue)
    ? listingValue.map(nameOfListingEntry,)
      .filter(isNamed,)
    : [];
  /**
   The combined task's own run, whose steps say which task started first.
   */
  const combined = await runMise({
    args: [
      'run',
      `//${FIXTURE_PACKAGE}:${COMBINED_TASK_NAME}`,
    ],
    environment,
    eventsPath,
    mise,
    root,
  },);
  /**
   The package's type check run on its own, which must record no build step.
   */
  const typeCheck = await runMise({
    args: [
      'run',
      `//${FIXTURE_PACKAGE}:${TYPE_CHECK_TASK_NAME}`,
    ],
    environment,
    eventsPath,
    mise,
    root,
  },);
  return {
    combined,
    taskNames,
    typeCheck,
  };
}
