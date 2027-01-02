/**
 One package of a shard of the browser tests check: what its suite's pages load is built, its browser and end-to-end
 test files run, and the runs judged.

 What a suite loads is read, not listed: the package's own build and `bundle` targets, the workspace packages whose built
 output its TypeScript imports, and the packages the harness server gives its pages.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { BuildTarget, } from './ci-push-checks-build-targets.ts';
import {
  testRunVerdictOf,
  type TestRunVerdict,
} from './ci-push-checks-browser-tests-one-run.ts';
import {
  PLAYWRIGHT_TEST_KINDS,
  playwrightTestRunsOf,
  type PlaywrightTestKind,
} from './ci-push-checks-browser-tests-kinds.ts';
import { isBundleTargetName, } from './ci-push-checks-browser-tests-suite-needs.ts';
import type {
  BrowserSuiteReader,
  BrowserTestRunner,
} from './ci-push-checks-browser-tests-task.ts';
import type { OxlintProgramAnswer, } from './ci-push-checks-oxlint-program.ts';
import {
  buildLayoutOf,
  ownBuildsOf,
  type buildingOnce,
  type PackageNeedsReader,
} from './ci-push-checks-package-tests-builds.ts';
import { buildRefusalOf, } from './ci-push-checks-package-tests-build-refusal.ts';
import type {
  PackageTargetsReader,
  PackageTestOutcome,
} from './ci-push-checks-package-tests-one-package.ts';
import { failingLinesOf, } from './ci-push-checks-package-tests-judge.ts';
import type { PackageTestRun, } from './ci-push-checks-package-tests-task.ts';

//region One suite

/**
 What every package of one shard is run with.
 */
export type SuiteTools = {
  /**
   The checkout root.
   */
  readonly cwd: string;
  /**
   Reads a package's suite.
   */
  readonly suiteOf: BrowserSuiteReader;
  /**
   Reads what a package's imports need.
   */
  readonly needsOf: PackageNeedsReader;
  /**
   Builds one folder, once a run.
   */
  readonly build: ReturnType<typeof buildingOnce>;
  /**
   Reads a package's targets.
   */
  readonly targetsOf: PackageTargetsReader;
  /**
   Runs one Pants task, once a run.
   */
  readonly runTask: (task: string,) => Promise<PackageTestRun>;
  /**
   Runs a suite's test files.
   */
  readonly runTests: BrowserTestRunner;
  /**
   Where the step's lines go.
   */
  readonly print: (line: string,) => void;
};

/**
 One step before a suite's tests, with what it builds and the task that builds it again.
 */
type SuiteBuild = {
  /**
   What is built, as the package under test calls it.
   */
  readonly named: string;
  /**
   The task reference that builds it again.
   */
  readonly task: string;
  /**
   Builds it.
   */
  readonly run: () => Promise<OxlintProgramAnswer>;
};

/**
 The builds of one package's suite, in order: each package whose built files its pages load and the package itself, each
 after the workspace packages whose built output it imports, then the package's `bundle` targets.

 @param folder - the package

 @param pageFolders - the packages whose built files the harness server gives its pages

 @param tools - what the shard runs with

 @returns the steps

 @example
 ```ts
 await suiteBuildsOf({ folder: 'package/a/core', pageFolders: [], tools });
 ```
 */
