/**
 The blocked family of findings the lint check stops counting, and the status the check decides from the linter's own
 JSONL.

 What each case drives is what the step reads: the finding reader, the exemption list, and the judgement that turns a
 linter's status plus its findings into the step's status and the lines it says. That judgement wired into the step is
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
  LINT_EXEMPTIONS,
  LintOutputError,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import {
  CLOSURE_FAILURE_MESSAGE,
  CLOSURE_FAILURES,
  findingLineOf,
  LINTER_FILE,
  OTHER_ERROR_FINDING,
  OTHER_PACKAGE_DEBT,
  printedOf,
  WRAPPER_DEBT,
  WRAPPER_FILE,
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
 The status the step answers when an error finding is outside the exemptions, which is the status the linter itself gives
 any error finding.
 */
const FINDINGS_OUTSIDE_STATUS = 1;

/**
 The rule whose name sits in a processing failure the exemptions never answer.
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
            expect(findingsOf({ text: printedOf({ lines: [...CLOSURE_FAILURES, ...WRAPPER_DEBT], },), },),).toStrictEqual([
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
    //region The exemption list
    describe({
      name: 'LINT_EXEMPTIONS',
      children: [
        it({
          name: 'names the blocked family, with the records that decide it and what removes it',
          fn: async () => {
            expect(LINT_EXEMPTIONS.map(function codesOf(exemption,) {
              return exemption.codes;
            },),).toStrictEqual([
              ['rust/folder-uses-links', 'rust/max-lines'],
            ],);
            for (const exemption of LINT_EXEMPTIONS) {
              expect(exemption.codes.length,).toBeGreaterThan(0,);
              expect(exemption.records.length,).toBeGreaterThan(0,);
              expect(exemption.removeWhen,).not.toBe('',);
            }
            expect(LINT_EXEMPTIONS[0]?.records,).toContain(
              'package/git-policy/cli/doc/the-lint-debt-this-package-still-carries-2026-12-06-and-what-blocks-each-family.md',
            );
          },
        },),
      ],
    },),
    //endregion The exemption list
    //region The judgement
    describe({
      name: judgementOf.name,
      children: [
        it({
          name: 'passes a run whose every error finding is the exempted wrapper family, and counts what it absorbed',
          fn: async () => {
            /**
             The judgement of a run that printed the wrapper's debt only.
             */
            const judgement = judgementOf({
              linterStatus: FINDING_STATUS,
              findings: findingsOf({ text: printedOf({ lines: WRAPPER_DEBT, },), },),
            },);
            expect(judgement.status,).toBe(OK_STATUS,);
            expect(judgement.errorLines,).toStrictEqual([],);
            /**
             The whole message, one line per line the step says.
             */
            const said = joinedOf({ lines: judgement.lines, },);
            for (const exemption of LINT_EXEMPTIONS) expect(said,).toContain(`${exemption.name}: absorbed 2 finding(s)`,);
            expect(said,).toContain('passes',);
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
            expect(judgement.status,).toBe(FINDINGS_OUTSIDE_STATUS,);
            /**
             The failure line, which names the processing failure and the package it was reported at.
             */
            const failed = joinedOf({ lines: judgement.errorLines, },);
            expect(failed,).toContain('core/processing-failure',);
            expect(failed,).toContain('package/browser-selector/desktop-app/Cargo.toml',);
            expect(joinedOf({ lines: judgement.lines, },),).toContain('may be due for removal',);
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
            expect(judgement.status,).toBe(FINDINGS_OUTSIDE_STATUS,);
            /**
             The lines the step writes to standard error.
             */
            const failed = joinedOf({ lines: judgement.errorLines, },);
            expect(failed,).toContain('core/processing-failure',);
            expect(failed,).toContain('package/wg/cli-quicker-exempt/Cargo.toml',);
          },
        },),
        ...OTHER_PACKAGE_DEBT.map(function nearMissCase(line,) {
          /**
           The rule the finding carries, which is the only one this case may fail on.
           */
          const { code } = JSON.parse(line,) as { readonly code: string };
          return it({
            name: `fails a ${code} finding outside the git wrapper package, which no family covers`,
            fn: async () => {
              /**
               The judgement of a run whose one layout finding is another package's.
               */
              const judgement = judgementOf({
                linterStatus: FINDING_STATUS,
                findings: findingsOf({ text: line, },),
              },);
              expect(judgement.status,).toBe(FINDINGS_OUTSIDE_STATUS,);
              expect(joinedOf({ lines: judgement.lines, },),).toContain('may be due for removal',);
              expect(joinedOf({ lines: judgement.errorLines, },),).toContain(code,);
              expect(joinedOf({ lines: judgement.errorLines, },),).toContain(LINTER_FILE,);
            },
          },);
        },),
        it({
          name: 'fails a layout finding of a folder whose name merely starts the wrapper package\'s, so the slash ends the match',
          fn: async () => {
            /**
             The judgement of a run whose long file sits in `package/git-policy/cli.fuzz`, not the wrapper package.
             */
            const judgement = judgementOf({
              linterStatus: FINDING_STATUS,
              findings: findingsOf({
                text: findingLineOf({
                  code: 'rust/max-lines',
                  severity: 'error',
                  filename: 'package/git-policy/cli.fuzz/src/main.rs',
                  message: 'file has 320 code lines, limit is 300 (blank and comment lines excluded)',
                },),
              },),
            },);
            expect(judgement.status,).toBe(FINDINGS_OUTSIDE_STATUS,);
          },
        },),
        it({
          name: 'keeps a newline or a percent in a file name from breaking its own annotation line',
          fn: async () => {
            /**
             The judgement of a run whose one surrounded error carries a file name holding a line feed and a percent.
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
          name: 'fails a run carrying one error finding the exemptions do not cover beside the ones they do',
          fn: async () => {
            /**
             The judgement of a run whose wrapper debt is exempted and whose one other error is not.
             */
            const judgement = judgementOf({
              linterStatus: FINDING_STATUS,
              findings: findingsOf({ text: printedOf({ lines: [...WRAPPER_DEBT, OTHER_ERROR_FINDING], },), },),
            },);
            expect(judgement.status,).toBe(FINDINGS_OUTSIDE_STATUS,);
            expect(joinedOf({ lines: judgement.lines, },),).toContain('absorbed 2 finding(s)',);
            expect(joinedOf({ lines: judgement.errorLines, },),).toContain('1 error finding(s) are outside the exemptions',);
            expect(joinedOf({ lines: judgement.errorLines, },),).toContain('rust/require-rustdoc',);
          },
        },),
        it({
          name: 'passes a run of warnings alone, which no exemption has to answer',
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
                  message: 'rust/avoidable-closure skipped package/wg/cli-quicker-exempt: `cargo dylint` is not installed; run `pants --no-pantsd export-codegen //:chromapm.install`',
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
            expect(judgement.status,).toBe(FINDINGS_OUTSIDE_STATUS,);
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
          name: 'says what each exemption absorbed, its records and what removes it, whether or not it absorbed anything',
          fn: async () => {
            /**
             The judgement of a run that printed nothing at all.
             */
            const judgement = judgementOf({
              linterStatus: OK_STATUS,
              findings: [],
            },);
            /**
             The whole message, one line per line the step says.
             */
            const said = joinedOf({ lines: judgement.lines, },);
            for (const exemption of LINT_EXEMPTIONS) {
              expect(said,).toContain(exemption.name,);
              expect(said,).toContain(exemption.removeWhen,);
              for (const record of exemption.records) expect(said,).toContain(record,);
              expect(said,).toContain('may be due for removal',);
            }
          },
        },),
      ],
    },),
    //endregion The judgement
  ],
},);
