/**
 The package's tasks that read the built copy build it before they read it, so a check never answers for a copy older than the
 sources it was asked about.

 74 of the package's 77 unit test files import `../dist/final/node/index.mjs`, which is the copy the exports map names for a user of
 the package, and nothing but a build writes it. In a worktree whose copy was older than its sources, each task that reads it failed on
 files the branch never touched: on 2026-11-27 two test files failed to load with `SyntaxError: The requested module
 '../dist/final/node/index.mjs' does not provide an export named 'AGENT_SCRATCH_FOLDER_PARTS'` while the rest said nothing (issue
 6635), and on 2026-11-28 the type check and the type-aware lint both reported every name three merges had added since the last build
 (issue 6409).

 The two readers are also run one after the other rather than by the shared fanout template, because each of them builds first and two
 builds writing one `dist` while the other reader reads it is the same false failure in a new shape.

 This test asks mise for each task's declaration, so a declaration that stops building, or that starts its readers at once, fails here
 instead of surfacing as a check that answers for whatever copy a worktree happens to hold.

 @module
 */

import { execFile, } from 'node:child_process';
import { dirname, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 What mise answers about one task, of the fields this test reads.

 @param depends - the tasks mise runs before this one
 */
type TaskInfo = {
  readonly depends: readonly string[];
};

/**
 What mise answers about one task whose words this test reads, of the fields it reads.

 @param run - every word mise runs for the task, in order
 */
type TaskWords = {
  readonly run?: readonly string[];
};

/**
 The package folder, which holds the `mise.toml` whose tasks this test asks mise about.
 */
const PACKAGE_FOLDER = dirname(new URL(import.meta.url,).pathname,);

/**
 The task a coordinator runs for this package's unit tests, named as this package's `mise.toml` names it.
 */
const TEST_UNIT_TASK = 'test:unit';

/**
 The task a coordinator runs to type check and lint this package, named as this package's `mise.toml` names it.
 */
const LINT_TASK = 'lint';

/**
 The type check, which reads the declarations beside the built entry its test files import.
 */
const LINT_TYPES_TASK = 'lint:types';

/**
 The type-aware lint, which resolves the same imports and so reads the same declarations.
 */
const LINT_OXLINT_TASK = 'lint:oxlint';

/**
 The task that writes every built file of this package.
 */
const BUILD_TASK = 'build';

/**
 The task that writes `dist/final/node`, whose declarations and entry the readers import, and nothing else.
 */
const BUILT_NODE_TASK = 'build:js:node';

/**
 Seconds mise may take to answer. It answers from the monorepo's task graph in well under a second on a warm machine, so the
 bound only keeps a mise that hangs from holding the test.
 */
const ANSWER_SECONDS = 120;

/**
 `execFile` with a promise result, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Runs a program without a shell and waits for it to end.
 */
const execFileAsync: typeof execFile.__promisify__ = promisifyExecFile(execFile,);

/**
 Asks mise about one task of this package, and hands back what it answered.

 @param task - the task, named as this package's `mise.toml` names it

 @param fields - the task fields the caller reads, which is what mise's own answer is parsed for

 @returns mise's answer about the task, of the fields asked for

 @throws Error when mise could not be run at all, which names what to put on `PATH`
 */
async function answerAboutTask<Fields>(
  {
    task,
    fields,
  }: {
    readonly task: string;
    readonly fields: (answer: Fields) => Fields;
  },
): Promise<Fields> {
  try {
    const ended = await execFileAsync('mise', [
      'tasks',
      'info',
      '--json',
      task,
    ], {
      cwd: PACKAGE_FOLDER,
      encoding: 'utf8',
      timeout: ANSWER_SECONDS * 1_000,
      killSignal: 'SIGKILL',
    },);
    return fields(JSON.parse(ended.stdout,) as Fields,);
  }
  catch (caught) {
    throw new Error(
      `mise could not be asked about ${task}: ${(caught as Error).message}`,
      { cause: caught, },
    );
  }
}

/**
 Reads the dependencies mise declares for a task of this package.

 @param task - the task, named as this package's `mise.toml` names it

 @returns the tasks mise runs before it, as mise's own task graph names them
 */
async function declaredDependenciesOf(task: string,): Promise<readonly string[]> {
  return answerAboutTask({
    task,
    fields: function dependenciesIn(answer: TaskInfo,) {
      return answer.depends;
    },
  },);
}

/**
 Reads the words mise runs for a task of this package.

 @param task - the task, named as this package's `mise.toml` names it

 @returns every word mise runs for it, in order, empty when mise declares none
 */
async function wordsOfTask(task: string,): Promise<readonly string[]> {
  return answerAboutTask({
    task,
    fields: function wordsIn(answer: TaskWords,) {
      return answer.run ?? [];
    },
  },);
}

await describe({
  name: 'a task of this package that reads the built copy',
  children: [
    it({
      name: `${TEST_UNIT_TASK} builds before it runs a test file, so no test reads a copy older than the sources`,
      fn: async () => {
        /**
         The tasks mise runs before the unit test task.
         */
        const depends = await declaredDependenciesOf(TEST_UNIT_TASK,);
        // The test files import the exports map's `dist/final/node/index.mjs`, and only the `build` task writes it.
        expect(depends,).toContain(BUILD_TASK,);
      },
    },),
    it({
      name: `${LINT_TYPES_TASK} builds the entry its test files import before it type checks them, so it answers for this branch's sources`,
      fn: async () => {
        /**
         The tasks mise runs before the type check.
         */
        const depends = await declaredDependenciesOf(LINT_TYPES_TASK,);
        // The check reads the declarations beside `dist/final/node/index.mjs`, which `build:js:node` writes; a `dist` copied into a
        // fresh worktree is often older than the branch, and the check then failed on files the branch never touched (issue 6409).
        expect(depends,).toContain(BUILT_NODE_TASK,);
      },
    },),
    it({
      name: `${LINT_OXLINT_TASK} builds that entry before the type-aware rules read it, so a stale copy is no finding`,
      fn: async () => {
        /**
         The tasks mise runs before the type-aware lint.
         */
        const depends = await declaredDependenciesOf(LINT_OXLINT_TASK,);
        // Against a `dist` older than the branch, every name it lacks reads as an unsafe value and the task, which exits 1 on any
        // warning, failed with 303 warnings and 47 errors on files the branch never touched (issue 6409).
        expect(depends,).toContain(BUILT_NODE_TASK,);
      },
    },),
    it({
      name: `${LINT_TASK} runs its two readers one after the other, so two builds never write the built copy at once`,
      fn: async () => {
        /**
         The words mise runs for the lint task, in order.
         */
        const words = await wordsOfTask(LINT_TASK,);
        // The shared fanout template starts every child at once; each of these two builds before it reads, so the fanout would have
        // two builds writing one `dist` while the other reader read it.
        expect(words,).toEqual([
          `mise run ${LINT_TYPES_TASK}`,
          `mise run ${LINT_OXLINT_TASK}`,
        ],);
      },
    },),
  ],
},);
