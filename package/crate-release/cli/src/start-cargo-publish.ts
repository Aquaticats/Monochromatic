/**
 Starts `cargo-publish.yml` for a release branch after looking at the unfinished runs of the same crate.

 A run whose deciding jobs all ended and passed has only the two long Git wrapper checks of an older commit left; it is
 cancelled so the next release of the same crate does not wait in the serial concurrency group for up to an hour and a
 half. A run whose deciding job is open or failed is left alone, as is every run of another crate. Failing to ask or to
 cancel prints one line and stops nothing.

 @module
 */

import {
  defaultWorkflow,
  failureExitCode,
  ghProgram,
  mergeJobName,
  publishReleaseCommitInput,
  releaseWorkflowInputs,
  unfinishedRunLimit,
} from './constants.ts';
import {
  failureReason,
  readRunOutcome,
  type WaitRunner,
} from './follow-run.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import {
  rehearsalBranchName,
  versionOfReleaseBranch,
} from './release-branch-names.ts';
import {
  completedStatus,
  isReleaseDecidingJobName,
  passingConclusions,
  type RunOutcome,
} from './run-outcome.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import {
  buildRunListArguments,
} from './run-request-arguments.ts';
import {
  parseBranchName,
  parseRepository,
} from './validate.ts';
import { isReleaseVersion } from './version.ts';

/**
 One unfinished run of `cargo-publish.yml` as the workflow listing gives it.
 */
export type UnfinishedPublishRun = {
  readonly runId: string;
  readonly status: string;
  readonly branch: string;
  readonly link: string;
};

/**
 Read the unfinished runs from GitHub's workflow-run listing.

 @param listing - JSON text of the workflow's runs

 @returns the runs whose status is not completed, or a miss when the answer cannot be read
 */
function unfinishedRunsOf(listing: string): Lookup<readonly UnfinishedPublishRun[]> {
  /**
   Parsed answer.
   */
  const answer = parseJson(listing);
  if (!answer.found)
    return answer;
  if (!isRecord(answer.value))
    return missingValue('The workflow-run listing is not an object.');
  /**
   The record the answer holds.
   */
  const listed = answer.value;
  if (!Array.isArray(listed.workflow_runs))
    return missingValue('The workflow-run listing holds no list of runs.');
  /**
   Every listed entry, read or not.
   */
  const entries = listed.workflow_runs as readonly unknown[];
  return foundValue(entries
    .flatMap(function runOf(entry): readonly UnfinishedPublishRun[] {
      if ((!isRecord(entry))
        || ((typeof entry.id) !== 'number')
        || ((typeof entry.status) !== 'string')
        || ((typeof entry.head_branch) !== 'string')
        || (entry.status === completedStatus))
        return [];
      /**
       The address of the run, when the answer gave one.
       */
      const link = ((typeof entry.html_url) === 'string') ? entry.html_url : '';
      return [{
        runId: String(entry.id),
        status: entry.status,
        branch: entry.head_branch,
        link,
      }];
    }));
}

/**
 Whether a branch is a release branch of the crate of the same kind as the run being started.

 A rehearsal and a real release wait in different concurrency groups, so neither kind ever counts the other.

 @param branch - branch name

 @param crate - crate being released

 @param rehearsal - true when the run being started is a rehearsal

 @returns true only for `release/<crate>-<version>` when real, or only for `release/dry-run-<crate>-<version>` when a rehearsal
 */
function isBranchOfCrate({
  branch,
  crate,
  rehearsal,
}: {
  readonly branch: string;
  readonly crate: string;
  readonly rehearsal: boolean;
}): boolean {
  if (!rehearsal) {
    /**
     Whether the branch is a real release branch of this crate.
     */
    const real = versionOfReleaseBranch({
      branch,
      crate,
    });
    return real.found;
  }
  /**
   The prefix of this crate's rehearsal branches.
   */
  const rehearsalPrefix = rehearsalBranchName({
    crate,
    version: '',
  });
  return branch.startsWith(rehearsalPrefix)
    && isReleaseVersion(branch.slice(rehearsalPrefix.length));
}

/**
 Whether every job of a run that decides its release ended and passed, leaving only a check still open.

 @param outcome - what the run says about itself

 @returns true when the run may be cancelled for the next release of its crate
 */
