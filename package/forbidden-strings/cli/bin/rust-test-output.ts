/**
 What a Rust test binary's standard output says about the tests that passed.
 */

/**
 Whether one character is an ASCII digit `0` to `9`.

 @param character - one character, or the empty string where an index falls outside the text

 @returns whether the character sits in `0` through `9`

 @example
 ```ts
 isAsciiDigit('4'); // true
 isAsciiDigit('x'); // false
 ```
 */
function isAsciiDigit(character: string): boolean {
  return (character >= '0') && (character <= '9');
}

/**
 Whether standard output reports exactly the given number of passed tests.

 @param stdout - standard output of the test binary

 @param count - number of tests the run must report as passed

 @returns true when the output carries the report for that many passed tests

 @example
 ```ts
 reportsPassedCount({ stdout: 'test result: ok. 3 passed; 0 failed;', count: 3 });
 ```
 */
export function reportsPassedCount({
  stdout,
  count,
}: {
  readonly stdout: string;
  readonly count: number;
}): boolean {
  /**
   The full pass-count phrase this run must report.
   */
  const needle = `${String(count)} passed`;
  for (
    /**
     Start of the current occurrence of the phrase.
     */
    let index = stdout.indexOf(needle);
    index >= 0;
    index = stdout.indexOf(
      needle,
      index + 1,
    )
  ) {
    /**
     Character immediately before the phrase.
     */
    const before = stdout.charAt(index - 1);
    /**
     Character immediately after the phrase.
     */
    const after = stdout.charAt(index + needle.length);
    if ((!isAsciiDigit(before)) && (!isAsciiDigit(after))) return true;
  }
  return false;
}
