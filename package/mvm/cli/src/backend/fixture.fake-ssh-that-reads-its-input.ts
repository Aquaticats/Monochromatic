/**
 Stand-in for `ssh` that reads its own standard input and writes down what it read.

 Run as `<node> <this file> <the words ssh would have received>`. It opens no
 connection and resolves no name.

 Every invocation appends one JSON line to the file `MVM_FAKE_SSH_INPUT_REPORT`
 names: `{ "ended": <whether the input reached its end>, "text": <what it read>,
 "words": <the argv it was given> }`. A case reads it to tell an input already at
 its end from one that stays open, and to read the command a backend handed ssh.

 The read is bounded by `MVM_FAKE_SSH_INPUT_DEADLINE_MS`, so a stand-in whose
 input never ends reports that instead of keeping the test alive.

 This file is written by hand and stands for no capture of a real `ssh`: what it
 answers is what this stand-in was built to answer.

 @module
 */

import {
  appendFile,
} from 'node:fs/promises';
import {
  setTimeout as delay,
} from 'node:timers/promises';
import { pauseStandIn, } from '../fixture.stand-in-pause.ts';
import {
  LAST_RESORT_MS,
} from '../fixture.test-limits-values.ts';

/**
 What one invocation read, as the report line holds it.
 */
type InputReport = {
  /**
   Whether the input reached its end before the deadline.
   */
  readonly ended: boolean;
  /**
   Everything the input held, decoded as UTF-8.
   */
  readonly text: string;
  /**
   The words ssh would have received, without the program name.
   */
  readonly words: readonly string[];
};

/**
 How long this invocation waits for its input to end.

 @returns the bound named in the environment, or {@link LAST_RESORT_MS}

 @example
 ```ts
 boundOfItsInput(); // 5000 when nothing named another bound
 ```
 */
function boundOfItsInput(): number {
  /**
   The bound the test named, `NaN` when it named none.
   */
  const named = Number(process.env
    .MVM_FAKE_SSH_INPUT_DEADLINE_MS
    ?? '',);
  return (Number.isFinite(named,) && (named > 0)) ? named : LAST_RESORT_MS;
}

/**
 Reads this process's standard input to its end, or until the deadline passes.

 @param deadlineMs - how long to wait for the input to end

 @returns whether the input ended, and everything it held

 @example
 ```ts
 const { ended, text } = await readInput({ deadlineMs: 5_000 });
 ```
 */
async function readInput({ deadlineMs, }: { readonly deadlineMs: number; },): Promise<{
  readonly ended: boolean;
  readonly text: string;
}> {
  /**
   What the input held, in the order it arrived.
   */
  const pieces: string[] = [];
  /**
   The waiting read, which settles only when the input ends.
   */
  const reading = (async function readToTheEnd(): Promise<boolean> {
    for await (const chunk of process.stdin) {
      pieces.push(String(chunk,),);
    }
    return true;
  })();
  /**
   Takes the deadline's timer away once the read is over, so this process ends
   with its input and not at the deadline.
   */
  const over = new AbortController();
  /**
   The deadline, which settles instead of a read that never ends.
   */
  const deadline = (async function waitForTheDeadline(): Promise<boolean> {
    await delay(
      deadlineMs,
      undefined,
      { signal: over.signal, },
    );
    return false;
  })();
  /**
   Which of the two settled first: the end of the input, or the deadline.
   */
  const ended = await Promise.race([
    reading,
    deadline,
  ],);
  over.abort();
  return {
    ended,
    text: pieces.join('',),
  };
}

/**
 File the report is appended to, `''` when the test wants no report.
 */
const reportPath = process.env
  .MVM_FAKE_SSH_INPUT_REPORT
  ?? '';

await pauseStandIn();

/**
 What this invocation read from its input.
 */
const {
  ended,
  text,
} = await readInput({ deadlineMs: boundOfItsInput(), },);

/**
 One line naming what this invocation read and the words it was given.
 */
const report: InputReport = {
  ended,
  text,
  words: process.argv
    .slice(2,),
};

if (reportPath !== '') {
  await appendFile(
    reportPath,
    `${JSON.stringify(report,)}\n`,
  );
}

// A read that never ended still holds this process open, and nothing else of this
// stand-in is waiting: the report is written, so it ends here.
process.stdin
  .destroy();
process.exitCode = 0;
