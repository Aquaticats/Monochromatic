/**
 The shared list of this repository's GitHub runs: where it lives under the user's state folder, the text of its lines and
 header, and the one ask of GitHub both commands read it through.

 The list is replaced whole by a rename, so a reader never sees half of it. Every session and agent reads this list instead
 of asking GitHub themselves, because the account's 5,000 calls an hour are shared by everything on the machine.

 @module
 */

import {
  mkdir,
  readFile,
  rename,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';
import { pid, } from 'node:process';
import { stateHomeOf, } from './checked-runs.ts';
import { errorCodeOf, } from './error-code-of.ts';
import { isRecord, } from './read-pi-fields.ts';
import { runCommandWithChildProcess, } from './run-command.ts';

/**
 The repository whose runs the list holds when the caller names another none.
 */
export const DEFAULT_GITHUB_REPOSITORY: string = 'Aquaticats/Monochromatic';

/**
 How many seconds lie between two asks of GitHub when the caller names another none.
 */
export const DEFAULT_SECONDS_BETWEEN_ASKS: number = 30;

/**
 How many asks in a row may pass without the list being renewed before a reader calls the list stale.
 */
export const STALE_ASKS_IN_A_ROW: number = 3;

/**
 The folder below the user's state folder that holds the shared list.
 */
const LIST_FOLDER_NAME = 'pi-github-runs';

/**
 The file's name inside that folder.
 */
const LIST_FILE_NAME = 'runs.txt';

/**
 The code the operating system gave a missing path.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 The absence of a shared list file, which is what a read answers when no writer has made one yet.
 */
export const NO_GITHUB_RUNS_LIST: unique symbol = Symbol('no shared GitHub runs list file at this path yet');

/**
 How many runs the list keeps, newest first.
 */
export const MAX_KEPT_GITHUB_RUNS: number = 1_000;

/**
 How many runs pushed off GitHub's first page are followed in one ask.
 */
export const MAX_FOLLOWED_GITHUB_RUNS: number = 10;

/**
 How many characters of a run's commit the list keeps.
 */
const COMMIT_PREFIX_CHARACTERS: number = 11;

/**
 How many words of a run's line hold its number, status and conclusion.
 */
const RUN_STATE_WORD_COUNT: number = 3;

/**
 How long one ask of GitHub may take, in milliseconds.
 */
const ASK_TIMEOUT_MILLISECONDS: number = 60_000;

/**
 How many characters of a failed ask's explanation a log line keeps.
 */
const ASK_ERROR_CHARACTERS: number = 300;

/**
 The first line every list starts with, after its timestamp.
 */
export const GITHUB_RUNS_LIST_HEADER_SUFFIX: string = '; id status conclusion | workflow | branch | commit | event | created | updated';

/**
 One GitHub workflow run, as GitHub's API answers it.
 */
export type GithubRun = {
  /**
   The run's number.
   */
  readonly id: number;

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
 What one list holds: when it was last renewed, and one line per run by its number.
 */
export type GithubRunsList = {
  /**
   The timestamp text the first line carries, or empty text when the first line has none.
   */
  readonly askedAtText: string;

  /**
   When the list was last written, as milliseconds since the epoch, when its first line holds a readable time.
   */
  readonly askedAtMilliseconds?: number;

  /**
   Each run's line, keyed by its number.
   */
  readonly runs: ReadonlyMap<number, string>;
};

/**
 Where the shared list lives when the caller names no file: under the user's state folder, never in a scratch folder.

 @returns the list's path

 @example
 ```ts
 const file = defaultGithubRunsListFile();
 ```
 */
export function defaultGithubRunsListFile(): string {
  return join(
    stateHomeOf(),
    LIST_FOLDER_NAME,
    LIST_FILE_NAME,
  );
}

/**
 Reads the first line's timestamp and every run line of one list's text.

 @param shown - the file as it was written

 @returns the timestamp on the first line and each run's line by its number

 @example
 ```ts
 const list = parseGithubRunsList({ shown: '# asked 2026-12-27T04:16:15.433Z; id status conclusion | workflow | branch | commit | event | created | updated\\n1 completed success | push-checks | main | abcdef12345 | push | a | b\\n', });
 ```
 */
export function parseGithubRunsList({ shown, }: { readonly shown: string },): GithubRunsList {
  /**
   The file's lines, with the first line its header.
   */
  const lines = shown.split('\n',);
  /**
   The header line.
   */
  const header = lines[0] ?? '';
  /**
   The prefix the header's timestamp follows.
   */
  const headerPrefix = '# asked ';
  /**
   Where the header's timestamp ends, or minus one when the header carries no timestamp line at all.
   */
  const headerEnd = header.startsWith(headerPrefix,)
    ? header.indexOf(
      ';',
      headerPrefix.length,
    )
    : -1;
  /**
   The timestamp text, empty when the header names none.
   */
  const askedAtText = (headerEnd === (-1))
    ? ''
    : header.slice(
      headerPrefix.length,
      headerEnd,
    );
  /**
   The timestamp as milliseconds, which a word that is no time does not make.
   */
  const askedAtMilliseconds = Date.parse(askedAtText,);
  /**
   Every run line, by its number.
   */
  const runs = new Map<number, string>();
  for (const line of lines.slice(1,)) {
    /**
     The line's first word, its run number.
     */
    const firstWord = line.split(
      ' ',
      RUN_STATE_WORD_COUNT,
    )
      .at(0);
    /**
     The run's number, which only a line starting with a positive whole number carries.
     */
    const id = Number(firstWord,);
    if (Number.isInteger(id,) && (id > 0)) {
      runs.set(
        id,
        line,
      );
    }
  }
  return {
    askedAtText,
    ...(Number.isFinite(askedAtMilliseconds,) ? { askedAtMilliseconds, } : {}),
    runs,
  };
}

/**
 Forms one run's line for the list.

 @param run - the run GitHub answered

 @returns the line, in the list's own form

 @example
 ```ts
 const line = githubRunLineOf({ run });
 ```
 */
export function githubRunLineOf({ run, }: { readonly run: GithubRun },): string {
  /**
   The commit's short prefix, which is what the list keeps.
   */
  const commit = run.head_sha
    .slice(
    0,
    COMMIT_PREFIX_CHARACTERS,
    );
  return [
    `${String(run.id,)} ${run.status} ${run.conclusion ?? '-'}`,
    run.name,
    run.head_branch,
    commit,
    run.event,
    run.created_at,
    run.updated_at,
  ].join(' | ',);
}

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
 Rewrites one run line's status and conclusion, keeping the rest of its fields.

 @param line - one run's line from the list

 @param status - the status the line should carry

 @param conclusion - the conclusion the line should carry

 @returns the line with the new status and conclusion

 @example
 ```ts
 const line = githubRunLineWithState({ line: '1 in_progress - | push-checks | main | abcdef12345 | push | a | b', status: 'completed', conclusion: 'unknown', });
 ```
 */
export function githubRunLineWithState({
  line,
  status,
  conclusion,
}: {
  readonly line: string;
  readonly status: string;
  readonly conclusion: string;
},): string {
  /**
   The line's fields, the head holding the number, status and conclusion and the rest holding what follows.
   */
  const fields = line.split(' | ',);
  /**
   The words before the first separator.
   */
  const headWords = (fields[0] ?? '').split(' ',);
  /**
   The run's number, which the line starts with.
   */
  const id = headWords[0] ?? '';
  return [
    `${id} ${status} ${conclusion}`,
    ...fields.slice(1,),
  ].join(' | ',);
}

/**
 Reads a run line's status and conclusion.

 @param line - one run's line from the list

 @returns its status and its conclusion, with a dash when the line carries none

 @example
 ```ts
 const state = githubRunStateOfLine({ line: '1 completed success | push-checks | main | abcdef12345 | push | a | b', });
 ```
 */
export function githubRunStateOfLine({ line, }: { readonly line: string },): {
  readonly status: string;
  readonly conclusion: string
} {
  /**
   The line's first three space-separated words: the number, the status and the conclusion.
   */
  const parts = line.split(
    ' ',
    RUN_STATE_WORD_COUNT,
  );
  return {
    status: parts[1] ?? '',
    conclusion: parts[2] ?? '-',
  };
}

/**
 Forms the whole text of one list, with its header first and a newline at the end.

 @param askedAt - when the list was written, as an ISO time

 @param lines - each run's line, newest first

 @returns the file's text

 @example
 ```ts
 const text = githubRunsListText({ askedAt: '2026-12-27T04:16:15.433Z', lines: [], });
 ```
 */
export function githubRunsListText({
  askedAt,
  lines,
}: {
  readonly askedAt: string;
  readonly lines: readonly string[]
},): string {
  return [
    `# asked ${askedAt}${GITHUB_RUNS_LIST_HEADER_SUFFIX}`,
    ...lines,
    '',
  ].join('\n',);
}

/**
 Writes one list whole, replacing the file by a rename so a reader never sees half of it.

 @param file - the file to write

 @param lines - each run's line, newest first

 @param askedAt - when the list was written, as an ISO time

 @example
 ```ts
 await writeGithubRunsList({ file: '/state/pi-github-runs/runs.txt', lines: [], askedAt: '2026-12-27T04:16:15.433Z', });
 ```
 */
export async function writeGithubRunsList({
  file,
  lines,
  askedAt,
}: {
  readonly file: string;
  readonly lines: readonly string[];
  readonly askedAt: string;
},): Promise<void> {
  await mkdir(
    dirname(file,),
    { recursive: true, },
  );
  /**
   The whole text written beside the file, never over it, so a reader sees one whole list or the one before.
   */
  const candidate = `${file}.${String(pid,)}.new`;
  await writeFile(
    candidate,
    githubRunsListText({
      askedAt,
      lines,
    },),
    { encoding: 'utf8', },
  );
  await rename(
    candidate,
    file,
  );
}

/**
 Reads the shared list, or answers nothing when the file is not there yet.

 @param file - the shared list's file

 @returns the list's text, or {@link NO_GITHUB_RUNS_LIST} when the file is missing

 @throws the error the read gave, other than a missing file

 @example
 ```ts
 const shown = await readGithubRunsListOrNothing({ file: '/state/pi-github-runs/runs.txt', });
 ```
 */
export async function readGithubRunsListOrNothing({ file, }: { readonly file: string },): Promise<string | typeof NO_GITHUB_RUNS_LIST> {
  try {
    return await readFile(
      file,
      { encoding: 'utf8', },
    );
  }
  catch (error) {
    // A list nobody has written yet is exactly what the caller asked about.
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return NO_GITHUB_RUNS_LIST;
    }
    throw error;
  }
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
