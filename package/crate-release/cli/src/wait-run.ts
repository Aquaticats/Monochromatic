import { askGithubWithinItsRateLimit } from './ask-github-within-its-rate-limit.ts';
import {
  curlProgram,
  failureExitCode,
  ghProgram,
  millisecondsPerSecond,
} from './constants.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { cratesIoRoute } from './crates-io-version-label.ts';
import {
  type CratesIoCheck,
  describeDuration,
  expandTemplate,
  formatPublishResult,
  parseAssetNames,
  parseCratesIoCheck,
  selectRunId,
} from './publish-results.ts';
import {
  failureReason,
  followRunOutcome,
  repositoryScope,
  type WaitRunner,
} from './follow-run.ts';
import type { ProgramResult, } from './run-program.ts';
import {
  decidingJobsPassedAndOnlyChecksOpen,
  releaseJobsThatDidNotPass,
  type RunOutcome,
} from './run-outcome.ts';
import {
  describeReleaseCheckStatus,
  printRehearsalReport,
} from './release-check-status-line.ts';
import { buildRunListArguments } from './run-request-arguments.ts';
import {
  buildCratesIoArguments,
  buildReleaseAssetsArguments,
} from './service-arguments.ts';
import type { WaitOptions } from './wait-options.ts';
import { yankOlderVersions } from './yank-older-versions.ts';

export {
  failureReason,
  followRunOutcome,
  readRunOutcome,
  repositoryScope,
  type WaitRunner,
} from './follow-run.ts';

/**
 Everything the lookups need besides the attempt number.
 */
type LookInput = {
  readonly options: WaitOptions;
  readonly run: WaitRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
};

/**
 Look for the workflow run of the commit from one attempt on, sleeping between attempts.

 The attempts are a bounded chain (the attempt limit), each waiting for the previous one, so the recursion is as deep
 as the limit and no deeper.

 @param input - options, program runner and sleeper

 @param attempt - number of this attempt, from one

 @returns the run identifier, or a miss that carries the last reason

 @example
 ```ts
 await findRun({ input, attempt: 1 });
 ```
 */
async function findRun({
  input,
  attempt,
}: {
  readonly input: LookInput;
  readonly attempt: number;
}): Promise<Lookup<string>> {
  /**
   Parts of the input this attempt uses.
   */
  const {
    options,
    run,
    sleep
  } = input;
  /**
   The listing of the workflow's runs.
   */
  const listing = await run({
    program: ghProgram,
    args: buildRunListArguments({
      workflow: options.workflow,
      limit: options.runLimit,
      ...repositoryScope(options)
    }),
    cwd: options.root,
  });
  /**
   The run of the commit, when the listing succeeded and holds it.
   */
  const lookup: Lookup<string> = listing.status === 0
    ? selectRunId({
      listing: listing.stdout,
      sha: options.sha
    })
    : missingValue(failureReason(listing));
  if (lookup.found || (attempt >= options.attempts))
    return lookup;
  await sleep(options.pollIntervalSeconds * millisecondsPerSecond);
  return await findRun({
    input,
    attempt: attempt + 1
  });
}

/**
 Turn the answer of `gh api` for one release into the asset names or the reason they are unknown.

 @param release - finished `gh api` call

 @returns the asset names, or a miss that carries the `gh` error text

 @example
 ```ts
 releaseAssets(result);
 ```
 */
function releaseAssets(release: ProgramResult): Lookup<readonly string[]> {
  return release.status === 0 ? foundValue(parseAssetNames(release.stdout)) : missingValue(failureReason(release));
}

/**
 The settings the check of a found publish run reads.
 */
export type PublishCheckInput = Pick<
  WaitOptions,
  | 'root' | 'crateName' | 'version' | 'repo' | 'workflow' | 'tagTemplate' | 'assetTemplates'
    | 'userAgent' | 'maxTimeSeconds' | 'pollIntervalSeconds' | 'followAttempts' | 'shipsReleaseArchives'
    | 'olderVersions' | 'expectsReleaseChecks'
  >;

/**
 Whether a publish run can stop being followed before the run itself ends: a deciding job failed, or every deciding job
 passed and only the long checks remain.

 @param value - what the publish run says about itself

 @returns true when the release is decided or failed

 @example
 ```ts
 decidingReleaseSettled(outcome);
 ```
 */
