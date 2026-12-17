
/**
 The ASCII_LOWERCASE_A value used by this script.
 */
const ASCII_LOWERCASE_A = 0x61;
/**
 The ASCII_LOWERCASE_Z value used by this script.
 */
const ASCII_LOWERCASE_Z = 0x7A;
// The test-name filter words the refresh-latency measurement accepts before it starts a container.
// What: whether a word holds only lowercase ASCII letters and underscores, and at least one character.
// Why: the measurement passes the word to a test-name filter, so a word of another shape must be refused before it
// copies the package and builds one; one pass over the characters answers the question the anchored `^[a-z_]+$`
// pattern answered.
// Tested in test-name-part.test.ts.

/**
 Code unit of the underscore, the only character besides the lowercase letters a filter word may hold.
 */
const underscoreCodeUnit = 0x5F;

/**
 Whether `word` is one or more lowercase ASCII letters and underscores.
 
 What: a non-empty word walked once, each character checked to be `a` to `z` or `_`.
 
 Why: the measurement checks the filter before building, so a word that holds a capital, a digit or a separator is
 refused at once.
 
 
 @returns whether the word holds only lowercase ASCII letters and underscores
 
 @param word - the filter word a caller passed
 
 @internal
 */
export function isLowercaseTestNamePart(word: string): boolean {
  if (word.length === 0) return false;
  for (let index = 0; index < word.length; index++) {
    /**
     The code unit value.
     */
    const codeUnit = word.codePointAt(index) ?? Number.NaN;
    if (!(((codeUnit >= ASCII_LOWERCASE_A) && (codeUnit <= ASCII_LOWERCASE_Z)) || (codeUnit === underscoreCodeUnit))) return false;
  }
  return true;
}