function decidingJobsPassedAndOnlyChecksOpen(outcome: RunOutcome): boolean {
  /**
   Every job of the run.
   */
  const { jobs } = outcome;
  /**
   Jobs whose result decides whether the release is out.
   */
  const deciding = jobs.filter(function decidesRelease(job) {
    return isReleaseDecidingJobName(job.name);
  });
  /**
   The long checks beside the release.
   */
  const checks = jobs.filter(function isCheck(job) {
    return !isReleaseDecidingJobName(job.name);
  });
  /**
   The last job, which needs every other deciding job.
   */
  const last = jobs.find(function isMerge(job) {
    return job.name === mergeJobName;
  });
  if ((last === undefined)
    || (last.status !== completedStatus)
    || (!passingConclusions.includes(last.conclusion)))
    return false;
  /**
   Whether every listed deciding job ended and passed.
   */
  const decidingPassed = (deciding.length > 0)
    && deciding.every(function endedPassed(job) {
      return (job.status === completedStatus) && passingConclusions.includes(job.conclusion);
    });
  /**
   Whether a check is still open.
   */
  const checkOpen = checks.some(function isOpen(job) {
    return job.status !== completedStatus;
  });
  return decidingPassed && checkOpen;
}

/**
 Cancel the unfinished runs of the same crate and kind whose last job passed and whose checks alone are left.

 Each run is read again just before it is cancelled. What remains of the gap between that second look and the cancel call
 cannot stop a release: merge-release, the last job, needs every other deciding job and had already ended and passed, so
 the whole release was already out.

 @param root - repository root

 @param crate - crate whose release is being started

 @param repo - `owner/name` of the repository

 @param rehearsal - true when the run being started is a rehearsal

 @param run - runs a program call and reports its result

 @param print - prints one line
 */
async function cancelSupersededRuns({
  root,
  crate,
  repo,
  rehearsal,
  run,
  print,
}: {
  readonly root: string;
  readonly crate: string;
  readonly repo: string;
  readonly rehearsal: boolean;
  readonly run: WaitRunner;
  readonly print: (line: string) => void;
}): Promise<void> {
  /**
   The request for the workflow's latest runs.
   */
  const listing = await run({
    program: ghProgram,
    args: buildRunListArguments({
      workflow: defaultWorkflow,
      limit: unfinishedRunLimit,
      repo,
    }),
    cwd: root,
  });
  if (listing.status !== 0) {
    print(`could not look for an unfinished ${defaultWorkflow} run of ${crate}: ${failureReason(listing)}`);
    return;
  }
  /**
   The unfinished runs of the listing.
   */
  const candidates = unfinishedRunsOf(listing.stdout);
  if (!candidates.found) {
    print(`could not read the unfinished ${defaultWorkflow} runs of ${crate}; starting the new run as before`);
    return;
  }
  /**
   Unfinished runs of this crate.
   */
  const own = candidates.value
    .filter(function isOwn(candidate) {
      return isBranchOfCrate({
        branch: candidate.branch,
        crate,
        rehearsal,
      });
    });
  /**
   What each own run says about itself and its jobs.
   */
  const readings = await Promise.all(own.map(async function read(candidate) {
    return {
      candidate,
      outcome: await readRunOutcome({
        options: {
          root,
          repo,
          pollIntervalSeconds: 0,
          followAttempts: 1,
        },
        run,
        runId: candidate.runId,
      }),
    };
  }));
  /**
   Runs whose deciding jobs passed with only a check still open.
   */
  const eligible: UnfinishedPublishRun[] = [];
  for (const {
    candidate,
    outcome,
  } of readings) {
    if (!outcome.found) {
      print(`could not read ${defaultWorkflow} run ${candidate.runId} of ${crate} before starting this one: ${outcome.reason}`);
      continue;
    }
    if (decidingJobsPassedAndOnlyChecksOpen(outcome.value))
      eligible.push(candidate);
  }
  await Promise.all(eligible.map(async function cancelOne(candidate) {
    /**
     What the run says about itself just before the cancel, so a run that changed is left alone.
     */
    const fresh = await readRunOutcome({
      options: {
        root,
        repo,
        pollIntervalSeconds: 0,
        followAttempts: 1,
      },
      run,
      runId: candidate.runId,
    });
    if (!fresh.found) {
      print(`could not read ${defaultWorkflow} run ${candidate.runId} of ${crate} again before cancelling it: ${fresh.reason}`);
      return;
    }
    if (!decidingJobsPassedAndOnlyChecksOpen(fresh.value))
      return;
    /**
     The request that cancels the run.
     */
    const cancel = await run({
      program: ghProgram,
      args: [
        'api',
        '--method=POST',
        `repos/${repo}/actions/runs/${candidate.runId}/cancel`,
      ],
      cwd: root,
    });
    /**
     The address of the run, for the line either way.
     */
    const link = candidate.link === '' ? `https://github.com/${repo}/actions/runs/${candidate.runId}` : candidate.link;
    if (cancel.status === 0)
      print(`cancelled ${defaultWorkflow} run ${candidate.runId} of ${crate}: its deciding jobs passed and only its checks remained: ${link}`);
    else
      print(`could not cancel ${defaultWorkflow} run ${candidate.runId} of ${crate} (${failureReason(cancel)}); the new run waits in the queue as before: ${link}`);
  }));
}

