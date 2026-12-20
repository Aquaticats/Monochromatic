/**
 Detect a crashed native analysis child in one Oxlint run's captured standard error.

 Oxlint's type-aware pass runs two helper processes beside itself: `tsrs-lint`,
 which implements the `typescript/*` rules, and the TypeScript 7 API server that a JavaScript plugin
 reaches through `tsrs/sync`. Both are Rust programs, so a crash inside one prints a Rust panic report
 on the inheriting standard error and leaves Oxlint itself running with one fewer analyzer.

 Oxlint's own exit status cannot express that: it counts the diagnostics it produced,
 so a run whose semantic analyzer died while nothing else was found exits zero,
 exactly like a clean run. This module supplies the missing evidence, so the wrapper
 can fail the run instead of letting a crashed analyzer look like a clean tree.

 The report is recognized from its own shape rather than from a rule or file name,
 because the crashing analyzer differs per rule family and the panic value differs per
 bug: a Rust panic header (`thread '<name>' panicked at <location>:`) followed by the
 panic hook's backtrace note or its stack backtrace marker. Ordinary prose that merely
 contains the word `panicked` matches neither part.

 @module
 */

//region Types and constants

/**
 Answer for a run that printed no crash report.

 A sentinel rather than a nullish value: absence is one of the answers this module
 reports, and the repository models absence without nullish unions.

 
 @internal
 */
export const NO_NATIVE_ANALYSIS_CRASH: unique symbol = Symbol('No native analysis crash in this run',);

/**
 Evidence that a Rust analysis child of Oxlint died during the run.

 
 @internal
 */
export type NativeAnalysisCrash = {
  /**
   First line of the crash report, which names the failure as the crashed program printed
   it, such as `thread 'tsrs-lint' (1705639) panicked at crates/tsrs_lint/src/engine.rs:472:5:`.
   */
  readonly headerLine: string;
};

/**
 Text every Rust panic header starts with.
 
 @internal
 */
const RUST_THREAD_PREFIX = 'thread \'';

/**
 Text that follows the thread name (and its optional numeric thread id) in a Rust panic header.
 
 @internal
 */
const RUST_PANICKED_AT = ' panicked at ';

/**
 Note the Rust panic hook prints after a panic when no backtrace is enabled, as captured from
 `tsrs` with `TSRS_CHECKER_ASSIGNMENT=bogus`.
 
 @internal
 */
const RUST_BACKTRACE_NOTE_PREFIX
  = 'note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace';

/**
 Note the Rust panic hook prints when a backtrace is enabled but frames are omitted.
 
 @internal
 */
const RUST_BACKTRACE_OMITTED_NOTE_PREFIX
  = 'note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.';

/**
 Line the Rust panic hook prints above an enabled stack backtrace.
 
 @internal
 */
const RUST_STACK_BACKTRACE_PREFIX = 'stack backtrace:';

/**
 The separator the walk splits captured output on.
 
 @internal
 */
const LINE_BREAK = '\n';

/**
 Answer from an offset search that found nothing.
 
 @internal
 */
const NOT_FOUND = -1;

//endregion Types and constants

//region Line shapes

/**
 Reports whether the line heads a Rust panic report, as
 `thread 'tsrs-lint' (1705639) panicked at crates/tsrs_lint/src/engine.rs:472:5:` does.

 @param line - One line of captured output

 @returns whether the line has a panic header's shape
 */
function isRustPanicHeaderLine(line: string,): boolean {
  if (!line.startsWith(RUST_THREAD_PREFIX,))
    return false;
  if (!line.endsWith(':',))
    return false;
  /**
   Portion after the opening quote of the thread name.
   */
  const afterOpeningQuote = line.slice(RUST_THREAD_PREFIX.length,);
  /**
   Offset of the quote that closes the thread name.
   */
  const nameEnd = afterOpeningQuote.indexOf('\'',);
  if (nameEnd === NOT_FOUND)
    return false;
  return afterOpeningQuote
    .slice(nameEnd + 1,)
    .includes(RUST_PANICKED_AT,);
}

/**
 Reports whether the line is the backtrace evidence the Rust panic hook writes below a header.

 @param line - One line of captured output

 @returns whether the line is a backtrace note or the stack backtrace marker
 */
function isRustBacktraceEvidenceLine(line: string,): boolean {
  return line.startsWith(RUST_BACKTRACE_NOTE_PREFIX,)
    || line.startsWith(RUST_BACKTRACE_OMITTED_NOTE_PREFIX,)
    || line.startsWith(RUST_STACK_BACKTRACE_PREFIX,);
}

//endregion Line shapes

//region Detection

/**
 Finds the crash report a Rust analysis child printed, if the run printed one.

 One linear pass over the captured standard error and two cursors that only move forward,
 so an unbounded stream costs one pass and constant stack. A crash header alone is not
 evidence; the report must also carry the panic hook's backtrace note or stack backtrace marker,
 which separates a real crash from a message that quotes one.

 @param stderr - Standard error Oxlint captured from the run, child output included

 @returns The crash header, or {@link NO_NATIVE_ANALYSIS_CRASH} when no report was printed

 @example
 ```ts
 detectNativeAnalysisCrash({ stderr: "thread 'tsrs-lint' (1) panicked at crates/tsrs_lint/src/engine.rs:472:5:\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n", });
 ```
 */
export function detectNativeAnalysisCrash({
  stderr,
}: {
  readonly stderr: string;
},): NativeAnalysisCrash | typeof NO_NATIVE_ANALYSIS_CRASH {
  return (function scan(): NativeAnalysisCrash | typeof NO_NATIVE_ANALYSIS_CRASH {
    /**
     Offset of the line being read, advanced past every line so the walk stays linear.
     */
    let cursor = 0;
    /**
     Crash header already read, kept until the report proves itself a crash.
     */
    let headerLine: string | typeof NO_NATIVE_ANALYSIS_CRASH = NO_NATIVE_ANALYSIS_CRASH;
    while (cursor < stderr.length) {
      /**
       Offset of the current line's terminator, or the end of the string.
       */
      const lineEnd = stderr.indexOf(
        LINE_BREAK,
        cursor,
      );
      /**
       Offset of the current line's terminator, or the end of the string when it has none.
       */
      const next = (lineEnd === NOT_FOUND) ? stderr.length : lineEnd;
      /**
       Current line, without its terminator.
       */
      const line = stderr.slice(
        cursor,
        next,
      );
      cursor = next + 1;
      if (headerLine === NO_NATIVE_ANALYSIS_CRASH) {
        if (isRustPanicHeaderLine(line,))
          headerLine = line;
        continue;
      }
      if (isRustBacktraceEvidenceLine(line,))
        return { headerLine, };
    }
    return NO_NATIVE_ANALYSIS_CRASH;
  })();
}

//endregion Detection
