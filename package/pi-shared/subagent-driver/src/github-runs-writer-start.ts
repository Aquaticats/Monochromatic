/**
 Starts the writer of the shared GitHub runs list once for one wait when the list is absent or stale, and gives a started
 writer the grace before the list counts as stale again. A writer that still runs gets that grace again each time it ends.

 @module
 */

import {
  GITHUB_RUNS_WRITER_UNIT_NAME,
  type GithubRunsWriterStartCommand,
  githubRunsWriterStartCommandOf,
} from './github-runs-list.ts';
import { runCommandWithChildProcess, } from './run-command.ts';

/**
 The writer-start state one wait keeps, so it tries the unit once and gives a started writer its grace.
 */
export type WriterStartState = {
  /**
   Whether this wait has already asked systemd-run for the writer.
   */
  asked: boolean;

  /**
   The time until which an old list is not counted as stale again, in milliseconds since the epoch.
   */
  graceUntil: number;

  /**
   The command, built once on the first ask.
   */
  command?: GithubRunsWriterStartCommand;

  /**
   The command on one line, empty until the first ask built it.
   */
  commandLine: string;

  /**
   Whether this wait has said that the list is stale although its writer runs.
   */
  toldWriterRuns: boolean;
};

/**
 The unit states systemd reports for a writer that stands already, so a refused start of the unit name is another wait's start.
 */
const STANDING_UNIT_STATES: ReadonlySet<string> = new Set([
  'active',
  'activating',
],);

/**
 Makes the writer-start state one wait carries across its looks at the list.

 @returns the state before the wait asked for the writer

 @example
 ```ts
 const writer = writerStartStateOf();
 ```
 */
export function writerStartStateOf(): WriterStartState {
  return {
    asked: false,
    graceUntil: 0,
    commandLine: '',
    toldWriterRuns: false,
  };
}

/**
 Asks this account's manager whether the writer's unit stands already.

 @param unit - the writer unit's name without its type suffix

 @param timeoutMilliseconds - how long the question may take, bounded by what the wait has left

 @returns whether systemctl answered active or activating

 @example
 ```ts
 const stands = await writerUnitStands({ unit: 'keep-the-list-of-github-runs', timeoutMilliseconds: 1000 });
 ```
 */
async function writerUnitStands({
  unit,
  timeoutMilliseconds,
}: {
  readonly unit: string;
  readonly timeoutMilliseconds: number;
},): Promise<boolean> {
  /**
   What systemctl answered about the unit's state.
   */
  const asked = await runCommandWithChildProcess({
    command: 'systemctl',
    words: [
      '--user',
      'is-active',
      `${unit}.service`,
    ],
    timeoutMilliseconds,
  },);
  /**
   The state word systemctl printed, which it prints for every state whether or not it exits zero.
   */
  const firstLine = asked.stdout
    .trim()
    .split('\n',)
    .at(0);
  /**
   The state word systemctl printed, or empty text when it printed none.
   */
  const state = firstLine?.trim() ?? '';
  return STANDING_UNIT_STATES.has(state,);
}

/**
 Gives a writer that still runs its grace once more when a stale list outlasted the last one.

 GitHub refuses every ask for up to an hour once the account's asks are used up, and the writer goes on asking. A wait that
 ended then would lose a run that is still going, so only a writer that is gone ends it before its deadline.

 @param writer - the state the wait carries across its looks

 @param staleReason - why the list counts as stale

 @param deadline - when the wait must be over, as milliseconds since the epoch

 @param staleAfterMilliseconds - how old a list may be before it counts as stale, which is also the grace

 @returns whether the writer runs and the wait goes on

 @example
 ```ts
 const goesOn = await graceOfRunningWriter({ writer, staleReason, deadline, staleAfterMilliseconds });
 ```
 */
