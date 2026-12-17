/**
 The lines one rented machine's action has written since the last look, and the wait that carries them to a caller's own
 output.

 `mvm exec` answers with everything its command printed once that command has ended
 (`package/mvm/cli/src/backend/ovh/ssh.ts`, `sshExec`, and `package/mvm/cli/src/cli.ts`, which writes the captured streams
 after the call returns), so a build that runs for ten minutes through it prints nothing for ten minutes. This module is
 the other way round: the action runs detached inside the machine and writes its own log, and this follower asks the
 machine for the lines it has not printed yet, writes them to the caller's output, and reads the action's exit status out
 of the status line the detached script writes last (`bin/mvm-guest-command-line.ts`, `ENDED_MARK`).

 A page is asked for by line rather than by byte, so a reader never has to agree with a decoder about how many bytes a
 character took: a newline in the machine's log is a newline in the page, and a page that ends in the middle of a line is
 asked for again from that line's beginning when the rest has arrived.

 Unapproved and non-final: the owner declares completion.
 */
import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  doneStatusOf,
  endedLineHolds,
  type DoneStatus,
} from './mvm-guest-command-line.ts';
import type {
  GuestBackend,
} from './mvm-guest-backend.ts';
import type { GuestFacts, } from './mvm-guest-guest-facts.ts';
import { HOST_COMMAND_TIMEOUT_MS, } from './mvm-guest-bounds.ts';
import { captureHostCommand, } from './mvm-guest-step-command.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import { tailLineOf, } from './native-rented-machine-command.ts';
import {
  CONTROL_NOT_RUN_MARK,
  notRunControlLinesFromLinesOf,
} from './native-rented-gate-summary.ts';

/**
 How long the follower waits between two asks, in milliseconds.

 Two seconds puts a compiler's first error in front of a round within the second after it is written, and each ask costs
 one `ssh` connection and the reads `mvm` resolves a machine's address with.
 */
export const FOLLOW_INTERVAL_MS = 2_000;

/**
 The newline that ends a line, which is what counts a page's lines.
 */
const LINE_END = '\n';

/**
 One page of a log, as a follower reads it.
 */
export type LogPage = {
  /**
   The whole lines to write to the caller's output, empty when the page held none.
   */
  readonly text: string;
  /**
   How many lines that text holds, which is what the next ask starts after.
   */
  readonly lines: number;
  /**
   Whether the page ended the script, and the status it named when it did.
   */
  readonly ended: DoneStatus;
};

/**
 Read the whole lines of one page, the status line it holds, and what a caller may print.

 The status line is kept out of what is printed: it is this package's own marker rather than the action's output, and
 the caller reads the action's status instead of a line of text.

 The marker is looked for anywhere in the page, not only at its end. A script whose own children outlive it, which is what a
 gate's checks are, keeps writing into the same file after the launcher has marked the script's end, and a follower that
 asked for the marker to be the page's last line never saw it: measured on 2026-12-01, a rented gate's launcher wrote
 `DONE=1` and the call kept asking for two hours while three checks appended their own output after it. What follows the
 marker is a straggler's, and this reader drops it.

 @param chunk - everything the machine answered from the line asked for

 @returns the printable text, how many lines it used, and the status when the page ends the script

 @example
 ```ts
 logPageOf({ chunk: 'one\ntwo' }); // { text: 'one\n', lines: 1, ended: { found: false } }
 logPageOf({ chunk: 'DONE=1\n' }); // { text: '', lines: 1, ended: { found: true, status: '1' } }
 ```
 */