async function suiteBuildsOf({
  folder,
  pageFolders,
  tools,
}: {
  readonly folder: string;
  readonly pageFolders: readonly string[];
  readonly tools: SuiteTools;
},): Promise<readonly SuiteBuild[]> {
  /**
   The packages built whole: those the pages load, then the package under test.
   */
  const whole = [
    ...new Set([
      ...pageFolders,
      folder,
    ],),
  ];
  /**
   The steps found so far.
   */
  const builds: SuiteBuild[] = [];
  /**
   The packages whose whole build is already among the steps, which an import of theirs needs no second build for.
   */
  const builtWhole = new Set<string>();
  /* oxlint-disable eslint/no-await-in-loop -- each package's imports and targets are read before the next, in build order. */
  for (const built of whole) {
    /**
     The workspace packages this one imports built output of, each before the one that imports it.
     */
    const layout = await buildLayoutOf({
      folder: built,
      cwd: tools.cwd,
      needsOf: tools.needsOf,
    },);
    for (const dependency of layout) {
      if ((dependency === built) || builtWhole.has(dependency,)) continue;
      builds.push({
        named: `the build of the imported dependency ${dependency}`,
        task: `//${dependency}:build`,
        run: async function buildImported(): Promise<OxlintProgramAnswer> {
          return await tools.build({ folder: dependency, },);
        },
      },);
    }
    /**
     What the package declares.
     */
    const targets: ReadonlyMap<string, BuildTarget> = await tools.targetsOf({
      folder: built,
      cwd: tools.cwd,
    },);
    /**
     The builds of the package itself.
     */
    const own = ownBuildsOf({
      folder: built,
      targets,
      exceptions: [],
    },);
    if (own.length > 0) builtWhole.add(built,);
    for (const target of own) {
      builds.push({
        named: built === folder ? 'its build' : `the build of ${built}, which its pages load,`,
        task: `//${built}:${target.replaceAll(
          '.',
          ':',
        )}`,
        run: async function buildWhole(): Promise<OxlintProgramAnswer> {
          return await tools.build({
            folder: built,
            useFullBuild: target === 'build',
          },);
        },
      },);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   The package's own targets.
   */
  const ownTargets = await tools.targetsOf({
    folder,
    cwd: tools.cwd,
  },);
  for (const name of [...ownTargets.keys(),].filter(function isBundle(target: string,): boolean {
    return isBundleTargetName(target,);
  },)) {
    /**
     The task reference of the bundle target.
     */
    const task = `//${folder}:${name.replaceAll(
      '.',
      ':',
    )}`;
    builds.push({
      named: `its ${name} target`,
      task,
      run: async function bundle(): Promise<OxlintProgramAnswer> {
        /**
         What running the task left.
         */
        const ran = await tools.runTask(task,);
        return {
          status: ran.status,
          stdout: ran.output,
        };
      },
    },);
  }
  return builds;
}

/**
 Builds what one package's suite loads and runs its browser and end-to-end tests.

 @param folder - the package

 @param tools - what the shard runs with

 @returns what became of it, without the time it took

 @example
 ```ts
 await suiteOutcomeOf({ folder: 'package/a/core', tools });
 ```
 */
export async function suiteOutcomeOf({
  folder,
  tools,
}: {
  readonly folder: string;
  readonly tools: SuiteTools;
},): Promise<Omit<PackageTestOutcome, 'milliseconds'>> {
  /**
   The package's test files of both kinds and what its pages load.
   */
  const {
    files,
    pageFolders,
  } = await tools.suiteOf({
    folder,
    cwd: tools.cwd,
  },);
  if (files.length === 0) return {
    folder,
    verdict: 'failed',
    reason: `it holds no ${PLAYWRIGHT_TEST_KINDS.map(function nameOfKind(kind: PlaywrightTestKind,): string {
      return `*${kind.suffix}`;
    },)
      .join(' or ',)} file; restore one, or remove the package`,
    failingLines: [],
    redTasks: [],
  };
  /**
   The builds, in order.
   */
  const builds = await suiteBuildsOf({
    folder,
    pageFolders,
    tools,
  },);
  /* oxlint-disable eslint/no-await-in-loop -- a build may import the one before it, so they run in order. */
  for (const build of builds) {
    /**
     Why the tests cannot run, when this build says so.
     */
    const refusal = buildRefusalOf({
      built: await build.run(),
      named: build.named,
      task: build.task,
    },);
    if (!refusal.present) continue;
    /**
     The refusal's own words, and what the build printed.
     */
    const {
      verdict,
      reason,
      output,
      task,
    } = refusal.value;
    if (output !== '') tools.print(output.trimEnd(),);
    return {
      folder,
      verdict,
      reason,
      failingLines: failingLinesOf({ output, },),
      redTasks: [task,],
    };
  }
  /* oxlint-enable eslint/no-await-in-loop */
  /**
   The runs that are red.
   */
  const red: TestRunVerdict[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- each run takes the whole container bound, so they run one after another. */
  for (const testRun of playwrightTestRunsOf({ files, },)) {
    /**
     What this run came to.
     */
    const judged = await testRunVerdictOf({
      testRun,
      cwd: tools.cwd,
      runTests: tools.runTests,
    },);
    if (judged.reason !== '') red.push(judged,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (red.length === 0) return {
    folder,
    verdict: 'passed',
    reason: '',
    failingLines: [],
    redTasks: [],
  };
  return {
    folder,
    verdict: 'failed',
    reason: red.map(function reasonOfRun(judged: TestRunVerdict,): string {
      return judged.reason;
    },)
      .join('; ',),
    failingLines: red.flatMap(function linesOfRun(judged: TestRunVerdict,): readonly string[] {
      return judged.failingLines;
    },),
    redTasks: red.map(function taskOfRun(judged: TestRunVerdict,): string {
      return judged.task;
    },),
  };
}

//endregion One suite
