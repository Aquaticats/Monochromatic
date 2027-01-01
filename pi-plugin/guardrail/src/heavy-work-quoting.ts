/**
 Spells a word for a command someone will copy: quoted only where a shell would read it otherwise.

 @module
 */

import {
  alphanumericCharacters,
  shellQuote,
  usesOnly,
} from '@monochromatic-dev/shell-argument-core/ts';

//region Constants

/**
 Characters a word may hold and still mean the same with no quotes around it.
 */
const PLAIN_CHARACTERS = `${alphanumericCharacters}_+,./:=@%-`;

//endregion Constants

//region Quoting

/**
 Spells one word, with quotes only when it needs them.

 @param word - value the shell should read

 @returns the word as to write it

 @example
 ```ts
 quotedWhereNeeded('a b'); // "'a b'"
 ```
 */
function quotedWhereNeeded(word: string,): string {
  return usesOnly({
    text: word,
    allowed: PLAIN_CHARACTERS,
  },)
    ? word
    : shellQuote(word,);
}

//endregion Quoting

export { quotedWhereNeeded, };