export function logPageOf({ chunk, }: { readonly chunk: string; },): LogPage {
  /**
   Where the last complete line of the page ends, which is no line at all for a page that holds none.
   */
  const end = chunk.lastIndexOf(LINE_END,);
  if (end === (-1))
    return {
      text: '',
      lines: 0,
      ended: { found: false, },
    };
  /**
   The page up to and including that last newline.
   */
  const complete = chunk.slice(
    0,
    end + 1,
  );
  /**
   The lines that page holds, with the empty text after the last newline dropped.
   */
  const lines = complete.split(LINE_END,);
  lines.pop();
  /**
   Where the status line stands, which is no place at all until the script has ended.
   */
  const statusAt = lines.findIndex(function namesTheStatus(line: string,): boolean {
    return endedLineHolds({ text: line, },);
  },);
  if (statusAt === (-1))
    return {
      text: complete,
      lines: lines.length,
      ended: { found: false, },
    };
  /**
   The status line itself, which carries the marker and the status.
   */
  const statusLine = lines[statusAt] ?? '';
  /**
   The status that line names, absent for a line with the marker and no number: such a line is the action's own output
   rather than this package's status line, and the wait below keeps asking rather than ending on it.
   */
  const ended: DoneStatus = doneStatusOf({ text: statusLine, },);
  if (!ended.found)
    return {
      text: complete,
      lines: lines.length,
      ended,
    };
  /**
   Every line before the status line, which are the action's own.
   */
  const printable = lines.slice(
    0,
    statusAt,
  );
  return {
    // The status line is this package's own marker rather than the action's output, so a caller reads the action's
    // status instead of a line of text.
    text: printable.length === 0 ? '' : `${printable.join(LINE_END,)}${LINE_END}`,
    // The lines counted are the ones before the marker and the marker itself, which is where the next ask would start
    // were the wait to go on.
    lines: printable.length + 1,
    ended,
  };
}

/**
 How one ask for the next page of a log is made, which a control replaces to read a fixture instead of a machine.

 @param page - the first line the caller has not printed, counted from one

 @returns everything the machine answered from that line

 @example
 ```ts
 const chunk = await readPage({ fromLine: 1 });
 ```
 */
export type PageReader = (page: { readonly fromLine: number; },) => Promise<string>;

/**
 The reader a run uses: `mvm exec` runs `tail --lines=+<n>` against the log inside the machine's shared folder.

 @param chosen - the machine the run drives and its host-side log folder

 @param log - the log's name inside the machine's shared folder

 @param backend - the backend this run drives, which decides the folder and the words that select it

 @returns what the machine answered from the line asked for, which is empty text when it could not answer at all

 @example
 ```ts
 const read = aPageOfTheLog({ chosen, log: 'rented-action-clippy-9f2c1d0e5b7a4c3f.log', backend });
 ```
 */
export function aPageOfTheLog({
  chosen,
  log,
  backend,
}: {
  readonly chosen: GuestFacts;
  readonly log: string;
  readonly backend: GuestBackend;
},): PageReader {
  return async function readPage({ fromLine, },): Promise<string> {
    return await captureHostCommand({
      command: 'mvm',
      args: [
        ...backend.mvmArgumentWords,
        'exec',
        chosen.name,
        '--',
        tailLineOf({
          logPath: `${backend.guestSharedFolder}/${log}`,
          fromLine,
        },),
      ],
      timeoutMilliseconds: HOST_COMMAND_TIMEOUT_MS,
    },);
  };
}

/**
 Follow one detached script's log, printing each line once as the machine writes it, until its status line arrives.

 The wait answers from the line it asked for each time, so the page a caller prints is the machine's own text with
 nothing repeated and nothing dropped, and the recursion carries that line forward rather than a mutable counter.

 @param chosen - the machine the run drives and its host-side log folder

 @param log - the log's name inside the machine's shared folder

 @param finishTimeoutMilliseconds - how long this host keeps asking before it gives up on the script

 @param write - where the lines go, which the driver points at its own standard output

 @param backend - the backend this run drives, which decides the folder the log is read from and the words that select
   the machine

 @param readPage - how the next page is asked for, which a control replaces to read a fixture

 @returns the status the script wrote before it ended

 @throws RentedMachineError when the script wrote no status line inside the bound

 @example
 ```ts
 const status = await followGuestLog({ chosen, log: 'rented-action-clippy-9f2c1d0e5b7a4c3f.log', finishTimeoutMilliseconds: 2_580_000, write, backend });
 ```
 */
