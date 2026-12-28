/**
 Reads the lines of a job log that say what is red: the Rust tests nextest names as failed with their panic, a Rust
 test's panic line, a package task's `red` summary, a Clippy error and its place, the findings of the repository's lint.
 A unit test's printed `##[error]` line is never taken for a cause, nor a panic a passing test prints on purpose.

 @module
 */

//region The words the answer is written in

/**
 How many lines one check's failure may print.
 */
const MAX_FAILURE_LINES: number = 4;

/**
 How many lines one package task's `red` block may print, its header included.
 */
const MAX_PACKAGE_TASK_LINES: number = 3;

/**
 How many failed Rust tests one job names before it only counts the rest: about one screen, each with its panic.
 */
const MAX_FAILED_TESTS_NAMED: number = 20;

/**
 How a line starts in which nextest names a test that did not pass.
 */
const NEXTEST_RED_STARTS: readonly string[] = [
  'FAIL [',
  'TIMEOUT [',
  'LEAK-FAIL [',
  'SIGABRT [',
  'SIGSEGV [',
  'SIGKILL [',
];

/**
 How the lint of the push checks starts the line that names its findings, printed by
 `package/monorepo-task/core-exec/src/ci-push-checks-lint-judgement.ts`.
 */
const LINT_SUMMARY_START: string = '##[error]The lint printed ';

/**
 The shortest timestamped line of a GitHub log, `2026-01-01T00:00:00Z `.
 */
const TIMESTAMP_MINIMUM_LENGTH: number = 20;

/**
 The position of the first dash in an ISO timestamp.
 */
const TIMESTAMP_FIRST_DASH_INDEX: number = 4;

/**
 The position of the second dash in an ISO timestamp.
 */
const TIMESTAMP_SECOND_DASH_INDEX: number = 7;

/**
 The position of the `T` in an ISO timestamp.
 */
const TIMESTAMP_T_INDEX: number = 10;

/**
 The terminal escape sequence `gh api --allow-escape-sequences` keeps in a job log.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex, eslint/no-control-regex -- one ANSI escape is a short fixed shape over a single line.
const ANSI_ESCAPE_PATTERN = /\u001B\[[0-9;]*[A-Za-z]/gu;

//region What a job log says is red

/**
 Splits a job log into lines without their timestamp, ANSI escapes or carriage return.

 @param log - the log's text

 @returns the log's lines

 @example
 ```ts
 const lines = logBodyLines({ log });
 ```
 */
export function logBodyLines({ log, }: { readonly log: string },): readonly string[] {
  return log.split('\n',)
    .map(function bodyOf(line,): string {
      /**
       The line with its ANSI escapes removed.
       */
      const withoutAnsi = line.replaceAll(
        ANSI_ESCAPE_PATTERN,
        '',
      );
      /**
       Whether the line starts with an ISO timestamp.
       */
      const isTimestamped = (withoutAnsi.length > TIMESTAMP_MINIMUM_LENGTH)
        && (withoutAnsi[TIMESTAMP_FIRST_DASH_INDEX] === '-')
        && (withoutAnsi[TIMESTAMP_SECOND_DASH_INDEX] === '-')
        && (withoutAnsi[TIMESTAMP_T_INDEX] === 'T');
      /**
       Where the timestamp ends, or minus one when the line has no space.
       */
      const space = withoutAnsi.indexOf(' ',);
      /**
       The line without its timestamp.
       */
      const body = (isTimestamped && (space !== (-1))) ? withoutAnsi.slice(space + 1,) : withoutAnsi;
      return body.endsWith('\r') ? body.slice(
        0,
        -1,
      ) : body;
    },);
}

/**
 Reads the first few lines of a job log that say what failed.

 @param log - the job's log text

 @returns the lines that say what is red, bounded

 @example
 ```ts
 const lines = failureLinesOfJobLog({ log });
 ```
 */
export function failureLinesOfJobLog({ log, }: { readonly log: string },): readonly string[] {
  /**
   The job log's lines without timestamps or escapes.
   */
  const lines = logBodyLines({ log, },);
  /**
   The Rust tests nextest names as failed, when there are any. They come before every panic line, because a whole run of
   the wrapper's tests holds many panics that passing tests cause on purpose.
   */
  const failedTests = failedRustTestLines({ lines, },);
  if (failedTests.length > 0) return failedTests;
  /**
   The Rust test panic lines, when there are any.
   */
  const panicLines = panicFailureLines({ lines, },);
  if (panicLines.length > 0) return panicLines;
  /**
   The package task red summary lines, when there are any.
   */
  const packageLines = packageTaskFailureLines({ lines, },);
  if (packageLines.length > 0) return packageLines;
  /**
   The Clippy error and place lines, when there are any.
   */
  const clippyLines = clippyFailureLines({ lines, },);
  if (clippyLines.length > 0) return clippyLines;
  /**
   The line in which the repository's lint names its findings, when there is one.
   */
  const lintSummary = lines.find(function isLintSummary(line,) {
    return line.startsWith(LINT_SUMMARY_START,);
  },);
  if (lintSummary !== undefined) return [lintSummary.slice('##[error]'.length,),];
  return errorLineFallback({ lines, },);
}

