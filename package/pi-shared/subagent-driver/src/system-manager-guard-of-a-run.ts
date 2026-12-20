#!/usr/bin/env node
/**
 The program the shell of one run's guard runs, one step behind the shell: it refuses a call that would ask the system service
 manager or end the machine, and otherwise answers which real tool the shell is to become. What it decides is
 `the-call-a-stand-in-runs.ts`, which the process this file replaces decided for itself until 2026-11-30; this entry only says which
 program named it, answers the shell, and says how a refusal ends.

 Which program named it, and which words the call gave it, are read by `the-call-a-stand-in-was-given.ts`, because this entry is
 reached in two shapes: the shell of a run armed today names the link first, and a link that starts this entry itself names it as
 `argv[1]` with no word in front of the call's own. A position fixed for one shape drops a call's first word in the other.

 The answer is the one channel between the two, so that neither a call's words nor its standard descriptors pass through this Node
 process:

 - descriptor 1 carries the answer, and descriptor 2 carries nothing: the shell hands this program a private descriptor 1 it reads,
   `/dev/null` for descriptor 2 and `/dev/null` for descriptor 0, so reaching a `node:process` stream here cannot put any descriptor
   the caller shares into non-blocking mode;
 - the status says which answer it is: 0 is the plan below, any other status is a refusal, and a status of this program's own with a
   sentence on descriptor 2 says the call was not run at all;
 - the plan is the real tool's path, and then on a second line the one word to put in front of the call's own words, when there is one
   to put there. The shell reads exactly those two lines, so a wider plan is refused here rather than half of it being run.

 Why a Node program cannot be the one that becomes the tool is measured in
 `doc/troubleshooting/node-cannot-pass-on-a-calls-bytes-or-descriptors.md`.

 @module
 */

import { writeSync, } from 'node:fs';
import {
  argv,
  env,
} from 'node:process';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  callAsWritten,
  type AProgramTheGuardStandsInFor,
} from './names-of-the-stand-ins.ts';
import { SYSTEM_MANAGER_REFUSAL_EXIT_STATUS, } from './refusal-of-a-call-to-the-system-manager.ts';
import { outcomeOfACallToTheSystemManager, } from './the-call-a-stand-in-runs.ts';
import { theCallAStandInWasGiven, } from './the-call-a-stand-in-was-given.ts';

//region Constants

/**
 The descriptor the answer, and a report of a guard that cannot run, are written to: the shell's to read and to print.
 */
const ANSWER_DESCRIPTOR = 1;

/**
 The status this entry ends with when the guard's own answer cannot be carried out, which is not the refusal's own status: a refusal
 is a decision about the call, and this is the guard failing to say anything a shell can run.
 */
const GUARD_CANNOT_ANSWER_STATUS = 1;

/**
 The descriptor a sentence about this program itself is written to when no shell of the guard's started it: a caller that started a
 link directly reads the real tool's output on descriptor 1, so its own failure belongs on descriptor 2.
 */
const STANDARD_ERROR_DESCRIPTOR = 2;

/**
 The number of words this entry may ask the shell to put in front of a call's own words: the slice word and, for a call that named
 no unit, the unit word the shell reads from the lines after the real tool's path.
 */
const WORDS_THE_SHELL_PUTS_IN_FRONT = 2;

/**
 What the decision named for the program that becomes the real tool: the tool, and the whole of its words.
 */
type ARequestToBecomeTheTool = {
  /**
   The real tool's path.
   */
  readonly file: string;

  /**
   The words it is to be run with, its own name first.
   */
  readonly words: readonly string[];
};

/**
 The box a decision fills: what it asked for, once it has decided that the call may run.
 */
type APlanNoted = {
  /**
   The request the decision made, which is absent for a call it refused.
   */
  asked?: ARequestToBecomeTheTool;
};

/**
 What the shell is to run: the real tool, and the words to put in front of the call's own.
 */
type APlanForTheShell = {
  /**
   The real tool's path.
   */
  readonly passesOnTo: string;

  /**
   The words to put in front of the call's own words, which are none for most calls.
   */
  readonly inFrontOfTheWords: readonly string[];
};

//endregion Constants

//region The answer

