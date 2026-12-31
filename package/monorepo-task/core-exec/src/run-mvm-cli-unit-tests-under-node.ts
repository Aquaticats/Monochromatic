#!/usr/bin/env node

/**
 The check of `.github/workflows/push-checks.yml` that runs the unit tests of `package/mvm/cli` with every TypeScript
 stand-in under Node.

 It starts `root-unit-test-discovery` in that package with `MVM_STAND_IN_RUNTIME=node`, records the runtime each test
 file chooses, and refuses a run that started no test file or chose Bun after all.

 @example
 ```bash
 RUNNER_TEMP="$PWD/.cache" node package/monorepo-task/core-exec/src/run-mvm-cli-unit-tests-under-node.ts
 ```
 */

import {
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  fileURLToPath,
} from 'node:url';

import {
  failWith,
  requiredEnvironment,
  runProgram,
  runStep,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  nodeStandInRunProblem,
  TEST_FILE_STARTED_LINE,
} from './mvm-cli-unit-tests-under-node.ts';

/**
 Folder of the repository, from this package's source.
 */
const REPOSITORY_ROOT = fileURLToPath(
  new URL(
    '../../../../',
    import.meta.url,
  ),
);

/**
 The discovery program that starts each test file with its preload and its package folder.
 */
const DISCOVERY_PROGRAM = join(
  REPOSITORY_ROOT,
  'package',
  'monorepo-task',
  'core-exec',
  'src',
  'root-unit-test-discovery.ts',
);

/**
 Folder of the package whose unit tests the check runs.
 */
const PACKAGE_FOLDER = join(
  REPOSITORY_ROOT,
  'package',
  'mvm',
  'cli',
);

/**
 Runs the mvm unit tests with every stand-in forced to Node.

 @throws {@link StepExitError} When the tests fail, start no file, choose Bun, or record no runtime
 */
async function runMvmUnitTestsUnderNode(): Promise<void> {
  await using folder = await mkdtempDisposable(join(
    requiredEnvironment('RUNNER_TEMP',),
    'mvm-cli-stand-ins-under-node-',
  ),);
  /**
   File the started test files append their chosen runtime path to.
   */
  const record = join(
    folder.path,
    'stand-in-runtimes.txt',
  );
  await writeFile(
    record,
    '',
  );
  /**
   What the test discovery program left.
   */
  const result = await runProgram({
    file: process.execPath,
    args: [
      DISCOVERY_PROGRAM,
    ],
    cwd: PACKAGE_FOLDER,
    env: {
      MVM_STAND_IN_RUNTIME: 'node',
      MVM_STAND_IN_RUNTIME_RECORD: record,
    },
    captureStdout: true,
    echoCaptured: true,
  },);
  if (result.status !== 0) throw new StepExitError(result.status,);
  /**
   Each runtime path the started test files recorded.
   */
  const runtimes = (await readFile(
    record,
    'utf8',
  ))
    .split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },);
  /**
   Why this run does not prove the stand-ins started under Node, empty when it does.
   */
  const problem = nodeStandInRunProblem({
    output: result.stdout,
    runtimes,
  },);
  if (problem !== '') {
    failWith({
      message: `::error::${problem}`,
      status: 1,
    },);
  }
  /**
   How many test files discovery started.
   */
  const started = result.stdout
    .split('\n',)
    .filter(function isStarted(line: string,): boolean {
      return line.startsWith(TEST_FILE_STARTED_LINE,);
    },)
    .length;
  say(`The mvm unit tests ran ${String(started,)} test files with every stand-in under Node`,);
}

await runStep(runMvmUnitTestsUnderNode,);
