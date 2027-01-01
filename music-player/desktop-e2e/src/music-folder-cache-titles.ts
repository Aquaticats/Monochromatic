/**
 Checking the row titles the track list shows against the tracks a step expects.

 @packageDocumentation
 */



import { expect, } from './errors.ts';

/**
 Fails when the row titles on screen lack an expected word or include a removed one.
 
 @param titles - row titles read from the track list
 
 @param expectedWords - words each of which must appear in some title
 
 @param forbiddenWords - words none of which may appear in any title
 
 @param what - step the check belongs to
 
 @throws CheckFailureError when a wanted word is missing or a forbidden word appears
 
 @example
 ```ts
 expectTrackTitles({ titles, expectedWords: ['One', 'Two'], forbiddenWords: ['Three'], what: 'step 3', });
 ```
 */
export function expectTrackTitles(
  {
    titles,
    expectedWords,
    forbiddenWords,
    what,
  }: {
    readonly expectedWords: readonly string[];
    readonly forbiddenWords: readonly string[];
    readonly titles: readonly string[];
    readonly what: string;
  },
): void {
  /**
   Wanted words no row title contains.
   */
  const missing = expectedWords.filter(function absent(word,): boolean {
    return !titles.some(function contains(title,): boolean {
      return title.includes(word,);
    },);
  },);
  /**
   Forbidden words some row title contains.
   */
  const present = forbiddenWords.filter(function shown(word,): boolean {
    return titles.some(function contains(title,): boolean {
      return title.includes(word,);
    },);
  },);
  expect({
    condition: (missing.length === 0) && (present.length === 0),
    message: `${what}: track list shows ${JSON.stringify(titles,)}; missing ${JSON.stringify(missing,)}; removed ${
      JSON.stringify(present,)
    }`,
  },);
}
