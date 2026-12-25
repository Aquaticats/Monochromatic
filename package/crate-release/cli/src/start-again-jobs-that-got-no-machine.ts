/**
 Tells a run that failed only because GitHub had no machine for some of its jobs from a run whose work failed, and
 starts such jobs again.

 A job counts as one that got no machine when all of these hold: it was cancelled, it reports no step, and GitHub's
 own annotation on it says no hosted runner acquired it. The run itself must have concluded `failure`: a run a person
 cancels concludes `cancelled`, so it is left alone even when one of its jobs was still waiting for a machine.

 @module
 */

import { formatCommandLine } from './command-line.ts';
import {
  ghProgram,
  noMachineAnnotation,
} from './constants.ts';
import {
  isRecord,
  parseJson,
} from './json-value.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import { describeDuration } from './publish-results.ts';
import {
  jobsThatDidNotPass,
  type RunJob,
  type RunOutcome,
} from './run-outcome.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import {
  buildRerunFailedArguments,
  buildRerunFailedRequestArguments,
} from './run-request-arguments.ts';
import { buildJobAnnotationsArguments } from './service-arguments.ts';

/**
 Conclusion GitHub gives a run in which a job did not pass and no person cancelled the run.
 */
const failedRunConclusion = 'failure';

/**
 Conclusion GitHub gives a job it ended without running it to its end.
 */
const cancelledJobConclusion = 'cancelled';

/**
 What the calls of this module need.
 */
type GhInput = {
  readonly options: {
    readonly root: string;
    readonly repo?: string;
  };
  readonly run: (call: ProgramCall) => Promise<ProgramResult>;
};

/**
 Say what a failed `gh` call said.

 @param result - finished call with a non-zero status

 @returns the call's error text, or its exit status when it printed none

 @example
 ```ts
 ghFailure({ status: 1, stdout: '', stderr: '' });
 ```
 */
function ghFailure(result: ProgramResult): string {
  /**
   Error text of the call.
   */
  const text = result.stderr
    .trim();
  return text === '' ? `gh exited with status ${String(result.status)}` : text;
}

/**
 Read whether GitHub's annotations say no machine took one job.

 @param options - repository root and repository

 @param run - runs a program call and reports its status and output

 @param jobId - numeric identifier of the job

 @returns true when an annotation says so, false when none does, or a miss that says why they could not be read

 @example
 ```ts
 await readNoMachine({ options, run, jobId: '123' });
 ```
 */
async function readNoMachine({
  options,
  run,
  jobId,
}: GhInput & { readonly jobId: string }): Promise<Lookup<boolean>> {
  /**
   Answer of `gh api`.
   */
  const answer = await run({
    program: ghProgram,
    args: buildJobAnnotationsArguments({
      jobId,
      ...(options.repo === undefined ? {} : { repo: options.repo })
    }),
    cwd: options.root,
  });
  if (answer.status !== 0)
    return missingValue(ghFailure(answer));
  /**
   Parsed annotations.
   */
  const annotations = parseJson(answer.stdout);
  if (!annotations.found)
    return annotations;
  if (!Array.isArray(annotations.value))
    return missingValue('The annotations answer is not a list.');
  return foundValue((annotations.value as readonly unknown[])
    .some(function saysNoMachine(annotation) {
      return isRecord(annotation) && (annotation.message === noMachineAnnotation);
    }));
}

/**
 Find the jobs to start again: those of a failed run in which every job that did not pass got no machine.

 @param options - repository root and repository

 @param run - runs a program call and reports its status and output

 @param outcome - what the ended run says about itself

 @returns the names of the jobs when every job that did not pass got no machine; an empty list when the run's verdict
 stands; a miss when annotations could not be read and nothing else decides

 @example
 ```ts
 await findJobsWithoutMachine({ options, run, outcome });
 ```
 */
