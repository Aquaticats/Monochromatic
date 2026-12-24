import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';
import spawn from 'nano-spawn';

import { dependenciesLoadedByBuild, } from './built-runtime-dependencies.ts';
import {
  planPackageTest,
  TEST_TARGET_NAMES,
} from './package-test-plan.ts';
import { buildIfDeclared, } from './publish-steps.ts';
import {
  readWorkspaceEntries,
  REPOSITORY_ROOT,
  type WorkspaceEntry,
} from './registry-read.ts';
import { WITHOUT_ACTIONS_ID_TOKEN, } from './without-actions-id-token.ts';

//region Testing one package before its archive is uploaded

/**
 Logger root for package test runs.
 */
const moduleLogger = tagged({ tag: 'pnpr-package-test', },);

/**
 Level the test harness writes before a line about a failed test or suite
 (`package/test-harness/core/src/it.ts`).
 */
const ERROR_LEVEL_MARKER = '[error]';

/**
 Word the test harness puts on the line of a failed test or suite.
 */
const FAILED_TEST_MARKER = '[FAIL]';

/**
 Start of the line that names the test files that exited nonzero
 (`package/monorepo-task/core-exec/src/root-unit-test-discovery.ts`).
 */
const FAILED_FILES_MARKER = 'Error: test files failed:';

/**
 Words the same program prints when its task succeeds without running one test file.
 */
const NO_TEST_FILE_MARKER = ' runs no file: ';

/**
 Warning Pants prints when `export-codegen` matches no target, after which it exits 0 having run nothing.
 */
const NOTHING_RUN_MARKER = 'No codegen files/targets matched';

/**
 Indentation of the lines a failure message quotes under its first line.
 */
const QUOTE_INDENT = '    ';

/**
 What running one task showed.
 */
export type TaskRunResult = {
  /**
   Whether the program exited 0.
   */
  readonly succeeded: boolean;
  /**
   Every line the program wrote to standard output or standard error.
   */
  readonly lines: readonly string[];
};

/**
 Error for a package whose test task failed, so its version is not uploaded.
 */
export class PackageTestsFailedError extends Error {
  /**
   Creates the error naming the failed command and every failing test its output names.

   @param command - Command that failed, as a person types it at the repository root.

   @param failing - Output lines naming failed tests and test files.

   @example
   ```ts
   throw new PackageTestsFailedError({ command: 'pants --no-pantsd export-codegen //package/example/core:test.unit', failing: [] });
   ```
   */
  constructor(
    {
      command,
      failing,
    }: {
      readonly command: string;
      readonly failing: readonly string[];
    },
  ) {
    super(
      failing.length === 0
        ? `tests failed in \`${command}\`, and its output names no failing test; read that output, which this run printed before this line`
        : `tests failed in \`${command}\`:\n${QUOTE_INDENT}${failing.join(`\n${QUOTE_INDENT}`,)}`,
    );
    this.name = 'PackageTestsFailedError';
  }
}

/**
 Error for a test command that exited 0 having run nothing, so the package does not count as tested.
 */
export class PackageTestsNotRunError extends Error {
  /**
   Creates the error naming the command.

   @param command - Command that ran nothing, as a person types it at the repository root.

   @example
   ```ts
   throw new PackageTestsNotRunError({ command: 'pants --no-pantsd export-codegen //package/example/core:test.unit' });
   ```
   */
  constructor({ command, }: { readonly command: string; },) {
    super(`\`${command}\` exited 0 having run nothing (Pants: "${NOTHING_RUN_MARKER}"), so the package is not counted as tested`,);
    this.name = 'PackageTestsNotRunError';
  }
}

/**
 Lines of a failed run that name what failed, each once: Pants prints a failed task's output twice.

 @param lines - Output of the failed run.

 @returns Failed test and suite lines of the test harness, and the line naming the failed test files.

 @example
 ```ts
 failingTestLines(['[error] [2026-12-24T00:00:00.000Z] [suite] [name] [FAIL] (1ms) Error: x']);
 ```
 */
export function failingTestLines(lines: readonly string[],): readonly string[] {
  /**
   Distinct naming lines, in output order.
   */
  const found = new Set<string>();
  for (const line of lines) {
    /**
     Position of the harness's error level, ahead of which Pants puts its own time and level.
     */
    const level = line.indexOf(ERROR_LEVEL_MARKER,);
    if ((level !== (-1)) && line.includes(FAILED_TEST_MARKER,)) {
      found.add(line.slice(level,),);
      continue;
    }
    /**
     Position of the failed-files line.
     */
    const files = line.indexOf(FAILED_FILES_MARKER,);
    if (files !== (-1))
      found.add(line.slice(files,),);
  }
  return [...found,];
}

/**
 Runs a program, writing each line it prints to standard error as it arrives, and keeps those lines.
 The child never receives GitHub's ID token request variables.

 @param program - Program to start.

 @param args - Its arguments.

 @param cwd - Directory to start it in.

 @returns Whether it exited 0, and what it printed.

 @example
 ```ts
 await runAndForward({ program: 'pants', args: ['--version'], cwd: '/repo' });
 ```
 */
