/**
 The package tests check of `.github/workflows/push-checks.yml`: each package of a shard is built as far as its tests
 import built output, and its `test.unit` target is run once.

 A package that is red at the end of a run is named in the run's last lines and carried in the state token the record step
 takes, so the next push looks at it again even when it changed nothing. A package the run had no time left to start is
 carried the same way: it was not looked at, which is neither a pass nor a finding of the package.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { oxlintBuildNeeds, } from './ci-push-checks-oxlint-build-needs.ts';
import {
  runBuildTask,
  type OxlintProgramAnswer,
  type OxlintTaskRunner,
} from './ci-push-checks-oxlint-program.ts';
import {
  buildLayoutOf,
  type PackageNeedsReader,
} from './ci-push-checks-package-tests-builds.ts';
import {
  failingLinesOf,
  redReasonOf,
  runPackageTest,
  type PackageTestRunner,
} from './ci-push-checks-package-tests-task.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';
import {
  say,
  sayOnStandardError,
} from './github-actions-step-support.ts';

//region Constants

/**
 How many milliseconds one second holds.
 */
const MILLISECONDS_PER_SECOND = 1_000;

//endregion Constants

//region What a run answers

/**
 What became of one package of a shard.
 */
export type PackageTestOutcome = {
  /**
   The package folder.
   */
  readonly folder: string;
  /**
   Whether its tests passed, failed, or were never run.
   */
  readonly verdict: 'passed' | 'failed' | 'not-looked-at';
  /**
   Why it is red, or an empty string for a pass.
   */
  readonly reason: string;
  /**
   The lines of its output that say what failed.
   */
  readonly failingLines: readonly string[];
  /**
   How long its builds and tests took, in milliseconds.
   */
  readonly milliseconds: number;
};

//endregion What a run answers

//region Testing the packages of one shard

/**
 Why one package's tests cannot run after one of its builds.
 */
type BuildRefusal = {
  /**
   Whether the build failed or could not be done here at all.
   */
  readonly verdict: 'failed' | 'not-looked-at';
  /**
   Why, in words a reader acts on.
   */
  readonly reason: string;
  /**
   What the build printed.
   */
  readonly output: string;
};

/**
 Whether one build keeps a package's tests from running.

 @param built - what building the folder left

 @param owner - the package whose tests need the build

 @param folder - the folder that was built

 @returns why the tests cannot run, or nothing

 @example
 ```ts
 buildRefusalOf({ built: { status: 1, stdout: '' }, owner: 'package/a/core', folder: 'package/a/core' });
 ```
 */
function buildRefusalOf({
  built,
  owner,
  folder,
}: {
  readonly built: OxlintProgramAnswer;
  readonly owner: string;
  readonly folder: string;
},): Absence<BuildRefusal> {
  /**
   What the folder is to the package under test.
   */
  const named = folder === owner ? 'it' : `its imported dependency ${folder}`;
  if (built.unavailable !== undefined) {
    return present({
      verdict: 'not-looked-at',
      reason: `${named} cannot be built here: ${built.unavailable}`,
      output: built.stdout,
    },);
  }
  if (built.status === 0) return NOTHING_FOUND;
  return present({
    verdict: 'failed',
    reason: `${named} failed its build with exit status ${String(built.status,)}`,
    output: built.stdout,
  },);
}

/**
 What every package of one shard is tested with.
 */
type ShardTools = {
  /**
   The checkout root.
   */
  readonly cwd: string;
  /**
   Reads what a package's imports need.
   */
  readonly needsOf: PackageNeedsReader;
  /**
   Builds one folder, once a run however many packages import it.
   */
  readonly build: (folder: string,) => Promise<OxlintProgramAnswer>;
  /**
   Runs one package's unit test task.
   */
  readonly runTest: PackageTestRunner;
  /**
   Where the step's lines go.
   */
  readonly print: (line: string,) => void;
};

/**
 Builds what one package needs and runs its tests.

 @param folder - the package

 @param tools - what the shard tests with

 @returns what became of it, without the time it took

 @example
 ```ts
 await outcomeOf({ folder: 'package/a/core', tools });
 ```
 */
