/**
 Countability and count validation helpers shared by locale noun-phrase renderers.
 
 @module
 */

import type { NounEntry, } from './entries.ts';

/**
 Asserts that a noun entry may appear in a `noun.counted` phrase.
 
 Mass-only nouns cannot safely combine with the bare numeric count carried
 by `noun.counted`. Consumers should model measured amounts as their own
 countable nouns or pass preformatted caller text through `noun.externalText`.
 
 @param entry - noun entry whose countability controls counted phrase validity
 
 @param noun - noun key used in the diagnostic when validation fails
 
 @throws Error when noun is marked mass-only
 
 @example
 ```ts
 assertCountableNoun({ entry: { surface: 'cat', countability: 'countable' }, noun: 'cat' });
 ```
 */
export function assertCountableNoun(
  {
    entry,
    noun,
  }: {
    readonly entry: NounEntry;
    readonly noun: string;
  },
): void {
  if (entry.countability
    === 'mass')
    throw new Error(`Cannot count mass noun '${noun}' with noun.counted`,);
}

/**
 Asserts that a `noun.counted` phrase carries a usable count.
 
 Counts outside the non-negative integers would otherwise render as literal
 text such as `-1 cats` or `NaN cats`, hiding the caller's bug in the UI.
 
 @param count - count attached to the `noun.counted` phrase
 
 @param noun - noun key used in the diagnostic when validation fails
 
 @throws Error when count is negative, fractional, NaN, or infinite
 
 @example
 ```ts
 assertValidCount({ count: 2, noun: 'cat' });
 ```
 */
export function assertValidCount(
  {
    count,
    noun,
  }: {
    readonly count: number;
    readonly noun: string;
  },
): void {
  /**
   True when count is a whole number the caller can render.
   */
  const isInteger = Number.isInteger(count,);
  if ((!isInteger) || (count < 0))
    throw new Error(
      `Cannot count noun '${noun}' with count ${String(count,)}; expected a non-negative integer`,
    );
}
