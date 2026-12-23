/**
 The linter's own findings as a test writes them, for the two suites of the push-checks lint step.

 The step reads what `monochromatic-lint` prints: one compact JSON object per finding on standard output, LF-terminated.
 `render` in `package/linter/monochromatic-lint/src/diagnostic.rs` writes it, in the field order of that crate's
 `Diagnostic` struct, and every string here is built that way rather than copied from a capture, so a case reads the shape
 the producer writes.

 This module carries no behavior and is imported by tests alone, never by a step.

 @module
 */

/**
 One finding as the linter prints it.

 The optional `url` and `help` keys are left out, which the producer's `skip_serializing_if` does for a finding without
 them, and `causes` and `related` are the empty arrays its wire format requires.

 @param code - the finding's rule code

 @param severity - `error` or `warn`, as the linter prints it

 @param filename - the repository-relative file the finding is about

 @param message - the finding's own sentence

 @returns the finding's own line, LF-terminated

 @example
 ```ts
 const line = findingLineOf({ code: 'rust/max-lines', severity: 'error', filename: 'a.rs', message: 'x' });
 ```
 */
export function findingLineOf({
  code,
  severity,
  filename,
  message,
}: {
  readonly code: string;
  readonly severity: string;
  readonly filename: string;
  readonly message: string;
},): string {
  return `${JSON.stringify({
    message,
    code,
    severity,
    causes: [],
    filename,
    labels: [
      {
        span: {
          offset: 0,
          length: 1,
          line: 1,
          column: 1,
        },
      },
    ],
    related: [],
  },)}\n`;
}

/**
 The message `rust/avoidable-closure` prints when `cargo dylint` could not check a package.

 It is the producer's own sentence, built at
 `package/linter/monochromatic-lint/src/closure/closure_step_package.rs:268`:
 the rule's name, the words `could not check this package: `, and cargo's answer.
 */
export const CLOSURE_FAILURE_MESSAGE
  = 'rust/avoidable-closure could not check this package: `cargo dylint` exited with 1. The result is incomplete, so the run cannot be trusted.';

/**
 One `rust/avoidable-closure` finding at warning severity, as the linter prints it.

 Built by {@link findingLineOf} from the producer's wire shape (`diagnostic.rs`, `render`); the message is the
 producer's own `primary_message` for a closure that captures no variables with no placement failure
 (`package/linter/monochromatic-lint-closure/src/message.rs`).
 */
export const CLOSURE_WARNING_FINDING: string = findingLineOf({
  code: 'rust/avoidable-closure',
  severity: 'warn',
  filename: 'package/a/core/src/lib.rs',
  message: 'this closure captures no variables, so a named function can take its place',
},);

/**
 The same closure finding at error severity, the severity the repository configuration gives a file that has no finding
 left.
 */
export const CLOSURE_ERROR_FINDING: string = findingLineOf({
  code: 'rust/avoidable-closure',
  severity: 'error',
  filename: 'package/a/core/src/lib.rs',
  message: 'this closure captures no variables, so a named function can take its place',
},);

/**
 The package the closure rule failed on first.
 */
const CLOSURE_FAILED_PACKAGE = 'package/browser-selector/desktop-app/Cargo.toml';

/**
 The second package the closure rule failed on.
 */
const CLOSURE_FAILED_WRAPPER = 'package/git-policy/cli/Cargo.toml';

/**
 The findings of `rust/avoidable-closure` failing to check two packages, as the linter prints them.
 */
export const CLOSURE_FAILURES: readonly string[] = [
  CLOSURE_FAILED_PACKAGE,
  CLOSURE_FAILED_WRAPPER,
].map(
  function closureFailure(filename,) {
    return findingLineOf({
      code: 'core/processing-failure',
      severity: 'error',
      filename,
      message: CLOSURE_FAILURE_MESSAGE,
    },);
  },
);

/**
 A file of the git wrapper package, whose layout debt the remaining exemption covers.
 */
export const WRAPPER_FILE = 'package/git-policy/cli/src/native/health/doctor.rs';

/**
 A file of another package, which the remaining exemption never covers.
 */
export const LINTER_FILE = 'package/linter/monochromatic-lint/src/closure/closure_cargo.rs';

/**
 The wrapper's layout debt as the linter prints it: one use no allow-list line records, and one file over the budget.

 These are the two families
 `package/git-policy/cli/doc/the-lint-debt-this-package-still-carries-2026-12-06-and-what-blocks-each-family.md` measures,
 with a message and a count of their own.
 */
export const WRAPPER_DEBT: readonly string[] = [
  findingLineOf({
    code: 'rust/folder-uses-links',
    severity: 'error',
    filename: WRAPPER_FILE,
    message: 'src/native/health uses the folder src/native/machine_route_facts, and both sit inside one loop the allow list tolerates today',
  },),
  findingLineOf({
    code: 'rust/max-lines',
    severity: 'error',
    filename: WRAPPER_FILE,
    message: 'file has 392 code lines, limit is 300 (blank and comment lines excluded)',
  },),
];

/**
 The same two rules in another package, which the exemption never covers.
 */
export const OTHER_PACKAGE_DEBT: readonly string[] = [
  findingLineOf({
    code: 'rust/folder-uses-links',
    severity: 'error',
    filename: LINTER_FILE,
    message: 'a uses b, and both sit inside one loop the allow list tolerates today',
  },),
  findingLineOf({
    code: 'rust/max-lines',
    severity: 'error',
    filename: LINTER_FILE,
    message: 'file has 340 code lines, limit is 300 (blank and comment lines excluded)',
  },),
];

/**
 The line the linter prints for an error finding no exemption covers.
 */
export const OTHER_ERROR_FINDING: string = findingLineOf({
  code: 'rust/require-rustdoc',
  severity: 'error',
  filename: 'package/wg/cli-quicker-exempt/src/main.rs',
  message: 'missing documentation for a public item',
},);

/**
 What the linter printed, from each finding's own line.

 @param lines - each finding's line

 @returns the text the linter wrote to standard output

 @example
 ```ts
 const text = printedOf({ lines: CLOSURE_FAILURES });
 ```
 */
export function printedOf({ lines, }: { readonly lines: readonly string[]; },): string {
  return lines.join('',);
}
