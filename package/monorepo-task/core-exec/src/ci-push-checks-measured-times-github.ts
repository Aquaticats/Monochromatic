/**
 Asking GitHub for the newest finished whole runs of `main` and reading their job logs.

 A whole run is a finished scheduled run: the scheduled workflow starts the whole Linux profile over the whole tree, so
 every measured-time list is measured by it, while a push run measures only the packages it selected. One API call
 lists the newest completed scheduled runs; each of the up to three newest that ended `success` or `failure` has its
 log read once with `gh run view --log`.

 @module
 */

import {
  MEASUREMENTS_KEPT,
} from './ci-push-checks-measured-times-measurements.ts';

//region Asking GitHub

/**
 What one `gh` call answered.
 */
export type MeasuredTimesGhAnswer = {
  /**
   The exit status.
   */
  readonly exitCode: number;
  /**
   Standard output.
   */
  readonly stdout: string;
  /**
   Standard error.
   */
  readonly stderr: string;
};

/**
 How the renewal asks GitHub.
 */
export type MeasuredTimesGhRunner = (request: {
  readonly args: readonly string[];
  readonly stdin: string;
}) => Promise<MeasuredTimesGhAnswer>;

/**
 The repository as `gh api` fills it in.
 */
const REPOSITORY = '{owner}/{repo}';

/**
 The workflow whose runs are read.
 */
const PUSH_CHECKS_WORKFLOW_FILE = 'push-checks.yml';

/**
 How many completed scheduled runs are listed to find the newest finished ones past any cancelled one.
 */
const RUNS_LISTED = 10;

/**
 One finished whole run of `main`.
 */
export type WholeRun = {
  /**
   The run's identifier.
   */
  readonly id: number;
  /**
   How the run ended: `success` or `failure`.
   */
  readonly conclusion: string;
  /**
   The moment GitHub created the run.
   */
  readonly createdAt: string;
};

/**
 The query that lists the newest completed scheduled runs of `main`.
 */
const WHOLE_RUNS_QUERY = `branch=main&event=schedule&status=completed&per_page=${String(RUNS_LISTED,)}`;

/**
 Whether text is a non-empty string.

 @param value - a field of a parsed JSON object

 @returns whether it is text

 @example
 ```ts
 isText('a'); // true
 ```
 */
function isText(value: unknown,): value is string {
  return (typeof value) === 'string';
}

/**
 One run from the API's answer.

 @param value - one parsed `workflow_runs` entry

 @returns the run, or nothing for an entry without the fields read here

 @example
 ```ts
 wholeRunOf({ id: 1, conclusion: 'success', created_at: '2026-12-26T05:00:00Z', event: 'schedule' });
 ```
 */
function wholeRunOf(value: unknown,): WholeRun | undefined {
  if (((typeof value) !== 'object') || (value === null)) return undefined;
  /**
   The run's fields read here.
   */
  const fields = value as Readonly<Record<string, unknown>>;
  /**
   The run identifier.
   */
  const id = fields.id;
  /**
   How the run ended.
   */
  const conclusion = fields.conclusion;
  /**
   When the run was created.
   */
  const createdAt = fields.created_at;
  /**
   The event that started the run.
   */
  const event = fields.event;
  if (((typeof id) !== 'number') || (!Number.isSafeInteger(id,)) || (!isText(conclusion,)) || (!isText(createdAt,)) || (event !== 'schedule')) return undefined;
  if ((conclusion !== 'success') && (conclusion !== 'failure')) return undefined;
  return {
    id,
    conclusion,
    createdAt,
  };
}

/**
 The newest finished whole runs of `main`, at most three.

 @param runGh - how the renewal asks GitHub

 @returns the runs, newest first

 @throws Error when GitHub's answer cannot be read or names no run list

 @example
 ```ts
 await newestWholeRuns({ runGh });
 ```
 */
export async function newestWholeRuns({
  runGh,
}: {
  readonly runGh: MeasuredTimesGhRunner;
},): Promise<readonly WholeRun[]> {
  /**
   What `gh api` answered.
   */
  const answer = await runGh({
    args: [
      'api',
      '--method',
      'GET',
      `repos/${REPOSITORY}/actions/workflows/${PUSH_CHECKS_WORKFLOW_FILE}/runs?${WHOLE_RUNS_QUERY}`,
    ],
    stdin: '',
  },);
  if (answer.exitCode !== 0) throw new Error(`the list of whole runs of main failed (gh exit status ${String(answer.exitCode,)}): ${answer.stderr.trim()}`,);
  /**
   The parsed answer.
   */
  let parsed: unknown;
  try {
    parsed = JSON.parse(answer.stdout,);
  }
  catch (error) {
    throw new Error(
      `the list of whole runs of main was not JSON: ${String(error,)}`,
      { cause: error, },
    );
  }
  if (((typeof parsed) !== 'object') || (parsed === null) || (!('workflow_runs' in parsed)) || (!Array.isArray(parsed.workflow_runs,))) throw new Error('the list of whole runs of main answered no workflow_runs array',);
  return parsed.workflow_runs
    .map(wholeRunOf,)
    .filter(function isRun(run: WholeRun | undefined,): run is WholeRun {
      return run !== undefined;
    },)
    .slice(
      0,
      MEASUREMENTS_KEPT,
    );
}

/**
 One run's full job log text.

 @param runGh - how the renewal asks GitHub

 @param runId - the run's identifier

 @returns the log text

 @throws Error when `gh` could not read the log

 @example
 ```ts
 await jobLogTextOfRun({ runGh, runId: 1 });
 ```
 */
export async function jobLogTextOfRun({
  runGh,
  runId,
}: {
  readonly runGh: MeasuredTimesGhRunner;
  readonly runId: number;
}): Promise<string> {
  /**
   What `gh` answered.
   */
  const answer = await runGh({
    args: [
      'run',
      'view',
      String(runId,),
      '--log',
    ],
    stdin: '',
  },);
  if (answer.exitCode !== 0) throw new Error(`the log of run ${String(runId,)} could not be read (gh exit status ${String(answer.exitCode,)}): ${answer.stderr.trim()}`,);
  return answer.stdout;
}
