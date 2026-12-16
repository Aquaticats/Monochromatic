/**
 What the words of a Markdown file are, for the check that a fixer changed only whitespace: every run of whitespace between two
 pieces of text stands for the same thing, and the text on either side of it is what the words are.

 @module
 */

/**
 Reads the words of a text: its text with every run of whitespace between words collapsed to one space, and none at either end.

 @param text - the text to read
 

 @returns the words, joined by one space
 

 @example
 ```ts
 const words = wordsOf({ text: 'one  two\nthree', }); // 'one two three'
 ```
 */
function wordsOf({ text, }: { readonly text: string },): string {
  // A single character class with one quantifier, linear over a string the caller read from a file, and the only separator a
  // word stream has.
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- the words of a file are its text split at whitespace.
  return text.split(/\s+/u,)
    .filter(function isAWord(word,) {
      return word !== '';
    },)
    .join(' ',);
}

/**
 Says whether two texts hold the same words in the same order, which is what a fixer that changes only whitespace keeps.

 @param before - the text before the fixer ran

 @param after - the text after the fixer ran

 @returns whether both hold the same words
 

 @example
 ```ts
 const same = holdsSameWords({ before: 'one two', after: 'one\n two', }); // true
 ```
 */
export function holdsSameWords({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): boolean {
  return wordsOf({ text: before, },) === wordsOf({ text: after, },);
}