/**
 Writes one answer to the caller that started this program, and nothing else: no stream of `node:process` is reached, because a
 stream puts the descriptor it is made from into non-blocking mode, and the descriptor it would be made from here is private only by
 this care.

 The write is the synchronous one on purpose: the answer and the status have to leave this process together, and an asynchronous write
 would let the process end before the bytes reached the pipe, leaving a caller with a status and no answer. Nothing is waiting on this
 process in the meantime, so blocking it for one write costs nothing.

 @param descriptor - where the answer goes: `ANSWER_DESCRIPTOR` for the plan or a refusal, which the shell reads, and
 `STANDARD_ERROR_DESCRIPTOR` for a sentence about this program itself, which a caller that started a link directly reads

 @param answer - the text the caller reads

 @param status - the status that says which answer it is
 */
function answerTheCaller({
  descriptor,
  answer,
  status,
}: {
  readonly descriptor: number;
  readonly answer: string;
  readonly status: number;
},): void {
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- the answer and the status must leave together, so the write is synchronous.
  writeSync(
    descriptor,
    answer,
  );
  process.exitCode = status;
}

/**
 Builds what the shell reads for a call it is to run: the real tool's path, and then the words to put in front of the call's own, each
 on its own line.

 @param passesOnTo - the real tool's path

 @param inFrontOfTheWords - the words to put in front of the call's own words

 @returns the plan's text

 @throws Error when the guard asks for more words than the shell reads, because a shell handed a wider plan would run half of it
 */
function planForTheShell({
  passesOnTo,
  inFrontOfTheWords,
}: APlanForTheShell,): string {
  if ((inFrontOfTheWords.length > WORDS_THE_SHELL_PUTS_IN_FRONT)) {
    /**
     Those words, written once, so the sentence about a plan that is too wide can name them.
     */
    const written = inFrontOfTheWords.join(', ',);
    throw new Error(
      `the guard of this run answered a call with ${String(inFrontOfTheWords.length,)} words to put in front of it (${written}), and the shell that passes the call on reads ${String(WORDS_THE_SHELL_PUTS_IN_FRONT,)}: nothing was run. Widen the shell in the-call-a-stand-in-passes-on.ts before the guard asks for more.`,
    );
  }
  return [
    passesOnTo,
    ...inFrontOfTheWords,
  ].join('\n',);
}

//endregion The answer

//region Reading the plan out of the decision

/**
 Reads the words the guard put in front of a call's own words out of the decision it made.

 `the-call-a-stand-in-runs.ts` hands the program that becomes the real tool the whole of its own words, the program's own name first,
 so what stands between that name and the call's own words is exactly what the shell has to put in front of them.

 @param handed - the words the decision named, the program's own name first

 @param callWords - the call's own words, as the shell was given them

 @returns the words to put in front of the call's own

 @throws Error when those words are not the call's own words after the program's name and one word, because a shell handed anything
 else would run a call nobody decided
 */
function inFrontOfTheCallsOwnWords({
  handed,
  callWords,
}: {
  readonly handed: readonly string[];
  readonly callWords: readonly string[];
},): readonly string[] {
  /**
   Where the call's own words begin in what the decision named.
   */
  const beginning = handed.length - callWords.length;
  /**
   The words in front of them, the program's own name first.
   */
  const inFront = handed.slice(
    1,
    beginning,
  );
  /**
   Whether the decision named the call's own words, in order, after its own program name and one word at most.
   */
  const holdsTheCall = (beginning >= 1)
    && (beginning <= (WORDS_THE_SHELL_PUTS_IN_FRONT + 1))
    && callWords.every(function sameWord(
      word,
      index,
    ) {
      /**
       The word the decision named where this one of the call's own stands.
       */
      const named = handed[beginning + index];
      return (named === word);
    },);
  if (!holdsTheCall) {
    throw new Error(
      `the guard of this run decided a call whose words it cannot hand to a shell: it named [${handed.join(', ')}] for the call [${callWords.join(', ')}]. Nothing was run.`,
    );
  }
  return inFront;
}

//endregion Reading the plan out of the decision

//region A call no shell stands ready to run