export async function followGuestLog({
  chosen,
  log,
  finishTimeoutMilliseconds,
  write,
  backend,
  readPage = aPageOfTheLog({
    chosen,
    log,
    backend,
  },),
  summarizeNotRunControls = false,
}: {
  readonly chosen: GuestFacts;
  readonly log: string;
  readonly finishTimeoutMilliseconds: number;
  readonly write: (text: string,) => void;
  readonly backend: GuestBackend;
  readonly readPage?: PageReader;
  readonly summarizeNotRunControls?: boolean;
},): Promise<number> {
  return await followed({
    chosen,
    log,
    write,
    readPage,
    fromLine: 1,
    deadline: Date.now() + finishTimeoutMilliseconds,
    summarizeNotRunControls,
    notRunControlLines: [],
  },);
}

/**
 One look at the log, and the recursion that asks again until the status line arrives.

 @param chosen - the machine the run drives and its host-side log folder

 @param log - the log's name inside the machine's shared folder

 @param write - where the lines go

 @param readPage - how the next page is asked for

 @param fromLine - the first line this host has not printed, counted from one

 @param deadline - the wall-clock time past which this follower stops asking

 @returns the status the script wrote before it ended

 @throws RentedMachineError when the deadline passed without a status line

 @example
 ```ts
 const status = await followed({ chosen, log, write, readPage, fromLine: 1, deadline });
 ```
 */
async function followed({
  chosen,
  log,
  write,
  readPage,
  fromLine,
  deadline,
  summarizeNotRunControls,
  notRunControlLines,
}: {
  readonly chosen: GuestFacts;
  readonly log: string;
  readonly write: (text: string,) => void;
  readonly readPage: PageReader;
  readonly fromLine: number;
  readonly deadline: number;
  readonly summarizeNotRunControls: boolean;
  readonly notRunControlLines: readonly string[];
},): Promise<number> {
  if (Date.now() >= deadline) {
    throw new RentedMachineError(
      `${log}: the action wrote no status line inside the bound this call gave it, so this call stopped following it and the machine keeps it; read ${log} in the machine's shared folder, or delete the machine`,
    );
  }
  /**
   Everything the machine answered from the line asked for, which is empty when the log holds nothing new.
   */
  const chunk = await readPage({ fromLine, },);
  /**
   That page's whole lines, what may be printed of them, and the status when it ended the script.
   */
  const {
    text,
    lines,
    ended,
  } = logPageOf({ chunk, },);
  /**
   Every control's marker line this run has printed so far, including this page's.
   */
  const collectedNotRunControlLines: readonly string[] = summarizeNotRunControls
    ? [
      ...notRunControlLines,
      ...text.split('\n',)
        .filter(function carriesNotRunMarker(line: string,): boolean {
          return line.includes(CONTROL_NOT_RUN_MARK,);
        },),
    ]
    : notRunControlLines;
  if (text.length > 0)
    write(text,);
  if (ended.found) {
    if (summarizeNotRunControls) {
      /**
       The lines naming each control the run reported as not run, and their count.
       */
      const summary: readonly string[] = notRunControlLinesFromLinesOf({ lines: collectedNotRunControlLines, },);
      if (summary.length > 0)
        write(`${summary.join('\n',)}\n`,);
    }
    /**
     The status the script named, which is the action's own exit status.
     */
    const status: number = Number(ended.status,);
    return status;
  }
  await wait(FOLLOW_INTERVAL_MS,);
  return await followed({
    chosen,
    log,
    write,
    readPage,
    fromLine: fromLine + lines,
    deadline,
    summarizeNotRunControls,
    notRunControlLines: collectedNotRunControlLines,
  },);
}
