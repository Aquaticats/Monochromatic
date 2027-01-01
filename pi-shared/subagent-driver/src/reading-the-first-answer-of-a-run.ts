/**
 The readings of a run's first answer and what one feed line says about it.

 `first-answers-of-runs-started-since.ts` re-exports these at the path callers knew.

 @module
 */

import { isRecord, } from './read-pi-fields.ts';
import { wholeLinesOf, } from './whole-lines-of-a-feed.ts';

/**
 The kind of feed line the driver notes for each answer, which is what a run says when it has answered a prompt.
 */
const ANSWER_LINE_KIND = 'assistant';

/**
 The field of a feed line that holds the milliseconds since the run started.
 */
const TIME_FIELD = 't';

/**
 When one run answered the first prompt it was given, or that it did not.
 */
export type ReadingOfARun =
  | {
    /**
     That the run answered, in the milliseconds the feed counted.
     */
    readonly kind: 'answered';

    /**
     When the first answer came, as milliseconds since the run started.
     */
    readonly answerMilliseconds: number;
  }
    | {
    /**
     That the run has no answer yet, and is still going.
     */
      readonly kind: 'no answer yet';

    /**
     How long it has been up, as milliseconds from its feed's creation time to the moment the caller asked.
     */
      readonly upMilliseconds: number;
    }
    | {
    /**
     That the run gave no answer and ended. When it ended, and why, are `list-runs-that-ended-since`'s line, which reads the run's
     summary: this reading says only that the summary is there, which is every reader's mark that a run ended.
     */
      readonly kind: 'no answer, and the run ended';
    }
    | {
    /**
     That the run's first answer cannot be stated: its feed could not be read, or nothing says when it started.
     */
      readonly kind: 'not read';

    /**
     Why it cannot be stated, in the words the line prints.
     */
      readonly why: string;
    };

/**
 One run started since the caller's time, with what its own feed says, or the reason it could not be timed.
 */
export type RunStartedSince = {
  /**
   The run's folder name, which is its name and the attempt's number.
   */
  readonly folder: string;

  /**
   When the run started: the creation time of its feed, which is what
   `doc/handover/agents-at-once-on-this-machine.md:838-839` counts a run by, or nothing when that time cannot be read.
   */
  readonly startedAtMilliseconds?: number;

  /**
   When it answered, or that it did not.
   */
  readonly reading: ReadingOfARun;
};

/**
 A name in the runs folder this reading left out, and why it could not be read as a run.
 */
export type RunLeftOut = {
  /**
   The name in the runs folder.
   */
  readonly folder: string;

  /**
   Why it was left out, in the words the line prints.
   */
  readonly why: string;
};

/**
 Every run of a runs folder that started since the caller's time.
 */
export type FirstAnswers = {
  /**
   The runs that started since then, oldest first.
   */
  readonly runs: readonly RunStartedSince[];

  /**
   The names in the runs folder this reading left out, and why each was, in the order the file system lists them.
   */
  readonly leftOut: readonly RunLeftOut[];
};

/**
 What one line of a feed holds.
 */
type LineOfAFeed =
  | {
    /**
     The value the line holds.
     */
    readonly held: unknown;
  }
    | {
    /**
     That the line holds no JSON at all.
     */
      readonly notJson: true;
    };

/**
 Reads a value as the milliseconds it holds.

 @param value - the value a feed line gives

 @returns the milliseconds, or nothing when the value is no number

 @example
 ```ts
 const milliseconds = millisecondsIn(12956);
 ```
 */
function millisecondsIn(value: unknown,): { readonly at?: number } {
  return (((typeof value) === 'number') && Number.isFinite(value,)) ? { at: value, } : {};
}

/**
 Reads one line of a feed as the value it holds.

 The parser's message is not kept and never printed: it quotes the text it could not read, which is a run's own words.

 @param line - the line, as the feed holds it

 @returns the value the line holds, or that it is not JSON

 @throws whatever the parse threw when that is no refusal of the text, such as a failure of the parser itself

 @example
 ```ts
 const read = lineOfAFeed({ line: '{}' });
 ```
 */
function lineOfAFeed({ line, }: { readonly line: string },): LineOfAFeed {
  try {
    return { held: JSON.parse(line,) as unknown, };
  }
  catch (error) {
    if (!(error instanceof SyntaxError)) {
      throw error;
    }
    return { notJson: true, };
  }
}

/**
 Reads the first answer of one feed.

 @param shown - the feed's text as it was read

 @returns when the first answer came, or nothing when the feed holds none

 @example
 ```ts
 const answer = firstAnswerIn({ shown: '{"t":12956,"kind":"assistant"}\n' });
 ```
 */
export function firstAnswerIn({ shown, }: { readonly shown: string },): { readonly answerMilliseconds?: number } {
  for (const line of wholeLinesOf({ shown, },)) {
    if (line === '') {
      continue;
    }
    /**
     What the line holds.
     */
    const read = lineOfAFeed({ line, },);
    if ('notJson' in read) {
      // A line the writer noted but no reader can parse is no answer: this run is read as one that gave none, and what the feed's
      // damage is belongs to whoever reads the feed rather than to an answer invented here.
      continue;
    }
    if ((!isRecord(read.held,)) || ((read.held
      .kind)
      !== ANSWER_LINE_KIND)) {
      continue;
    }
    /**
     When the answer came, which is the first such line of the feed.
     */
    const answer = millisecondsIn(read.held[TIME_FIELD],);
    if (answer.at !== undefined) {
      return { answerMilliseconds: answer.at, };
    }
  }
  return {};
}