export async function findJobsWithoutMachine({
  options,
  run,
  outcome,
}: GhInput & { readonly outcome: RunOutcome }): Promise<Lookup<readonly string[]>> {
  if (outcome.conclusion !== failedRunConclusion)
    return foundValue([]);
  /**
   Jobs that keep the run from passing.
   */
  const failed = jobsThatDidNotPass(outcome);
  /**
   True when one of them ran, was not cancelled, or cannot be asked about, which settles the question without a call.
   */
  const oneRan = failed.some(function couldNotHaveMissedAMachine(job) {
    return (job.conclusion !== cancelledJobConclusion)
      || (job.steps
        .length
        > 0)
      || (job.databaseId === undefined);
  });
  if (oneRan)
    return foundValue([]);
  /**
   What the annotations of each such job say.
   */
  const answers = await Promise.all(failed.map(async function askAbout(job: RunJob) {
    return await readNoMachine({
      options,
      run,
      jobId: String(job.databaseId)
    });
  }));
  if (answers.some(function saysOtherwise(answer) {
    return answer.found && (!answer.value);
  }))
    return foundValue([]);
  /**
   First job whose annotations could not be read.
   */
  const unread = answers.find(function wasNotRead(answer) {
    return !answer.found;
  });
  if ((unread !== undefined) && (!unread.found))
    return missingValue(unread.reason);
  return foundValue(failed.map(function nameOf(job) {
    return job.name;
  }));
}

/**
 What became of a run that ended without passing: its verdict stands, its failed jobs were started again, or whether
 they should be could not be read and another look has to ask.
 */
export type AfterEndedRun = 'verdict-stands' | 'started-again' | 'look-again';

/**
 Start the failed jobs of an ended run again when GitHub had no machine for each of them and the wait has looks left.

 @param options - repository root and repository

 @param run - runs a program call and reports its status and output

 @param print - prints one line

 @param workflow - workflow file of the run, for the lines that name it

 @param runId - numeric identifier of the run

 @param outcome - what the ended run says about itself

 @param timeLeft - false when this was the last look the wait had for the run

 @param boundSeconds - how long the wait may follow this run

 @returns what became of the run; every answer other than a run that passed or failed on its own is printed

 @example
 ```ts
 await startJobsWithoutMachineAgain({ options, run, print, workflow, runId, outcome, timeLeft: true, boundSeconds });
 ```
 */
export async function startJobsWithoutMachineAgain({
  options,
  run,
  print,
  workflow,
  runId,
  outcome,
  timeLeft,
  boundSeconds,
}: GhInput & {
  readonly print: (line: string) => void;
  readonly workflow: string;
  readonly runId: string;
  readonly outcome: RunOutcome;
  readonly timeLeft: boolean;
  readonly boundSeconds: number;
}): Promise<AfterEndedRun> {
  /**
   Arguments that start the failed jobs again, which the lines also give for doing it by hand.
   */
  const rerunArguments = buildRerunFailedArguments({
    runId,
    ...(options.repo === undefined ? {} : { repo: options.repo })
  });
  /**
   The same call as a line to paste into a shell.
   */
  const rerunLine = formatCommandLine({
    program: ghProgram,
    args: rerunArguments
  });
  /**
   Jobs to start again, none, or why that could not be read.
   */
  const jobs = await findJobsWithoutMachine({
    options,
    run,
    outcome
  });
  if (!jobs.found) {
    print(
      timeLeft
        ? `${workflow} run ${runId}: could not read whether its cancelled jobs got a machine (${jobs.reason}); asking again`
        : `${workflow} run ${runId}: could not read whether its cancelled jobs got a machine (${jobs.reason}), so they were not started again. If GitHub says a job was not acquired by a runner, run ${rerunLine}, then this command again.`,
    );
    return timeLeft ? 'look-again' : 'verdict-stands';
  }
  if (jobs.value
    .length
    === 0)
    return 'verdict-stands';
  /**
   The jobs, as the lines name them.
   */
  const named = jobs.value
    .map(function asJob(name) {
      return `job ${name}`;
    })
    .join(', ');
  if (!timeLeft) {
    print(
      `${workflow} run ${runId}: GitHub had no machine for ${named}; not started again, because the ${describeDuration(boundSeconds)} this wait follows one run are used up. Run ${rerunLine}, then this command again.`,
    );
    return 'verdict-stands';
  }
  print(`${workflow} run ${runId}: GitHub had no machine for ${named}; starting the failed jobs again: ${rerunLine}`);
  /**
   Answer to the request `gh run rerun` would make, made with `gh api` so a refusal's headers can be read.
   */
  const rerun = await run({
    program: ghProgram,
    args: buildRerunFailedRequestArguments({
      runId,
      ...(options.repo === undefined ? {} : { repo: options.repo })
    }),
    cwd: options.root,
  });
  if (rerun.status === 0)
    return 'started-again';
  print(
    `${workflow} run ${runId}: could not start the failed jobs again (${ghFailure(rerun)}). Look with gh run view ${runId}; if they are not running, run ${rerunLine}, then this command again.`,
  );
  return 'verdict-stands';
}
