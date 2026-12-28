import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';

import {
  branchRefPrefix,
  dryRunVariable,
  manifestFileName,
  releaseBranchNamespace,
  releaseCommitVariable,
  repositoryVariable,
} from './constants.ts';
import type { CrateRegistry } from './crate-registry.ts';
import { CrateReleaseError } from './error.ts';
import { readPackageVersion } from './package-version.ts';
import { verifyReleaseRun } from './release-run-guard.ts';
import type { RepositoryReleaseFiles } from './repository-release-files.ts';
import {
  type ProgramCall,
  type ProgramResult,
  spawnProgram,
} from './run-program.ts';

/**
 Environment variable that names the commit this run is built from.
 */
const headCommitVariable = 'GITHUB_SHA';

/**
 Environment variable that names the reference this run is on.
 */
const refVariable = 'GITHUB_REF';

/**
 Environment variable that names the repository's default branch, which the workflow passes from the event.
 */
export const defaultBranchVariable = 'DEFAULT_BRANCH';

/**
 Read a variable the workflow step passes, as an empty text when it is not set.

 @param name - variable name

 @returns the value, or an empty text
 */
function environment(name: string): string {
  return process.env[name] ?? '';
}

/**
 Read a variable the guard cannot do without.

 @param name - variable name

 @returns the value

 @throws CrateReleaseError when it is not set
 */
function needed(name: string): string {
  /**
   The value.
   */
  const value = environment(name);
  if (value === '')
    throw new CrateReleaseError(`No ${name} is set, so this run cannot be checked against its release.`);
  return value;
}

/**
 Run one program call of the guard and capture its output.

 @param call - program, arguments and working directory

 @returns the exit status and the captured text
 */
async function runGuardProgram(call: ProgramCall): Promise<ProgramResult> {
  return await spawnProgram({
    ...call,
    capture: true,
  });
}

/**
 Read the version the manifest of a crate holds in the checkout.

 @param root - absolute path of the repository root

 @param crateDirectory - repository-relative directory of the crate

 @returns the version

 @throws CrateReleaseError when the manifest holds none
 */
async function readVersionIn({
  root,
  crateDirectory,
}: {
  readonly root: string;
  readonly crateDirectory: string;
}): Promise<string> {
  /**
   Path of the manifest.
   */
  const manifest = resolve(
    root,
    crateDirectory,
    manifestFileName,
  );
  /**
   The version it holds.
   */
  const version = readPackageVersion(await readFile(
    manifest,
    'utf8',
  ));
  if (!version.found)
    throw new CrateReleaseError(version.reason);
  return version.value;
}

/**
 Run the publish guard on what the workflow step's environment says about this run.

 A run that names no release commit and is on no release branch, such as a push, asks nothing.

 @param root - absolute path of the repository root

 @param registry - the registry that names the crate's paths

 @param crate - the crate the dispatch names

 @param repositoryFiles - repository snapshot read once for the run, when the caller already has one

 @throws CrateReleaseError when a required environment variable is absent or the run is refused

 @example
 ```ts
 await verifyReleaseRunFromEnvironment({ root: '/repo', registry, crate: 'forbidden-strings' });
 ```
 */
export async function verifyReleaseRunFromEnvironment({
  root,
  registry,
  crate,
  repositoryFiles,
}: {
  readonly root: string;
  readonly registry: CrateRegistry;
  readonly crate: string;
  readonly repositoryFiles?: RepositoryReleaseFiles;
}): Promise<void> {
  /**
   The reference of the run.
   */
  const ref = environment(refVariable);
  /**
   The bump the dispatch names.
   */
  const releaseCommit = environment(releaseCommitVariable);
  if ((releaseCommit === '') && (!ref.startsWith(`${branchRefPrefix}${releaseBranchNamespace}`)))
    return;
  /**
   The crate's registry entry, absent for a crate the registry does not list.
   */
  const entry = registry.get(crate);
  await verifyReleaseRun({
    releaseRun: {
      root,
      repo: needed(repositoryVariable),
      ref,
      headCommit: needed(headCommitVariable),
      releaseCommit,
      rehearsal: environment(dryRunVariable) === 'true',
      crate,
      ...(entry === undefined ? {} : { entry }),
      ...(repositoryFiles === undefined ? {} : { repositoryFiles }),
      readVersion: async function readVersion(): Promise<string> {
        return await readVersionIn({
          root,
          crateDirectory: entry?.crateDirectory ?? '',
        });
      },
      defaultBranch: needed(defaultBranchVariable),
    },
    run: runGuardProgram,
    print: console.log,
  });
}
