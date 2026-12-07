/**
 Disposable process boundary for the combined build-then-type-check task's regression tests.

 The fixture renders the repository's own `[task_templates."buildAndLint:types"]` into a throwaway repository instead of
 writing the shape again, so the control reads the file the packages inherit from: a template that stops running the
 build first, or that lets a failed build reach the type check, fails the control rather than passing a copy of it.

 mise's job count is left at its default here. `fixtureEnvironment` pins `MISE_JOBS=1`, which runs one task at a time
 and would let a template that starts both tasks at once record the build's steps first: measured on mise 2026.11.14,
 `run = [{ tasks = ["build", "lint:types"] }]` runs both at once with mise's default job count and one after the other
 under `MISE_JOBS=1`.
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
 Name of the root task template a package reaches to build and then type-check itself.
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
 The exit status the fixture build ends with when the case asks for a failing build.

 A status that no mise exit path shares with a successful run, so a template that swallows the failure cannot look like
 a build that succeeded.
 */
export const BUILD_FAILURE_STATUS = 3;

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
 What one task run recorded: its steps in order, its exit status, and both streams.
 */
export type TaskRun = {
  /**
   The step names each program appended, in the order the runs wrote them.
   */
  readonly events: readonly string[];
  /**
   mise's own exit status, absent when a signal ended it.
   */
  readonly exitCode: number;
  /**
   Both streams of the run, so a failure names what mise said.
   */
  readonly output: string;
  /**
   The stream mise wrote its own answer to, which is what a listing is read from.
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
 Run one mise command in the fixture repository and read back the steps it recorded.

 @param options - the repository, its executable, its environment, the directory to start in, the arguments, and the
 path of the file the step programs append to

 @returns the steps in the order they were written, mise's exit status, and both streams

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
  await writeFile(eventsPath, '',);
  const child = spawn(mise, [...args,], {
    cwd: root,
    timeout: CHILD_TIMEOUT_MS,
    env: environment,
    stdio: ['ignore', 'pipe', 'pipe',],
  },);
  /**
   Both streams are drained while the child runs, so a failing run cannot block on a full pipe.
   */
  const [stdout, stderr,] = await Promise.all([
    text(child.stdout,),
    text(child.stderr,),
    once(child, 'close',),
  ],);
  const { exitCode, } = child;
  if (exitCode === null)
    throw new Error(`mise did not exit normally (${String(child.signalCode,)}): ${stderr}`,);
  const events = await readEvents(eventsPath,);
  return { events, exitCode, output: `${stdout}\n${stderr}`, stdout, };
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
  const recorded = await readFile(eventsPath, 'utf8',);
  return recorded === '' ? [] : recorded.trimEnd()
    .split('\n',);
}

/**
 Build a throwaway repository holding the root template, run the combined task, then run the package's type check alone.

 @param options - whether the fixture build fails

 @returns the task names the repository lists and both runs

 @throws Error when mise is unavailable, when the fixture build does not exit normally, or when the root task file holds
 no build-then-type-check template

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
  await using directory = await mkdtempDisposable(join(scratchRoot(), 'mise-build-and-lint-types-',),);
  /**
   Canonical paths keep mise's own directory ceiling effective on a home folder reached through a link.
   */
  const root = await realpath(directory.path,);
  const mise = await resolveMise();
  const packageRoot = join(root, 'package', 'fixture', 'demo',);
  const eventsPath = join(root, 'events',);
  await mkdir(packageRoot, { recursive: true, },);
  await writeFile(eventsPath, '',);
  await Promise.all([
    writeFile(join(root, 'mise.toml',), rootConfiguration(),),
    writeFile(join(packageRoot, 'mise.toml',), packageConfiguration(),),
    writeFile(join(packageRoot, 'step.ts',), STEP_PROGRAM,),
  ],);
  /**
   The environment keeps mise's state, home and trust inside the fixture, so no outer configuration is read.
   */
  const environment = fixtureEnvironment({ root, mise, },);
  /**
   mise's default job count is what a caller gets; one job serializes the runs and would hide a template that starts
   both tasks at once.
   */
  delete environment.MISE_JOBS;
  environment.FIXTURE_BUILD_WORK_MS = String(BUILD_WORK_MS,);
  if (buildFails) environment.FIXTURE_BUILD_STATUS = String(BUILD_FAILURE_STATUS,);
  const listing = await runMise({
    args: ['tasks', 'ls', '--all', '--json',],
    environment,
    eventsPath,
    mise,
    root,
  },);
  const listingValue: unknown = JSON.parse(listing.stdout,);
  /**
   Task names only, so the assertion reads mise's own answer rather than this fixture's copy of one.
   */
  const taskNames = Array.isArray(listingValue)
    ? listingValue.flatMap(function nameOf(entry,): string[] {
      if ((entry === null) || (typeof entry !== 'object') || !('name' in entry)) return [];
      const { name, } = entry;
      return typeof name === 'string' ? [name,] : [];
    },)
    : [];
  const combined = await runMise({
    args: ['run', `//${FIXTURE_PACKAGE}:${COMBINED_TASK_NAME}`,],
    environment,
    eventsPath,
    mise,
    root,
  },);
  const typeCheck = await runMise({
    args: ['run', `//${FIXTURE_PACKAGE}:${TYPE_CHECK_TASK_NAME}`,],
    environment,
    eventsPath,
    mise,
    root,
  },);
  return { combined, taskNames, typeCheck, };
}