/**
 Adds one line to a bounded answer when it is new and there is room.

 @param answer - the lines already collected

 @param line - the line to add
 */
function addLine({
  answer,
  line,
}: {
  readonly answer: string[];
  readonly line: string
}): void {
  /**
   The line with leading and trailing whitespace removed.
   */
  const trimmed = line.trim();
  if ((trimmed === '') || (answer.length >= MAX_FAILURE_LINES)
    || answer.includes(trimmed,)) return;
  answer.push(trimmed,);
}

/**
 Finds the first line after one place that holds text.

 @param lines - the job log's lines

 @param index - the line to start after

 @param skipped - how a line starts that is passed over

 @returns that line without surrounding whitespace, empty when the log ends first

 @example
 ```ts
 const said = textAfter({ lines, index: 4, skipped: 'note: run with' });
 ```
 */
function textAfter({
  lines,
  index,
  skipped,
}: {
  readonly lines: readonly string[];
  readonly index: number;
  readonly skipped?: string;
},): string {
  for (let next = index + 1; next < lines.length; next += 1) {
    /**
     This line with whitespace trimmed.
     */
    const trimmed = lines[next]
      ?.trim()
      ?? '';
    if ((trimmed !== '') && ((skipped === undefined) || (!trimmed.startsWith(skipped,)))) return trimmed;
  }
  return '';
}

/**
 Reads the tests nextest names as failed under each of its summaries, each with the panic of its own thread.

 @param lines - the job log's lines

 @returns the failed tests with what each one said, bounded

 @example
 ```ts
 const lines = failedRustTestLines({ lines });
 ```
 */
