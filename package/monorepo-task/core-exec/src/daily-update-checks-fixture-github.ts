/**
 The stand-in `gh api` of the daily update's fixture: it answers the run lists, the jobs and the logs of the push checks
 from the runs a test names.

 @module
 */

import { CHECK_CATALOGUE, } from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  PLUGIN_BUNDLES_CHECK_STEP_NAME,
  type GhResult,
  type GithubCheckId,
} from '../dist/final/node/testing.mjs';

import type { FixtureRun, } from './daily-update-checks-fixture-types.ts';

/**
 The character that begins a terminal escape sequence.
 */
const ESCAPE = '\u001B';

/**
 When the oldest run of a fixture was created.
 */
const OLDEST_RUN_AT = Date.parse('2026-12-20T00:00:00Z',);

/**
 Milliseconds between two runs of a fixture.
 */
const BETWEEN_RUNS_MS = 1_000;

/**
 One run as the list of runs names it.
 */
type ListedRun = {
  /**
   The run's identifier, its place in the fixture's list counted from one.
   */
  readonly id: number;
  /**
   Commit it ran at.
   */
  readonly head_sha: string;
  /**
   When it was created.
   */
  readonly created_at: string;
  /**
   How it ended.
   */
  readonly conclusion: string;
};

/**
 The name of the record step a push check writes, with the marker the workflow's catalogue gives it.

 @param check - the check

 @param state - the state the step carries

 @returns the step's name

 @throws Error when the catalogue holds no such check

 @example
 ```ts
 recordStepOf({ check: 'rust-lint', state: 'state=0', },);
 ```
 */
export function recordStepOf({
  check,
  state,
}: {
  readonly check: GithubCheckId;
  readonly state: string;
},): string {
  /**
   The check's entry.
   */
  const entry = CHECK_CATALOGUE.find(function hasId({ id, },): boolean {
    return id === check;
  },);
  if (entry === undefined)
    throw new Error(`the push checks hold no check ${check}`,);
  return `record ${check} ${entry.marker} ${state}`;
}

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
 The answer for one job's log. `gh` 2.108.0 prints no body that holds terminal escape sequences unless it is told to.

 @param log - the log

 @param args - arguments of the call

 @returns the log, or the refusal

 @example
 ```ts
 answerLog({ log: 'plain', args: [], },);
 ```
 */
function answerLog({
  log,
  args,
}: {
  readonly log: string;
  readonly args: readonly string[];
},): GhResult {
  return log.includes(ESCAPE,) && (!args.includes('--allow-escape-sequences',))
    ? {
      exitCode: 1,
      stdout: '',
      stderr: 'the response contains terminal escape sequences; pass --allow-escape-sequences to output it anyway',
    }
    : printed(log,);
}

/**
 Answers one `gh api` call from the runs, where a run and its one job are numbered by the run's place, from one.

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
   The API path asked for and its query.
   */
  const [route = '', query = '',] = (args.at(-1,) ?? '').split('?',);
  /**
   The parts of the path after `actions`: what is asked about, its number and what of it.
   */
  const [kind, id = '', leaf,] = route.split('/actions/',)
    .slice(1,)
    .join('',)
    .split('/',);
  /**
   The run the number names.
   */
  const run = runs[Number(id,) - 1];
  /**
   The commits a list of one commit's runs names, none for a list of all.
   */
  const wanted = new URLSearchParams(query,).getAll('head_sha',);
  /**
   The stand-in run id the plugin-bundles workflow list answers with, after every fixture run.
   */
  const greenPluginRunId = runs.length + 1;
  if ((kind === 'jobs') && (leaf === 'logs')) {
    return answerLog({
      log: run?.log ?? '',
      args,
    },);
  }
  if ((kind === 'runs') && (leaf === 'jobs')) {
    /**
     Whether the run number is the stand-in green plugin-bundles run.
     */
    const synthetic = Number(id,) === greenPluginRunId;
    return printed(JSON.stringify({
      jobs: [{
        id: Number(id,),
        steps: synthetic
          ? [{
            name: PLUGIN_BUNDLES_CHECK_STEP_NAME,
            conclusion: 'success',
          },]
          : (run?.records ?? []).map(function step(name: string,) {
            return {
              name,
              conclusion: 'success',
            };
          },),
      },],
    },),);
  }
  if ((kind === 'workflows') && (id === 'push-checks.yml')
    && (leaf === 'runs')
    && (wanted.length > 0)) {
    return printed(JSON.stringify({
      total_count: wanted.length,
      workflow_runs: wanted.map(function entry(sha: string,) {
        return {
          id: greenPluginRunId,
          head_sha: sha,
          head_branch: 'main',
          event: 'push',
          status: 'completed',
          conclusion: 'success',
        };
      },),
    },),);
  }
  /**
   Each run as the list names it; a list of one conclusion holds every run, which the reader takes once each.
   */
  const listed = runs.map(function entry(
    one: FixtureRun,
    at: number,
  ): ListedRun {
    return {
      id: at + 1,
      head_sha: one.commit,
      created_at: new Date(OLDEST_RUN_AT + ((runs.length - at) * BETWEEN_RUNS_MS),).toISOString(),
      conclusion: 'success',
    };
  },)
    .filter(function ofCommit(one: ListedRun,): boolean {
      return (wanted.length === 0) || wanted.includes(one.head_sha,);
    },);
  return printed(JSON.stringify({
    total_count: listed.length,
    workflow_runs: listed,
  },),);
}
