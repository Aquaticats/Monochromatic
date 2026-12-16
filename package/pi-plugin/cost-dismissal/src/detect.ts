/**
 Detection of size dismissals in pi assistant prose.

 A sentence that carries algorithmic cost and waves it away is a dismissal;
 the hit records only a block hash, a sentence index and a pattern id,
 so no reasoning text leaves this machine.

 Kept apart from the extension so the extension file stays under the linter's
 line limit and the detector can be driven on its own
 (`package/pi-plugin/cost-dismissal/src/index.unit.test.ts`).

 @module
 */

import { createHash, } from 'node:crypto';

import {
  COST_TERMS,
  DISMISSAL_TERMS,
  SENTENCE_END,
  SIZE_DISMISSAL,
  WHITESPACE,
} from './patterns.ts';

/**
 Whether the character at one offset is whitespace.

 @param text - Text to inspect

 @param offset - Character offset to test

 @returns True when a whitespace character sits at the offset

 @example
 ```ts
 whitespaceAt({ text: 'a b', offset: 1 }); // => true
 ```
 */
function whitespaceAt(
  {
    text,
    offset,
  }: {
    readonly text: string;
    readonly offset: number;
  },
): boolean {
  /**
   True when the offset sits past the end of the text.
   */
  const past = offset >= text.length;
  if (past) return false;
  return WHITESPACE.has(text.charAt(offset,),);
}

/**
 Splits prose into sentences in one left-to-right pass.

 @param prose - Text to split

 @returns Sentences in order, with closing punctuation preserved

 @example
 ```ts
 sentencesOf('One. Two.'); // => ['One.', 'Two.']
 ```
 */
function sentencesOf(prose: string,): readonly string[] {
  /**
   Sentences collected so far.
   */
  const sentences: string[] = [];
  /**
   Start offset of the sentence being accumulated.
   */
  let start = 0;
  for (let index = 0; index < prose.length; index += 1) {
    if (!SENTENCE_END.has(prose.charAt(index,))) continue;
    /**
     Offset just past this punctuation character.
     */
    const after = index + 1;
    /**
     True when the punctuation closes the text.
     */
    const atEnd = after >= prose.length;
    /**
     True when whitespace follows the punctuation.
     */
    const atWhitespace = whitespaceAt({
      text: prose,
      offset: after,
    },);
    /**
     True when the punctuation ends the sentence.
     */
    const closed = atEnd || atWhitespace;
    if (!closed) continue;
    /**
     Sentence just closed, punctuation included.
     */
    const sentence = prose.slice(
      start,
      after,
    );
    sentences.push(sentence,);
    /**
     Offset of the next sentence's first character.
     */
    let next = after;
    while (whitespaceAt({
      text: prose,
      offset: next,
    },)) {
      next += 1;
    }
    index = next - 1;
    start = next;
  }
  /**
   True when text remains after the last sentence-ending punctuation.
   */
  const trailing = start < prose.length;
  if (trailing) {
    /**
     Closing sentence without trailing punctuation.
     */
    const sentence = prose.slice(start,);
    sentences.push(sentence,);
  }
  return sentences;
}

/**
 Whether a sentence carries any term of one vocabulary.

 @param sentence - Lowercased sentence under test

 @param vocabulary - Lowercase terms to look for

 @returns True when any term occurs in the sentence

 @example
 ```ts
 hasTerm({ sentence: 'the lines are short', vocabulary: ['short'] }); // => true
 ```
 */
function hasTerm(
  {
    sentence,
    vocabulary,
  }: {
    readonly sentence: string;
    readonly vocabulary: readonly string[];
  },
): boolean {
  for (const term of vocabulary) {
    if (sentence.includes(term)) return true;
  }
  return false;
}

/**
 One detection inside one assistant text unit.
 */
type DismissalHit = {
  /**
   Pattern the sentence matches.
   */
  readonly pattern: typeof SIZE_DISMISSAL;

  /**
   First 16 hex characters of the SHA-256 of the whole unit.
   */
  readonly blockHash: string;

  /**
   Zero-based index of the matching sentence inside the unit.
   */
  readonly sentenceIndex: number;
};

/**
 Finds size-dismissal sentences in one assistant text unit.

 @param unit - Assistant prose of one block

 @returns Hits in sentence order, empty when the unit dismisses nothing

 @example
 ```ts
 findSizeDismissal('Quadratic, but the rows are short.');
 ```
 */
function findSizeDismissal(unit: string,): readonly DismissalHit[] {
  /**
   SHA-256 of the unit, truncated, so records can locate it without text.
   */
  const digest = createHash('sha256',)
    .update(unit,)
    .digest('hex',);
  /**
   Short unit identifier recorded instead of any text.
   */
  const blockHash = digest.slice(
    0,
    16,
  );
  /**
   Hits found so far.
   */
  const hits: DismissalHit[] = [];
  /**
   Sentences of the unit, matched one at a time.
   */
  const sentences = sentencesOf(unit,);
  for (const [sentenceIndex, sentence,] of sentences.entries()) {
    /**
     Lowercased sentence, matched case-insensitively.
     */
    const lowered = sentence.toLowerCase();
    /**
     True when the sentence puts algorithmic cost in scope.
     */
    const cost = hasTerm({
      sentence: lowered,
      vocabulary: COST_TERMS,
    },);
    /**
     True when the sentence waves the cost away.
     */
    const dismissal = hasTerm({
      sentence: lowered,
      vocabulary: DISMISSAL_TERMS,
    },);
    if (cost && dismissal) {
      hits.push({
        pattern: SIZE_DISMISSAL,
        blockHash,
        sentenceIndex,
      },);
    }
  }
  return hits;
}
export type { DismissalHit, };

export { findSizeDismissal, };
