/**
 Controls for the build that runs before a package's check.

 The four controls stand in for the commands, so no build runs and nothing waits: a package whose type check reads a
 file only a build writes gets that build first, in both passes, and its verdict is what the type check says after it; a
 build that fails is reported in its own words and never as a type error or as a pass; a package whose type check reads
 no built file runs no build; and a Rust check is left as it is.

 The decision they rest on is read from what a package declares and from what its own files import, so each case below
 carries a `package.json` and a source file rather than a list of package names.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  buildTaskOf,
  builtFileReadBy,
  type CheckResult,
  checksFromTasks,
  checksWithBuilds,
  type CommandRunner,
  compareChecks,
  dailyUpdateGroups,
  errorOf,
  firstErrorOf,
  type ListedTask,
  NO_BUILD_TASK,
  NO_BUILT_FILE,
  NO_ERROR_IN_OUTPUT,
  type PackageCheck,
  type PackageSources,
  renderIssue,
  reproduceCombinedCommand,
  runCheckBounded,
  runOneCheck,
  runUpdateWithChecks,
  TYPESCRIPT_CHECK_TIMEOUT_MS,
} from '../dist/final/node/testing-build.mjs';
import {
  FIXTURE_GLOBAL_LOCK,
  FIXTURE_REPOSITORY,
  type FixtureOptions,
  fixture,
  PASSES,
} from './daily-update-checks-fixture.ts';

/**
 Name of the combined build-and-type-check task the package declares.
 */
const COMBINED_TASK_NAME = 'buildAndLint:types';

//region Stand-ins for the commands

/**
 How a stand-in answers one command line.
 */
type StandInAnswer = {
  /**
   Exit status.
   */
  readonly exitCode: number;
  /**
   Whether the command was stopped at its bound.
   */
  readonly timedOut?: boolean;
  /**
   Output the command printed.
   */
  readonly output?: string;
};

/**
 One command line a stand-in was asked to run, with the bound it was given.
 */
type RanCommand = {
  /**
   The command line.
   */
  readonly command: string;
  /**
   The bound it was given, in milliseconds.
   */
  readonly timeoutMs: number;
};

/**
 A stand-in for the commands one check runs: it records each command line with its bound and answers from the caller's
 own script, so no build runs and nothing waits.

 @param answerOf - what the stand-in answers for one command line

 @returns the runner, and the commands it was given in order

 @example
 ```ts
 const { runCommand, ran, } = standInCommands(() => ({ exitCode: 0, }),);
 ```
 */
function standInCommands(answerOf: (command: string,) => StandInAnswer,): {
  readonly ran: RanCommand[];
  readonly runCommand: CommandRunner;
} {
  /**
   Every command line it was asked to run.
   */
  const ran: RanCommand[] = [];
  return {
    ran,
    runCommand: async function answer(request,) {
      ran.push({
        command: request.command,
        timeoutMs: request.timeoutMs,
      },);
      /**
       What the script says about this command.
       */
      const scriptedAnswer = answerOf(request.command,);
      /**
       The error its output starts, read the way the check's own reader reads it.
       */
      const found = firstErrorOf(scriptedAnswer.output ?? '',);
      return {
        exitCode: scriptedAnswer.exitCode,
        timedOut: scriptedAnswer.timedOut ?? false,
        seconds: 1,
        ...found === NO_ERROR_IN_OUTPUT ? {} : { firstError: found, },
      };
    },
  };
}

/**
 The command line a task of one package runs, as a person types it at the repository root.

 @param packageDirectory - repository-relative package directory

 @param task - the task

 @returns the command line

 @example
 ```ts
 const command = taskCommandLine({ packageDirectory: 'package/a/b', task: 'lint:types', },);
 ```
 */
function taskCommandLine({
  packageDirectory,
  task,
}: {
  readonly packageDirectory: string;
  readonly task: string;
},): string {
  return `pants --no-pantsd export-codegen //${packageDirectory}:${task.replaceAll(':', '.')}`;
}

