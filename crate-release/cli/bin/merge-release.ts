#!/usr/bin/env node
/**
 Merge the version bump of a publish run from a release branch into the default branch, or in a dry run rehearse that
 merge on a throwaway branch and delete the trial branches. The last job of `cargo-publish.yml` runs this.

 The facts arrive in the environment the workflow step passes: `NEEDS` (`toJSON(needs)`), `INPUT_CRATE`,
 `RELEASE_COMMIT`, `DRY_RUN`, `DEFAULT_BRANCH`, and GitHub's own `GITHUB_REF` and `GITHUB_REPOSITORY`. Run it from the
 repository root.
 */
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';

import {
  dryRunVariable,
  failureExitCode,
  manifestFileName,
  releaseCommitVariable,
  repositoryVariable,
} from '../src/constants.ts';
import {
  findCrate,
  loadCrateRegistry,
} from '../src/crate-registry.ts';
import { CrateReleaseError } from '../src/error.ts';
import { readPackageVersion } from '../src/package-version.ts';
import { branchOfRef } from '../src/release-branch-names.ts';
import { parseJobResults } from '../src/release-job-results.ts';
import { mergeRelease } from '../src/release-merge.ts';
import { defaultBranchVariable } from '../src/release-run-guard-step.ts';
import {
  type ProgramCall,
  type ProgramResult,
  spawnProgram,
} from '../src/run-program.ts';

/**
 The repository root: the workflow runs the program in the workspace root.
 */
const root = process.cwd();

/**
 Read a variable the merge cannot do without.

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
 Read a file as text.

 @param path - absolute path

 @returns the file's text
 */
async function readText(path: string): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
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

/**
 Merge as the environment of this step says.

 @returns the exit status
 */
async function execute(): Promise<number> {
  /**
   The crate the dispatch named.
   */
  const crate = needed('INPUT_CRATE');
  /**
   The crate's registry entry, which says where its manifest is and whether it has a GitHub release.
   */
  const entry = findCrate({
    registry: await loadCrateRegistry({
      packageDirectory: resolve(
        import.meta.dirname,
        '..',
      ),
      readText,
    }),
    name: crate,
  });
  /**
   The crate's manifest in the checkout.
   */
  const manifest = resolve(
    root,
    entry.crateDirectory,
    manifestFileName,
  );
  /**
   The version the published commit holds.
   */
  const version = readPackageVersion(await readText(manifest));
  if (!version.found)
    throw new CrateReleaseError(version.reason);
  /**
   The release branch the run is on.
   */
  const branch = branchOfRef(needed('GITHUB_REF'));
  if (!branch.found)
    throw new CrateReleaseError(branch.reason);
  return await mergeRelease({
    merge: {
      root,
      repo: needed(repositoryVariable),
      branch: branch.value,
      releaseCommit: needed(releaseCommitVariable),
      rehearsal: process.env[dryRunVariable] === 'true',
      crate,
      version: version.value,
      hasGithubRelease: entry.publishSettings
        .githubRelease
        !== undefined,
      defaultBranch: needed(defaultBranchVariable),
      // The runner's own folder for a job's passing files.
      scratchDirectory: needed('RUNNER_TEMP'),
      needs: parseJobResults(needed('NEEDS')),
    },
    run,
    print: console.log,
  });
}

try {
  process.exitCode = await execute();
}
catch (error) {
  if (!(error instanceof CrateReleaseError))
    throw error;
  console.error(`::error::${error.message}`);
  process.exitCode = failureExitCode;
}
