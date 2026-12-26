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
 Moves past the characters that `accepts` takes.

 @param text - prose being read

 @param from - position to start at

 @param accepts - whether a character belongs to the run

 @returns position of the first character outside the run, or the end of the prose

 @example
 ```ts
 pastRun({ text: '  be', from: 0, accepts: isWhitespace }); // 2
 ```
 */
function pastRun(
  {
    text,
    from,
    accepts,
  }: {
    readonly text: string;
    readonly from: number;
    readonly accepts: (character: string,) => boolean;
  },
): number {
  /**
   Cursor moved over the run.
   */
  let at = from;
  while ((at < text.length) && accepts(text.charAt(at,),))
    at += 1;
  return at;
}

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
   First character of the word.
   */
  const start = pastRun({
    text,
    from,
    accepts: isWhitespace,
  },);
  return text.slice(
    start,
    pastRun({
      text,
      from: start,
      accepts: isWordChar,
    },),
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
 One use of a phrase in lowercase prose.
 */
type PhraseUse = {
  /**
   Lowercase prose around the use.
   */
  readonly lower: string;

  /**
   Position just past the phrase.
   */
  readonly end: number;
};

/**
 Finds where `phrase` stands alone instead of inside a longer word.

 @param lower - lowercase prose

 @param phrase - lowercase phrase that starts and ends with a letter

 @returns start positions, in order

 @example
 ```ts
 wholeUses({ lower: 'should be, should become', phrase: 'should be' }); // [0]
 ```
 */
function wholeUses(
  {
    lower,
    phrase,
  }: {
    readonly lower: string;
    readonly phrase: string;
  },
): readonly number[] {
  /**
   Start positions found so far.
   */
  const starts: number[] = [];
  for (
    let at = lower.indexOf(phrase,);
    at !== (-1);
    at = lower.indexOf(
      phrase,
      at + phrase.length,
    )
  ) {
    if ((!isWordChar(lower.charAt(at - 1,),)) && (!isWordChar(lower.charAt(at + phrase.length,),)))
      starts.push(at,);
  }
  return starts;
}

/**
 Removes each whole-word use of `phrase` that `drops` accepts.

 @param text - prose with ASCII apostrophes

 @param phrase - lowercase phrase to look for

 @param drops - decides from one use whether to remove it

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
    readonly drops: (use: PhraseUse,) => boolean;
  },
): string {
  /**
   Lowercase prose for the lookup.
   */
  const lower = text.toLowerCase();
  /**
   Uses to remove, in order.
   */
  const removed = wholeUses({
    lower,
    phrase,
  },)
    .filter(function dropped(at,) {
      return drops({
        lower,
        end: at + phrase.length,
      },);
    },);
  return [
    ...removed,
    text.length,
  ]
    .map(function keptBefore(
      at,
      index,
    ) {
      /**
       Use removed just before this piece, absent for the first piece.
       */
      const previous = removed[index - 1];
      return text.slice(
        (previous === undefined) ? 0 : (previous + phrase.length),
        at,
      );
    },)
    .join('',);
}

/**
 Accepts every use of a phrase that already names whose doubt it is.

 @returns always true

 @example
 ```ts
 withoutUses({ text, phrase: 'you may be', drops: anyUse });
 ```
 */
function anyUse(): boolean {
  return true;
}

/**
 Whether the word after this use of "should be" makes it a rule.

 @param lower - lowercase prose around the use

 @param end - position just past the phrase

 @returns whether the use states a rule

 @example
 ```ts
 isRule({ lower: 'should be refused', end: 9 }); // true
 ```
 */
function isRule(
  {
    lower,
    end,
  }: PhraseUse,
): boolean {
  return statesRule(wordAfter({
    text: lower,
    from: end,
  },),);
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
  const agentsOwn = READER_PHRASES.reduce(
    function withoutPhrase(
      text,
      phrase,
    ) {
      return withoutUses({
        text,
        phrase,
        drops: anyUse,
      },);
    },
    prose,
  );
  return withoutUses({
    text: agentsOwn,
    phrase: OBLIGATION_PHRASE,
    drops: isRule,
  },);
}

//endregion Removing those uses

export {
  OUTCOME_WORDS,
  READER_PHRASES,
  withoutOtherSenses,
};
