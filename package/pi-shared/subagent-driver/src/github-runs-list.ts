/**
 The shared list of this repository's GitHub runs: where it lives under the user's state folder and the text of its lines and
 header.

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
  delimiter,
  dirname,
  join,
} from 'node:path';
import { pid, } from 'node:process';
import { AGENT_WORK_SLICE, } from './agent-work-slice.ts';
import { checkoutFolderOf, } from './checkout-of-a-command.ts';
import { stateHomeOf, } from './checked-runs.ts';
import { errorCodeOf, } from './error-code-of.ts';
import type { GithubRun, } from './github-run-answer.ts';
import { siblingCommandEntry, } from './sibling-command-entry.ts';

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
 The unit name the writer of the shared list runs under, which is also the unit a stale wait starts.
 */
export const GITHUB_RUNS_WRITER_UNIT_NAME: string = 'keep-the-list-of-github-runs';

/**
 The folder below the user's state folder that holds the shared list.
 */
const LIST_FOLDER_NAME = 'pi-github-runs';

/**
 The folder of the distribution's programs, which holds `node` and `gh` when the checkout's own folder does not.
 */
const SYSTEM_BIN_FOLDER = '/usr/bin';

/**
 The folder below the checkout where `chromapm` keeps the tools it installed, such as a `node` of its own.
 */
const CHROMAPM_BIN_FOLDER = join(
  '.cache',
  'chromapm-bin',
);

/**
 The command that starts the shared list's writer as a systemd user unit.
 */
export type GithubRunsWriterStartCommand = {
  /**
   The program to run, which is `systemd-run`.
   */
  readonly command: 'systemd-run';

  /**
   The words after the program's own name.
   */
  readonly words: readonly string[];

  /**
   The whole command on one line, for a reader to type or a refusal to show.
   */
  readonly text: string;
};

/**
 Builds the command that starts the shared list's writer unit.

 Its words are built once here, so the command a stale list prints and the command the wait runs cannot drift apart, and the
 writer's entry is found beside this list module rather than from a typed-in home folder. The unit is handed the caller's home and
 a search path holding the checkout's own tool folder beside `/usr/bin`, because a unit inherits no search path and still needs
 `node` and `gh`.

 @param file - the shared list's file, handed to the writer so it renews this list and not another

 @param home - the caller's home folder, handed to the unit as its `HOME`

 @returns the program, its words and the line a reader can type

 @example
 ```ts
 const command = await githubRunsWriterStartCommandOf({ file: '/state/pi-github-runs/runs.txt', home: '/home/a', });
 ```
 */
export async function githubRunsWriterStartCommandOf({
  file,
  home,
}: {
  readonly file: string;
  readonly home: string;
},): Promise<GithubRunsWriterStartCommand> {
  /**
   The writer's own entry beside this module.
   */
  const writerEntry = await siblingCommandEntry({
    folder: import.meta.dirname,
    command: 'keep-the-list-of-github-runs',
  },);
  /**
   The checkout the writer belongs to.
   */
  const checkoutFolder = await checkoutFolderOf({
    from: import.meta.dirname,
  },);
  /**
   The search path the unit gets: the checkout's installed tools first, then the distribution's own programs.
   */
  const path = [
    join(
      checkoutFolder,
      CHROMAPM_BIN_FOLDER,
    ),
    SYSTEM_BIN_FOLDER,
  ].join(delimiter,);
  /**
   The words after `systemd-run`.
   */
  const words = [
    '--user',
    `--unit=${GITHUB_RUNS_WRITER_UNIT_NAME}`,
    `--slice=${AGENT_WORK_SLICE}`,
    '--collect',
    '--expand-environment=no',
    '--property=MemoryMax=600M',
    '--property=CPUQuota=50%',
    '--property=TasksMax=80',
    '--property=IOWeight=1',
    `--setenv=HOME=${home}`,
    `--setenv=PATH=${path}`,
    `--working-directory=${checkoutFolder}`,
    'node',
    writerEntry,
    `--file=${file}`,
  ];
  return {
    command: 'systemd-run',
    words,
    text: [
      'systemd-run',
      ...words,
    ].join(' ',),
  };
}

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
 The first line every list starts with, after its timestamp.
 */
