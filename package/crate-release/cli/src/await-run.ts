import {
  defaultBranchName,
  failureExitCode,
  ghProgram,
  millisecondsPerSecond,
  releaseWorkflow,
  releaseWorkflowName,
} from './constants.ts';
import type { AwaitOptions } from './await-options.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { CrateReleaseError } from './error.ts';
import { readPackageVersion } from './package-version.ts';
import { askGithubWithinItsRateLimit } from './ask-github-within-its-rate-limit.ts';
import { describeDuration } from './publish-results.ts';
import {
  rehearsalBranchName,
  releaseBranchName,
} from './release-branch-names.ts';
import { selectPublishRun } from './publish-run-selection.ts';
import {
  describeRunFailures,
  describeRunOutcome,
  releaseJobsThatDidNotPass,
} from './run-outcome.ts';
import type { DispatchedRun } from './run-results.ts';
import { buildDispatchedRunListArguments } from './run-request-arguments.ts';
import { buildManifestContentsArguments } from './contents-arguments.ts';
import { buildAwaitCommandLine } from './service-arguments.ts';
import {
  checkPublishedRun,
  failureReason,
  followRunOutcome,
  readRunOutcome,
  repositoryScope,
  type WaitRunner,
} from './wait-run.ts';

/**
 Everything the look for the publish run needs besides the attempt number.
 */
type LookInput = {
  readonly options: AwaitOptions;
  readonly run: WaitRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly notBefore: string;
};

/**
 Build the `gh api` arguments that read the crate's manifest at a commit.

 @param options - validated await options

 @param sha - commit to read the manifest at

 @returns the arguments, or a miss that carries the refusal when the commit is not a hash the API could have written

 @example
 ```ts
 manifestReadArguments({ options, sha: 'abc1234' });
 ```
 */
function manifestReadArguments({
  options,
  sha,
}: {
  readonly options: AwaitOptions;
  readonly sha: string;
}): Lookup<readonly string[]> {
  try {
    return foundValue(buildManifestContentsArguments({
      manifestPath: options.manifestPath,
      sha,
      ...repositoryScope(options)
    }));
  }
  catch (error) {
    if (error instanceof CrateReleaseError)
      return missingValue(error.message);
    throw error;
  }
}

/**
 Read the version a commit holds in the crate's manifest.

 @param options - validated await options

 @param run - runs a program call and reports its status and output

 @param sha - commit to read the manifest at

 @returns the version, or a miss that carries the reason `gh` or the manifest gave

 @example
 ```ts
 await readManifestVersion({ options, run, sha: 'abc1234' });
 ```
 */
async function readManifestVersion({
  options,
  run,
  sha,
}: {
  readonly options: AwaitOptions;
  readonly run: WaitRunner;
  readonly sha: string;
}): Promise<Lookup<string>> {
  /**
   The arguments of the read, or why the commit is not a hash the API could have written.
   */
  const args = manifestReadArguments({
    options,
    sha
  });
  if (!args.found)
    return args;
  /**
   Answer of `gh api`.
   */
  const contents = await run({
    program: ghProgram,
    args: args.value,
    cwd: options.root,
  });
  return contents.status === 0 ? readPackageVersion(contents.stdout) : missingValue(failureReason(contents));
}

/**
 Look for the publish run that the release run started, from one attempt on, sleeping between attempts.

 The attempts are a bounded chain (the attempt limit), each waiting for the previous one, so the recursion is as deep
 as the limit and no deeper.

 @param input - options, program runner, sleeper and the creation time of the release run

 @param attempt - number of this attempt, from one

 @returns the run, or a miss that carries the last reason

 @example
 ```ts
 await findPublishRun({ input, attempt: 1 });
 ```
 */
