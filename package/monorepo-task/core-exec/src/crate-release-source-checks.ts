/**
 The checks a publishing step makes right before it does something that cannot be taken back, in a run from a release
 branch (`release/<crate>-<version>`), so that one version is never published from two commits.

 A release branch can be made anew at another commit while an older publish run of it is run again: the version is
 dispatched again after a failed publish, and then somebody runs `gh run rerun <old run> --failed`. The older run would
 upload its source under the version, and the newer run would find the version there and pass. So each upload and each
 GitHub release first asks whether the branch still points at the commit of this run, and a run that finds its version on
 crates.io already passes over it only when the published `.crate` records this run's commit in
 `.cargo_vcs_info.json`.

 A run from any other reference, such as a dispatch on the default branch that rebuilds the archives of a published
 version, is asked neither.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node.

 @module
 */

import { join, } from 'node:path';

import { USER_AGENT_HEADER, } from './crate-publish-registry.ts';
import { loadDownloadRetry, } from './load-download-retry.ts';
import {
  failWith,
  jsonAt,
  requiredEnvironment,
  runProgram,
} from './github-actions-step-support.ts';

/**
 What the full name of a branch reference starts with.
 */
const BRANCH_REF_PREFIX = 'refs/heads/';

/**
 What the full name of a release branch's reference starts with.
 */
const RELEASE_BRANCH_REF_PREFIX = `${BRANCH_REF_PREFIX}release/`;

/**
 Where crates.io serves the `.crate` of each version.
 */
const CRATE_DOWNLOAD_BASE = 'https://static.crates.io/crates';

/**
 The release branch this run is on.

 @returns The branch, empty for a run from any other reference

 @example
 ```ts
 releaseBranchOfRun();
 ```
 */
export function releaseBranchOfRun(): string {
  /**
   The reference of the run.
   */
  const ref = process.env
    .GITHUB_REF
    ?? '';
  return ref.startsWith(RELEASE_BRANCH_REF_PREFIX,) ? ref.slice(BRANCH_REF_PREFIX.length,) : '';
}

/**
 Ends the step unless the release branch of this run still points at the commit the run is built from. A run from any
 other reference passes.

 @param refused - What is not done when the branch has moved, such as `a 1.0.0 is not uploaded`

 @throws {@link StepExitError} With status 1 when the branch points elsewhere or cannot be read

 @example
 ```ts
 await requireReleaseBranchAtRunCommit({ refused: 'a 1.0.0 is not uploaded', },);
 ```
 */
export async function requireReleaseBranchAtRunCommit({ refused, }: { readonly refused: string; },): Promise<void> {
  /**
   The release branch of this run.
   */
  const branch = releaseBranchOfRun();
  if (branch === '')
    return;
  /**
   The commit this run is built from.
   */
  const commit = requiredEnvironment('GITHUB_SHA',);
  /**
   How the read of the branch ended.
   */
  const run = await runProgram({
    file: 'gh',
    args: [
      'api',
      `repos/${requiredEnvironment('GITHUB_REPOSITORY',)}/git/ref/heads/${branch}`,
      '--jq',
      '.object.sha',
    ],
    cwd: process.cwd(),
    captureStdout: true,
  },);
  /**
   Where the branch is, empty when it could not be read.
   */
  const head = run.status === 0 ? run.stdout
    .trim() : '';
  if (head === commit)
    return;
  failWith({
    message: `::error::${refused}: ${branch} ${head === '' ? 'could not be read' : `points at ${head}`}, and this run is built from ${commit}. The version was dispatched again, or its release has ended, so only the run that is current publishes it.`,
    status: 1,
  },);
}

/**
 The commit a `.crate` records it was packaged from.

 @param record - Text of its `.cargo_vcs_info.json`

 @returns The commit, empty when the record names none or says the files differed from it

 @example
 ```ts
 packagedCommit('{"git":{"sha1":"abc"}}',);
 ```
 */
function packagedCommit(record: string,): string {
  try {
    /**
     The record as cargo wrote it.
     */
    const parsed: unknown = JSON.parse(record,);
    if (jsonAt({
      value: parsed,
      keys: [
        'git',
        'dirty',
      ],
    },) === true)
      return '';
    /**
     The commit it names.
     */
    const commit = jsonAt({
      value: parsed,
      keys: [
        'git',
        'sha1',
      ],
    },);
    return (typeof commit) === 'string' ? commit : '';
  }
  catch (error) {
    sayUnreadable(error,);
    return '';
  }
}

/**
 Says why a vcs record was not read, so the refusal that follows can be traced to it.

 @param error - What the parser threw

 @example
 ```ts
 sayUnreadable(new SyntaxError('x'),);
 ```
 */
function sayUnreadable(error: unknown,): void {
  process.stdout
    .write(`The published crate's .cargo_vcs_info.json is not JSON: ${String(error,)}\n`,);
}

/**
 Ends the step unless the `.crate` crates.io holds for a version was packaged from the commit of this run. A run from any
 reference but a release branch passes, without a download.

 @param crate - Crate name

 @param version - Version crates.io holds

 @throws {@link StepExitError} With status 1 when the published crate cannot be downloaded or was packaged from anything
 else

 @example
 ```ts
 await requirePublishedFromRunCommit({ crate: 'a', version: '1.0.0', },);
 ```
 */
export async function requirePublishedFromRunCommit(
  {
    crate,
    version,
  }: {
    readonly crate: string;
    readonly version: string;
  },
): Promise<void> {
  if (releaseBranchOfRun() === '')
    return;
  /**
   The shared download retry policy.
   */
  const { curlDownloadRetryFlags, } = await loadDownloadRetry();
  /**
   The commit this run is built from.
   */
  const commit = requiredEnvironment('GITHUB_SHA',);
  /**
   Where the published crate is written.
   */
  const archive = join(
    requiredEnvironment('RUNNER_TEMP',),
    `${crate}-${version}.published.crate`,
  );
  /**
   How the download ended.
   */
  const download = await runProgram({
    file: 'curl',
    args: [
      '--silent',
      '--show-error',
      '--fail',
      ...curlDownloadRetryFlags(),
      '--header',
      USER_AGENT_HEADER,
      '--output',
      archive,
      `${CRATE_DOWNLOAD_BASE}/${crate}/${crate}-${version}.crate`,
    ],
    cwd: process.cwd(),
  },);
  if (download.status !== 0)
    failWith({
      message: `::error::crates.io holds ${crate} ${version}, and its .crate could not be downloaded to see which commit it was packaged from. Run the failed jobs again.`,
      status: 1,
    },);
  /**
   The vcs record inside the crate; a crate without one gives an empty text and a failed status.
   */
  const record = await runProgram({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--to-stdout',
      '--file',
      archive,
      `${crate}-${version}/.cargo_vcs_info.json`,
    ],
    cwd: process.cwd(),
    captureStdout: true,
    discardStderr: true,
  },);
  /**
   The commit the published crate records.
   */
  const source = record.status === 0 ? packagedCommit(record.stdout,) : '';
  if (source === commit)
    return;
  failWith({
    message: `::error::crates.io holds ${crate} ${version}, and the published crate ${source === '' ? 'records no commit its files match' : `was packaged from ${source}`}, not from this run's commit ${commit}. This version is taken by other source: nothing of this run is published under it. Release a new version.`,
    status: 1,
  },);
}