function decidingReleaseSettled(value: RunOutcome): boolean {
  /**
   Deciding jobs that ended without passing.
   */
  const failed = releaseJobsThatDidNotPass(value);
  if (failed.length > 0)
    return true;
  return decidingJobsPassedAndOnlyChecksOpen(value);
}

/**
 Link of a run, from its answer or the named repository.

 @param outcome - what the run says about itself

 @param repo - repository named on the command line, when one was

 @param runId - numeric run identifier

 @returns the link, or an empty text when neither names one

 @example
 ```ts
 runLinkOf({ outcome, repo: 'o/r', runId: '77' });
 ```
 */
function runLinkOf({
  outcome,
  repo,
  runId,
}: {
  readonly outcome: Lookup<RunOutcome>;
  readonly repo?: string;
  readonly runId: string;
}): string {
  if (!outcome.found)
    return '';
  /**
   What the run says about itself.
   */
  const { value } = outcome;
  if (value.link !== undefined)
    return value.link;
  if (repo === undefined)
    return '';
  return `https://github.com/${repo}/actions/runs/${runId}`;
}

/**
 Follow a publish workflow run to its own end, then check crates.io and the GitHub release.

 The run is the one that publishes the crate and the one whose jobs build and upload the archives, so the archives the
 release holds come from it, never from the release run that dispatched it.

 A run that is still going says which jobs it is still running, and the wait keeps following it until the look limit;
 a run that never ended is reported as still going rather than passed or failed.

 A version that never goes to crates.io (`-alpha.N`, `-beta.N` and every form the label rule does not name) is not
 looked up there: the report says crates.io was skipped and why, and the result depends on the workflow run and the
 GitHub release.

 A failed workflow run does not skip the checks, so the report shows everything that is and is not in place. The result
 is zero only when the run ended with success, crates.io has the version, and the release holds every expected asset.

 When all of that is in place and the version went to crates.io, the crate's older versions are yanked there, unless the
 registry says they stay (see `yankOlderVersions`), and only then is the verdict printed, as the last line. A publish that
 is not complete yanks nothing, because the older version is then the one people can still use.

 @param options - the crate, its version and the check settings

 @param run - runs a program call and reports its status and output

 @param sleep - waits the given milliseconds between two looks at the run

 @param runId - numeric identifier of the publish run

 @param print - prints one line

 @param startAgain - true to start the failed jobs of the run again when GitHub had no machine for each of them

 @returns zero when the publish is complete and no older version is left to yank, the failure status otherwise

 @param waitForChecks - true to follow the run until it ends; false to stop once the deciding jobs passed or failed

 @param checksWaitCommand - command printed for waiting on the long checks too

 @example
 ```ts
 await checkPublishedRun({ options, run, sleep, runId: '77', print: console.log });
 ```
 */
