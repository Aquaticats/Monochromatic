/**
 One package of a shard: the tasks and images its needs name, the builds before its tests, and its `test.unit` target,
 judged.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { OxlintProgramAnswer, } from './ci-push-checks-oxlint-program.ts';
import { textIfPresent, } from './ci-push-checks-oxlint-workspace-packages.ts';
import {
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import {
  buildLayoutOf,
  type PackageNeedsReader,
} from './ci-push-checks-package-tests-builds.ts';
import type { NeededStep, } from './ci-push-checks-package-tests-runner-needs.ts';
import {
  failingLinesOf,
  redReasonOf,
  type PackageTestRun,
  type PackageTestRunner,
} from './ci-push-checks-package-tests-task.ts';
import { join, } from 'node:path';

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region What a package's run answers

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

//endregion What a package's run answers

//region What a package is run with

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
 Whether one step before a package's tests keeps them from running.

 @param built - what the step left

 @param named - what was built or run, as the package under test would call it

 @returns why the tests cannot run, or nothing

 @example
 ```ts
 buildRefusalOf({ built: { status: 1, stdout: '' }, named: 'it' });
 ```
 */
function buildRefusalOf({
  built,
  named,
}: {
  readonly built: OxlintProgramAnswer;
  readonly named: string;
},): Absence<BuildRefusal> {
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
    reason: `${named} failed with exit status ${String(built.status,)}`,
    output: built.stdout,
  },);
}

/**
 Meets one need of a package's tests: runs a Pants task, or pulls a container image.
 */
export type NeededStepRunner = (request: {
  readonly step: NeededStep;
  readonly cwd: string;
}) => Promise<PackageTestRun>;

/**
 Reads what one package's `BUILD` file declares.
 */
export type PackageTargetsReader = (request: {
  readonly folder: string;
  readonly cwd: string;
}) => Promise<ReadonlyMap<string, BuildTarget>>;

/**
 The targets one package's `BUILD` file declares.

 @param folder - the package

 @param cwd - the checkout root

 @returns its targets, none when it has no `BUILD` file

 @example
 ```ts
 await packageTargetsOf({ folder: 'package/or-throw/core', cwd: process.cwd() });
 ```
 */
export async function packageTargetsOf({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<ReadonlyMap<string, BuildTarget>> {
  return targetsIn(await textIfPresent({
    path: join(
      cwd,
      folder,
      'BUILD',
    ),
  },),);
}

/**
 What every package of one shard is tested with.
 */
export type ShardTools = {
  /**
   The checkout root.
   */
  readonly cwd: string;
  /**
   Reads what a package's imports need.
   */
  readonly needsOf: PackageNeedsReader;
  /**
   Builds one folder as an imported dependency, once a run however many packages import it.
   */
  readonly build: (folder: string,) => Promise<OxlintProgramAnswer>;
  /**
   Runs, in order, the builds of one package that come before its own tests.
   */
  readonly ownBuildsOf: (folder: string,) => Promise<readonly (() => Promise<OxlintProgramAnswer>)[]>;
  /**
   What one package needs done before its tests.
   */
  readonly stepsOf: (folder: string,) => readonly NeededStep[];
  /**
   Does one such step, once a run.
   */
  readonly runNeeded: (step: NeededStep,) => Promise<PackageTestRun>;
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
export async function outcomeOf({
  folder,
  tools,
}: {
  readonly folder: string;
  readonly tools: ShardTools;
},): Promise<Omit<PackageTestOutcome, 'milliseconds'>> {
  /**
   The builds of the workspace packages this one imports, in order.
   */
  const layout = await buildLayoutOf({
    folder,
    cwd: tools.cwd,
    needsOf: tools.needsOf,
  },);
  /**
   Everything run before the tests, in order: the tasks and images the package needs, its imported dependencies' builds,
   its own.
   */
  const steps: readonly (() => Promise<Absence<BuildRefusal>>)[] = [
    ...tools.stepsOf(folder,)
      .map(function needed(need: NeededStep,) {
        return async function meetNeed(): Promise<Absence<BuildRefusal>> {
          /**
           What doing it left.
           */
          const ran = await tools.runNeeded(need,);
          return buildRefusalOf({
            built: {
              // A Pants run that ran no target ends with status 0 and met nothing; a pull has no such line.
              status: redReasonOf({ run: ran, },) === '' ? 0 : ran.status || 1,
              stdout: ran.output,
            },
            named: need.kind === 'task'
              ? `${need.target}, which its tests need,`
              : `pulling ${need.target}, which its tests need,`,
          },);
        };
      },),
    ...layout.filter(function isImported(buildFolder: string,): boolean {
      return buildFolder !== folder;
    },)
      .map(function imported(buildFolder: string,) {
        return async function buildImported(): Promise<Absence<BuildRefusal>> {
          return buildRefusalOf({
            built: await tools.build(buildFolder,),
            named: `the build of its imported dependency ${buildFolder}`,
          },);
        };
      },),
    ...(await tools.ownBuildsOf(folder,))
      .map(function own(build: () => Promise<OxlintProgramAnswer>,) {
        return async function buildSelf(): Promise<Absence<BuildRefusal>> {
          return buildRefusalOf({
            built: await build(),
            named: 'its build',
          },);
        };
      },),
  ];
  /* oxlint-disable eslint/no-await-in-loop -- a build may import the one before it, so they run in order. */
  for (const step of steps) {
    /**
     Why the tests cannot run, when this step says so.
     */
    const refusal = await step();
    if (!refusal.present) continue;
    /**
     The refusal's own words, and what the step printed.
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

//endregion What a package is run with