/**
 The command lines an issue's "Reproduce" section shows, in the order it shows them.

 @param body - the issue's body

 @returns the lines of its `sh` fence, and every line of a later one

 @example
 ```ts
 reproduceCommands('```sh\npants --no-pantsd export-codegen //package/a/b:build\n```',); // ['pants --no-pantsd export-codegen //package/a/b:build']
 ```
 */
function reproduceCommands(body: string,): readonly string[] {
  /**
   The fence's lines read so far.
   */
  const commands: string[] = [];
  /**
   Whether the reading stands inside a fence.
   */
  let inside = false;
  for (const line of body.split('\n',)) {
    if (line === '```sh') {
      inside = true;
      continue;
    }
    if (!inside)
      continue;
    if (line === '```') {
      inside = false;
      continue;
    }
    commands.push(line,);
  }
  return commands;
}

/**
 Running one check through the real command runner over a stand-in for its commands.

 @param runCommand - the stand-in

 @returns the effect the check pass calls for one check

 @example
 ```ts
 const runCheck = checkOverStandIn(runCommand,);
 ```
 */
function checkOverStandIn(runCommand: CommandRunner,): (check: PackageCheck,) => ReturnType<typeof runCheckBounded> {
  return function runOverStandIn(check,) {
    return runCheckBounded({
      repository: FIXTURE_REPOSITORY,
      check,
      environment: {},
      runCommand,
    },);
  };
}

//endregion Stand-ins for the commands

//region The texts a package declares and imports

/**
 A declaration whose own name is answered with a built file.
 */
const DECLARATION_WITH_BUILT_EXPORTS = JSON.stringify({
  name: '@fixture/built',
  exports: { '.': { import: './dist/final/node/index.mjs', }, },
},);

/**
 A declaration whose own name is answered with source, and whose built file is reachable only by its relative path.
 */
const DECLARATION_WITH_SOURCE_EXPORTS = JSON.stringify({
  name: '@fixture/source',
  exports: {
    '.': { import: './dist/final/node/index.mjs', },
    './ts': './src/index.ts',
  },
},);

/**
 A source file that imports the package's own built file through a relative path.
 */
const SOURCE_IMPORTING_BUILT_PATH = "import { thing, } from '../dist/final/node/index.mjs';\n";

/**
 A source file that imports the package by its own name, which resolves through `exports`.
 */
const SOURCE_IMPORTING_OWN_NAME = "import { thing, } from '@fixture/source';\n";

/**
 A source file that imports the package's source subpath, which `exports` answers with source.
 */
const SOURCE_IMPORTING_SOURCE_SUBPATH = "import { thing, } from '@fixture/source/ts';\n";

/**
 The lock before the update, which the fixture's update moves.
 */
const LOCK_BEFORE = '{"tools":{"rust":{"request":"rust@nightly","version":"nightly-2026-12-01"}}}';

/**
 The lock after the update.
 */
const LOCK_AFTER = '{"tools":{"rust":{"request":"rust@nightly","version":"nightly-2026-12-02"}}}';

/**
 The tracked files of a package whose check reads a built file: its declaration, and a source file importing `dist/`.
 */
const BUILT_READING_PACKAGE: Readonly<Record<string, string>> = {
  'package/a/b/package.json': DECLARATION_WITH_BUILT_EXPORTS,
  'package/a/b/src/thing.unit.test.ts': SOURCE_IMPORTING_BUILT_PATH,
};

/**
 The tracked files of a package whose check reads no built file: every file imports the source subpath.
 */
const SOURCE_ONLY_PACKAGE: Readonly<Record<string, string>> = {
  'package/c/d/package.json': DECLARATION_WITH_SOURCE_EXPORTS,
  'package/c/d/src/thing.unit.test.ts': SOURCE_IMPORTING_SOURCE_SUBPATH,
};

/**
 The declaration and files of that package, in the shape the decision reads.
 */
const SOURCE_ONLY_SOURCES: PackageSources = {
  declaration: DECLARATION_WITH_SOURCE_EXPORTS,
  sources: [{ path: 'package/c/d/src/thing.unit.test.ts', text: SOURCE_IMPORTING_SOURCE_SUBPATH, },],
};

/**
 The tasks a package publishes beside its check, which say which build writes what its check reads.
 */
