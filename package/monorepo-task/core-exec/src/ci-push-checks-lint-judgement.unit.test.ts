/**
 The status the lint check decides from the linter's own JSONL.

 What each case drives is what the step reads: the finding reader and the judgement that turns a linter's status plus its
 findings into the step's status and the lines it says. That judgement wired into the step is
 `ci-push-checks-lint-files.unit.test.ts`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CLOSURE_DRIVER_GAP_STATUS,
  findingsOf,
  judgementOf,
  LintOutputError,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  CLOSURE_FAILURE_MESSAGE,
  CLOSURE_FAILURES,
  findingLineOf,
  OTHER_ERROR_FINDING,
  printedOf,
  WRAPPER_FILE,
  WRAPPER_LAYOUT_FINDINGS,
} from './ci-push-checks-lint-fixture.ts';

//region The words the fixtures use

/**
 The status a linter ends with when it carried its work through and enforced no warning limit.
 */
const OK_STATUS = 0;

/**
 The status a linter ends with when it printed an error finding.
 */
const FINDING_STATUS = 1;

/**
 The status a linter ends with when a package could not be checked, which is what a Dylint failure answers.
 */
const PROCESSING_FAILURE_STATUS = 2;

/**
 The status a linter ends with when it panicked, as `cargo` panics with 101.
 */
const PANIC_STATUS = 101;

/**
 The status the step answers when the linter printed an error finding, which is the status the linter itself gives any
 error finding.
 */
const ERROR_FINDING_STATUS = 1;

/**
 The rule whose name sits in a processing failure the check never answers.
 */
const OTHER_RULE = 'rust/explicit-types';

//endregion The words the fixtures use

//region Reading the lines a step says

/**
 Joins the lines of one list a judgement answers, so a case reads the whole message.

 @param lines - the lines, in the order the step says them

 @returns the lines with `\n` between them

 @example
 ```ts
 const text = joinedOf({ lines: judgement.lines });
 ```
 */
function joinedOf({ lines, }: { readonly lines: readonly string[]; },): string {
  return lines.join('\n',);
}

//endregion Reading the lines a step says

