/**
 Answers a test's stand-in for `gh` gives to the requests the wait commands make, from answers written the way the
 recordings of `gh run view` are. Only tests import this.
 */

import type {
  ProgramCall,
  ProgramResult,
} from '../run-program.ts';
import {
  restJobsOf,
  restRunOf,
} from './recorded-run-answers.ts';

/**
 What `gh api --include` prints for a success: the status line and headers before the body.

 @param call - the call being answered

 @param result - the answer's body as a finished call

 @returns the answer as that call would print it
 */
export function githubPrints({
  call,
  result,
}: {
  readonly call: ProgramCall;
  readonly result: ProgramResult;
}): ProgramResult {
  if ((!call.args
    .includes('--include')) || (result.status !== 0))
    return result;
  return {
    ...result,
    stdout: `HTTP/2.0 200 OK\n\n${result.stdout}`,
  };
}

/**
 A finished call whose answer is turned into another one, when it succeeded and holds JSON.

 @param result - the finished call

 @param turn - what to make of the parsed answer

 @returns the call with the new answer, or the call as it was
 */
function turned({
  result,
  turn,
}: {
  readonly result: ProgramResult;
  readonly turn: (recorded: unknown) => string;
}): ProgramResult {
  if (result.status !== 0)
    return result;
  try {
    return {
      ...result,
      stdout: turn(JSON.parse(result.stdout)),
    };
  }
  catch (error) {
    if (error instanceof SyntaxError)
      return result;
    throw error;
  }
}

/**
 Answer the requests about one run, the run itself and its jobs, from one recorded answer per look: the request for the
 run takes the next answer, and the request for its jobs that follows reads the same one.

 @param viewOf - the next recorded answer about a run

 @returns the answer to a call that asks about a run, or nothing for another call
 */
export function runRequestsFrom(viewOf: (runId: string) => ProgramResult): (call: ProgramCall) => ProgramResult | undefined {
  /**
   The answer each run's last request took.
   */
  const held = new Map<string, ProgramResult>();
  return function answerAboutRun(call: ProgramCall): ProgramResult | undefined {
    /**
     The run the request names, and what of it.
     */
    const asked = /\/actions\/runs\/(\d+)(\/jobs\?.*)?$/u.exec(call.args
      .find(function isPath(argument) {
        return argument.startsWith('repos/');
      }) ?? '');
    if (asked === null)
      return undefined;
    const [
      , runId = '',
      jobs,
    ] = asked;
    if (jobs === undefined) {
      /**
       The answer this look takes.
       */
      const view = viewOf(runId);
      held.set(
        runId,
        view,
      );
      return githubPrints({
        call,
        result: turned({
          result: view,
          turn: restRunOf,
        }),
      });
    }
    return githubPrints({
      call,
      result: turned({
        result: held.get(runId) ?? viewOf(runId),
        turn: function jobsPage(recorded) {
          /**
           The jobs of the recorded answer.
           */
          const listed = restJobsOf(recorded);
          return JSON.stringify({
            total_count: listed.length,
            jobs: listed,
          });
        },
      }),
    });
  };
}
