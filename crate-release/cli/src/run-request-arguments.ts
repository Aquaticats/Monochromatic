/**
 The `gh` calls that read and restart workflow runs. The reads are requests of GitHub's REST API made with
 `gh api`, because only such a request can carry the `ETag` of the last answer; `gh run view` and `gh run list`
 ask for everything again every time.

 @module
 */

import {
  decimalDigits,
  usesOnly,
} from '@monochromatic-dev/shell-argument-core/ts/character-set.ts';

import { workingDirectoryRepository } from './constants.ts';
import { CrateReleaseError } from './error.ts';
import {
  parseBranchName,
  parseRepository,
} from './validate.ts';

/**
 Jobs asked for in one request. A run with more is read page by page.
 */
export const jobsAskedPerRequest = 100;

/**
 The start of the API path of a repository.

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns `repos/<repository>`
 */
function repositoryPath(repo?: string): string {
  return `repos/${
    repo === undefined
      ? workingDirectoryRepository
      : parseRepository({
        option: 'the repository',
        value: repo,
      })
  }`;
}

/**
 Refuse a run identifier that is not all digits.

 @param runId - text under test

 @returns the identifier

 @throws CrateReleaseError for anything else
 */
function requireRunId(runId: string): string {
  if ((runId === '') || (!usesOnly({
    text: runId,
    allowed: decimalDigits,
  })))
    throw new CrateReleaseError(`A run identifier must be all digits, got ${JSON.stringify(runId)}.`);
  return runId;
}

/**
 Arguments of `gh api` that read one run: its workflow, when it was created, how it stands and which attempt it is.

 The answer of this request is the only verdict a wait accepts about a run: `gh run watch --exit-status` exits 1 both
 for a run that concluded otherwise than success and for a failure of the watcher itself, so its status cannot be read
 as the run's.

 @param runId - numeric run identifier

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the run identifier is not all digits

 @example
 ```ts
 buildRunArguments({ runId: '123' });
 ```
 */
export function buildRunArguments({
  runId,
  repo,
}: {
  readonly runId: string;
  readonly repo?: string;
}): readonly string[] {
  return [
    'api',
    `${repositoryPath(repo)}/actions/runs/${requireRunId(runId)}`,
  ];
}

/**
 Arguments of `gh api` that read one page of the jobs of a run's latest attempt.

 @param runId - numeric run identifier

 @param page - page to read, from 1

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the run identifier is not all digits

 @example
 ```ts
 buildRunJobsArguments({ runId: '123', page: 1 });
 ```
 */
export function buildRunJobsArguments({
  runId,
  page,
  repo,
}: {
  readonly runId: string;
  readonly page: number;
  readonly repo?: string;
}): readonly string[] {
  return [
    'api',
    `${repositoryPath(repo)}/actions/runs/${requireRunId(runId)}/jobs?per_page=${String(jobsAskedPerRequest)}&page=${String(page)}`,
  ];
}

/**
 Arguments of `gh api` for the latest runs of a workflow, newest first.

 The list is filtered by the caller in code, so no commit hash is put into the request.

 @param workflow - workflow file name

 @param limit - how many recent runs to list

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @example
 ```ts
 buildRunListArguments({ workflow: 'cargo-publish.yml', limit: 10 });
 ```
 */
export function buildRunListArguments({
  workflow,
  limit,
  repo,
}: {
  readonly workflow: string;
  readonly limit: number;
  readonly repo?: string;
}): readonly string[] {
  return [
    'api',
    `${repositoryPath(repo)}/actions/workflows/${encodeURIComponent(workflow)}/runs?per_page=${String(limit)}`,
  ];
}

/**
 Arguments of `gh api` for the latest manually started runs of a workflow on one branch.

 The list is filtered by the caller in code, so no time or hash is put into the request.

 @param workflow - workflow file name

 @param branch - branch whose runs are listed

 @param limit - how many recent runs to list

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @example
 ```ts
 buildDispatchedRunListArguments({ workflow: 'cargo-publish.yml', branch: 'release/a-1.0.0', limit: 10 });
 ```
 */
export function buildDispatchedRunListArguments({
  workflow,
  branch,
  limit,
  repo,
}: {
  readonly workflow: string;
  readonly branch: string;
  readonly limit: number;
  readonly repo?: string;
}): readonly string[] {
  /**
   The branch, checked and written for a query.
   */
  const named = encodeURIComponent(parseBranchName({
    option: 'the branch',
    value: branch,
  }));
  return [
    'api',
    `${repositoryPath(repo)}/actions/workflows/${encodeURIComponent(workflow)}/runs?branch=${named}&event=workflow_dispatch&per_page=${String(limit)}`,
  ];
}

/**
 Arguments of `gh run rerun` that start the jobs of a run that did not pass again, with the jobs that depend on them:
 the line a person runs, which the wait prints.

 @param runId - numeric run identifier

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the run identifier is not all digits

 @example
 ```ts
 buildRerunFailedArguments({ runId: '123' });
 ```
 */
export function buildRerunFailedArguments({
  runId,
  repo,
}: {
  readonly runId: string;
  readonly repo?: string;
}): readonly string[] {
  return [
    'run',
    'rerun',
    requireRunId(runId),
    '--failed',
    ...(repo === undefined ? [] : [`--repo=${repo}`]),
  ];
}

/**
 Arguments of `gh api` that make the same request as `gh run rerun --failed`, so the wait can read the answer's
 headers.

 @param runId - numeric run identifier

 @param repo - `owner/name`; absent to use the repository of the working directory

 @returns the arguments after `gh`

 @throws CrateReleaseError when the run identifier is not all digits

 @example
 ```ts
 buildRerunFailedRequestArguments({ runId: '123' });
 ```
 */
export function buildRerunFailedRequestArguments({
  runId,
  repo,
}: {
  readonly runId: string;
  readonly repo?: string;
}): readonly string[] {
  return [
    'api',
    '--method=POST',
    `${repositoryPath(repo)}/actions/runs/${requireRunId(runId)}/rerun-failed-jobs`,
  ];
}
