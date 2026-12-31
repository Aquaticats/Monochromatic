/**
 What one shard of the package tests check tests its packages and parts with.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import type { OxlintTaskRunner, } from './ci-push-checks-oxlint-program.ts';
import type { PackageNeedsReader, } from './ci-push-checks-package-tests-builds.ts';
import type { NeededStepRunner, } from './ci-push-checks-needed-steps-met-once.ts';
import type { PackageTestFilesRunner, } from './ci-push-checks-package-test-files-run.ts';
import type {
  PackageTargetsReader,
} from './ci-push-checks-package-tests-one-package.ts';
import type {
  PackageTaskRunner,
  PackageTasksRunner,
} from './ci-push-checks-package-tests-other-task.ts';
import type {
  PackageOwnBuild,
  PackageRunnerNeed,
} from './ci-push-checks-package-tests-runner-needs.ts';
import type {
  PackageTestRunner,
} from './ci-push-checks-package-tests-task.ts';

//region What a shard tests with

/**
 What one shard's tools are made from.
 */
export type ShardToolsOptions = {
  /**
   The checkout root.
   */
  readonly cwd: string;
  /**
   Reads the moment, in milliseconds since the epoch.
   */
  readonly now: () => number;
  /**
   Reads what a package's imports need.
   */
  readonly needsOf: PackageNeedsReader;
  /**
   Builds one package.
   */
  readonly runBuild: OxlintTaskRunner;
  /**
   Reads what a package's `BUILD` file declares.
   */
  readonly targetsOf: PackageTargetsReader;
  /**
   What packages need before their tests.
   */
  readonly needs: readonly PackageRunnerNeed[];
  /**
   The packages not built by their own `build` target.
   */
  readonly ownBuilds: readonly PackageOwnBuild[];
  /**
   Runs one task, or pulls one image, a package needs.
   */
  readonly runNeeded: NeededStepRunner;
  /**
   The Pants addresses of the tasks this check leaves alone.
   */
  readonly leftOutAddresses: ReadonlySet<string>;
  /**
   Runs one package's type check task.
   */
  readonly runTypeCheck: NeededStepRunner;
  /**
   Runs one package's unit test task.
   */
  readonly runTest: PackageTestRunner;
  /**
   Runs one part of a package's unit test files.
   */
  readonly runTestFiles: PackageTestFilesRunner;
  /**
   Runs one package's window test task.
   */
  readonly runWindowTest: NeededStepRunner;
  /**
   Runs one of a package's other test tasks.
   */
  readonly runTestTask: PackageTaskRunner;
  /**
   Runs several of a package's other test or lint tasks together in one Pants call.
   */
  readonly runTestTasks: PackageTasksRunner;
  /**
   Where the step's lines go.
   */
  readonly print: (line: string,) => void;
};

//endregion What a shard tests with
