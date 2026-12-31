#!/usr/bin/env node
/**
 Start `cargo-publish.yml` for the crate of a release branch. The publish job of `crate-release.yml` runs this after
 the release job made the branch and its bump.

 The facts arrive in the environment the workflow step passes: `CRATE`, `DRY_RUN`, `BRANCH`, `RELEASE_COMMIT` and
 `GITHUB_REPOSITORY`. Run from the repository root.
 */
import {
  buildAndTestOnlyVariable,
  failureExitCode,
  repositoryVariable,
} from '../src/constants.ts';
import { CrateReleaseError } from '../src/error.ts';
import {
  type ProgramCall,
  type ProgramResult,
  spawnProgram,
} from '../src/run-program.ts';
import { startCargoPublish } from '../src/start-cargo-publish.ts';

/**
 The repository root: the workflow runs the program in the workspace root.
 */
const root = process.cwd();

/**
 Read a variable the step cannot do without.

 @param name - variable name

 @returns the value

 @throws CrateReleaseError when it is not set
 */
function needed(name: string): string {
  /**
   The value.
   */
  const value = process.env[name] ?? '';
  if (value === '')
    throw new CrateReleaseError(`No ${name} is set; run this program as a workflow step.`);
  return value;
}

/**
 Run one program call and capture its output.

 @param call - program, arguments and working directory

 @returns the exit status and the captured text
 */
async function run(call: ProgramCall): Promise<ProgramResult> {
  return await spawnProgram({
    ...call,
    capture: true,
  });
}

try {
  process.exitCode = await startCargoPublish({
    root,
    crate: needed('CRATE'),
    branch: needed('BRANCH'),
    dryRun: needed('DRY_RUN') === 'true',
    buildAndTestOnly: needed(buildAndTestOnlyVariable) === 'true',
    releaseCommit: needed('RELEASE_COMMIT'),
    repo: needed(repositoryVariable),
    run,
    print: console.log,
  });
}
catch (error) {
  if (!(error instanceof CrateReleaseError))
    throw error;
  console.error(`::error::${error.message}`);
  process.exitCode = failureExitCode;
}
