/**
 The GitHub workflow run the shared list holds, one run from an answer of GitHub, and the one ask of GitHub the list is read
 through.

 @module
 */

import {
  runCommandWithChildProcess,
} from './run-command.ts';
import { isRecord, } from './read-pi-fields.ts';

/**
 How long one ask of GitHub may take, in milliseconds.
 */
const ASK_TIMEOUT_MILLISECONDS: number = 60_000;

/**
 How many characters of a failed ask's explanation a log line keeps.
 */
const ASK_ERROR_CHARACTERS: number = 300;

/**
 One GitHub workflow run, as GitHub's API answers it.
 */
export type GithubRun = {
  /**
   The run's number.
   */
  readonly id: number;

  /**
   The run's attempt number, which starts at one and grows when the run is started again.
   */
  readonly run_attempt: number;

  /**
   Whether the run is queued, in progress or over.
   */
  readonly status: string;

  /**
   How a completed run ended, absent while it still runs.
   */
  readonly conclusion?: string;

  /**
   The workflow's name.
   */
  readonly name: string;

  /**
   The branch the run is for.
   */
  readonly head_branch: string;

  /**
   The commit the run is for.
   */
  readonly head_sha: string;

  /**
   What started the run, such as a push or a workflow dispatch.
   */
  readonly event: string;

  /**
   When the run was created.
   */
  readonly created_at: string;

  /**
   When the run was last updated.
   */
  readonly updated_at: string;
};

/**
 Reads one field of a GitHub answer as text.

 @param record - the JSON object the field stands in

 @param field - the field's name

 @returns the field's text

 @throws Error when the field is missing or is no text

 @example
 ```ts
 const id = textFieldOf({ id: '100' }, 'id');
 ```
 */
function textFieldOf({
  record,
  field,
}: {
  readonly record: Readonly<Record<string, unknown>>;
  readonly field: string;
},): string {
  /**
   The field as the answer carries it.
   */
  const value = record[field];
  if ((typeof value) !== 'string') {
    throw new Error(`gh api answered a run without text in ${field}`,);
  }
  return value;
}

/**
 Reads a run GitHub answered, refusing an answer that lacks its fields.

 @param value - one run as GitHub's JSON carries it

 @returns the run

 @throws Error when the value is no run with the fields the list needs

 @example
 ```ts
 const run = githubRunFromAnswer({ id: 100, status: 'in_progress' });
 ```
 */
export function githubRunFromAnswer(value: unknown,): GithubRun {
  if (!isRecord(value,)) {
    throw new Error('gh api answered a run that is no object',);
  }
  /**
   The value's readable fields.
   */
  const record = value;
  /**
   The run's number.
   */
  const { id, } = record;
  if ((typeof id) !== 'number') {
    throw new Error('gh api answered a run without a numeric id',);
  }
  /**
   The run's attempt number.
   */
  const { run_attempt: runAttempt, } = record;
  if ((typeof runAttempt) !== 'number') {
    throw new Error(`gh api answered run ${String(id,)} without a numeric run_attempt`,);
  }
  /**
   The run's conclusion, which is a text when it is there and absent otherwise.
   */
  const { conclusion, } = record;
  if ((conclusion !== null)
    && (conclusion !== undefined)
    && ((typeof conclusion) !== 'string')) {
    throw new Error(`gh api answered run ${String(id,)} with a conclusion that is no text`,);
  }
  return {
    id,
    run_attempt: runAttempt,
    status: textFieldOf({
      record,
      field: 'status',
    },),
    ...(((typeof conclusion) === 'string') ? { conclusion, } : {}),
    name: textFieldOf({
      record,
      field: 'name',
    },),
    head_branch: textFieldOf({
      record,
      field: 'head_branch',
    },),
    head_sha: textFieldOf({
      record,
      field: 'head_sha',
    },),
    event: textFieldOf({
      record,
      field: 'event',
    },),
    created_at: textFieldOf({
      record,
      field: 'created_at',
    },),
    updated_at: textFieldOf({
      record,
      field: 'updated_at',
    },),
  };
}

/**
 Asks GitHub one API path through `gh`, which is found on `PATH`.

 @param path - the API path below the repository, such as `actions/runs?per_page=100`

 @returns the JSON answer

 @throws Error when `gh` fails or answers without JSON

 @example
 ```ts
 const runs = await askGithubFor({ path: 'repos/Aquaticats/Monochromatic/actions/runs?per_page=100', });
 ```
 */
export async function askGithubFor({ path, }: { readonly path: string },): Promise<unknown> {
  /**
   What `gh api` answered.
   */
  const answer = await runCommandWithChildProcess({
    command: 'gh',
    words: [
      'api',
      path,
    ],
    timeoutMilliseconds: ASK_TIMEOUT_MILLISECONDS,
  },);
  if (answer.status !== 0) {
    /**
     What the failed call printed on standard error.
     */
    const stderrText = answer.stderr
      .trim();
    /**
     Why the failed call never ran to an exit, when it never did.
     */
    const problemText = answer.problem ?? '';
    /**
     What the failed call said, which is its standard error when it wrote one.
     */
    const said = (stderrText !== '')
      ? stderrText
      : ((problemText !== '')
        ? problemText
        : `gh exited with status ${String(answer.status,)}`);
    /**
     The opening of the failure's explanation that the error carries.
     */
    const reason = said.slice(
      0,
      ASK_ERROR_CHARACTERS,
    );
    throw new Error(`gh api ${path} failed: ${reason}`,);
  }
  return JSON.parse(answer.stdout,);
}

/**
 The attempt number and status of one run, as GitHub answers now.
 */
export type GithubRunCurrentState = {
  /**
   The run's attempt number, which starts at one and grows when the run is started again.
   */
  readonly attempt: number;

  /**
   Whether the run is queued, in progress or over.
   */
  readonly status: string;
};

/**
 Reads a run's attempt and status from GitHub's answer about that one run.

 @param answer - what `gh api` answered about the run

 @returns the attempt number and status GitHub reports now

 @throws Error when the answer is no object or lacks a numeric run_attempt or a text status

 @example
 ```ts
 const current = githubRunCurrentStateOfAnswer({ answer: { run_attempt: 2, status: 'in_progress', }, });
 ```
 */
export function githubRunCurrentStateOfAnswer({ answer, }: { readonly answer: unknown },): GithubRunCurrentState {
  if (!isRecord(answer,)) {
    throw new Error('gh api answered a run that is no object',);
  }
  /**
   The field holding the attempt number.
   */
  const { run_attempt: attempt, } = answer;
  if ((typeof attempt) !== 'number') {
    throw new Error('gh api answered a run without a numeric run_attempt',);
  }
  /**
   The field holding the status text.
   */
  const { status, } = answer;
  if ((typeof status) !== 'string') {
    throw new Error('gh api answered a run without text in status',);
  }
  return {
    attempt,
    status,
  };
}
