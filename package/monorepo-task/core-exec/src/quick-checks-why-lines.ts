/**
 The last output lines one failed quick check prints under its result line.

 @module
 */

//region The words and numbers the report uses

/**
 How many trailing output lines a red check shows.
 */
const WHY_LINE_COUNT = 20;

/**
 How many characters of one output line a red check shows.
 */
const WHY_LINE_LENGTH = 300;

//endregion The words and numbers the report uses

//region Reading the output lines

/**
 The last non-empty lines of one output, each cut at the report's line length.

 @param text - what the program wrote to its output streams

 @returns the lines that say why

 @example
 ```ts
 whyLinesOf('one\ntwo\n');
 ```
 */
export function whyLinesOf(text: string,): readonly string[] {
  /**
   The lines kept so far.
   */
  const kept: string[] = [];
  for (const line of text.split('\n',)) {
    /**
     The line without trailing spaces.
     */
    const trimmed = line.trimEnd();
    if (trimmed.length === 0) continue;
    kept.push(trimmed.slice(
      0,
      WHY_LINE_LENGTH,
    ),);
  }
  return kept.slice(-WHY_LINE_COUNT,);
}

//endregion Reading the output lines