/**
 Says that a call which the guard would let through was not run, because no shell of the guard's started this program to run it.

 This entry answers a shell: the plan it writes on descriptor 1 is the real tool's path and the word to put in front of the call's
 own words, and the shell is what becomes the tool with the call's own words and descriptors. A link that starts this program
 directly leaves that answer for a caller who reads it as the tool's output, so the call would end with status 0 having run nothing.
 Saying so on descriptor 2, with a status of its own, is the only answer that keeps a run from believing a call it never made.

 @param program - the program the call named

 @param words - the call's own words, which are named so a reader sees the call that was not run

 @returns the sentence, ready to be written

 @example
 ```ts
 const sentence = thereIsNoShellToRun({ program: 'systemd-run', words: ['--user', '--scope', '--', 'true'] });
 ```
 */
function thereIsNoShellToRun({
  program,
  words,
}: {
  readonly program: AProgramTheGuardStandsInFor;
  readonly words: readonly string[];
},): string {
  return `\`${callAsWritten({
    program,
    words,
  },)}\` was not run: this program answers the shell a run's guard writes beside its links, and no shell named the link it was started by, so a plan written to this caller's standard output would be a call nothing ran. Every link of a run's guard points at that shell (package/pi-shared/subagent-driver/README.md).`;
}

//endregion A call no shell stands ready to run

//region The work of one call

/**
 The work of one call: refuses it or answers with the plan, written for the shell that started this program.

 The shell of a run's guard names the link it was reached by as this program's first argument and the call's words after it, and a
 link that starts this program directly names it as this program's own path. Which of the two it was is read in one place,
 `the-call-a-stand-in-was-given.ts`, so that neither shape can lose a call's first word here.
 */
async function answerTheCallItWasGiven(): Promise<void> {
  /**
   The program this entry stands in for, the link the call was made through, and the words after the program's own name.
   */
  const given = theCallAStandInWasGiven({ argv, },);
  /**
   What the decision named the real tool and its words as, which is filled in only for a call the guard lets through: the seam it is
   noted through is a callback, so the box it fills is a `const` and its one field is absent until the call is decided.
   */
  const noted: APlanNoted = {};
  /**
   What the call came to: a sentence for the run, or the words the process that becomes the tool is handed.
   */
  const outcome = await outcomeOfACallToTheSystemManager({
    program: given.program,
    words: given.words,
    environment: env,
    invokedAs: given.invokedAs,
    // The seam this module offers a test, used here because what the process does next is the shell's to do: this program answers,
    // and the program that becomes the tool keeps the call's words and its descriptors.
    becomes: function noteThePlan(request,) {
      noted.asked = request;
    },
  },);
  if ('refused' in outcome) {
    answerTheCaller({
      descriptor: ANSWER_DESCRIPTOR,
      answer: outcome.refused,
      status: SYSTEM_MANAGER_REFUSAL_EXIT_STATUS,
    },);
    return;
  }
  /**
   Whether a shell of the guard's is there to run what this program answers, which a link that started this program directly leaves
   absent: the plan would be written to the caller's own standard output and nothing would run it.
   */
  if (!given.namedByAShell) {
    answerTheCaller({
      descriptor: STANDARD_ERROR_DESCRIPTOR,
      answer: `${thereIsNoShellToRun({
        program: given.program,
        words: given.words,
      },)}\n`,
      status: GUARD_CANNOT_ANSWER_STATUS,
    },);
    return;
  }
  /**
   What the guard asked for, which a decision that let the call through always leaves.
   */
  const handed = noted.asked;
  if (handed === undefined) {
    throw new Error(
      `the guard of this run decided to run \`${outcome.ran}\` and named no words to run it with, so the shell that passes the call on was told nothing. Nothing was run.`,
    );
  }
  answerTheCaller({
    descriptor: ANSWER_DESCRIPTOR,
    answer: planForTheShell({
      passesOnTo: handed.file,
      inFrontOfTheWords: inFrontOfTheCallsOwnWords({
        handed: handed.words,
        callWords: given.words,
      },),
    },),
    status: 0,
  },);
}

try {
  await answerTheCallItWasGiven();
}
catch (error) {
  // A guard that cannot run is not a manager that was busy: it says so, and ends with a status that is not a refusal's.
  answerTheCaller({
    descriptor: ANSWER_DESCRIPTOR,
    answer: caughtValueText(error,),
    status: GUARD_CANNOT_ANSWER_STATUS,
  },);
}

//endregion The work of one call