const PACKAGE_TASKS: Readonly<Record<string, string>> = {
  '//package/a/b:build': "runWorkspaceNode('package/a/b', 'build', [])",
  '//package/a/b:test': "runWorkspaceNode('package/a/b', 'test', [])",
  '//package/c/d:build': "runWorkspaceNode('package/c/d', 'build', [])",
};

/**
 The same package's tasks when it also declares the combined task the root template names, which runs its build and then
 its type check itself.
 */
const PACKAGE_TASKS_WITH_COMBINED: Readonly<Record<string, string>> = {
  ...PACKAGE_TASKS,
  [`//package/a/b:${COMBINED_TASK_NAME}`]: "runWorkspaceNode('package/a/b', 'buildAndLint', [])",
};

/**
 The edit the fixture's update makes, so that the second pass over the checks runs.
 */
const MOVES_THE_LOCK: Readonly<Record<string, string>> = { 'chromapm.lock.json': LOCK_AFTER, };

//endregion The texts a package declares and imports

//region One check over a package, as the effects discover it

/**
 The checks a fixture's task listing discovers, each with the build it needs.

 @param options - the fixture options

 @returns the checks, the listing, and the effects they were discovered through

 @example
 ```ts
 const { checks, tasks, checkEffects, } = await discoveredChecks(options,);
 ```
 */
async function discoveredChecks(options: FixtureOptions,): Promise<{
  readonly checks: readonly PackageCheck[];
  readonly tasks: readonly ListedTask[];
  readonly checkEffects: ReturnType<typeof fixture>['checkEffects'];
}> {
  const { checkEffects, } = fixture(options,);
  /**
   Every task of every package.
   */
  const tasks = await checkEffects.listTasks();
  return {
    checks: await checksWithBuilds({
      checks: checksFromTasks({ tasks, },),
      tasks,
      checkEffects,
    },),
    tasks,
    checkEffects,
  };
}

/**
 A check of one package, failing the test when the listing discovered none.

 @param options - the discovered checks and the package's directory

 @param options.checks - the discovered checks

 @param options.packageDirectory - repository-relative package directory

 @returns the check

 @example
 ```ts
 const check = onlyCheckOf({ checks, packageDirectory: 'package/a/b', },);
 ```
 */
function onlyCheckOf({
  checks,
  packageDirectory,
}: {
  readonly checks: readonly PackageCheck[];
  readonly packageDirectory: string;
},): PackageCheck {
  const check = checks.find((candidate,) => candidate.package === packageDirectory,);
  if (check === undefined)
    throw new Error(`the listing discovered no check of ${packageDirectory}`,);
  return check;
}

//endregion One check over a package, as the effects discover it