export async function checkPublishedRun({
  options,
  run,
  sleep,
  runId,
  print,
  startAgain = false,
  waitForChecks = true,
  checksWaitCommand = '',
  rehearsal = false,
  buildAndTestOnly = false,
}: {
  readonly options: PublishCheckInput;
  readonly run: WaitRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly runId: string;
  readonly print: (line: string) => void;
  readonly startAgain?: boolean;
  readonly waitForChecks?: boolean;
  readonly checksWaitCommand?: string;
  readonly rehearsal?: boolean;
  readonly buildAndTestOnly?: boolean;
}): Promise<number> {
  /**
   What the run said about itself when it ended, or why it never did.
   */
  const outcome = await followRunOutcome({
    options,
    run,
    sleep,
    print,
    workflow: options.workflow,
    runId,
    startAgain,
    ...(waitForChecks ? {} : { stopWhen: decidingReleaseSettled }),
  });
  if (rehearsal)
    return printRehearsalReport({
      workflow: options.workflow,
      runId,
      outcome,
      waitCommand: checksWaitCommand,
      waitedForChecks: waitForChecks,
      expectsReleaseChecks: options.expectsReleaseChecks === true,
      buildAndTestOnly,
      print,
    });
  /**
   Whether the label rule sends the version to crates.io, and why not when it does not.
   */
  const route = cratesIoRoute(options.version);
  /**
   How the crates.io check stands; a version that never goes there is skipped without asking.
   */
  const cratesIo: CratesIoCheck = route.goes
    ? parseCratesIoCheck(await run({
      program: curlProgram,
      args: buildCratesIoArguments({
        crateName: options.crateName,
        version: options.version,
        userAgent: options.userAgent,
        maxTimeSeconds: options.maxTimeSeconds,
      }),
      cwd: options.root,
    }))
    : {
      state: 'skipped',
      reason: route.reason
    };
  /**
   Tag of the release.
   */
  const tag = expandTemplate({
    template: options.tagTemplate,
    crateName: options.crateName,
    version: options.version
  });
  /**
   Asset names of the release, never asked for when the crate has no GitHub release.
   */
  const release = options.shipsReleaseArchives
    ? releaseAssets(await run({
      program: ghProgram,
      args: buildReleaseAssetsArguments({
        tag,
        ...repositoryScope(options)
      }),
      cwd: options.root,
    }))
    : foundValue([]);
  /**
   What was found, and whether it is complete.
   */
  const report = formatPublishResult({
    workflow: options.workflow,
    runId,
    outcome,
    version: options.version,
    cratesIo,
    tag,
    expectedAssets: options.assetTemplates
      .map(function expandAsset(template) {
        return expandTemplate({
          template,
          crateName: options.crateName,
          version: options.version
        });
      }),
    release,
    shipsReleaseArchives: options.shipsReleaseArchives,
  });
  /**
   Link of the run, from its answer or the named repository.
   */
  const runLink = runLinkOf({
    outcome,
    ...(options.repo === undefined ? {} : { repo: options.repo }),
    runId,
  });
  /**
   Line about the long checks beside the release, when any still run or ended red.
   */
  const checksLine = outcome.found
    ? describeReleaseCheckStatus({
      outcome: outcome.value,
      runLink,
      waitCommand: checksWaitCommand,
      expectsChecks: options.expectsReleaseChecks === true,
    })
    : missingValue('The run gave no outcome.');
  /**
   What was found, with the check line before the verdict.
   */
  const lines = [...report.lines];
  if (checksLine.found) {
    /**
     Verdict, which stays the last line.
     */
    const verdict = lines.pop();
    if (verdict !== undefined) {
      lines.push(
        checksLine.value,
        verdict,
      );
    }
  }
  if ((!report.ok) || (!route.goes)) {
    for (const line of lines)
      print(line);
    return report.ok ? 0 : failureExitCode;
  }
  /**
   What was found, and the verdict, which is the last line of a wait: whoever stops reading at it has not cut off the
   yanks; how many lines come before it.
   */
  const findings = lines.length - 1;
  for (const line of lines.slice(
    0,
    findings
  ))
    print(line);
  /**
   Zero when no older version is left to yank.
   */
  const yankStatus = await yankOlderVersions({
    options,
    run,
    sleep,
    print
  });
  if (yankStatus === 0) {
    for (const verdict of lines.slice(findings))
      print(verdict);
  }
  return yankStatus;
}

/**
 Wait for the publish workflow run of a commit, then check crates.io and the GitHub release.

 The wait is bounded by the attempt limit and the poll interval. A failed workflow run does not skip the checks, so the
 report shows everything that is and is not in place. The result is zero only when the workflow succeeded, crates.io
 has the version, and the release holds every expected asset.

 @param options - validated wait options

 @param run - runs a program call and reports its status and output

 @param sleep - waits the given milliseconds

 @param print - prints one line

 @returns zero when the publish is complete, the failure status otherwise

 @example
 ```ts
 await waitForPublish({ options, run, sleep, print: console.log });
 ```
 */
export async function waitForPublish({
  options,
  run,
  sleep,
  print,
}: {
  readonly options: WaitOptions;
  readonly run: WaitRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly print: (line: string) => void;
}): Promise<number> {
  /**
   Runs every call, spending as few of the account's GitHub requests as it can and outlasting a refusal for a rate
   limit.
   */
  const sparing = askGithubWithinItsRateLimit({
    run,
    sleep,
    print,
  });
  /**
   The run of the commit, or why none turned up.
   */
  const runLookup = await findRun({
    input: {
      options,
      run: sparing,
      sleep
    },
    attempt: 1
  });
  if (!runLookup.found) {
    print(
      `no ${options.workflow} run for ${options.sha} within ${describeDuration(options.attempts * options.pollIntervalSeconds)}`,
    );
    print(`last result: ${runLookup.reason}`);
    return failureExitCode;
  }
  return await checkPublishedRun({
    options,
    run: sparing,
    sleep,
    runId: runLookup.value,
    print
  });
}
