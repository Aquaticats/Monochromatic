/**
 Follows one workflow run to its own end by reading what the run says about itself.

 @module
 */

import {
  ghProgram,
  millisecondsPerSecond,
} from './constants.ts';
import {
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
  parseRunOutcome,
  type RunOutcome,
} from './run-outcome.ts';
import { buildRunViewArguments, } from './service-arguments.ts';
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
};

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
 Read what one run says about itself from a single `gh run view` call.

 @param options - the repository scope and the bounds of the wait

 @param run - runs a program call and reports its status and output

 @param runId - numeric identifier of the run

 @returns what the run says about itself, or a miss that says why the call or its answer could not be read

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
   Answer of `gh run view`.
   */
  const view = await run({
    program: ghProgram,
    args: buildRunViewArguments({
      runId,
      ...repositoryScope(options)
    }),
    cwd: options.root,
  });
  return view.status === 0
    ? parseRunOutcome(view.stdout)
    : missingValue(failureReason(view));
}

/**
 Look at a run from one look on, sleeping between the looks, until the run says it ended.

 The answer of `gh run view` is the only verdict read here. A look that cannot be read costs one look, not the whole
 wait: a release must not be reported as failed because the GitHub API failed once while the run was still going.

 @param input - the run, the settings and the readers

 @param look - number of this look, from one

 @param alreadyRead - answer already read for this look, so a caller that checked it does not ask again

 @returns what the run said about itself once it ended, or a miss that says why it never did

 @example
 ```ts
 await followLook({ input: { options, run, sleep, print, workflow, runId }, look: 1 });
 ```
 */
async function followLook({
  input,
  look,
  alreadyRead,
}: {
  readonly input: FollowInput;
  readonly look: number;
  readonly alreadyRead?: Lookup<RunOutcome>;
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
    runId
  } = input;
  /**
   What the run says about itself, or why this look read nothing.
   */
  const lookup: Lookup<RunOutcome> = alreadyRead ?? await readRunOutcome({
    options,
    run,
    runId
  });
  if (lookup.found && isRunCompleted(lookup.value))
    return lookup;
  /**
   Seconds this wait may follow one run.
   */
  const boundSeconds = options.followAttempts * options.pollIntervalSeconds;
  if (look >= options.followAttempts)
    return lookup.found
      ? missingValue(describeStillGoing({
        outcome: lookup.value,
        boundSeconds
      }))
      : missingValue(`The run could not be read within ${describeDuration(boundSeconds)}: ${lookup.reason}`);
  print(
    lookup.found
      ? `${describeRunOutcome({
        workflow,
        runId,
        outcome: lookup.value
      })}; waiting up to ${describeDuration(boundSeconds)}`
      : `${workflow} run ${runId} could not be read (${lookup.reason}); waiting up to ${describeDuration(boundSeconds)}`,
  );
  await sleep(options.pollIntervalSeconds * millisecondsPerSecond);
  return await followLook({
    input,
    look: look + 1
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
}: {
  readonly options: FollowInput['options'];
  readonly run: WaitRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly print: (line: string) => void;
  readonly workflow: string;
  readonly runId: string;
  readonly alreadyRead?: Lookup<RunOutcome>;
}): Promise<Lookup<RunOutcome>> {
  return await followLook({
    input: {
      options,
      run,
      sleep,
      print,
      workflow,
      runId
    },
    look: 1,
    ...(alreadyRead === undefined ? {} : { alreadyRead })
  });
}
