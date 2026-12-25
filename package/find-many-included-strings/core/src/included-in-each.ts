/**
 For each of some texts, which of some needles it includes, in time that grows
 with the two together.

 Asking `text.includes(needle)` for every pair reads each text once for each
 needle, so needles and texts that grow together cost the square. It is also
 far quicker for each character than a tree walked in JavaScript. So pairs are
 asked one at a time while there is a fixed amount of that work at most, and
 past it the needles are made into a tree and each text is read once. The time
 is then bounded by a constant or by one pass, whatever the sizes.

 @module
 */

import { createTreeStringFinder, } from './included-string-finder.ts';

/**
 What one call of `includes` costs besides reading its text, counted in
 characters of text.
 */
const CHARACTERS_ONE_CALL_COSTS = 1_000;

/**
 Most work asked one pair at a time, counted as the characters of every text
 and the cost of every call, once for each needle. Measured on 2026-12-25 on a
 30-thread host at load average 171, with needles and texts of 829 characters:
 4,000 needles in one long text, which is about three times this, took 100 ms
 one at a time and 133 ms by the tree; 1,000 needles in each of 1,000 texts,
 about half of it, took 17 ms and 28 ms; 4,000 in each of 4,000 took 255 ms and
 131 ms.
 */
const MOST_WORK_ASKED_ONE_PAIR_AT_A_TIME = 4_000_000_000;

/**
 Finds, for each text, the needles it includes.

 @param needles - Strings looked for; the empty string is in every text

 @param texts - Texts looked in

 @returns One set for each text, in the order of the texts, holding each needle
 the text includes

 @example
 ```ts
 includedInEach({ needles: ['he', 'x',], texts: ['the', 'fox',], },);
 // [Set { 'he' }, Set { 'x' }]
 ```
 */
export function includedInEach({
  needles,
  texts,
}: {
  readonly needles: readonly string[];
  readonly texts: readonly string[];
},): readonly ReadonlySet<string>[] {
  /**
   Each needle once: asking about a repeated one again finds nothing new.
   */
  const distinct = [...new Set(needles,),];
  /**
   Characters every text holds together.
   */
  const characters = texts.reduce(
    function addLength(
      total,
      text,
    ): number {
      return total + text.length;
    },
    0,
  );
  /**
   Whether every pair may be asked in turn.
   */
  const askEachPair = (distinct.length * (characters + (texts.length * CHARACTERS_ONE_CALL_COSTS)))
    <= MOST_WORK_ASKED_ONE_PAIR_AT_A_TIME;
  if (askEachPair) {
    return texts.map(function includedIn(text,): ReadonlySet<string> {
      return new Set(distinct.filter(function isIncluded(needle,): boolean {
        return text.includes(needle,);
      },),);
    },);
  }
  /**
   Finder of the needles, whose tree is made once for all the texts.
   */
  const includedIn = createTreeStringFinder(distinct,);
  return texts.map(function heldBy(text,): ReadonlySet<string> {
    return includedIn(text,);
  },);
}