await describe({
  name: '',
  children: [
    //region The decision, from what a package declares and imports

    describe({
      name: builtFileReadBy.name,
      children: [
        it({
          name: 'names the file that imports a relative `dist/` path, which only a build of the package writes',
          fn: async () => {
            expect(builtFileReadBy({
              declaration: DECLARATION_WITH_SOURCE_EXPORTS,
              sources: [{ path: 'src/thing.unit.test.ts', text: SOURCE_IMPORTING_BUILT_PATH, },],
            },),).toBe(
              'src/thing.unit.test.ts imports ../dist/final/node/index.mjs, which only a build of the package writes',
            );
          },
        },),
        it({
          name: 'names the own-name import whose `exports` answer a built file',
          fn: async () => {
            expect(builtFileReadBy({
              declaration: DECLARATION_WITH_SOURCE_EXPORTS,
              sources: [{ path: 'src/thing.unit.test.ts', text: SOURCE_IMPORTING_OWN_NAME, },],
            },),).toBe(
              "src/thing.unit.test.ts imports @fixture/source, which the package's own exports answer with a file only a build writes",
            );
          },
        },),
        it({
          name: 'answers nothing for a `/ts` import, which `exports` answer with source',
          fn: async () => {
            expect(builtFileReadBy(SOURCE_ONLY_SOURCES,),).toBe(NO_BUILT_FILE,);
          },
        },),
        it({
          name: 'answers nothing for a declaration that does not parse, so no import resolves through it',
          fn: async () => {
            expect(builtFileReadBy({
              declaration: '{',
              sources: [{ path: 'src/a.ts', text: SOURCE_IMPORTING_OWN_NAME, },],
            },),).toBe(NO_BUILT_FILE,);
          },
        },),
      ],
    },),
    describe({
      name: buildTaskOf.name,
      children: [
        it({
          name: 'takes the build task the package\'s own test task runs first',
          fn: async () => {
            expect(buildTaskOf({
              package: 'package/a/b',
              tasks: new Map([
                ['//package/a/b:build', { name: '//package/a/b:build', command: 'x', dependencies: [], },],
                ['//package/a/b:build:js', { name: '//package/a/b:build:js', command: 'x', dependencies: [], },],
                ['//package/a/b:test', {
                  name: '//package/a/b:test',
                  command: '',
                  dependencies: ['//package/a/b:build:js',],
                },],
              ],),
            },),).toBe('build:js',);
          },
        },),
        it({
          name: 'falls back to the package\'s own build task, and to no task for a package that has none',
          fn: async () => {
            expect(buildTaskOf({
              package: 'package/a/b',
              tasks: new Map([
                ['//package/a/b:build', { name: '//package/a/b:build', command: 'x', dependencies: [], },],
              ],),
            },),).toBe('build',);
            expect(buildTaskOf({
              package: 'package/c/d',
              tasks: new Map([
                ['//package/c/d:test', {
                  name: '//package/c/d:test',
                  command: '',
                  dependencies: [],
                },],
              ],),
            },),).toBe(NO_BUILD_TASK,);
          },
        },),
      ],
    },),
    describe({
      name: checksWithBuilds.name,
      children: [
        it({
          name: 'gives the build to the TypeScript check whose package reads a built file, and to no other check',
          fn: async () => {
            const { checks, } = await discoveredChecks({
              tracked: {
                ...BUILT_READING_PACKAGE,
                ...SOURCE_ONLY_PACKAGE,
                'package/e/f/package.json': DECLARATION_WITH_BUILT_EXPORTS,
                'package/e/f/src/a.unit.test.ts': SOURCE_IMPORTING_BUILT_PATH,
              },
              checks: {
                '//package/a/b:lint:types': { before: PASSES, after: PASSES, },
                '//package/c/d:lint:types': { before: PASSES, after: PASSES, },
                '//package/e/f:lint:clippy': { before: PASSES, after: PASSES, },
              },
              commands: {
                ...PACKAGE_TASKS,
                '//package/e/f:build': "runWorkspaceNode('package/e/f', 'build', [])",
              },
            },);
            expect(onlyCheckOf({ checks, packageDirectory: 'package/a/b', },).build,).toEqual({
              task: 'build',
              reason:
                'package/a/b/src/thing.unit.test.ts imports ../dist/final/node/index.mjs, which only a build of the package writes',
            },);
            expect(onlyCheckOf({ checks, packageDirectory: 'package/c/d', },).build,).toBeUndefined();
            expect(onlyCheckOf({ checks, packageDirectory: 'package/e/f', },).build,).toBeUndefined();
          },
        },),
      ],
    },),

    //endregion The decision, from what a package declares and imports

    //region The four controls

    describe({
      name: 'a check whose package reads a built file',
      children: [
        it({
          name: 'runs the build before the check in both passes, inside the check\'s own bound',
          fn: async () => {
            /**
             How many type checks have started, so the first pass fails and the second passes.
             */
            let typeChecksStarted = 0;
            const { ran, runCommand, } = standInCommands((command,) => {
              if (command === taskCommandLine({ packageDirectory: 'package/a/b', task: 'build', },))
                return { exitCode: 0, };
              typeChecksStarted += 1;
              return typeChecksStarted === 1
                ? { exitCode: 1, output: "error TS2307: Cannot find module '../dist/final/node/index.mjs'.", }
                : { exitCode: 0, };
            },);
            const { effects, checkEffects, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, ...BUILT_READING_PACKAGE, },
              checks: { '//package/a/b:lint:types': { before: PASSES, after: PASSES, }, },
              commands: PACKAGE_TASKS,
              edits: { 'pants --no-pantsd export-codegen //:chromapm.update': MOVES_THE_LOCK, },
              runCheck: checkOverStandIn(runCommand,),
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(ran.map((entry,) => entry.command,),).toEqual([
              'pants --no-pantsd export-codegen //package/a/b:build',
              'pants --no-pantsd export-codegen //package/a/b:lint.types',
              'pants --no-pantsd export-codegen //package/a/b:build',
              'pants --no-pantsd export-codegen //package/a/b:lint.types',
            ],);
            // The build is given the check's own bound in both passes; the check then gets what is left of it.
            expect(ran[0]?.timeoutMs,).toBe(TYPESCRIPT_CHECK_TIMEOUT_MS,);
            expect(ran[2]?.timeoutMs,).toBe(TYPESCRIPT_CHECK_TIMEOUT_MS,);
            expect(ran[1]?.timeoutMs,).toBeGreaterThan(0,);
            expect(ran[1]?.timeoutMs,).toBeLessThanOrEqual(TYPESCRIPT_CHECK_TIMEOUT_MS,);
            // The verdict is the type check's: it failed before the update and passes after it.
            expect(result.checks.recovered.map((entry,) => entry.check.package,),).toEqual(['package/a/b',],);
            expect(result.checks.recovered[0]?.after.status,).toBe('passed',);
            expect(result.checks.recovered[0]?.after.build?.outcome,).toBe('built',);
          },
        },),
        it({
          name: 'says a build that failed in the build\'s own words, and never as a type error or as a pass',
          fn: async () => {
            /**
             The build's error, as the build itself prints it.
             */
            const buildOutput =
              "error TS5083: Cannot read file '/repo/package/a/b/tsconfig.json'.";
            const { ran, runCommand, } = standInCommands((command,) => command
              === taskCommandLine({ packageDirectory: 'package/a/b', task: 'build', },)
              ? { exitCode: 1, output: buildOutput, }
              : { exitCode: 0, },);
            const { checks, checkEffects, } = await discoveredChecks({
              tracked: BUILT_READING_PACKAGE,
              checks: { '//package/a/b:lint:types': { before: PASSES, after: PASSES, }, },
              commands: PACKAGE_TASKS,
            },);
            /**
             The check, as the listing discovered it.
             */
            const check = onlyCheckOf({ checks, packageDirectory: 'package/a/b', },);
            /**
             The journal lines the check wrote.
             */
            const journal: string[] = [];
            const result = await runOneCheck({
              effects: {
                ...checkEffects,
                runCheck: checkOverStandIn(runCommand,),
              },
              check,
              deadlineAt: 1_000_000,
              log: function keep(line,) {
                journal.push(line,);
              },
            },);
            expect(result.status,).toBe('build-failed',);
            expect(result.build?.outcome,).toBe('failed',);
            // The type check never ran behind the failed build.
            expect(ran.map((entry,) => entry.command,),).toEqual(['pants --no-pantsd export-codegen //package/a/b:build',],);
            expect(journal,).toContain('the build failed in 1 s: pants --no-pantsd export-codegen //package/a/b:build (TS5083)',);
            expect(result.firstError?.excerpt,).toBe(buildOutput,);
            // Read against a passing first pass, the failure is the build's, in its own words.
            const [comparison,] = compareChecks({
              before: [{ check, status: 'passed', seconds: 1, } satisfies CheckResult,],
              after: [result,],
            },);
            expect(comparison?.verdict,).toBe('newly-red',);
            expect(comparison?.reason,).toBe('passed before the update and cannot be built after it',);
            expect(renderIssue({
              check,
              firstError: errorOf(result,),
              updateCommits: [],
              baselineCommit: 'c0',
              moves: [],
              buildFailed: result.status === 'build-failed',
            },).title,).toBe(
              'package/a/b: the build before lint:types fails after the daily update (TS5083)',
            );
          },
        },),
      ],
    },),
    describe({
      name: 'a check whose package reads no built file',
      children: [
        it({
          name: 'runs no build, in either pass',
          fn: async () => {
            const { ran, runCommand, } = standInCommands(() => ({ exitCode: 0, }),);
            const { effects, checkEffects, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, ...SOURCE_ONLY_PACKAGE, },
              checks: { '//package/c/d:lint:types': { before: PASSES, after: PASSES, }, },
              commands: PACKAGE_TASKS,
              edits: { 'pants --no-pantsd export-codegen //:chromapm.update': MOVES_THE_LOCK, },
              runCheck: checkOverStandIn(runCommand,),
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(ran.map((entry,) => entry.command,),).toEqual([
              'pants --no-pantsd export-codegen //package/c/d:lint.types',
              'pants --no-pantsd export-codegen //package/c/d:lint.types',
            ],);
            expect(result.checks.comparisons.map((entry,) => entry.verdict,),).toEqual(['still-green',],);
          },
        },),
      ],
    },),
    describe({
      name: 'a check whose package declares the combined task',
      children: [
        it({
          name: "runs the package's own combined task, once, for a check the update decided needs a build",
          fn: async () => {
            /**
             How many combined runs have started, so the first pass fails and the second passes.
             */
            let combinedRunsStarted = 0;
            /**
             The command the package's combined task is typed as at the repository root.
             */
            const combined = taskCommandLine({
              packageDirectory: 'package/a/b',
              task: COMBINED_TASK_NAME,
            },);
            const { ran, runCommand, } = standInCommands((command,) => {
              if (command !== combined)
                return { exitCode: 0, };
              combinedRunsStarted += 1;
              return combinedRunsStarted === 1
                ? { exitCode: 1, output: "error TS2307: Cannot find module '../dist/final/node/index.mjs'.", }
                : { exitCode: 0, };
            },);
            const { effects, checkEffects, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, ...BUILT_READING_PACKAGE, },
              checks: { '//package/a/b:lint:types': { before: PASSES, after: PASSES, }, },
              commands: PACKAGE_TASKS_WITH_COMBINED,
              edits: { 'pants --no-pantsd export-codegen //:chromapm.update': MOVES_THE_LOCK, },
              runCheck: checkOverStandIn(runCommand,),
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            // One command per pass: the package's own combined task, and never the build and the check apart.
            expect(ran.map((entry,) => entry.command,),).toEqual([combined, combined,],);
            // The one command is given the check's own bound in both passes.
            expect(ran[0]?.timeoutMs,).toBe(TYPESCRIPT_CHECK_TIMEOUT_MS,);
            expect(ran[1]?.timeoutMs,).toBe(TYPESCRIPT_CHECK_TIMEOUT_MS,);
            // The verdict is the combined task's: it failed before the update and passes after it.
            expect(result.checks.recovered.map((entry,) => entry.check.package,),).toEqual(['package/a/b',],);
            expect(result.checks.recovered[0]?.after.status,).toBe('passed',);
            expect(result.checks.recovered[0]?.after.build,).toBeUndefined();
          },
        },),
        it({
          name: 'reads a combined task that fails as a failure of the check, never as a pass and never as a type error of the package',
          fn: async () => {
            /**
             The error the combined task printed, which is the only thing that says what stopped working.
             */
            const combinedOutput = "error TS2307: Cannot find module '../dist/final/node/index.mjs'.";
            /**
             The command the package's combined task is typed as at the repository root.
             */
            const combined = taskCommandLine({
              packageDirectory: 'package/a/b',
              task: COMBINED_TASK_NAME,
            },);
            const { ran, runCommand, } = standInCommands((command,) => command === combined
              ? { exitCode: 1, output: combinedOutput, }
              : { exitCode: 0, },);
            const { checks, checkEffects, } = await discoveredChecks({
              tracked: BUILT_READING_PACKAGE,
              checks: { '//package/a/b:lint:types': { before: PASSES, after: PASSES, }, },
              commands: PACKAGE_TASKS_WITH_COMBINED,
            },);
            /**
             The check, as the listing discovered it: it names the combined task the update runs.
             */
            const check = onlyCheckOf({ checks, packageDirectory: 'package/a/b', },);
            /**
             The journal lines the check wrote.
             */
            const journal: string[] = [];
            const result = await runOneCheck({
              effects: {
                ...checkEffects,
                runCheck: checkOverStandIn(runCommand,),
              },
              check,
              deadlineAt: 1_000_000,
              log: function keep(line,) {
                journal.push(line,);
              },
            },);
            /**
             The command the check names for the one task the update runs, which is the same line a person types.
             */
            const named = reproduceCombinedCommand(check,);
            expect(named,).toBe(combined,);
            // A nonzero exit of one command is a failure of the check: it is never a pass, and one command cannot say
            // which of the two steps inside it failed.
            expect(result.status,).toBe('failed',);
            expect(result.status,).not.toBe('build-failed',);
            expect(result.build,).toBeUndefined();
            expect(result.firstError?.code,).toBe('TS2307',);
            expect(result.firstError?.excerpt,).toBe(combinedOutput,);
            expect(ran.map((entry,) => entry.command,),).toEqual([named,],);
            // The check is named on one line of the journal, and the one command that ran on a line of its own.
            expect(journal,).toContain(`check failed in ${result.seconds} s: package/a/b lint:types (TS2307)`,);
            expect(journal,).toContain(`the combined task failed in ${result.seconds} s: ${named} (TS2307)`,);
            /**
             The issue the failure opens.
             */
            const issue = renderIssue({
              check,
              firstError: errorOf(result,),
              updateCommits: [],
              baselineCommit: 'c0',
              moves: [],
              buildFailed: result.status === 'build-failed',
            },);
            expect(issue.title,).toBe('package/a/b: lint:types fails after the daily update (TS2307)',);
            // One command reproduces what failed: the one the update ran, which builds and then checks.
            expect(reproduceCommands(issue.body,),).toEqual([combined,],);
            expect(issue.comment,).toContain(`Reproduce: \`${combined}\``,);
          },
        },),
      ],
    },),
    describe({
      name: 'a package that has a build and declares no combined task',
      children: [
        it({
          name: 'keeps the two commands, the build and then the check, in both passes',
          fn: async () => {
            const { ran, runCommand, } = standInCommands(() => ({ exitCode: 0, }),);
            const { effects, checkEffects, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, ...BUILT_READING_PACKAGE, },
              checks: { '//package/a/b:lint:types': { before: PASSES, after: PASSES, }, },
              commands: PACKAGE_TASKS,
              edits: { 'pants --no-pantsd export-codegen //:chromapm.update': MOVES_THE_LOCK, },
              runCheck: checkOverStandIn(runCommand,),
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(ran.map((entry,) => entry.command,),).toEqual([
              'pants --no-pantsd export-codegen //package/a/b:build',
              'pants --no-pantsd export-codegen //package/a/b:lint.types',
              'pants --no-pantsd export-codegen //package/a/b:build',
              'pants --no-pantsd export-codegen //package/a/b:lint.types',
            ],);
            expect(result.checks.comparisons.map((entry,) => entry.verdict,),).toEqual(['still-green',],);
          },
        },),
      ],
    },),
    describe({
      name: 'a Rust check',
      children: [
        it({
          name: 'is untouched, though its package reads a built file and has a build task',
          fn: async () => {
            const { checks, } = await discoveredChecks({
              tracked: {
                'package/g/h/package.json': DECLARATION_WITH_BUILT_EXPORTS,
                'package/g/h/src/a.unit.test.ts': SOURCE_IMPORTING_BUILT_PATH,
              },
              checks: { '//package/g/h:lint:clippy': { before: PASSES, after: PASSES, }, },
              commands: {
                '//package/g/h:build': "runWorkspaceNode('package/g/h', 'build', [])",
                '//package/g/h:lint:clippy': 'cargo clippy --all-targets',
              },
            },);
            /**
             The Rust check, as the listing discovered it.
             */
            const check = onlyCheckOf({ checks, packageDirectory: 'package/g/h', },);
            expect(check.kind,).toBe('rust',);
            expect(check.build,).toBeUndefined();
            const { ran, runCommand, } = standInCommands(() => ({ exitCode: 0, }),);
            await runCheckBounded({
              repository: FIXTURE_REPOSITORY,
              check,
              environment: {},
              runCommand,
            },);
            expect(ran.map((entry,) => entry.command,),).toEqual(['pants --no-pantsd export-codegen //package/g/h:lint.clippy',],);
          },
        },),
      ],
    },),

    //endregion The controls
  ],
},);
