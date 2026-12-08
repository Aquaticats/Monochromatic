/**
 The package's tasks that read the built copy build it before they read it, so no check answers for a copy older than the sources
 it was asked about, and the type check builds nothing: a caller that needs the build runs the combined task, which runs the build
 first.

 26 of the package's unit test files import `../dist/final/neutral/index.mjs` and `src/test-support.ts` imports it for the rest,
 counted 2026-11-30 with `rg -l "from '\S*dist/final/" package/upstream-fork/conf/src -g '*.unit.test.ts'`; that is the neutral
 bundle a user of the package loads, and nothing but `build:js:browser` writes it. In a
 worktree whose copy was older than its sources, each task that reads it failed on files the branch never touched: on 2026-11-30 the
 type check reported `src/file-io.unit.test.ts(23,3): error TS2305: Module '"../dist/final/neutral/index.mjs"' has no exported member
 'isFileStateEqual'` (issue 6707), and `src/file-io.unit.test.ts` stopped to load with `SyntaxError: The requested module
 '../dist/final/neutral/index.mjs' does not provide an export named 'isFileStateEqual'`.

 `test:container` runs the same test files inside a container that mounts this checkout read-only, so it needs the same build on the
 host before it starts.

 The two lint readers are also run one after the other rather than by the shared fanout template, because each of them builds first
 and two builds writing one `dist` while the other reader reads it is the same false failure in a new shape.

 This test asks mise for each task's declaration, so a declaration that stops building fails here instead of surfacing as a check
 that answers for whatever copy a worktree happens to hold.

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

 @param run - every word mise runs for the task, in order, absent when mise declares none
 */
type TaskAnswer = {
  readonly depends: readonly string[];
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
 The container variant of the same suites, which runs them against this checkout mounted read-only.
 */
const TEST_CONTAINER_TASK = 'test:container';

/**
 The task a coordinator runs to type check and lint this package, named as this package's `mise.toml` names it.
 */
const LINT_TASK = 'lint';

/**
 The type check, which reads the declarations beside the built bundle its test files import.
 */
const LINT_TYPES_TASK = 'lint:types';

/**
 The combined task a caller runs when it needs a fresh build before its type check, named by the root task template.
 */
const COMBINED_TASK = 'buildAndLint:types';

/**
 The type-aware lint, which resolves the same imports and so reads the same declarations.
 */
const LINT_OXLINT_TASK = 'lint:oxlint';

/**
 The fixer that runs the same rules as {@link LINT_OXLINT_TASK} with `--fix`, and so reads the same declarations.
 */
const FORMAT_OXLINT_TASK = 'format:oxlint';

/**
 The task that writes every built file of this package.
 */
const BUILD_TASK = 'build';

/**
 The task that writes `dist/final/neutral`, whose declarations and entry the readers import, and nothing else. This package builds
 no node bundle, so the task named here is the browser flavour rather than the `build:js:node` its siblings name.
 */
const BUILT_NEUTRAL_TASK = 'build:js:browser';

/**
 Milliseconds per second, which the timeouts given to mise are counted in.
 */
const MILLISECONDS_PER_SECOND = 1_000;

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
 Asks mise about one task of this package, and hands back its whole answer.

 @param task - the task, named as this package's `mise.toml` names it

 @returns mise's answer about the task, whose fields each caller reads for itself

 @throws Error when mise could not be run at all, which names what to put on `PATH`
 */
async function answerAboutTask(task: string,): Promise<TaskAnswer> {
  try {
    const ended = await execFileAsync('mise', [
      'tasks',
      'info',
      '--json',
      task,
    ], {
      cwd: PACKAGE_FOLDER,
      encoding: 'utf8',
      killSignal: 'SIGKILL',
      timeout: ANSWER_SECONDS * MILLISECONDS_PER_SECOND,
    },);
    return JSON.parse(ended.stdout,) as TaskAnswer;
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
  return (await answerAboutTask(task,)).depends;
}

/**
 Reads the words mise runs for a task of this package.

 @param task - the task, named as this package's `mise.toml` names it

 @returns every word mise runs for it, in order, empty when mise declares none
 */
async function wordsOfTask(task: string,): Promise<readonly string[]> {
  return (await answerAboutTask(task,)).run ?? [];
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
        // Every one of the 26 test files imports the exports map's `dist/final/neutral/index.mjs`, and only the `build` task writes it.
        expect(depends,).toContain(BUILD_TASK,);
      },
    },),
    it({
      name: `${TEST_CONTAINER_TASK} builds before the container runs a test file, so the copy it mounts is this branch's`,
      fn: async () => {
        /**
         The tasks mise runs before the container variant.
         */
        const depends = await declaredDependenciesOf(TEST_CONTAINER_TASK,);
        // The container mounts the checkout read-only and runs the same test files, so a copy older than the sources stops them to load
        // inside it after the image work is paid for.
        expect(depends,).toContain(BUILD_TASK,);
      },
    },),
    it({
      name: `${LINT_TYPES_TASK} names no build, and a caller that needs one runs ${COMBINED_TASK}`,
      fn: async () => {
        /**
         The tasks mise runs before the type check.
         */
        const depends = await declaredDependenciesOf(LINT_TYPES_TASK,);
        // The owner's answer of 2026-11-29 makes a type check build nothing, so no `depends` of it may name a build.
        expect(depends,).not.toContain(BUILT_NEUTRAL_TASK,);
        /**
         The words the combined task runs, in order.
         */
        const steps = await wordsOfTask(COMBINED_TASK,);
        // The check reads the declarations beside `dist/final/neutral/index.mjs`, which `build:js:browser` writes; a `dist` copied into
        // a fresh worktree is often older than the branch, and the check then failed on files the branch never touched (issue 6707).
        expect(steps,).toEqual([`mise run ${BUILD_TASK}`, `mise run ${LINT_TYPES_TASK}`],);
      },
    },),
    it({
      name: `${LINT_OXLINT_TASK} builds that bundle before the type-aware rules read it, so a stale copy is no finding`,
      fn: async () => {
        /**
         The tasks mise runs before the type-aware lint.
         */
        const depends = await declaredDependenciesOf(LINT_OXLINT_TASK,);
        // A name an older build lacks reads as an unsafe value, and this task exits 1 on any warning.
        expect(depends,).toContain(BUILT_NEUTRAL_TASK,);
      },
    },),
    it({
      name: `${FORMAT_OXLINT_TASK} builds that bundle before the fixer rewrites a file, so it fixes no stale finding`,
      fn: async () => {
        /**
         The tasks mise runs before the fixer.
         */
        const depends = await declaredDependenciesOf(FORMAT_OXLINT_TASK,);
        // The fixer runs the type-aware rules with `--fix`, so a stale copy has it rewrite test files the branch never touched.
        expect(depends,).toContain(BUILT_NEUTRAL_TASK,);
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
