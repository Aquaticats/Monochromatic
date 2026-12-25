/**
 Follows one workflow run to its own end by reading what the run says about itself.

 @module
 */

import {
  ghProgram,
  millisecondsPerSecond,
} from './constants.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import {
  describeDuration,
} from './publish-results.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import {
  describeRunOutcome,
  isRunCompleted,
  jobsStillGoing,
  parseJobsPage,
  parseRunOutcome,
  type RunOutcome,
  runPassed,
} from './run-outcome.ts';
import {
  buildRunArguments,
  buildRunJobsArguments,
} from './run-request-arguments.ts';
import { startJobsWithoutMachineAgain } from './start-again-jobs-that-got-no-machine.ts';
import type { WaitOptions, } from './wait-options.ts';

/**
 Runs one program call to completion and reports how it ended.
 */
export type WaitRunner = (call: ProgramCall) => Promise<ProgramResult>;

/**
 Repository argument of every `gh` call: the named repository, or none so `gh` reads the working directory.

 @param options - anything that may name the repository

 @returns an object to spread into a builder call

 @example
 ```ts
 repositoryScope(options);
 ```
 */
export function repositoryScope(options: { readonly repo?: string }): { readonly repo?: string } {
  return options.repo === undefined ? {} : { repo: options.repo };
}

/**
 Describe why a failed program call has no usable answer.

 @param result - finished call with a non-zero status

 @returns the call's error text, or its exit status when it printed none

 @example
 ```ts
 failureReason({ status: 1, stdout: '', stderr: 'not logged in' });
 ```
 */
export function failureReason(result: ProgramResult): string {
  return result.stderr
    .trim()
    === '' ? `gh exited with status ${String(result.status)}` : result.stderr
      .trim();
}


/**
 Everything one look at a run needs besides the look number.
 */
type FollowInput = {
  readonly options: Pick<WaitOptions, 'root' | 'repo' | 'pollIntervalSeconds' | 'followAttempts'>;
  readonly run: WaitRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly print: (line: string) => void;
  readonly workflow: string;
  readonly runId: string;
  /**
   Whether the failed jobs of a run are started again when GitHub had no machine for each of them.
   */
  readonly startAgain: boolean;
};

/**
 Say what a wait had done before it left a run.

 @param runId - numeric identifier of the run

 @param startedAfter - attempts after which the failed jobs were started again

 @returns a sentence to add to the reason, or an empty text when nothing was started again

 @example
 ```ts
 describeStarts({ runId: '77', startedAfter: [1] });
 ```
 */
function describeStarts({
  runId,
  startedAfter,
}: {
  readonly runId: string;
  readonly startedAfter: readonly number[];
}): string {
  /**
   How many times the failed jobs were started again.
   */
  const starts = startedAfter.length;
  return starts === 0
    ? ''
    : ` GitHub had no machine for some of its jobs, so this wait started the failed jobs again ${String(starts)} ${
      starts === 1 ? 'time' : 'times'
    }. Look with gh run view ${runId}, then run this command again.`;
}

/**
 Say why a run that never ended was left.

 @param outcome - the last thing the run said about itself

 @param boundSeconds - how long the wait was allowed to follow it

 @returns text naming what the wait was still waiting for

 @example
 ```ts
 describeStillGoing({ outcome, boundSeconds: 2400 });
 ```
 */
function describeStillGoing({
  outcome,
  boundSeconds,
}: {
  readonly outcome: RunOutcome;
  readonly boundSeconds: number;
}): string {
  /**
   Jobs the run had not ended when the wait left it.
   */
  const going = jobsStillGoing(outcome);
  return going.length === 0
    ? `The run was still going after ${describeDuration(boundSeconds)}, with status ${JSON.stringify(outcome.status)}.`
    : `The run was still going after ${describeDuration(boundSeconds)}, waiting for ${going.join(', ')}.`;
}

/**
 Read the jobs of a run, page by page until GitHub has listed as many as it says the run has.

 @param options - the repository scope and the bounds of the wait

 @param run - runs a program call and reports its status and output

 @param runId - numeric identifier of the run

 @param page - page to read, from 1

 @param read - the jobs of the pages before it

 @returns the jobs, or a miss that says why a page could not be read

 @example
 ```ts
 await readJobs({ options, run, runId: '77', page: 1, read: [] });
 ```
 */