async function findPublishRun({
  input,
  attempt,
  rehearsal,
}: {
  readonly input: LookInput;
  readonly attempt: number;
  readonly rehearsal: boolean;
}): Promise<Lookup<{
  readonly run: DispatchedRun;
  readonly rehearsal: boolean;
}>> {
  /**
   Parts of the input this attempt uses.
   */
  const {
    options,
    run,
    sleep,
    notBefore
  } = input;
  /**
   The branch whose runs are listed.
   */
  const branch = rehearsal
    ? rehearsalBranchName({
      crate: options.crateName,
      version: options.version,
    })
    : releaseBranchName({
      crate: options.crateName,
      version: options.version,
    });
  /**
   The listing of the runs of the release branch.
   */
  const listing = await run({
    program: ghProgram,
    args: buildDispatchedRunListArguments({
      workflow: options.workflow,
      branch,
      limit: options.runLimit,
      ...repositoryScope(options)
    }),
    cwd: options.root,
  });
  /**
   The publish run, when the listing succeeded and holds it.
   */
  const lookup: Lookup<DispatchedRun> = listing.status === 0
    ? await selectPublishRun({
      listing: listing.stdout,
      notBefore,
      version: options.version,
      manifestPath: options.manifestPath,
      readVersion: async function readVersionAt(sha) {
        return await readManifestVersion({
          options,
          run,
          sha
        });
      }
    })
    : missingValue(failureReason(listing));
  if (lookup.found) {
    return foundValue({
      run: lookup.value,
      rehearsal,
    });
  }
  if (attempt >= options.attempts)
    return lookup;
  await sleep(options.pollIntervalSeconds * millisecondsPerSecond);
  return await findPublishRun({
    input,
    attempt: attempt + 1,
    rehearsal,
  });
}

/**
 Wait for a release workflow run, then for the publish run it started, then check crates.io and the GitHub release.

 Before following anything, the wait checks that the given run belongs to the release workflow: a run of another
 workflow ends at once with a refusal naming that workflow, because following it would report the wrong run and could
 take another workflow's run for the publish run. The release run is then followed to its own end, and the verdict is
 what the run says about itself, never the exit status of a watcher: `gh run watch --exit-status` exits 1 for its own
 failures too. A release run or publish run that failed only because GitHub had no machine for some of its jobs has
 those jobs started again and is followed on, within the same bound (see `startJobsWithoutMachineAgain`). When the run failed, the publish run is never looked for, because a failed release run starts none; the
 report names the failing job and step and the run whose log names it. When it succeeded, the publish run is the
 earliest manually started run of the publish workflow that was created at or after the release run and was built from
 a commit whose crate manifest holds the version being released (see `selectPublishRun`), so a publish run that
 someone else dispatched in the same window on another commit cannot be taken for it.

 @param options - validated await options

 @param run - runs a program call and reports its status and output

 @param sleep - waits the given milliseconds

 @param print - prints one line

 @returns zero when the whole release is published, the failure status otherwise

 @example
 ```ts
 await awaitRelease({ options, run, sleep, print: console.log });
 ```
 */
