import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  detectNativeAnalysisCrash,
  NO_NATIVE_ANALYSIS_CRASH,
} from '../dist/final/node/testing.mjs';

/**
 Rust panic header the tsrs-lint 7.1.0 backend printed under Oxlint with
 `TSRS_CHECKER_ASSIGNMENT=bogus`, quoted in
 `doc/troubleshooting/tsrs-rust-panic-exits-as-not-implemented.md`.
 */
const RUST_PANIC_HEADER
  = "thread 'lint-program-0' (1705693) panicked at crates/tsrs_compiler/src/checkerpool.rs:2242:9:";
/**
 Panic message tsrs printed below that header.
 */
const RUST_PANIC_MESSAGE
  = 'unknown checker assignment "bogus" (locality, go, file:<path>, random:<seed>)';
/**
 Backtrace note the Rust panic hook printed below that message.
 */
const RUST_PANIC_NOTE
  = 'note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace';
/**
 Complete stderr capture of that Oxlint type-aware run, whose Oxlint process exited 1.
 */
const RUST_PANIC_REPORT = `\n${RUST_PANIC_HEADER}\n${RUST_PANIC_MESSAGE}\n${RUST_PANIC_NOTE}\n`
  + "\nthread 'tsrs-lint' (1705639) panicked at crates/tsrs_lint/src/engine.rs:472:5:\n"
  + 'a scoped thread panicked\ntsrs-lint panicked\n';
/**
 Header of the backtrace-enabled tsrs 7.1.0 panic captured with `RUST_BACKTRACE=1` and
 `TSRS_CHECKER_ASSIGNMENT=bogus`, quoted in the same troubleshooting page.
 */
const RUST_BACKTRACE_HEADER
  = "thread 'tsrs' (1996577) panicked at crates/tsrs_compiler/src/checkerpool.rs:2242:9:";
/**
 Stack backtrace marker the Rust panic hook printed in that capture.
 */
const RUST_BACKTRACE_STACK_LINE = 'stack backtrace:';
/**
 Omitted-details note the Rust panic hook printed in that capture.
 */
const RUST_BACKTRACE_OMITTED_NOTE
  = 'note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.';
/**
 Complete stderr capture of that backtrace-enabled tsrs run, whose tsrs process exited 5.
 */
const RUST_BACKTRACE_REPORT = `\n${RUST_BACKTRACE_HEADER}\n${RUST_PANIC_MESSAGE}\n`
  + `${RUST_BACKTRACE_STACK_LINE}\n${RUST_BACKTRACE_OMITTED_NOTE}\n`;

/**
 Header the detection reported for one captured stream, or the empty string for the sentinel.

 Keeps the assertions free of the sentinel check, so each one reads as the header it expects.

 @param stderr - Standard error to scan

 @returns The crash header, or `''` when no crash was reported

 @example
 ```ts
 expect(headerOf({ stderr: report, },),).toBe(RUST_PANIC_HEADER,);
 ```
 */
function headerOf({ stderr }: { readonly stderr: string },): string {
  /**
   What the detector answered for this stream.
   */
  const detection = detectNativeAnalysisCrash({ stderr, },);
  return (detection === NO_NATIVE_ANALYSIS_CRASH) ? '' : detection.headerLine;
}

await describe({
  name: detectNativeAnalysisCrash.name,
  children: [
    //region Reports that prove a crash

    it({
      name: 'finds the header of a Rust panic report carrying the backtrace note',
      fn: async () => {
        expect(headerOf({ stderr: RUST_PANIC_REPORT, },),).toBe(RUST_PANIC_HEADER,);
      },
    },),
    it({
      name: 'finds the header of a Rust panic report carrying a stack backtrace marker',
      fn: async () => {
        expect(headerOf({ stderr: RUST_BACKTRACE_REPORT, },),).toBe(RUST_BACKTRACE_HEADER,);
      },
    },),
    it({
      name: 'finds the header of a Rust panic report carrying the omitted-details note',
      fn: async () => {
        expect(
          headerOf({
            stderr: `${RUST_BACKTRACE_HEADER}\n${RUST_PANIC_MESSAGE}\n${RUST_BACKTRACE_OMITTED_NOTE}\n`,
          },),
        ).toBe(RUST_BACKTRACE_HEADER,);
      },
    },),
    it({
      name: 'finds a report that follows ordinary Oxlint output',
      fn: async () => {
        expect(headerOf({ stderr: `Found 0 warnings and 2 errors.\n${RUST_PANIC_REPORT}`, },),)
          .toBe(RUST_PANIC_HEADER,);
      },
    },),
    it({
      name: 'finds a report whose last line carries no newline',
      fn: async () => {
        expect(headerOf({ stderr: `${RUST_PANIC_HEADER}\n${RUST_PANIC_NOTE}`, },),)
          .toBe(RUST_PANIC_HEADER,);
      },
    },),

    //endregion Reports that prove a crash

    //region Text that proves nothing

    it({
      name: 'ignores a clean run',
      fn: async () => {
        expect(detectNativeAnalysisCrash({ stderr: 'Found 0 warnings and 0 errors.\n', },),)
          .toBe(NO_NATIVE_ANALYSIS_CRASH,);
        expect(detectNativeAnalysisCrash({ stderr: '', },),).toBe(NO_NATIVE_ANALYSIS_CRASH,);
      },
    },),
    it({
      name: 'ignores a panic header with no backtrace evidence beside it',
      fn: async () => {
        expect(detectNativeAnalysisCrash({ stderr: `${RUST_PANIC_HEADER}\n${RUST_PANIC_MESSAGE}\n`, },),)
          .toBe(NO_NATIVE_ANALYSIS_CRASH,);
      },
    },),
    it({
      name: 'ignores a backtrace note with no panic header above it',
      fn: async () => {
        expect(detectNativeAnalysisCrash({ stderr: `${RUST_PANIC_NOTE}\n`, },),)
          .toBe(NO_NATIVE_ANALYSIS_CRASH,);
      },
    },),
    it({
      name: 'ignores a message that merely mentions a panic',
      fn: async () => {
        expect(
          detectNativeAnalysisCrash({ stderr: 'help: a panic: here is not a crash report\n', },),
        ).toBe(NO_NATIVE_ANALYSIS_CRASH,);
      },
    },),
    it({
      name: 'ignores a header line without its closing colon',
      fn: async () => {
        expect(
          detectNativeAnalysisCrash({
            stderr: `${RUST_PANIC_HEADER.slice(0, -1)}\n${RUST_PANIC_NOTE}\n`,
          },),
        ).toBe(NO_NATIVE_ANALYSIS_CRASH,);
      },
    },),
    it({
      name: 'ignores a thread line without its closing quote or panic phrase',
      fn: async () => {
        expect(
          detectNativeAnalysisCrash({
            stderr: `thread 'unterminated panicked at a.ts:1:1:\n${RUST_PANIC_NOTE}\n`,
          },),
        ).toBe(NO_NATIVE_ANALYSIS_CRASH,);
        expect(
          detectNativeAnalysisCrash({
            stderr: `thread 'main' finished at a.ts:1:1:\n${RUST_PANIC_NOTE}\n`,
          },),
        ).toBe(NO_NATIVE_ANALYSIS_CRASH,);
      },
    },),

    //endregion Text that proves nothing
  ],
},);