async function readJobs({
  options,
  run,
  runId,
  page,
  read,
}: {
  readonly options: FollowInput['options'];
  readonly run: WaitRunner;
  readonly runId: string;
  readonly page: number;
  readonly read: readonly unknown[];
}): Promise<Lookup<readonly unknown[]>> {
  /**
   Answer about one page of the jobs.
   */
  const answer = await run({
    program: ghProgram,
    args: buildRunJobsArguments({
      runId,
      page,
      ...repositoryScope(options)
    }),
    cwd: options.root,
  });
  if (answer.status !== 0)
    return missingValue(failureReason(answer));
  /**
   The page read out of the answer.
   */
  const listed = parseJobsPage(answer.stdout);
  if (!listed.found)
    return listed;
  /**
   How many jobs the run has, and those of this page.
   */
  const {
    total,
    jobs: ofPage,
  } = listed.value;
  /**
   The jobs of every page so far.
   */
  const jobs = [
    ...read,
    ...ofPage,
  ];
  // An empty page ends the reading too, so a total GitHub never reaches cannot keep it going.
  if ((jobs.length >= total) || (ofPage.length === 0))
    return foundValue(jobs);
  return await readJobs({
    options,
    run,
    runId,
    page: page + 1,
    read: jobs,
  });
}

/**
 Read what one run says about itself: the run and the jobs of its latest attempt.

 @param options - the repository scope and the bounds of the wait

 @param run - runs a program call and reports its status and output

 @param runId - numeric identifier of the run

 @returns what the run says about itself, or a miss that says why a request or its answer could not be read

 @example
 ```ts
 await readRunOutcome({ options, run, runId: '77' });
 ```
 */
export async function readRunOutcome({
  options,
  run,
  runId,
}: {
  readonly options: FollowInput['options'];
  readonly run: WaitRunner;
  readonly runId: string;
}): Promise<Lookup<RunOutcome>> {
  /**
   Answer about the run.
   */
  const view = await run({
    program: ghProgram,
    args: buildRunArguments({
      runId,
      ...repositoryScope(options)
    }),
    cwd: options.root,
  });
  if (view.status !== 0)
    return missingValue(failureReason(view));
  /**
   The jobs of the run.
   */
  const jobs = await readJobs({
    options,
    run,
    runId,
    page: 1,
    read: [],
  });
  if (!jobs.found)
    return jobs;
  return parseRunOutcome({
    run: view.stdout,
    jobs: jobs.value,
  });
}

/**
 Look at a run from one look on, sleeping between the looks, until the run says it ended.

 The run's own answer is the only verdict read here. A look that cannot be read costs one look, not the whole
 wait: a release must not be reported as failed because the GitHub API failed once while the run was still going.

 @param input - the run, the settings and the readers

 @param look - number of this look, from one

 @param alreadyRead - answer already read for this look, so a caller that checked it does not ask again

 @param startedAfter - attempts after which the failed jobs were started again; an answer that still describes the
 last of them is not taken as news

 @returns what the run said about itself once it ended, or a miss that says why it never did

 @example
 ```ts
 await followLook({ input: { options, run, sleep, print, workflow, runId, startAgain: true }, look: 1, startedAfter: [] });
 ```
 */
