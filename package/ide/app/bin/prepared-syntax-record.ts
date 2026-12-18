// The record the application prints when it prepared syntax highlighting for a source file, read for its span count.
// What: the count in the line that names the prepared file and the spans it prepared, `source syntax prepared
// path=<file> spans=<count>`, and absence when the output holds no such line for the file the check opened.
// Why: the bundle checks judge a session by two records of that line: its presence settles a session, and its count is
// what proves a lone copy highlighted from the runtime it carries rather than by accident. The path before the file
// name is whatever the application was told to open, so the line is found by the file name and read from there.
// Tested in prepared-syntax-record.test.ts.
import {
  isAsciiDigit,
  isWhitespace
} from './scan-characters.ts';

/**
 The words that open the record.
 */
const recordPrefix = 'source syntax prepared path=';

/**
 The file the bundle checks open, which the record names at the end of its path.
 */
const openedFile = 'fixture.sql';

/**
 The words between the file name and the count.
 */
const countPrefix = ' spans=';
/**
 Sentinel returned when the output holds no prepared-syntax record for the opened file.
 A unique symbol; callers narrow with `=== NO_SPAN_COUNT`.
 */
export const NO_SPAN_COUNT: unique symbol = Symbol('output has no prepared syntax record for fixture.sql');

/**
 The spans the output says were prepared for the opened file, or absence when it holds no such record.
 
 What: one pass from each occurrence of the record prefix: the path runs to the first whitespace and must end in the
 opened file's name, the count follows ` spans=` and is the run of ASCII digits there; the answer a
 `source syntax prepared path=\S*fixture\.sql spans=(\d+)` match gave to the same output.
 
 Why: the bundle checks read the count as the proof that highlighting came from the embedded runtime, and a record
 for another file or a missing count settles nothing.
 
 
 @returns The count of prepared spans, or absence when the output holds no record for the opened file.
 
 @param output - the session's combined output
 
 @internal
 */
export function preparedSyntaxSpanCount(output: string): number | typeof NO_SPAN_COUNT {
  for (let at = output.indexOf(recordPrefix); at >= 0; at = output.indexOf(
    recordPrefix,
    at + 1
  )) {
    /**
     The path start value.
     */
    const pathStart = at + recordPrefix.length;
    /**
     The path end value.
     */
    let pathEnd = pathStart;
    while ((pathEnd < output.length) && (!isWhitespace(output[pathEnd] ?? ''))) pathEnd++;
    if ((!output.startsWith(
      openedFile,
      pathEnd - openedFile.length
    )) || ((pathEnd - openedFile.length) < pathStart)) continue;
    if (!output.startsWith(
      countPrefix,
      pathEnd
    )) continue;
    /**
     The count start value.
     */
    const countStart = pathEnd + countPrefix.length;
    /**
     The count end value.
     */
    let countEnd = countStart;
    while ((countEnd < output.length) && isAsciiDigit(output[countEnd] ?? '')) countEnd++;
    if (countEnd === countStart) continue;
    return Number(output.slice(
      countStart,
      countEnd
    ));
  }
  return NO_SPAN_COUNT;
}