async function outcomeOf({
  folder,
  tools,
}: {
  readonly folder: string;
  readonly tools: ShardTools;
},): Promise<Omit<PackageTestOutcome, 'milliseconds'>> {
  /**
   The builds this package's tests need, in order.
   */
  const layout = await buildLayoutOf({
    folder,
    cwd: tools.cwd,
    needsOf: tools.needsOf,
  },);
  /* oxlint-disable eslint/no-await-in-loop -- a build may import the one before it, so they run in order. */
  for (const buildFolder of layout) {
    /**
     Why the tests cannot run, when this build says so.
     */
    const refusal = buildRefusalOf({
      built: await tools.build(buildFolder,),
      owner: folder,
      folder: buildFolder,
    },);
    if (!refusal.present) continue;
    /**
     The refusal's own words, and what the build printed.
     */
    const {
      verdict,
      reason,
      output,
    } = refusal.value;
    if (output !== '') tools.print(output.trimEnd(),);
    return {
      folder,
      verdict,
      reason,
      failingLines: failingLinesOf({ output, },),
    };
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   What the test task left.
   */
  const run = await tools.runTest({
    folder,
    cwd: tools.cwd,
  },);
  /**
   Why the run is red, or nothing.
   */
  const reason = redReasonOf({ run, },);
  return {
    folder,
    verdict: reason === '' ? 'passed' : 'failed',
    reason,
    failingLines: reason === '' ? [] : failingLinesOf({ output: run.output, },),
  };
}

/**
 Builds and tests each package of one shard, one after another.

 @param folders - the shard's package folders, in the order they run

 @param cwd - the checkout root

 @param deadline - the moment after which no further package starts, in milliseconds since the epoch

 @param now - reads the moment

 @param needsOf - reads what a package's imports need

 @param runBuild - builds one package

 @param runTest - runs one package's unit test task

 @param print - where the step's lines go

 @param printError - where the step's error lines go

 @returns what became of each package

 @example
 ```ts
 await testPackages({ folders: ['package/or-throw/core'], cwd: process.cwd() });
 ```
 */
export async function testPackages({
  folders,
  cwd,
  deadline = Number.POSITIVE_INFINITY,
  now = Date.now,
  needsOf = oxlintBuildNeeds,
  runBuild = runBuildTask,
  runTest = runPackageTest,
  print = say,
  printError = sayOnStandardError,
}: {
  readonly folders: readonly string[];
  readonly cwd: string;
  readonly deadline?: number;
  readonly now?: () => number;
  readonly needsOf?: PackageNeedsReader;
  readonly runBuild?: OxlintTaskRunner;
  readonly runTest?: PackageTestRunner;
  readonly print?: (line: string,) => void;
  readonly printError?: (line: string,) => void;
},): Promise<readonly PackageTestOutcome[]> {
  /**
   Build results of this run, so a package two others import is built once.
   */
  const builds = new Map<string, Promise<OxlintProgramAnswer>>();
  /**
   What this shard tests with.
   */
  const tools: ShardTools = {
    cwd,
    needsOf,
    runTest,
    print,
    build: function buildOnce(folder: string,): Promise<OxlintProgramAnswer> {
      /**
       The build an earlier package already asked for, which this one reuses.
       */
      const held = builds.get(folder,);
      if (held !== undefined) return held;
      /**
       This folder's own build.
       */
      const built = runBuild({
        folder,
        cwd,
      },);
      builds.set(
        folder,
        built,
      );
      return built;
    },
  };
  /**
   What became of each package.
   */
  const outcomes: PackageTestOutcome[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- the packages share the checkout's build outputs, so they are tested one after another. */
  for (const [at, folder,] of folders.entries()) {
    if (now() >= deadline) {
      /**
       Why a package the leg had no time left for is red.
       */
      const reason = 'the shard\'s time ran out before it started';
      printError(`::error::${folder} was not looked at: ${reason}`,);
      outcomes.push({
        folder,
        verdict: 'not-looked-at',
        reason,
        failingLines: [],
        milliseconds: 0,
      },);
      continue;
    }
    /**
     When this package started.
     */
    const startedAt = now();
    print(`::group::${folder}: test.unit (${String(at + 1,)} of ${String(folders.length,)})`,);
    /**
     What became of the package.
     */
    const outcome = await outcomeOf({
      folder,
      tools,
    },);
    print('::endgroup::',);
    /**
     How long it took.
     */
    const milliseconds = now() - startedAt;
    /**
     The time in seconds, for the run's line.
     */
    const seconds = (milliseconds / MILLISECONDS_PER_SECOND).toFixed(1,);
    print(`package-time ${folder} ${String(milliseconds,)}`,);
    if (outcome.verdict === 'passed') print(`Passed ${folder} in ${seconds} s`,);
    else printError(`::error::${folder} is red: ${outcome.reason} (after ${seconds} s)`,);
    outcomes.push({
      ...outcome,
      milliseconds,
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return outcomes;
}

/**
 The run's last lines: how many packages passed, and each red one with why and the lines that say what failed.

 @param outcomes - what became of each package

 @returns the lines

 @example
 ```ts
 summaryLinesOf({ outcomes: [] }); // ['0 package(s) passed, 0 red']
 ```
 */
export function summaryLinesOf({ outcomes, }: { readonly outcomes: readonly PackageTestOutcome[]; },): readonly string[] {
  /**
   The packages that are red.
   */
  const red = outcomes.filter(function isRed(outcome: PackageTestOutcome,): boolean {
    return outcome.verdict !== 'passed';
  },);
  return [
    `${String(outcomes.length - red.length,)} package(s) passed, ${String(red.length,)} red`,
    ...red.flatMap(function linesOf(outcome: PackageTestOutcome,): readonly string[] {
      return [
        `red ${outcome.folder}: ${outcome.reason}`,
        ...outcome.failingLines
          .map(function indented(line: string,): string {
            return `    ${line}`;
          },),
      ];
    },),
  ];
}

//endregion Testing the packages of one shard