async function followLook({
  input,
  look,
  alreadyRead,
  startedAfter,
}: {
  readonly input: FollowInput;
  readonly look: number;
  readonly alreadyRead?: Lookup<RunOutcome>;
  readonly startedAfter: readonly number[];
}): Promise<Lookup<RunOutcome>> {
  /**
   Parts of the input this look uses.
   */
  const {
    options,
    run,
    sleep,
    print,
    workflow,
    runId,
    startAgain
  } = input;
  /**
   What the run says about itself, or why this look read nothing.
   */
  const lookup: Lookup<RunOutcome> = alreadyRead ?? await readRunOutcome({
    options,
    run,
    runId
  });
  /**
   Seconds this wait may follow one run.
   */
  const boundSeconds = options.followAttempts * options.pollIntervalSeconds;
  /**
   Attempt the answer describes; an answer that names none is taken for the first.
   */
  const attempt = lookup.found
    ? (lookup.value
      .attempt
      ?? 1)
    : 1;
  /**
   Attempt after which the failed jobs were last started again, when they were.
   */
  const lastStarted = startedAfter.at(-1);
  /**
   True while GitHub still answers with the attempt that was already started again, whose conclusion is old news.
   */
  const oldAttempt = lookup.found
    && (lastStarted !== undefined)
    && (attempt <= lastStarted);
  if (lookup.found
    && (!oldAttempt)
    && isRunCompleted(lookup.value)) {
    if (!startAgain)
      return lookup;
    /**
     Whether the run's verdict stands, or the wait goes on.
     */
    const after = await startJobsWithoutMachineAgain({
      options,
      run,
      print,
      workflow,
      runId,
      outcome: lookup.value,
      timeLeft: look < options.followAttempts,
      boundSeconds
    });
    if (after === 'verdict-stands') {
      if ((startedAfter.length > 0) && (!runPassed(lookup.value)))
        print(`${workflow} run ${runId}:${describeStarts({
          runId,
          startedAfter
        })}`);
      return lookup;
    }
    await sleep(options.pollIntervalSeconds * millisecondsPerSecond);
    return await followLook({
      input,
      look: look + 1,
      startedAfter: after === 'started-again' ? [
        ...startedAfter,
        attempt
      ] : startedAfter
    });
  }
  if (look >= options.followAttempts) {
    /**
     What the wait had done, for the reason it gives.
     */
    const starts = describeStarts({
      runId,
      startedAfter
    });
    if (!lookup.found)
      return missingValue(`The run could not be read within ${describeDuration(boundSeconds)}: ${lookup.reason}${starts}`);
    return missingValue(
      oldAttempt
        ? `No attempt after attempt ${String(lastStarted)} showed within ${describeDuration(boundSeconds)}.${starts}`
        : `${describeStillGoing({
          outcome: lookup.value,
          boundSeconds
        })}${starts}`,
    );
  }
  print(
    lookup.found
      ? `${
        oldAttempt
          ? `${workflow} run ${runId} still shows attempt ${String(attempt)}`
          : describeRunOutcome({
            workflow,
            runId,
            outcome: lookup.value
          })
      }; waiting up to ${describeDuration(boundSeconds)}`
      : `${workflow} run ${runId} could not be read (${lookup.reason}); waiting up to ${describeDuration(boundSeconds)}`,
  );
  await sleep(options.pollIntervalSeconds * millisecondsPerSecond);
  return await followLook({
    input,
    look: look + 1,
    startedAfter
  });
}

/**
 Follow one workflow run to its own end, bounded by the look limit and the poll interval.

 Every look at a run that has not ended prints what the run says about itself, so a run that takes a while says which
 jobs it is still running instead of looking stuck, and a look that could not be read costs one look rather than the
 whole wait. The caller prints the verdict, from the outcome this returns.

 @param options - the repository scope and the bounds of the wait

 @param run - runs a program call and reports its status and output

 @param sleep - waits the given milliseconds

 @param print - prints one line

 @param workflow - workflow file of the run, for the lines that name it

 @param runId - numeric identifier of the run

 @param alreadyRead - answer already read for the first look, when the caller checked it before following

 @param startAgain - true to start the failed jobs of the run again when GitHub had no machine for each of them; the
 new attempt is followed within the same bound

 @returns what the run said when it ended, or a miss that says why it never did

 @example
 ```ts
 await followRunOutcome({ options, run, sleep, print, workflow: 'cargo-publish.yml', runId: '77' });
 ```
 */
export async function followRunOutcome({
  options,
  run,
  sleep,
  print,
  workflow,
  runId,
  alreadyRead,
  startAgain,
}: {
  readonly options: FollowInput['options'];
  readonly run: WaitRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly print: (line: string) => void;
  readonly workflow: string;
  readonly runId: string;
  readonly alreadyRead?: Lookup<RunOutcome>;
  readonly startAgain: boolean;
}): Promise<Lookup<RunOutcome>> {
  return await followLook({
    input: {
      options,
      run,
      sleep,
      print,
      workflow,
      runId,
      startAgain
    },
    look: 1,
    startedAfter: [],
    ...(alreadyRead === undefined ? {} : { alreadyRead })
  });
}
