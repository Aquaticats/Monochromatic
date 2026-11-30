#!/usr/bin/env node
/**
 The program this run's guard's links point at, one step behind the shell that passes a call on: it refuses a call that would ask the
 system service manager or end the machine, and otherwise answers which real tool the shell is to become. What it does is
 `the-call-a-stand-in-runs.ts`; this entry only says which program named it, writes the answer where that shell reads it, and says how
 a refusal ends.

 The answer is the one channel between the two, so that neither a call's words nor its standard descriptors pass through this Node
 process:

 - descriptor 1 carries the answer, and descriptor 2 carries nothing: the shell hands this program a private descriptor 1 it reads,
   `/dev/null` for descriptor 2 and `/dev/null` for descriptor 0, so reaching a `node:process` stream here cannot put any descriptor
   the caller shares into non-blocking mode;
 - the status says which answer it is: 0 is the plan below, and any other status is a refusal;
 - the plan is the real tool's path, and then on a second line the one word to put in front of the call's own words, when there is one
   to put there. The shell reads exactly those two lines, so a wider plan is refused here rather than half of it being run.

 @module
 */

import { writeSync, } from 'node:fs';
import {
  argv,
  env,
} from 'node:process';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { SYSTEM_MANAGER_REFUSAL_EXIT_STATUS, } from './refusal-of-a-call-to-the-system-manager.ts';
import {
  outcomeOfACallToTheSystemManager,
  programOfThisStandIn,
} from './the-call-a-stand-in-runs.ts';

//region Constants

/**
 The descriptors the answer and a report of a guard that cannot run are written to, which are the shell's to read and to print.
 */
const ANSWER_DESCRIPTOR = 1;

/**
 The status this entry ends with when the guard's own answer cannot be carried out, which is not the refusal's own status: a refusal
 is a decision about the call, and this is the guard failing to say anything a shell can run.
 */
const GUARD_CANNOT_ANSWER_STATUS = 1;

/**
 The number of words this entry may ask the shell to put in front of a call's own words, which is the one line the shell reads after
 the real tool's path.
 */
const WORDS_THE_SHELL_PUTS_IN_FRONT = 1;

/**
 The words of this program's own command line, which come before a call's own words: the interpreter's path, this entry's path, and the
 link the call was made through.
 */
const WORDS_BEFORE_A_CALLS_OWN = 3;

//endregion Constants

//region The answer

/**
 Writes one answer to the shell that will read it, and nothing else: no stream of `node:process` is reached, because a stream puts
 the descriptor it is made from into non-blocking mode and the descriptor it would be made from here is private only by this care.

 The write is the synchronous one on purpose: the answer and the status have to leave this process together, and an asynchronous write
 would let the process end before the bytes reached the pipe, leaving the shell with a status and no plan. Nothing is waiting on this
 process in the meantime, so blocking it for one write costs nothing.

 @param answer - the text the shell reads, which is the plan or the refusal's sentence

 @param status - the status that says which of the two it is
 */
function answerTheShell({
  answer,
  status,
}: {
  readonly answer: string;
  readonly status: number;
},): void {
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- the answer and the status must leave together, so the write is synchronous.
  writeSync(
    ANSWER_DESCRIPTOR,
    answer,
  );
  process.exitCode = status;
}

/**
 Builds what the shell reads for a call it is to run: the real tool's path, and then the words to put in front of the call's own,
 each on its own line.

 @param passesOnTo - the real tool's path

 @param inFrontOfTheWords - the words to put before the call's own words

 @returns the plan's text

 @throws Error when the guard asks for more words than the shell reads, because a shell handed a wider plan would run half of it
 */
function planForTheShell({
  passesOnTo,
  inFrontOfTheWords,
}: {
  readonly passesOnTo: string;
  readonly inFrontOfTheWords: readonly string[];
},): string {
  if (inFrontOfTheWords.length > WORDS_THE_SHELL_PUTS_IN_FRONT) {
    throw new Error(
      `the guard of this run answered a call with ${inFrontOfTheWords.length} words to put in front of it (${inFrontOfTheWords.join(', ')}), and the shell that passes the call on reads ${WORDS_THE_SHELL_PUTS_IN_FRONT}: nothing was run. Widen the shell in the-call-a-stand-in-passes-on.ts before the guard asks for more.`,
    );
  }
  return [
    passesOnTo,
    ...inFrontOfTheWords,
  ].join('\n',);
}

//endregion The answer

//region The work of one call

/**
 The work of one call: refuses it or answers with the plan, written for the shell that started this program.

 The shell names the link it was reached by as this program's first argument and the call's words after it.
 */
async function answerTheCallItWasGiven(): Promise<void> {
  /**
   The path the call was made through, which is the link the shell was started as.
   */
  const invokedAs = argv[2] ?? '';
  /**
   The words after the program's own name, as the shell was given them.
   */
  const words = argv.slice(WORDS_BEFORE_A_CALLS_OWN,);
  /**
   What the call came to: a sentence for the run, or the plan the shell runs.
   */
  const outcome = await outcomeOfACallToTheSystemManager({
    program: programOfThisStandIn({ invokedAs, },),
    words,
    environment: env,
    invokedAs,
  },);
  if ('refused' in outcome) {
    answerTheShell({
      answer: outcome.refused,
      status: SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,
    },);
    return;
  }
  answerTheShell({
    answer: planForTheShell(outcome,),
    status: 0,
  },);
}

try {
  await answerTheCallItWasGiven();
}
catch (error) {
  // A guard that cannot run is not a manager that was busy: it says so, and ends with a status that is not a refusal's.
  answerTheShell({
    answer: caughtValueText(error,),
    status: GUARD_CANNOT_ANSWER_STATUS,
  },);
}

//endregion The work of one call