function failedRustTestLines({ lines, }: { readonly lines: readonly string[] },): readonly string[] {
  /**
   Each failed test's own name with the line that names it.
   */
  const failed = new Map<string, string>();
  /**
   Whether the line stands in the list nextest prints under a summary.
   */
  const place = { underSummary: false, };
  for (const line of lines) {
    /**
     This line with whitespace trimmed.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('Summary [',) && trimmed.includes(' tests run:',)) {
      place.underSummary = true;
      continue;
    }
    if (trimmed.startsWith('error: test run failed',)) place.underSummary = false;
    if ((!place.underSummary) || (!NEXTEST_RED_STARTS.some(function startsLine(start,) {
      return trimmed.startsWith(start,);
    },))) continue;
    failed.set(
      trimmed.slice(trimmed.lastIndexOf(' ',) + 1,),
      trimmed,
    );
  }
  if (failed.size === 0) return [];
  /**
   What each failed test's thread said when it panicked.
   */
  const panics = new Map<string, readonly string[]>();
  for (const [index, line,] of lines.entries()) {
    /**
     This line with whitespace trimmed.
     */
    const trimmed = line.trim();
    if ((!trimmed.startsWith("thread '",)) || (!trimmed.includes(' panicked at ',))) continue;
    /**
     The name of the thread, which is the test's own name.
     */
    const name = trimmed.slice(
      "thread '".length,
      trimmed.indexOf(
        "'",
        "thread '".length,
      ),
    );
    if ((!failed.has(name,)) || panics.has(name,)) continue;
    panics.set(
      name,
      [
        trimmed,
        textAfter({
          lines,
          index,
          skipped: 'note: run with',
        },),
      ],
    );
  }
  /**
   The failed tests that are named.
   */
  const named = [...failed,].slice(
    0,
    MAX_FAILED_TESTS_NAMED,
  )
    .flatMap(function withItsPanic(entry: readonly [
      string,
      string,
    ],) {
      /**
       The test's own name and the line that names it.
       */
      const [name, line,] = entry;
      return [
        line,
        ...(panics.get(name,) ?? []),
      ].filter(function holdsText(text,) {
        return text !== '';
      },);
    },);
  return (failed.size > MAX_FAILED_TESTS_NAMED)
    ? [
      ...named,
      `and ${String(failed.size - MAX_FAILED_TESTS_NAMED,)} more failed tests`,
    ]
    : named;
}

/**
 Reads Rust test panic lines, with the next meaningful line that says what the test saw.

 @param lines - the job log's lines

 @returns the panic lines, bounded

 @example
 ```ts
 const lines = panicFailureLines({ lines });
 ```
 */
function panicFailureLines({ lines, }: { readonly lines: readonly string[] },): readonly string[] {
  /**
   The panic lines collected so far.
   */
  const answer: string[] = [];
  for (let index = 0; (index < lines.length) && (answer.length < MAX_FAILURE_LINES); index += 1) {
    /**
     This line with whitespace trimmed.
     */
    const trimmed = lines[index]
      ?.trim()
      ?? '';
    if ((!trimmed.startsWith("thread '",)) || (!trimmed.includes(' panicked at ',))) continue;
    addLine({
      answer,
      line: trimmed,
    },);
    /**
     The first following non-empty line that is not the backtrace note.
     */
    const nextText = textAfter({
      lines,
      index,
      skipped: 'note: run with',
    },);
    if (nextText !== '') {
      addLine({
        answer,
        line: nextText,
      },);
    }
  }
  return answer;
}

/**
 Reads a Pants package task's `red` summary and the first indented lines under it.

 @param lines - the job log's lines

 @returns the task and its error lines, bounded

 @example
 ```ts
 const lines = packageTaskFailureLines({ lines });
 ```
 */
function packageTaskFailureLines({ lines, }: { readonly lines: readonly string[] },): readonly string[] {
  /**
   The package task lines collected so far.
   */
  const answer: string[] = [];
  for (let index = 0; (index < lines.length) && (answer.length < MAX_PACKAGE_TASK_LINES); index += 1) {
    /**
     This line without surrounding whitespace.
     */
    const raw = lines[index] ?? '';
    /**
     This line with leading and trailing whitespace removed.
     */
    const trimmed = raw.trim();
    if ((!trimmed.startsWith('red ',)) || (!trimmed.includes(': its '))) continue;
    addLine({
      answer,
      line: trimmed,
    },);
    for (let next = index + 1; (next < lines.length) && (answer.length < MAX_PACKAGE_TASK_LINES); next += 1) {
      /**
       The next line as the log holds it.
       */
      const nextRaw = lines[next] ?? '';
      /**
       The next line without surrounding whitespace.
       */
      const nextText = nextRaw.trim();
      if (nextText === '') continue;
      if (nextRaw === nextRaw.trimStart()) break;
      if (nextText.startsWith('throw new ',)
        || nextText.startsWith('at ',)
        || nextText.startsWith('^',)
        || nextText.startsWith('PASS ',)
        || nextText.startsWith('FAIL ',)
        || nextText.startsWith('START ',)
        || nextText.startsWith('NOT RUN ',)) {
        continue;
      }
      addLine({
        answer,
        line: nextText,
      },);
    }
    if (answer.length > 0) break;
  }
  return answer;
}

/**
 Reads a Clippy or compiler error line and its place, skipping the closing "could not compile" line.

 @param lines - the job log's lines

 @returns the error and its place, bounded

 @example
 ```ts
 const lines = clippyFailureLines({ lines });
 ```
 */
function clippyFailureLines({ lines, }: { readonly lines: readonly string[] },): readonly string[] {
  /**
   The error lines collected so far.
   */
  const answer: string[] = [];
  for (let index = 0; index < lines.length; index += 1) {
    /**
     This line with whitespace trimmed.
     */
    const trimmed = lines[index]
      ?.trim()
      ?? '';
    /**
     Whether this line starts an error.
     */
    const isError = trimmed.startsWith('error:',) || trimmed.startsWith('error[',);
    if (!isError) continue;
    if (trimmed.startsWith('error: could not compile',)
      || trimmed.startsWith('error: test run failed',)
      || trimmed.startsWith('error: test failed',)
      || trimmed.startsWith('error: aborting',)) {
      continue;
    }
    /**
     The first following non-empty line.
     */
    const nextText = textAfter({
      lines,
      index,
    },);
    /**
     Whether the error line or its next line names a source place.
     */
    const hasPlace = trimmed.includes('-->',) || nextText.startsWith('-->',);
    if (!hasPlace) continue;
    addLine({
      answer,
      line: trimmed,
    },);
    if ((!trimmed.includes('-->',)) && (nextText !== '')) {
      addLine({
        answer,
        line: nextText,
      },);
    }
    break;
  }
  return answer;
}

/**
 Reads the last plain `Error:` or `error:` line when no structured summary matched.

 @param lines - the job log's lines

 @returns that line and its place when the next line names one

 @example
 ```ts
 const lines = errorLineFallback({ lines });
 ```
 */
function errorLineFallback({ lines, }: { readonly lines: readonly string[] },): readonly string[] {
  /**
   The fallback line collected so far.
   */
  const answer: string[] = [];
  for (let index = lines.length - 1; index >= 0; index -= 1) {
    /**
     This line with whitespace trimmed.
     */
    const trimmed = lines[index]
      ?.trim()
      ?? '';
    if ((!trimmed.startsWith('Error: ',)) && (!trimmed.startsWith('error: ',))) continue;
    if (trimmed.startsWith('Error: Process completed with exit code',)) continue;
    addLine({
      answer,
      line: trimmed,
    },);
    /**
     The first following non-empty line.
     */
    const nextText = textAfter({
      lines,
      index,
    },);
    if (nextText.startsWith('-->',)) {
      addLine({
        answer,
        line: nextText,
      },);
    }
    break;
  }
  return answer;
}

//endregion What a job log says is red
