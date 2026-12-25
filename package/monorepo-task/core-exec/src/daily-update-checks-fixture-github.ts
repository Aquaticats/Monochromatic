/**
 The stand-in `gh api` of the daily update's fixture: it answers the run lists, the jobs and the logs of the push checks
 from the runs a test names.

 @module
 */

import type { GhResult, } from '../dist/final/node/testing.mjs';

import type { FixtureRun, } from './daily-update-checks-fixture-types.ts';

/**
 A successful answer.

 @param stdout - what was printed

 @returns the answer

 @example
 ```ts
 printed('[]',);
 ```
 */
function printed(stdout: string,): GhResult {
  return {
    exitCode: 0,
    stdout,
    stderr: '',
  };
}

/**
 Answers one `gh api` path from the runs, where a run and its one job are numbered by the run's place, from one.

 @param args - arguments of the call, the API path last

 @param runs - the push runs, newest first

 @returns what `gh` would print

 @example
 ```ts
 answerApi({ args: ['api', 'repos/{owner}/{repo}/actions/runs/1/jobs',], runs: [], },);
 ```
 */
export function answerApi({
  args,
  runs,
}: {
  readonly args: readonly string[];
  readonly runs: readonly FixtureRun[];
},): GhResult {
  /**
   The API path asked for.
   */
  const path = args.at(-1,) ?? '';
  /**
   The log asked for, by job number.
   */
  const logOfJob = /\/actions\/jobs\/(\d+)\/logs/u.exec(path,)?.[1];
  if (logOfJob !== undefined) {
    /**
     The log of that job.
     */
    const log = runs[Number(logOfJob,) - 1]?.log ?? '';
    // `gh` 2.108.0 prints no body that holds terminal escape sequences unless it is told to.
    return log.includes('\u001B',) && (!args.includes('--allow-escape-sequences',))
      ? {
        exitCode: 1,
        stdout: '',
        stderr: 'the response contains terminal escape sequences; pass --allow-escape-sequences to output it anyway',
      }
      : printed(log,);
  }
  /**
   The run whose jobs are asked for.
   */
  const jobsOfRun = /\/actions\/runs\/(\d+)\/jobs/u.exec(path,)?.[1];
  if (jobsOfRun !== undefined) {
    return printed(JSON.stringify({
      jobs: [{
        id: Number(jobsOfRun,),
        steps: (runs[Number(jobsOfRun,) - 1]?.records ?? []).map(function step(name,) {
          return {
            name,
            conclusion: 'success',
          };
        },),
      },],
    },),);
  }
  /**
   The commit a list of one commit's runs names, absent for a list of all.
   */
  const wanted = /[?&]head_sha=([^&]+)/u.exec(path,)?.[1];
  /**
   Each run as the list names it; a list of one conclusion holds every run, which the reader takes once each.
   */
  const listed = runs.map(function entry(
    run,
    at,
  ) {
    return {
      id: at + 1,
      head_sha: run.commit,
      created_at: new Date(Date.UTC(2026, 11, 20, 0, runs.length - at,),).toISOString(),
      conclusion: 'success',
    };
  },)
    .filter(function ofCommit(run,) {
      return (wanted === undefined) || (run.head_sha === wanted);
    },);
  return printed(JSON.stringify({
    total_count: listed.length,
    workflow_runs: listed,
  },),);
}