/**
 Start `cargo-publish.yml` for one crate on a release branch, cancelling an older run of the same crate and kind only
 when merge-release, the last deciding job, ended and passed and its checks alone are left.

 @param root - repository root

 @param crate - crate being published

 @param branch - release branch the run is dispatched on

 @param dryRun - whether the publish is a rehearsal

 @param releaseCommit - bump commit the release job made

 @param repo - `owner/name` of the repository

 @param run - runs a program call and reports its result

 @param print - prints one line

 @returns zero when `gh workflow run` started the workflow, the failure status when it refused

 @example
 ```ts
 await startCargoPublish({ root: '/repo', crate: 'c', branch: 'release/c-1.0.0', dryRun: false, releaseCommit: 'a'.repeat(40), repo: 'o/r', run, print: console.log });
 ```
 */
export async function startCargoPublish({
  root,
  crate,
  branch,
  dryRun,
  releaseCommit,
  repo,
  run,
  print,
}: {
  readonly root: string;
  readonly crate: string;
  readonly branch: string;
  readonly dryRun: boolean;
  readonly releaseCommit: string;
  readonly repo: string;
  readonly run: WaitRunner;
  readonly print: (line: string) => void;
}): Promise<number> {
  /**
   The branch, checked before it reaches a `gh` argument.
   */
  const branchName = parseBranchName({
    option: 'the branch',
    value: branch,
  });
  /**
   The repository, checked before it reaches a `gh` argument.
   */
  const repository = parseRepository({
    option: 'the repository',
    value: repo,
  });
  await cancelSupersededRuns({
    root,
    crate,
    repo: repository,
    rehearsal: dryRun,
    run,
    print,
  });
  /**
   The call that starts the publish workflow.
   */
  const dispatch: ProgramCall = {
    program: ghProgram,
    args: [
      'workflow',
      'run',
      defaultWorkflow,
      `--repo=${repository}`,
      `--ref=${branchName}`,
      `--raw-field=${releaseWorkflowInputs.crate}=${crate}`,
      `--raw-field=${releaseWorkflowInputs.dryRun}=${String(dryRun)}`,
      `--raw-field=${publishReleaseCommitInput}=${releaseCommit}`,
    ],
    cwd: root,
  };
  /**
   How `gh` ended.
   */
  const result: ProgramResult = await run(dispatch);
  /**
   Standard output and standard error, each printed line by line.
   */
  const outputs: readonly string[] = [
    result.stdout,
    result.stderr,
  ];
  for (const text of outputs) {
    /**
     Non-blank lines of this stream.
     */
    const lines = text.split('\n')
      .filter(function nonBlank(candidate) {
        return candidate.trim() !== '';
      });
    for (const line of lines)
      print(line);
  }
  if (result.status !== 0) {
    print(`FAILED ${defaultWorkflow} was not started (gh exited ${String(result.status)})`);
    return failureExitCode;
  }
  return 0;
}