export async function awaitRelease({
  options,
  run,
  sleep,
  print,
}: {
  readonly options: AwaitOptions;
  readonly run: WaitRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly print: (line: string) => void;
}): Promise<number> {
  /**
   Runs every call, spending as few of the account's GitHub requests as it can and outlasting a refusal for a rate
   limit, which is no failure of the release.
   */
  const sparing = askGithubWithinItsRateLimit({
    run,
    sleep,
    print,
  });
  /**
   First answer about the given run, read before anything is followed so a run of another workflow is refused at once.
   */
  const firstAnswer = await readRunOutcome({
    options,
    run: sparing,
    runId: options.releaseRunId
  });
  if (firstAnswer.found) {
    /**
     Workflow the given run belongs to, as GitHub reports it.
     */
    const { workflowName } = firstAnswer.value;
    if (workflowName !== releaseWorkflowName) {
      print(
        `REFUSED run ${options.releaseRunId} belongs to workflow ${JSON.stringify(workflowName)}, not ${releaseWorkflow}.`,
      );
      print(
        `release.wait takes the run the release command printed after RELEASE STARTED; find it with: gh run list --workflow=${releaseWorkflow} --limit=1`,
      );
      return failureExitCode;
    }
  }
  print(`${releaseWorkflow} run ${options.releaseRunId}`);
  /**
   What the release run says about itself: its creation time, and how it ended once it has.
   */
  const release = await followRunOutcome({
    options,
    run: sparing,
    sleep,
    print,
    workflow: releaseWorkflow,
    runId: options.releaseRunId,
    alreadyRead: firstAnswer,
    // Safe for the release run: a job that got no machine ran no step, so it pushed, published and dispatched nothing.
    startAgain: true
  });
  if (!release.found) {
    print(`RELEASE RUN NOT FINISHED: ${release.reason}`);
    /**
     Why the release run gave no outcome.
     */
    const { reason } = release;
    if (reason.startsWith('The run could not be read within')) {
      print(
        `Whether ${releaseWorkflow} run ${options.releaseRunId} ended is unknown; go on waiting with: ${
          buildAwaitCommandLine({
            crate: options.crateName,
            version: options.version,
            runId: options.releaseRunId,
            ...(options.repo === undefined ? {} : { repo: options.repo }),
            ...(options.rehearsal === true ? { dryRun: true } : {}),
            ...(options.buildAndTestOnly === true ? { buildAndTestOnly: true } : {}),
          })
        }`,
      );
    }
    return failureExitCode;
  }
  print(describeRunOutcome({
    workflow: releaseWorkflow,
    runId: options.releaseRunId,
    outcome: release.value
  }));
  /**
   The named release jobs of the release run that did not pass.
   */
  const releaseFailures = releaseJobsThatDidNotPass(release.value);
  if (releaseFailures.length > 0) {
    for (const line of describeRunFailures(release.value))
      print(line);
    print(
      `RELEASE RUN FAILED: no publish was started. Read its log with: gh run view ${options.releaseRunId} --log-failed`,
    );
    return failureExitCode;
  }
  /**
   When the release run was created, from the same answer: a publish run older than it cannot be the one it started.
   */
  const { createdAt: releaseCreatedAt } = release.value;
  /**
   Whether this wait follows a rehearsal: the command names it, or the release run was dispatched off the default
   branch.
   */
  const releaseOutcome = release.value;
  /**
   The branch the release run ran on, when GitHub named one.
   */
  const { headBranch } = releaseOutcome;
  /**
   Whether this wait follows a rehearsal.
   */
  const rehearsal = (options.rehearsal === true)
    || ((headBranch !== undefined) && (headBranch !== defaultBranchName));
  /**
   The publish run the release run started, or why none turned up.
   */
  const publishRun = await findPublishRun({
    input: {
      options,
      run: sparing,
      sleep,
      notBefore: releaseCreatedAt
    },
    attempt: 1,
    rehearsal,
  });
  if (!publishRun.found) {
    print(
      `no ${options.workflow} run was started since ${releaseCreatedAt} within ${describeDuration(options.attempts * options.pollIntervalSeconds)}`,
    );
    print(`last result: ${publishRun.reason}`);
    return failureExitCode;
  }
  /**
   The found publish run and its rehearsal flag.
   */
  const foundPublishRun = publishRun.value;
  /**
   The run and the rehearsal flag it carries.
   */
  const {
    run: foundRun,
    rehearsal: isRehearsal,
  } = foundPublishRun;
  /**
   Commit and identifier of the publish run.
   */
  const {
    headSha,
    runId: publishRunId,
  } = foundRun;
  print(`publish run built from ${headSha}`);
  /**
   Command that waits for the long checks beside the release too.
   */
  const checksWaitCommand = [
    'crate-release-await',
    '--crate',
    options.crateName,
    ...(options.repo === undefined ? [] : [
      '--repo',
      options.repo
    ]),
    ...(isRehearsal ? ['--dry-run'] : []),
    '--wait-for-checks',
    options.releaseRunId,
    options.version
  ].join(' ');
  /**
   Whether this wait follows the long checks of the publish run.
   */
  const waitForChecks = options.buildAndTestOnly === true
    ? false
    : (isRehearsal ? (options.noWaitForChecks !== true) : options.waitForChecks);
  return await checkPublishedRun({
    options,
    run: sparing,
    sleep,
    runId: publishRunId,
    print,
    // The publish run too: the jobs started again never ran, and they are what the missing crate or archives wait on.
    startAgain: true,
    waitForChecks,
    checksWaitCommand,
    rehearsal: isRehearsal,
    buildAndTestOnly: options.buildAndTestOnly === true,
  });
}
