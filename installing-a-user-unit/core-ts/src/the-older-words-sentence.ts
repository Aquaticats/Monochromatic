/**
 The sentence a person reads when the manager kept older words than the files an install wrote: which words those are, when the
 written file counts, and that reloading the manager is the person's own step with the recorded failure beside it.

 Every program puts its own words in the three parts that differ, and the rest of the sentence is the same for all of them.

 @module
 */

import { RELOAD_RECORD_PATH, } from './a-command-of-the-machine.ts';
import {
  type LingeringAnswer,
  whenTheManagerNextReadsItsUnitFiles,
} from './when-the-manager-next-reads-its-unit-files.ts';

//region The sentence

/**
 The parts of the sentence that differ between programs.
 */
export type WhatRuns = {
  /**
   What runs now and on which words, up to the held lines.
   */
  readonly now: string;

  /**
   What follows from that.
   */
  readonly consequence: string;

  /**
   What the install wrote, with its verb, such as `the file this install wrote is read`.
   */
  readonly written: string;
};

/**
 The one sentence a person reads when the manager kept the older copy.

 It says which words those are, that the older copy goes on working, when the written file counts, and that a reload is the person's own
 step, with the recorded failure beside it.

 @param runs - the parts that differ between programs

 @param heldLines - the manager's own lines for the units it kept

 @param lingering - what the login manager answered about whether the account lingers, which decides whether a login reads the files
 again or only a boot does

 @returns the sentence, for one report line

 @example
 ```ts
 const line = theOlderWordsSentence({ runs, heldLines, lingering: 'no', },);
 ```
 */
export function theOlderWordsSentence({
  runs,
  heldLines,
  lingering,
}: {
  readonly runs: WhatRuns;
  readonly heldLines: readonly string[];
  readonly lingering: LingeringAnswer;
},): string {
  return `${runs.now} (${heldLines.join(' | ',)}), so ${runs.consequence} and ${runs.written} when the manager next reads its`
    + ` unit files, which is ${whenTheManagerNextReadsItsUnitFiles({ lingering, },)}, or after a reload a person runs with`
    + ` \`systemctl --user daemon-reload\` (${RELOAD_RECORD_PATH}).`;
}

//endregion