export async function runAndForward(
  {
    program,
    args,
    cwd,
  }: {
    readonly program: string;
    readonly args: readonly string[];
    readonly cwd: string;
  },
): Promise<TaskRunResult> {
  /**
   Lines printed so far.
   */
  const lines: string[] = [];
  try {
    for await (const line of spawn(
      program,
      args,
      {
        cwd,
        stdin: 'ignore',
        env: WITHOUT_ACTIONS_ID_TOKEN,
      },
    )) {
      process.stderr
        .write(`${line}\n`,);
      lines.push(line,);
    }
  }
  catch (error: unknown) {
    moduleLogger.error(String(error,),);
    return {
      succeeded: false,
      lines,
    };
  }
  return {
    succeeded: true,
    lines,
  };
}

/**
 Builds the runtime dependencies a package's built files load, so its tests can import it.

 @param entry - Built workspace package.

 @param repositoryRoot - Repository root holding the packages.

 @param build - Builds one package.

 @example
 ```ts
 await buildWhatItLoads({ entry, repositoryRoot: REPOSITORY_ROOT, build: buildIfDeclared });
 ```
 */
async function buildWhatItLoads(
  {
    entry,
    repositoryRoot,
    build,
  }: {
    readonly entry: WorkspaceEntry;
    readonly repositoryRoot: string;
    readonly build: typeof buildIfDeclared;
  },
): Promise<void> {
  /**
   Workspace packages by name.
   */
  const workspace = new Map((await readWorkspaceEntries({ rootDir: repositoryRoot, },))
    .map(function toPair(candidate,) {
      return [
        candidate.name,
        candidate,
      ] as const;
    },),);
  for (const dependency of await dependenciesLoadedByBuild({
    entry,
    repositoryRoot,
    workspace,
  },)) {
    moduleLogger.info(`${entry.name}: its built files load ${dependency.name}, building that before the tests`,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- builds share the checkout and run one at a time.
    await build({ entry: dependency, },);
  }
}

/**
 Runs a package's own tests through Pants, when its `BUILD` declares a test target,
 after building the runtime dependencies its built files load.

 A package that declares none, or whose test task runs no test file,
 goes on without a test run and is named in a log line starting `untested:` after its name.

 @param entry - Workspace package about to be uploaded, already built.

 @param repositoryRoot - Repository root holding the package.

 @param run - Runs a program and reports what it printed.

 @param build - Builds a dependency the package's built files load.

 @throws {@link PackageTestsFailedError} when the test task fails.

 @throws {@link PackageTestsNotRunError} when Pants ran nothing for it.

 @throws Error when the test target is of a kind this program cannot run.

 @example
 ```ts
 await testIfDeclared({ entry });
 ```
 */
export async function testIfDeclared(
  {
    entry,
    repositoryRoot = REPOSITORY_ROOT,
    run = runAndForward,
    build = buildIfDeclared,
  }: {
    readonly entry: WorkspaceEntry;
    readonly repositoryRoot?: string;
    readonly run?: typeof runAndForward;
    readonly build?: typeof buildIfDeclared;
  },
): Promise<void> {
  /**
   Which task tests this package.
   */
  const plan = await planPackageTest({
    packageDirectory: join(
      repositoryRoot,
      entry.directory,
    ),
    directory: entry.directory,
  },);
  if (plan.kind === 'none') {
    moduleLogger.warn(`${entry.name}: untested: ${entry.directory}/BUILD declares no ${TEST_TARGET_NAMES.join(' or ',)} target, so it goes on without a test run`,);
    return;
  }
  await buildWhatItLoads({
    entry,
    repositoryRoot,
    build,
  },);
  /**
   Arguments that run the test task.
   */
  const args = [
    '--no-pantsd',
    plan.goal,
    `//${entry.directory}:${plan.target}`,
  ];
  /**
   The same as a person types it.
   */
  const command = `pants ${args.join(' ',)}`;
  moduleLogger.info(`${entry.name}: ${command}`,);
  /**
   What the run showed.
   */
  const {
    succeeded,
    lines,
  } = await run({
    program: 'pants',
    args,
    cwd: repositoryRoot,
  },);
  if (!succeeded)
    throw new PackageTestsFailedError({
      command,
      failing: failingTestLines(lines,),
    },);
  if (lines.some(function saysNothingRan(line,) {
    return line.includes(NOTHING_RUN_MARKER,);
  },))
    throw new PackageTestsNotRunError({ command, },);
  /**
   Line by which the task says it ran no test file, when it did.
   */
  const noFile = lines.find(function saysNoFile(line,) {
    return line.includes(NO_TEST_FILE_MARKER,);
  },);
  if (noFile !== undefined) {
    moduleLogger.warn(`${entry.name}: untested: its test task ran no test file, so it goes on without a test run: ${noFile}`,);
    return;
  }
  moduleLogger.info(`${entry.name}: tests passed`,);
}

//endregion Testing one package before its archive is uploaded
