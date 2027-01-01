// The microsecond count a log record states it took, read from the line the record printed.
// What: the digits after `elapsed_us=`, as the number of microseconds that record reports, and absence when the line
// states none.
// Why: the bundle checks print how long unpacking a parser took and how long reusing one took, and compare them
// between starts, so a line that states no count must read as no measurement rather than as zero.
// Tested in logged-elapsed-time.test.ts.
import { isAsciiDigit } from './scan-characters.ts';

/**
 The field a record states its microseconds with.
 */
const elapsedField = 'elapsed_us=';

/**
 The microseconds the first `elapsed_us=` field of `line` states, or absence when the line states none.
 
 What: from each field occurrence, the run of ASCII digits after it; the answer an unanchored `elapsed_us=(\d+)` match
 gave to the same line. A field written without digits after it is skipped, as the pattern's own search skipped it.
 
 Why: the bundle checks read the unpacked and reused timings from the session output and print no measurement when a
 record states none.
 
 
 @returns The stated microseconds, or absence when the line states none.
 
 @param line - one line of a session's output
 
 @internal
 */
/**
 Sentinel returned when a line states no elapsed microsecond count.
 A unique symbol; callers narrow with `=== NO_ELAPSED`.
 */
export const NO_ELAPSED: unique symbol = Symbol('line states no elapsed microsecond count');
/**
 The loggedElapsedMicroseconds function.
 
 @param line - The line argument.
 
 @returns The loggedElapsedMicroseconds result.
 
 @internal
 */
export function loggedElapsedMicroseconds(line: string): number | typeof NO_ELAPSED {
  for (let field = line.indexOf(elapsedField); field >= 0; field = line.indexOf(
    elapsedField,
    field + 1
  )) {
    /**
     The digits start value.
     */
    const digitsStart = field + elapsedField.length;
    /**
     The digits end value.
     */
    let digitsEnd = digitsStart;
    while ((digitsEnd < line.length) && isAsciiDigit(line[digitsEnd] ?? '')) digitsEnd++;
    if (digitsEnd > digitsStart) return Number(line.slice(
      digitsStart,
      digitsEnd
    ));
  }
  return NO_ELAPSED;
}
