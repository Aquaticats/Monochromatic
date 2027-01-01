/**
 Waiting, bounded, until one Claude Code transcript's newest answer has read more than a mark the session named, so a long-lived
 subagent is replaced before the context it reads with an answer grows further.

 The mark is the caller's: this module holds no figure of its own, because the number is the owner's answer and the command that
 carries it decides what it is.

 @module
 */

import type { ContextReadWithAnAnswer, } from './the-context-a-claude-subagent-reads-with-an-answer.ts';

/**
 What waiting for a mark ended with.
 */
export type MarkWaitEnding =
  | {
    /**
     One transcript's newest answer read more than the mark.
     */
    readonly kind: 'past the mark';

    /**
     The transcript that passed it, with its counts.
     */
    readonly read: ContextReadWithAnAnswer;
  }
    | {
    /**
     The bound passed with no transcript's newest answer past the mark.
     */
      readonly kind: 'none before the bound';

    /**
     How many times the transcripts were read.
     */
      readonly looks: number;
    };

/**
 Waits, bounded, until one transcript's newest answer has read more than the mark.

 Every wait is the shorter of the period and what the deadline leaves, so the wait ends on its own, and the first look happens
 before any wait, so a transcript already past the mark ends it at once. A transcript that cannot be read stops the wait rather
 than leaving it to look at the others.

 @param files - the transcripts to read, in the order their passing is looked for

 @param markTokens - the mark the caller named

 @param deadline - when the wait must be over, as milliseconds since the epoch

 @param periodMilliseconds - how long to wait between two reads of the transcripts

 @param readingOf - one read of one transcript, which a test replaces

 @param now - where the wait reads the time

 @param wait - how the wait passes time

 @returns the transcript that passed the mark, or that none did before the bound

 @throws TranscriptUnreadableError when a transcript cannot be read, naming the file and the operating system's reason

 @example
 ```ts
 const ending = await waitForATranscriptToPassItsMark({ files, markTokens: 250_000, deadline: Date.now() + 3_600_000, periodMilliseconds: 120_000, readingOf: contextReadIn, now: Date.now, wait },);
 ```
 */
export async function waitForATranscriptToPassItsMark({
  files,
  markTokens,
  deadline,
  periodMilliseconds,
  readingOf,
  now,
  wait,
}: {
  readonly files: readonly string[];
  readonly markTokens: number;
  readonly deadline: number;
  readonly periodMilliseconds: number;
  readonly readingOf: (file: string) => Promise<ContextReadWithAnAnswer>;
  readonly now: () => number;
  readonly wait: (milliseconds: number) => Promise<void>;
},): Promise<MarkWaitEnding> {
  /**
   How many times the transcripts have been read.
   */
  const counted: { looks: number } = { looks: 0, };
  /* oxlint-disable eslint/no-await-in-loop -- a read of every transcript, then one wait, then the next read: the command exists
     to keep reading while the owners work. See doc/lint/sequential-awaits.md. */
  for (;;) {
    /**
     What each transcript comes to now.
     */
    const readings = await Promise.all(files.map(readingOf,),);
    counted.looks += 1;
    /**
     The transcript whose newest answer passed the mark, if one did.
     */
    const passed = readings.find(function newestAnswerPastTheMark(read,) {
      return read.newestAnswerTokens > markTokens;
    },);
    if (passed !== undefined) {
      return {
        kind: 'past the mark',
        read: passed,
      };
    }
    /**
     How much of the deadline is left.
     */
    const left = deadline - now();
    if (left <= 0) {
      return {
        kind: 'none before the bound',
        looks: counted.looks,
      };
    }
    await wait(Math.min(
      periodMilliseconds,
      left,
    ),);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}