export async function graceOfRunningWriter({
  writer,
  staleReason,
  deadline,
  staleAfterMilliseconds,
}: {
  readonly writer: WriterStartState;
  readonly staleReason: string;
  readonly deadline: number;
  readonly staleAfterMilliseconds: number;
},): Promise<boolean> {
  /**
   Whether the writer's unit runs right now.
   */
  const runs = await writerUnitStands({
    unit: GITHUB_RUNS_WRITER_UNIT_NAME,
    timeoutMilliseconds: Math.max(
      1,
      deadline - Date.now(),
    ),
  },);
  if (!runs) return false;
  writer.graceUntil = Date.now() + staleAfterMilliseconds;
  if (!writer.toldWriterRuns) {
    writer.toldWriterRuns = true;
    process.stderr
      .write(`${staleReason}; its writer still runs and says why with journalctl --user --unit=${GITHUB_RUNS_WRITER_UNIT_NAME}; waiting on until the deadline\n`,);
  }
  return true;
}

/**
 Asks systemd-run for the writer unit once when the list is absent or stale.

 @param writer - the state the wait carries across its looks

 @param file - the shared list's file

 @param listAbsent - whether the list file is not there yet

 @param stale - whether the list's first line is older than some asks in a row should take

 @param staleReason - why the list counts as stale, empty when it does not

 @param deadline - when the wait must be over, as milliseconds since the epoch

 @param staleAfterMilliseconds - how old a list may be before it counts as stale, which is also a started writer's grace

 @param home - the caller's home folder, handed to the writer unit

 @returns whether a refused start ends the wait stale now

 @example
 ```ts
 const start = await startGithubRunsWriterIfNeeded({ writer, file, listAbsent: false, stale: true, staleReason, deadline, staleAfterMilliseconds, home });
 ```
 */
export async function startGithubRunsWriterIfNeeded({
  writer,
  file,
  listAbsent,
  stale,
  staleReason,
  deadline,
  staleAfterMilliseconds,
  home,
}: {
  readonly writer: WriterStartState;
  readonly file: string;
  readonly listAbsent: boolean;
  readonly stale: boolean;
  readonly staleReason: string;
  readonly deadline: number;
  readonly staleAfterMilliseconds: number;
  readonly home: string;
},): Promise<{ readonly refusedStale: boolean }> {
  /**
   Whether the list is missing or stale, which is when the writer is asked for.
   */
  const writerNeeded = listAbsent || stale;
  if ((!writerNeeded) || writer.asked) return { refusedStale: false, };
  writer.asked = true;
  writer.command ??= await githubRunsWriterStartCommandOf({
    file,
    home,
  },);
  /**
   The built command, its program, its words and its line.
   */
  const {
    command: program,
    words: commandWords,
    text: commandLine,
  } = writer.command;
  writer.commandLine = commandLine;
  /**
   What is left before the deadline for the start itself, because the deadline counts on during it.
   */
  const leftForStart = deadline - Date.now();
  /**
   What systemd-run answered.
   */
  const started = await runCommandWithChildProcess({
    command: program,
    words: commandWords,
    timeoutMilliseconds: (leftForStart > 0) ? leftForStart : 1,
  },);
  /**
   What systemd-run printed, both streams together.
   */
  const said = `${started.stderr}${started.stdout}`.trim();
  /**
   Whether a refused start found the writer unit already standing, which systemd-run's words cannot say because they
   change with the release and the language.
   */
  const writerStands = (started.status !== 0)
    && await writerUnitStands({
      unit: GITHUB_RUNS_WRITER_UNIT_NAME,
      timeoutMilliseconds: Math.max(
        1,
        deadline - Date.now(),
      ),
    },);
  if ((started.status === 0) || writerStands) {
    writer.graceUntil = Date.now() + staleAfterMilliseconds;
    /**
     Why the writer was started, as the line names it.
     */
    const why = stale ? staleReason : `the list ${file} is absent`;
    process.stderr
      .write(`${why}; started it with ${commandLine}\n`,);
    return { refusedStale: false, };
  }
  /**
   What systemd-run said, or why it never answered.
   */
  const refusal = (said !== '')
    ? said
    : (started.problem ?? `systemd-run exited with status ${String(started.status,)}`);
  /**
   Why the writer was asked for, as the refusal line names it.
   */
  const why = stale ? staleReason : `the list ${file} is absent`;
  process.stderr
    .write(`${why}; could not start ${GITHUB_RUNS_WRITER_UNIT_NAME} with ${commandLine}: ${refusal}\n`,);
  return { refusedStale: stale && (Date.now() < deadline), };
}
