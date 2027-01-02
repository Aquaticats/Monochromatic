/**
 The per-line filter pipeline: applies every filter transformation to raw tool output and collapses
 runs of identical lines, with the module logger the pipeline reports a failed transform through.
 @module
 */

import {
  tagged,
  type Logger,
} from '@monochromatic-dev/logger-core/ts';
import type { PathCollapseContext, } from './filter-patterns.ts';
import {
  collapseCwdPaths,
  collapseHomePaths,
  collapseRepeatedChars,
  flushRepeated,
  shouldStripLine,
  truncateLine,
} from './filter-transforms.ts';

/**
 Module logger for the filter pipeline.
 */
export const loggerForFilter: Logger = tagged({ tag: 'bash-output-filter', },);

/**
 Applies all filter transformations to raw tool output.
 
 @param input - raw stdout/stderr text from the Bash tool
 
 @param context - prefixes of the call's own folder and home
 
 @returns filtered text with boilerplate, long lines, duplicates, and trailing
   whitespace removed
 
 @example
 ```ts
 filterOutput({ input: 'hello\nhello\nhello\nworld', context: await pathCollapseContextOf({ cwd: '/repo', home: '/home/me' }) }); // 'hello (x3 repeated lines)\nworld'
 ```
 */
function filterOutput({
  input,
  context,
}: {
  readonly input: string;
  readonly context: PathCollapseContext;
},): string {
  return collapseLines({
    lines: input.split('\n',),
    context,
  },)
    .join('\n',);
}

/**
 Applies per-line transformations and collapses consecutive duplicates,
 returning the resulting lines.
 
 Helper-function shape: encapsulates the mutable state machine
 (`prevLine`, `repeatCount`) needed to detect and collapse runs of
 identical lines without leaking those bindings to callers.
 
 @param lines - raw lines from the input, before transformations
 
 @param context - prefixes of the call's own folder and home
 
 @returns processed lines with duplicates collapsed via {@link flushRepeated}
 
 @example
 ```ts
 const out = collapseLines({ lines: ['hello', 'hello', 'world'], context: await pathCollapseContextOf({ cwd: '/repo', home: '/home/me' }) });
 ```
 */
function collapseLines({
  lines,
  context,
}: {
  readonly lines: readonly string[];
  readonly context: PathCollapseContext;
},): string[] {
  /**
   Output buffer that receives each line (or `(xN)` marker) once duplicates are flushed.
   */
  const result: string[] = [];
  /**
   Last line emitted, compared against the next line to detect runs of duplicates.
   */
  let prevLine = '';
  /**
   Number of consecutive occurrences of `prevLine` so far in the current run.
   */
  let repeatCount = 0;

  for (const rawLine of lines) {
    /**
     Line with trailing whitespace removed before pattern checks and pipeline transforms.
     */
    const trimmed = rawLine.trimEnd();

    if (shouldStripLine(trimmed,))
      continue;

    /**
     Trimmed line after runs of identical characters are collapsed.
     */
    const collapsed = collapseRepeatedChars(trimmed,);
    /**
     Same line with absolute paths under the cwd rewritten as relative paths.
     */
    const relative = collapseCwdPaths({
      line: collapsed,
      context,
    },);
    /**
     Same line with paths under the user's home rewritten as `~/...`.
     */
    const shortened = collapseHomePaths({
      line: relative,
      context,
    },);
    /**
     Fully-processed line, possibly truncated when too long to display.
     */
    const processed = truncateLine(shortened,);

    if ((processed === prevLine) && (repeatCount > 0))
      repeatCount++;
    else {
      result.push(
        ...flushRepeated({
          line: prevLine,
          count: repeatCount,
        },),
      );
      prevLine = processed;
      repeatCount = 1;
    }
  }

  result.push(
    ...flushRepeated({
      line: prevLine,
      count: repeatCount,
    },),
  );

  return result;
}


export {
  collapseLines,
  filterOutput,
};
