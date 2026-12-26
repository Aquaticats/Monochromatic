/**
 Whether a recorded Mac process still runs or is gone, ending it with TERM and
 then KILL, and whether an attempt folder still stands on the Mac.

 @module
 */

import { runOnHost, } from '../hosts/index.ts';
import { posixQuote, } from './utmctl.ts';

//region Constants

/**
 Extra milliseconds a recorded process gets to answer after TERM, beyond its
 tenths-of-a-second wait.
 */
const PROCESS_END_GRACE_MS = 30_000;

//endregion Constants

//region Process records

/**
 Reads one two-word answer from the Mac, refusing any other status or word.

 @param args - question, alias and the host answer

 @returns one of the allowed words

 @throws Error when the answer status is not 0 or the word is neither allowed word
 */
function answerWord(args: {
  readonly alias: string;
  readonly allowed: readonly string[];
  readonly answer: {
    readonly status: number;
    readonly stderr: string;
    readonly stdout: string;
  };
  readonly question: string;
},): string {
  /**
   Alias of the host.
   */
  const alias = args.alias;
  /**
   Allowed answer words.
   */
  const allowed = args.allowed;
  /**
   Question asked of the host.
   */
  const question = args.question;
  /**
   Host answer status.
   */
  const status = args.answer.status;
  /**
   Host answer standard error.
   */
  const stderr = args.answer.stderr;
  /**
   Host answer standard output.
   */
  const stdout = args.answer.stdout;
  /**
   Trimmed answer word.
   */
  const word = stdout
    .trim();
  /**
   Whether the answer failed by status.
   */
  const failed = status !== 0;
  /**
   Whether the word is not one of the allowed words.
   */
  const unknown = !allowed
    .includes(word,);
  if (failed || unknown) {
    /**
     Expected words joined for the error.
     */
    const expected = allowed
      .join(' or ',);
    /**
     Trimmed stderr.
     */
    const trimmedStderr = stderr
      .trim();
    /**
     Trimmed stderr or none.
     */
    const shownStderr = trimmedStderr || 'none';
    throw new Error(`host ${alias} answered ${question} with status ${String(status,)} and word ${JSON.stringify(word,)}; expected ${expected} (stderr: ${shownStderr})`,);
  }
  return word;
}

/**
 Whether a recorded process is still alive, matched by process number and start
 time on the Mac, fenced with `\x1f` because the start time holds spaces.

 @param alias - SSH alias of the Mac

 @param pid - process number

 @param startedAt - start time as `ps -o lstart=` printed it

 @returns whether it is alive

 @example
 ```ts
 const result = await recordedProcessAlive();
 ```
 */
export async function recordedProcessAlive({
  alias,
  pid,
  startedAt,
}: {
  readonly alias: string;
  readonly pid: number;
  readonly startedAt: string;
},): Promise<boolean> {
  /**
   Shell script comparing both fields.
   */
  const script = `current="$(ps -p ${String(pid,)} -o lstart= 2>/dev/null | sed 's/^ *//;s/ *$//')"
if kill -0 ${String(pid,)} 2>/dev/null && [ "$current" = ${posixQuote(startedAt,)} ]; then printf ALIVE; else printf GONE; fi`;
  /**
   Answer of the Mac.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  return answerWord({
    alias,
    allowed: [
      'ALIVE',
      'GONE',
    ],
    answer,
    question: `whether process ${String(pid,)} is alive`,
  },) === 'ALIVE';
}

/**
 Ends one recorded process: TERM, wait bounded, then KILL, and answers whether
 it is gone.

 @param alias - SSH alias of the Mac

 @param pid - process number

 @param startedAt - start time as `ps -o lstart=` printed it

 @param waitTicks - tenths of a second to wait after TERM before KILL

 @returns whether it is gone

 @example
 ```ts
 const result = await endRecordedProcess();
 ```
 */
export async function endRecordedProcess({
  alias,
  pid,
  startedAt,
  waitTicks,
}: {
  readonly alias: string;
  readonly pid: number;
  readonly startedAt: string;
  readonly waitTicks: number;
},): Promise<boolean> {
  /**
   Script that checks the start time, sends TERM, waits, then KILL.
   */
  const script = `pid=${String(pid,)}
started=${posixQuote(startedAt,)}
current="$(ps -p "$pid" -o lstart= 2>/dev/null | sed 's/^ *//;s/ *$//')"
if ! kill -0 "$pid" 2>/dev/null || [ "$current" != "$started" ]; then printf GONE; exit 0; fi
kill -TERM "$pid" 2>/dev/null || true
i=0
while kill -0 "$pid" 2>/dev/null && [ "$i" -lt ${String(waitTicks,)} ]; do sleep 0.1; i=$((i + 1)); done
if kill -0 "$pid" 2>/dev/null; then kill -KILL "$pid" 2>/dev/null || true; sleep 0.2; fi
if kill -0 "$pid" 2>/dev/null; then printf LEFT; else printf GONE; fi`;
  /**
   Answer of the Mac.
   */
  const answer = await runOnHost({
    alias,
    deadlineMs: (waitTicks * 100) + PROCESS_END_GRACE_MS,
    words: [
      'sh',
      '-c',
      posixQuote(script,),
    ],
  },);
  return (answer.status === 0) && (answer.stdout
    .trim()
    === 'GONE');
}

/**
 Whether an attempt folder still stands on the Mac.

 @param alias - SSH alias of the Mac

 @param folder - attempt folder

 @returns whether it exists

 @example
 ```ts
 const result = await folderStands();
 ```
 */
export async function folderStands({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<boolean> {
  /**
   Answer of the check.
   */
  const answer = await runOnHost({
    alias,
    words: [
      'sh',
      '-c',
      posixQuote(`if [ -e ${posixQuote(folder,)} ]; then printf YES; else printf NO; fi`,),
    ],
  },);
  return answerWord({
    alias,
    allowed: [
      'YES',
      'NO',
    ],
    answer,
    question: `whether folder ${folder} stands`,
  },) === 'YES';
}