await describe({
  name: '',
  children: [
    //region Reading the linter's lines
    describe({
      name: findingsOf.name,
      children: [
        it({
          name: 'reads one finding per JSON line and takes the empty tail a run that found nothing ends with as nothing',
          fn: async () => {
            expect(findingsOf({ text: printedOf({ lines: [...CLOSURE_FAILURES, ...WRAPPER_LAYOUT_FINDINGS], },), },),).toStrictEqual([
              {
                code: 'core/processing-failure',
                severity: 'error',
                filename: 'package/browser-selector/desktop-app/Cargo.toml',
                message: CLOSURE_FAILURE_MESSAGE,
              },
              {
                code: 'core/processing-failure',
                severity: 'error',
                filename: 'package/git-policy/cli/Cargo.toml',
                message: CLOSURE_FAILURE_MESSAGE,
              },
              {
                code: 'rust/folder-uses-links',
                severity: 'error',
                filename: WRAPPER_FILE,
                message: 'src/native/health uses the folder src/native/machine_route_facts, and both sit inside one loop the allow list tolerates today',
              },
              {
                code: 'rust/max-lines',
                severity: 'error',
                filename: WRAPPER_FILE,
                message: 'file has 392 code lines, limit is 300 (blank and comment lines excluded)',
              },
            ],);
            expect(findingsOf({ text: '', },),).toStrictEqual([],);
          },
        },),
        it({
          name: 'refuses a line that is not JSON rather than reading a broken run as a clean one',
          fn: async () => {
            /**
             What the read threw.
             */
            let caught: unknown;
            try {
              findingsOf({ text: `${printedOf({ lines: CLOSURE_FAILURES, },)}error: could not compile\n`, },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(LintOutputError,);
            expect((caught as Error).message,).toContain('line 3',);
            expect((caught as Error).message,).toContain('not JSON',);
          },
        },),
        it({
          name: 'refuses a line whose severity is neither of the two the linter prints',
          fn: async () => {
            /**
             What the read threw.
             */
            let caught: unknown;
            try {
              findingsOf({
                text: findingLineOf({
                  code: 'rust/max-lines',
                  severity: 'Error',
                  filename: WRAPPER_FILE,
                  message: 'file has 392 code lines, limit is 300 (blank and comment lines excluded)',
                },),
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(LintOutputError,);
            expect((caught as Error).message,).toContain('"Error"',);
            expect((caught as Error).message,).toContain('error and warn',);
          },
        },),
        it({
          name: 'refuses a JSON line that carries none of the four fields every finding has',
          fn: async () => {
            /**
             What the read threw.
             */
            let caught: unknown;
            try {
              findingsOf({ text: '{"code":"rust/max-lines"}\n', },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(LintOutputError,);
            expect((caught as Error).message,).toContain('line 1',);
            expect((caught as Error).message,).toContain('not a finding',);
          },
        },),
      ],
    },),
    //endregion Reading the linter's lines
    //region The judgement
    describe({
      name: judgementOf.name,
      children: [
        it({
          name: 'fails a run whose error findings are the git wrapper\'s layout findings, and the error line names them',
          fn: async () => {
            /**
             The judgement of a run that printed the git wrapper's layout findings only.
             */
            const judgement = judgementOf({
              linterStatus: FINDING_STATUS,
              findings: findingsOf({ text: printedOf({ lines: WRAPPER_LAYOUT_FINDINGS, },), },),
            },);
            expect(judgement.status,).toBe(ERROR_FINDING_STATUS,);
            /**
             The failure line, which names both findings by code and file.
             */
            const failed = joinedOf({ lines: judgement.errorLines, },);
            expect(failed,).toContain('2 error finding(s)',);
            expect(failed,).toContain(`rust/folder-uses-links ${WRAPPER_FILE}`,);
            expect(failed,).toContain(`rust/max-lines ${WRAPPER_FILE}`,);
            expect(joinedOf({ lines: judgement.lines, },),).not.toContain('passes',);
          },
        },),
        it({
          name: 'fails a run whose closure rule could not check packages, because a rule that could not run is no pass',
          fn: async () => {
            /**
             The judgement of a run whose only error findings are the closure rule's processing failures.
             */
            const judgement = judgementOf({
              linterStatus: PROCESSING_FAILURE_STATUS,
              findings: findingsOf({ text: printedOf({ lines: CLOSURE_FAILURES, },), },),
            },);
            expect(judgement.status,).toBe(ERROR_FINDING_STATUS,);
            /**
             The failure line, which names the processing failure and the package it was reported at.
             */
            const failed = joinedOf({ lines: judgement.errorLines, },);
            expect(failed,).toContain('core/processing-failure',);
            expect(failed,).toContain('package/browser-selector/desktop-app/Cargo.toml',);
          },
        },),
        it({
          name: 'fails a run whose processing failure names another rule, and the failure line names that finding',
          fn: async () => {
            /**
             The judgement of a run whose only error finding is another rule's processing failure.
             */
            const judgement = judgementOf({
              linterStatus: PROCESSING_FAILURE_STATUS,
              findings: [
                {
                  code: 'core/processing-failure',
                  severity: 'error',
                  filename: 'package/wg/cli-quicker-exempt/Cargo.toml',
                  message: `${OTHER_RULE} could not check this package: the manifest would not parse`,
                },
              ],
            },);
            expect(judgement.status,).toBe(ERROR_FINDING_STATUS,);
            /**
             The lines the step writes to standard error.
             */
            const failed = joinedOf({ lines: judgement.errorLines, },);
            expect(failed,).toContain('core/processing-failure',);
            expect(failed,).toContain('package/wg/cli-quicker-exempt/Cargo.toml',);
          },
        },),
        it({
          name: 'keeps a newline or a percent in a file name from breaking its own annotation line',
          fn: async () => {
            /**
             The judgement of a run whose one error carries a file name holding a line feed and a percent.
             */
            const judgement = judgementOf({
              linterStatus: FINDING_STATUS,
              findings: [
                {
                  code: 'rust/max-lines',
                  severity: 'error',
                  filename: 'package/a%0Ab\nfile.rs',
                  message: 'file has 320 code lines, limit is 300 (blank and comment lines excluded)',
                },
              ],
            },);
            /**
             The failure line, with the file name it names.
             */
            const failed = joinedOf({ lines: judgement.errorLines, },);
            expect(failed,).not.toContain('\n',);
            expect(failed,).toContain('package/a%250Ab%0Afile.rs',);
          },
        },),
        it({
          name: 'fails a run carrying the git wrapper\'s findings beside another error finding, and names all three',
          fn: async () => {
            /**
             The judgement of a run with the wrapper's two layout findings and one other error.
             */
            const judgement = judgementOf({
              linterStatus: FINDING_STATUS,
              findings: findingsOf({ text: printedOf({ lines: [...WRAPPER_LAYOUT_FINDINGS, OTHER_ERROR_FINDING], },), },),
            },);
            expect(judgement.status,).toBe(ERROR_FINDING_STATUS,);
            /**
             The failure line, which names all three findings.
             */
            const failed = joinedOf({ lines: judgement.errorLines, },);
            expect(failed,).toContain('3 error finding(s)',);
            expect(failed,).toContain(`rust/folder-uses-links ${WRAPPER_FILE}`,);
            expect(failed,).toContain(`rust/max-lines ${WRAPPER_FILE}`,);
            expect(failed,).toContain('rust/require-rustdoc',);
          },
        },),
        it({
          name: 'passes a run of warnings alone, which no error finding has to answer',
          fn: async () => {
            expect(judgementOf({
              linterStatus: OK_STATUS,
              findings: [
                {
                  code: 'markdown/link-image-style',
                  severity: 'warn',
                  filename: 'doc/a.md',
                  message: 'a link has no reference definition',
                },
              ],
            },).status,).toBe(OK_STATUS,);
          },
        },),
        it({
          name: 'fails with the linter\'s own status when the closure rule was left out for a missing driver',
          fn: async () => {
            /**
             The judgement of a run that left the closure rule out, which prints one warning per package.
             */
            const judgement = judgementOf({
              linterStatus: CLOSURE_DRIVER_GAP_STATUS,
              findings: [
                {
                  code: 'rust/avoidable-closure',
                  severity: 'warn',
                  filename: 'package/wg/cli-quicker-exempt/Cargo.toml',
                  message: 'rust/avoidable-closure skipped package/wg/cli-quicker-exempt: `cargo dylint` is not installed; run `pants --no-pantsd run //:chromapm.install`',
                },
              ],
            },);
            expect(judgement.status,).toBe(CLOSURE_DRIVER_GAP_STATUS,);
            expect(joinedOf({ lines: judgement.errorLines, },),).toContain('rust/avoidable-closure',);
          },
        },),
        it({
          name: 'fails a run that ended with status 1 and printed no finding at all',
          fn: async () => {
            /**
             The judgement of a run whose status says it found an error and whose output says nothing.
             */
            const judgement = judgementOf({
              linterStatus: FINDING_STATUS,
              findings: [],
            },);
            expect(judgement.status,).toBe(ERROR_FINDING_STATUS,);
            expect(joinedOf({ lines: judgement.errorLines, },),).toContain('printed no finding at all',);
          },
        },),
        it({
          name: 'fails a run that reported a processing failure it printed no finding for',
          fn: async () => {
            /**
             The judgement of a run whose status says a package could not be checked and whose output says nothing.
             */
            const judgement = judgementOf({
              linterStatus: PROCESSING_FAILURE_STATUS,
              findings: [],
            },);
            expect(judgement.status,).toBe(PROCESSING_FAILURE_STATUS,);
            expect(joinedOf({ lines: judgement.errorLines, },),).toContain('no processing failure',);
          },
        },),
        it({
          name: 'fails with the linter\'s own status when it ended in a way that is no completed lint, and names it',
          fn: async () => {
            /**
             The judgement of a run that panicked.
             */
            const judgement = judgementOf({
              linterStatus: PANIC_STATUS,
              findings: [],
            },);
            expect(judgement.status,).toBe(PANIC_STATUS,);
            expect(joinedOf({ lines: judgement.errorLines, },),).toContain(String(PANIC_STATUS,),);
          },
        },),
        it({
          name: 'passes a run with no error finding and says nothing of an exemption',
          fn: async () => {
            /**
             The judgement of a run that printed nothing at all.
             */
            const judgement = judgementOf({
              linterStatus: OK_STATUS,
              findings: [],
            },);
            expect(judgement.status,).toBe(OK_STATUS,);
            expect(judgement.errorLines,).toStrictEqual([],);
            /**
             The whole message, one line per line the step says.
             */
            const said = joinedOf({ lines: judgement.lines, },);
            expect(said,).toContain('0 finding(s)',);
            expect(said,).toContain('passes',);
            expect(said.toLowerCase(),).not.toContain('exempt',);
          },
        },),
      ],
    },),
    //endregion The judgement
  ],
},);
