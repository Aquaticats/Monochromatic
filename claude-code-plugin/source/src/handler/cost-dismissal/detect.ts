/**
 Size-dismissal detection over one assistant text unit.

 Detection returns hashes and indexes,
 never the scanned text.

 @module
 */

import { createHash, } from 'node:crypto';

import {
  COST_TERMS,
  DISMISSAL_TERMS,
  SIZE_DISMISSAL,
} from './patterns.ts';
import {
  hasTerm,
  sentencesOf,
} from './sentences.ts';

/**
 Number of leading hex characters of the text unit's SHA-256 kept as its hash.

 Long enough to tell text units apart on this machine,
 short enough that the shadow log stays small.
 */
const BLOCK_HASH_CHARS = 16;

/**
 One detection inside one assistant text unit.

 Carries a hash of the text unit and the sentence index instead of any text,
 since scanned text stays on this machine.
 */
type CostDismissalHit = {
  /**
   Pattern the sentence matches.
   */
  readonly pattern: typeof SIZE_DISMISSAL;

  /**
   First 16 hex characters of the SHA-256 of the whole text unit.
   */
  readonly blockHash: string;

  /**
   Zero-based index of the matching sentence inside the text unit.
   */
  readonly sentenceIndex: number;
};

/**
 Finds size-dismissal sentences in one assistant text unit.

 One left-to-right pass per unit: sentences are walked in order,
 and each is checked against both vocabularies once.

 @param block - Assistant text of one unit

 @returns Hits in sentence order, empty when the unit dismisses nothing

 @example
 ```ts
 findSizeDismissal('Quadratic, but the lines are short.');
 // => [{ pattern: 'size-dismissal', blockHash: '...', sentenceIndex: 0 }]
 ```
 */
function findSizeDismissal(block: string,): readonly CostDismissalHit[] {
  /**
   SHA-256 of the text unit, truncated, so records can locate it without text.
   */
  const digest = createHash('sha256',)
    .update(block,)
    .digest('hex',);
  /**
   Short text-unit identifier recorded instead of any text.
   */
  const blockHash = digest.slice(
    0,
    BLOCK_HASH_CHARS,
  );
  /**
   Hits found so far.
   */
  const hits: CostDismissalHit[] = [];
  /**
   Sentences of the unit, matched one at a time.
   */
  const sentences = sentencesOf(block,);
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

export type { CostDismissalHit, };

export {
  BLOCK_HASH_CHARS,
  findSizeDismissal,
};
