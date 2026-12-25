/**
 Senses in which a listed hedge does not hedge a claim the agent makes.

 The phrase scan in `uncertainty.ts` matches words, not meaning. Two uses are not the agent's own doubt:

 - the doubt belongs to the reader ("if you're not sure of the PIN");
 - "should be" with a participle states a rule ("the slot should be refused").

 Measured on the hook's own verdict log, in `doc/troubleshooting/stop-reminder-deontic-modal-false-positives.md`.

 @module
 */

import {
  isWhitespace,
  isWordChar,
} from '@monochromatic-dev/agent-harness-shared-text-scan/ts';

//region Whose doubt it is

/**
 Lowercase phrases in which the reader is the one who is unsure, or whose own situation is described.

 "You're probably" and "you could be" stay out: there the agent guesses at something it can check.
 */
const READER_PHRASES: readonly string[] = [
  "you're not sure",
  'you are not sure',
  "you're not entirely sure",
  'you are not entirely sure',
  "you're not certain",
  'you are not certain',
  'you may be',
  'you might be',
];

//endregion Whose doubt it is

//region Rule or guess

/**
 Lowercase phrase that is a rule before some participles and a guess before everything else.
 */
const OBLIGATION_PHRASE = 'should be';

/**
 Ending of a regular participle.
 */
const REGULAR_ENDING = 'ed';

/**
 Participles without the regular ending, as they appear after "should be" in a rule.
 */
const IRREGULAR_PARTICIPLES: ReadonlySet<string> = new Set([
  'built',
  'chosen',
  'cut',
  'drawn',
  'given',
  'held',
  'hidden',
  'kept',
  'left',
  'made',
  'paid',
  'put',
  'read',
  'run',
  'sent',
  'set',
  'shown',
  'split',
  'taken',
  'told',
  'written',
],);

/**
 Words that end like a participle and still report an outcome, so "should be fixed" keeps its reminder.
 "Red" is a colour, and "needed" and "affected" are guesses about a need or an effect.
 */
const OUTCOME_WORDS: ReadonlySet<string> = new Set([
  'affected',
  'cleared',
  'closed',
  'completed',
  'covered',
  'enabled',
  'finished',
  'fixed',
  'handled',
  'installed',
  'landed',
  'merged',
  'needed',
  'red',
  'resolved',
  'restored',
  'settled',
  'solved',
  'supported',
  'unaffected',
  'unchanged',
  'updated',
],);

/**
 Reads the word that starts after the whitespace at `from`.

 @param text - lowercase prose

 @param from - position just past the phrase

 @returns that word, or an empty string when punctuation or the end follows

 @example
 ```ts
 wordAfter({ text: 'should be refused.', from: 9 }); // 'refused'
 ```
 */
function wordAfter(
  {
    text,
    from,
  }: {
    readonly text: string;
    readonly from: number;
  },
): string {
  /**
   Cursor moved past the whitespace, then past the word.
   */
  let end = from;
  while ((end < text.length) && isWhitespace(text.charAt(end,),))
    end += 1;
  /**
   First character of the word.
   */
  const start = end;
  while ((end < text.length) && isWordChar(text.charAt(end,),))
    end += 1;
  return text.slice(
    start,
    end,
  );
}

/**
 Whether "should be" followed by `word` states a rule rather than an expected outcome.

 @param word - lowercase word right after "should be"

 @returns whether the pair is an instruction

 @example
 ```ts
 statesRule('refused'); // true
 statesRule('fixed');   // false
 ```
 */
function statesRule(word: string,): boolean {
  if (OUTCOME_WORDS.has(word,))
    return false;
  return word.endsWith(REGULAR_ENDING,) || IRREGULAR_PARTICIPLES.has(word,);
}

//endregion Rule or guess

//region Removing those uses

/**
 Removes each whole-word use of `phrase` that `drops` accepts.

 @param text - prose with ASCII apostrophes

 @param phrase - lowercase phrase to look for

 @param drops - decides from the lowercase prose and the position after the phrase

 @returns prose without those uses

 @example
 ```ts
 withoutUses({ text: 'you may be right', phrase: 'you may be', drops: () => true }); // ' right'
 ```
 */
function withoutUses(
  {
    text,
    phrase,
    drops,
  }: {
    readonly text: string;
    readonly phrase: string;
    readonly drops: (use: { readonly lower: string; readonly end: number },) => boolean;
  },
): string {
  /**
   Lowercase prose for the lookup.
   */
  const lower = text.toLowerCase();
  /**
   Pieces of prose between the removed uses.
   */
  const kept: string[] = [];
  /**
   Start of the piece not yet copied.
   */
  let copied = 0;
  for (
    let at = lower.indexOf(phrase,);
    at !== (-1);
    at = lower.indexOf(
      phrase,
      at + phrase.length,
    )
  ) {
    /**
     Position just past this use.
     */
    const end = at + phrase.length;
    /**
     Whether the phrase stands alone here instead of inside a longer word.
     */
    const whole = (!isWordChar(lower.charAt(at - 1,),)) && (!isWordChar(lower.charAt(end,),));
    if (whole && drops({
      lower,
      end,
    },)) {
      kept.push(text.slice(
        copied,
        at,
      ),);
      copied = end;
    }
  }
  kept.push(text.slice(copied,),);
  return kept.join('',);
}

/**
 Removes hedge phrases that express the reader's doubt or a rule, leaving every other hedge in place.

 @param prose - prose with ASCII apostrophes, quotes and code already removed

 @returns prose in which a remaining hedge phrase is the agent's own

 @example
 ```ts
 withoutOtherSenses("If you're not sure, ask."); // 'If , ask.'
 withoutOtherSenses('It should be fixed.');      // 'It should be fixed.'
 ```
 */
function withoutOtherSenses(prose: string,): string {
  /**
   Prose without the reader's own doubts.
   */
  let rest = prose;
  for (const phrase of READER_PHRASES) {
    rest = withoutUses({
      text: rest,
      phrase,
      drops: function always() {
        return true;
      },
    },);
  }
  return withoutUses({
    text: rest,
    phrase: OBLIGATION_PHRASE,
    drops: function isRule({
      lower,
      end,
    },) {
      return statesRule(wordAfter({
        text: lower,
        from: end,
      },),);
    },
  },);
}

//endregion Removing those uses

export {
  OUTCOME_WORDS,
  READER_PHRASES,
  withoutOtherSenses,
};
