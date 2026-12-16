import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { dirname } from 'node:path';

import type { CrateRegistry } from './crate-registry.ts';
import { CrateReleaseError } from './error.ts';
import { verifyPublishCommit } from './publish-commit-guard.ts';
import {
  type ProgramCall,
  type ProgramResult,
  spawnProgram,
} from './run-program.ts';

/**
 Environment variable that names the release commit the release workflow pushed, empty for every other event.
 */
const releaseCommitVariable = 'RELEASE_COMMIT';

/**
 Environment variable that names the repository the workflow runs in.
 */
const repositoryVariable = 'GITHUB_REPOSITORY';

/**
 Environment variable that names the commit this run is built from.
 */
const headCommitVariable = 'GITHUB_SHA';

/**
 Environment variable that names the runner's temporary directory, outside the checkout.
 */
const runnerTempVariable = 'RUNNER_TEMP';

/**
 Read a variable the workflow step passes, as an empty text when it is not set.

 @param name - variable name

 @returns the value, or an empty text

 @example
 ```ts
 environment(releaseCommitVariable);
 ```
 */
function environment(name: string): string {
  return process.env[name] ?? '';
}

/**
 Run one program call of the release commit check and capture its output.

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
 Write a request file of the release commit check, creating its directory.

 @param path - absolute path of the file

 @param text - contents
 */
async function writeGuardText({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
}): Promise<void> {
  await mkdir(
    dirname(path),
    { recursive: true }
  );
  await writeFile(
    path,
    text
  );
}

/**
 Refuse a publish run when its dispatch names a release commit and a path the release depends on differs from it.

 The release commit arrives in `RELEASE_COMMIT`, empty for every event but a release workflow's dispatch, so a push
 skips this check entirely. When one is named, the commit this run checks out and the repository come from the
 workflow's own environment, and the shared guard compares the two commits.

 @param root - absolute path of the repository root

 @param registry - the registry that names the crate's paths

 @param crate - the crate the dispatch names

 @throws CrateReleaseError when a required environment variable is absent, the crate is not one the release selected,
 a path closure cannot be read, or a watched path changed between the two commits

 @example
 ```ts
 await verifyPublishCommitIfRequested({ root: '/repo', registry, crate: 'forbidden-strings' });
 ```
 */
export async function verifyPublishCommitIfRequested({
  root,
  registry,
  crate,
}: {
  readonly root: string;
  readonly registry: CrateRegistry;
  readonly crate: string;
}): Promise<void> {
  /**
   The commit the release workflow pushed, when this dispatch carries one.
   */
  const releaseCommit = environment(releaseCommitVariable);
  if (releaseCommit === '')
    return;
  /**
   The commit this run checks out.
   */
  const headCommit = environment(headCommitVariable);
  if (headCommit === '')
    throw new CrateReleaseError(`No ${headCommitVariable} is set, so the release commit cannot be compared with the commit this run builds.`);
  /**
   The repository the API comparison reads.
   */
  const repo = environment(repositoryVariable);
  if (repo === '')
    throw new CrateReleaseError(`No ${repositoryVariable} is set, so the release commit cannot be compared with the commit this run builds.`);
  /**
   The runner's temporary directory, where the comparison request file goes.
   */
  const scratchDirectory = environment(runnerTempVariable);
  if (scratchDirectory === '')
    throw new CrateReleaseError(`No ${runnerTempVariable} is set, so the release commit comparison has no scratch directory.`);
  await verifyPublishCommit({
    root,
    registry,
    crate,
    releaseCommit,
    headCommit,
    repo,
    scratchDirectory,
    run: runGuardProgram,
    writeText: writeGuardText,
    print: console.log,
  });
}