export const GITHUB_RUNS_LIST_HEADER_SUFFIX: string = '; id status conclusion | workflow | branch | commit | event | created | updated | attempt';

/**
 How many characters of a run's commit the list keeps.
 */
const COMMIT_PREFIX_CHARACTERS: number = 11;

/**
 How many words of a run's line hold its number, status and conclusion.
 */
const RUN_STATE_WORD_COUNT: number = 3;

/**
 The number of fields a run's line carries after its state head, including its attempt.
 */
const RUN_LINE_FIELD_COUNT_WITH_ATTEMPT: number = 8;

/**
 The attempt number of a run whose line came from before the list carried attempts.
 */
const FIRST_RUN_ATTEMPT: number = 1;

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
    String(run.run_attempt,),
  ].join(' | ',);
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
 One run's fields read from a line of the shared list.
 */
export type GithubRunLine = {
  /**
   The run's number.
   */
  readonly id: number;

  /**
   The run's attempt number, one for a line written before attempts were listed.
   */
  readonly attempt: number;

  /**
   Whether the run is queued, in progress or over.
   */
  readonly status: string;

  /**
   How a completed run ended.
   */
  readonly conclusion: string;

  /**
   The workflow's name.
   */
  readonly workflow: string;

  /**
   The branch the run is for.
   */
  readonly branch: string;

  /**
   The run's commit as the list keeps it.
   */
  readonly commit: string;

  /**
   What started the run.
   */
  readonly event: string;

  /**
   When the run was created.
   */
  readonly createdAt: string;

  /**
   When the run was last updated.
   */
  readonly updatedAt: string;
};

/**
 Reads one run's fields from a line of the shared list.

 @param line - one run's line from the list

 @returns its number, state, workflow, branch, commit, event and times, with empty text for a field the line does not carry

 @example
 ```ts
 const fields = githubRunFieldsOfLine({ line: '1 completed success | push-checks | main | abcdef12345 | push | a | b', });
 ```
 */
export function githubRunFieldsOfLine({ line, }: { readonly line: string },): GithubRunLine {
  /**
   The line's fields separated by the list's separator.
   */
  const fields = line.split(' | ',);
  /**
   The head of the line's first field, and its workflow, branch, commit, event, created, updated and attempt fields.
   */
  const [head = '', workflow = '', branch = '', commit = '', event = '', createdAt = '', updatedAt = '', attemptText = '',] = fields;
  /**
   The run's first three words: its number, status and conclusion.
   */
  const [idWord = '', status = '', conclusion = '-',] = head.split(' ',);
  /**
   The attempt number as the line carries it.
   */
  const parsedAttempt = Number(attemptText,);
  /**
   The attempt number, which a line older than the attempt field carries as its first attempt.
   */
  const attempt = (Number.isInteger(parsedAttempt,) && (parsedAttempt >= FIRST_RUN_ATTEMPT))
    ? parsedAttempt
    : FIRST_RUN_ATTEMPT;
  return {
    id: Number(idWord,),
    attempt,
    status,
    conclusion,
    workflow,
    branch,
    commit,
    event,
    createdAt,
    updatedAt,
  };
}

/**
 Returns a run's line with its attempt field, appending the first attempt when an older line lacks one.

 @param line - one run's line from the list

 @returns the line with its attempt field last

 @example
 ```ts
 const line = githubRunLineWithAttempt({ line: '1 completed success | push-checks | main | abcdef12345 | push | a | b', });
 ```
 */
export function githubRunLineWithAttempt({ line, }: { readonly line: string },): string {
  /**
   The line's fields separated by the list's separator.
   */
  const fields = line.split(' | ',);
  if (fields.length >= RUN_LINE_FIELD_COUNT_WITH_ATTEMPT) return line;
  /**
   The run's attempt number, one for an older line.
   */
  const { attempt, } = githubRunFieldsOfLine({ line, },);
  return `${line} | ${String(attempt,)}`;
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
