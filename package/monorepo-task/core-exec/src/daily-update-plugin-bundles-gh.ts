/**
 GitHub's `gh api` answers and changes for the daily update's plugin-bundle step, and the names of the step, temporary
 branch and wait bound the step reads.

 @module
 */

import type {
  CheckEffects,
  GhResult,
} from './daily-update-package-check-types.ts';
import {
  isRecord,
  textFieldOf,
} from './take-plugin-bundles-programs.ts';

//region Constants

/**
 Name of the workflow step whose failure leaves the plugin-bundles artifact.
 */
export const PLUGIN_BUNDLES_CHECK_STEP_NAME = 'Check every committed plugin bundle against its source';

/**
 Prefix of the temporary branch a run started for one commit is made on.
 */
export const PLUGIN_BUNDLES_BRANCH_PREFIX = 'daily-update-plugin-bundles/';

/**
 The repository as `gh api` fills it in from the checkout or `GH_REPO`.
 */
export const REPOSITORY = '{owner}/{repo}';

/**
 How long a started `plugin-bundles` run is waited for: the workflow's plan and quick jobs each have a 30-minute
 timeout (`.github/workflows/push-checks.yml`), with five minutes beside them and the daily update service's four-hour
 start timeout above both (`SERVICE_LIMITS` in `daily-update-timer-install-logic.ts`).
 */
export const PLUGIN_BUNDLES_RUN_WAIT: {
  readonly looks: number;
  readonly pauseMs: number;
} = {
  looks: 195,
  pauseMs: 20_000,
};

//endregion Constants

//region Reading and changing through gh

/**
 The text of a JSON value's identifier field, empty when it is not a string or number.

 @param record - parsed JSON object

 @returns the identifier as text, or an empty string

 @example
 ```ts
 idTextOf({ record: { id: 7, }, }); // '7'
 ```
 */
export function idTextOf({ record, }: { readonly record: Record<string, unknown>; },): string {
  /**
   The identifier field of the parsed object.
   */
  const value = Reflect.get(
    record,
    'id',
  );
  if ((typeof value) === 'number') return String(value,);
  if ((typeof value) === 'string') return value;
  return '';
}

/**
 One `gh api` call's answer, failing on a nonzero status with GitHub's own words.

 @param checkEffects - the outside world of the report

 @param args - arguments after `gh`

 @param what - what the call reads or changes, for the failure message

 @returns the answer

 @throws Error when `gh` ended nonzero

 @example
 ```ts
 await apiAnswer({ checkEffects, args: ['api', 'repos/{owner}/{repo}/actions/runs'], what: 'the runs' },);
 ```
 */
export async function apiAnswer({
  checkEffects,
  args,
  what,
}: {
  readonly checkEffects: CheckEffects;
  readonly args: readonly string[];
  readonly what: string;
},): Promise<GhResult> {
  /**
   What `gh` answered.
   */
  const answer = await checkEffects.gh({
    args,
    stdin: '',
  },);
  if (answer.exitCode !== 0) {
    throw new Error(
      `${what} failed (gh exit status ${String(answer.exitCode,)}): ${
        (answer.stderr
          .trim()
          || answer.stdout
            .trim())
      }`,
    );
  }
  return answer;
}

/**
 One `gh api` call that changes GitHub.

 @param checkEffects - the outside world of the report

 @param method - HTTP method

 @param path - API path

 @param fields - raw fields, each `name=value`

 @returns what `gh` answered

 @example
 ```ts
 await apiChange({ checkEffects, method: 'DELETE', path: 'repos/{owner}/{repo}/git/refs/heads/x', fields: [] },);
 ```
 */
export async function apiChange({
  checkEffects,
  method,
  path,
  fields,
}: {
  readonly checkEffects: CheckEffects;
  readonly method: string;
  readonly path: string;
  readonly fields: readonly string[];
},): Promise<GhResult> {
  return await checkEffects.gh({
    args: [
      'api',
      '--method',
      method,
      path,
      ...fields.flatMap(function fieldPair(field: string,): readonly string[] {
        return [
          '--raw-field',
          field,
        ];
      },),
    ],
    stdin: '',
  },);
}

/**
 The text of a refused change.

 @param answer - what `gh` answered

 @returns the message without surrounding whitespace

 @example
 ```ts
 changeTextOf({ exitCode: 1, stdout: '', stderr: 'refused', });
 ```
 */
export function changeTextOf(answer: GhResult,): string {
  return (answer.stderr
    .trim()
    || answer.stdout
      .trim());
}

/**
 The parsed JSON value of one API read.

 @param checkEffects - the outside world of the report

 @param path - API path and query

 @param what - what the read asks GitHub for

 @returns the parsed value

 @throws Error when the call or its JSON failed

 @example
 ```ts
 await jsonOf({ checkEffects, path: 'repos/{owner}/{repo}/actions/runs', what: 'the runs' },);
 ```
 */
export async function jsonOf({
  checkEffects,
  path,
  what,
}: {
  readonly checkEffects: CheckEffects;
  readonly path: string;
  readonly what: string;
},): Promise<unknown> {
  /**
   What `gh` answered.
   */
  const answer = await apiAnswer({
    checkEffects,
    args: [
      'api',
      '--method',
      'GET',
      path,
    ],
    what,
  },);
  try {
    return JSON.parse(answer.stdout,);
  }
  catch (error) {
    throw new Error(
      `${what} was not JSON: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 A run the push-checks workflow listed: its number, status, conclusion, branch, commit and event.
 */
export type ListedRun = {
  /**
   The run's identifier.
   */
  readonly id: string;
  /**
   Whether the run is queued, running or completed.
   */
  readonly status: string;
  /**
   How the run ended, empty while it has not.
   */
  readonly conclusion: string;
  /**
   The branch the run ran on.
   */
  readonly branch: string;
  /**
   The commit the run ran at.
   */
  readonly headSha: string;
  /**
   The event that started the run.
   */
  readonly event: string;
};

/**
 The runs of the push-checks workflow the API listed for one query.

 @param checkEffects - the outside world of the report

 @param query - API query after the workflow path

 @returns each run's fields

 @throws Error when the list cannot be read

 @example
 ```ts
 await runsListed({ checkEffects, query: 'head_sha=abc&per_page=100', },);
 ```
 */
export async function runsListed({
  checkEffects,
  query,
}: {
  readonly checkEffects: CheckEffects;
  readonly query: string;
},): Promise<readonly ListedRun[]> {
  /**
   The parsed run list.
   */
  const value = await jsonOf({
    checkEffects,
    path: `repos/${REPOSITORY}/actions/workflows/push-checks.yml/runs?${query}`,
    what: 'the list of push-checks runs',
  },);
  /**
   The runs the answer lists.
   */
  const runs = isRecord(value,) && Array.isArray(value.workflow_runs,) ? value.workflow_runs : [];
  /**
   The runs read so far.
   */
  const listed: ListedRun[] = [];
  for (const run of runs) {
    if (!isRecord(run,)) continue;
    /**
     The run's identifier as text.
     */
    const id = idTextOf({ record: run, },);
    if (id === '') continue;
    listed.push({
      id,
      status: textFieldOf({
        record: run,
        field: 'status',
      },),
      conclusion: textFieldOf({
        record: run,
        field: 'conclusion',
      },),
      branch: textFieldOf({
        record: run,
        field: 'head_branch',
      },),
      headSha: textFieldOf({
        record: run,
        field: 'head_sha',
      },),
      event: textFieldOf({
        record: run,
        field: 'event',
      },),
    },);
  }
  return listed;
}

//endregion Reading and changing through gh
