// The directory one refresh-log line reports having read, taken from the `path=` field it prints.
// What: the run of characters after that field up to the first whitespace, or undefined when the line names none.
// Why: the idle-cost measurement counts the distinct directories the IDE listed, and asked for this field through
// a pattern, which the repository lint bans where a cursor reaches the same field.
// Tested in directory-snapshot-path.test.ts.
import { isWhitespace } from './scan-characters.ts';

/**
 Field name that opens the directory a listing line reports.
 */
const pathLabel = 'path=';
/**
 Sentinel returned when a log line names no listed directory.
 A unique symbol; callers narrow with `=== NO_DIRECTORY_PATH`.
 */
export const NO_DIRECTORY_PATH: unique symbol = Symbol('log line names no listed directory');

/**
 Directory a listing line reports.
 
 @param line - One line of the IDE's refresh log.
 
 @returns The path as the line spells it, or undefined when the line names none.
 
 @example
 ```ts
 listedDirectoryPath('read directory snapshot path=/a/b folders=2'); // '/a/b'
 ```
 */
export function listedDirectoryPath(line: string): string | typeof NO_DIRECTORY_PATH {
  // A field followed by whitespace names no directory, so the search resumes at the next field.
  for (let start = line.indexOf(pathLabel); start >= 0; start = line.indexOf(
    pathLabel,
    start + 1
  )) {
    /**
     The cursor value.
     */
    let cursor = start + pathLabel.length;
    /**
     The path start value.
     */
    const pathStart = cursor;
    while ((cursor < line.length) && (!isWhitespace(line[cursor] ?? ''))) {
      cursor++;
    }
    if (cursor > pathStart) return line.slice(
      pathStart,
      cursor
    );
  }
  return NO_DIRECTORY_PATH;
}
