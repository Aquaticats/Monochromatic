/**
 The words of a text a person reads: prose whose words are separated by spaces, tab stops and line breaks, counted the way a reader
 counts them.

 A word count is what a pass prints beside the prompt it wrote, so it is read in one pass over the text and needs no pattern.

 @module
 */

/**
 Reads every word of a text, in the order the text writes them.

 @param text - the text, whose words are separated by any run of spaces, tab stops and line breaks

 @returns the words, with no empty one kept

 @example
 ```ts
 const words = wordsInProse('two words\nand a third');
 ```
 */
export function wordsInProse(text: string,): readonly string[] {
  /**
   The words read so far.
   */
  const words: string[] = [];
  /**
   The word being read.
   */
  let current = '';
  for (const character of text) {
    if ((character === ' ') || (character === '\t')
      || (character === '\n')
      || (character === '\r')) {
      if (current !== '') {
        words.push(current,);
        current = '';
      }
      continue;
    }
    current += character;
  }
  if (current !== '') {
    words.push(current,);
  }
  return words;
}

/**
 Counts the words of a text.

 @param text - the text, whose words are separated by any run of spaces, tab stops and line breaks

 @returns how many words it holds

 @example
 ```ts
 const count = wordCountOf('two words');
 ```
 */
export function wordCountOf(text: string,): number {
  /**
   The words the text holds.
   */
  const words = wordsInProse(text,);
  return words.length;
}
