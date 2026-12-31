/**
 The lint check's file selection, which replaced the `Static changed paths` shell step of `advisory-core.yml`.

 That step named only `*.md`, `*.mdx` and `*.rs`, so a workflow file that changed was never linted where changes are
 checked and a step breaking a `shell/` rule was reported only on `main`, after the merge (issue 6706). The selection and
 its pathspec words moved into a tested program, and what is checked here is the Git command it builds for each range, the
 paths it takes out of the answer, and what it does when Git cannot list anything.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ARGUMENT_LIST_REFUSED,
  lintChangedFiles,
  listedPathsOf,
  LintSelectionError,
  LintOutputError,
  refusedArgumentListLineOf,
  STATIC_PATHSPECS,
  staticCoverageOf,
  staticFilesOf,
  WHOLE_TREE_LINE,
  wholeTreeLinesOf,
  type GitAnswer,
  type GitRunner,
} from '../dist/final/node/ci-push-checks-testing.mjs';
import { GAME_FILES_GLOB, } from '../dist/final/node/ci-push-checks-ignored-range-testing.mjs';
import {
  CLOSURE_FAILURES,
  OTHER_ERROR_FINDING,
  printedOf,
  WRAPPER_FILE,
  WRAPPER_LAYOUT_FINDINGS,
} from './ci-push-checks-lint-fixture.ts';

//region The words the fixtures use

/**
 Arguments of a whole-tree lint: no path, and the games left out as GitHub's checkout leaves them out.
 */
const WALK_WITHOUT_GAMES: readonly string[] = ['--ignore-pattern', GAME_FILES_GLOB,];

/**
 A commit name the fixtures compare against.
 */
const SINCE_COMMIT = 'a'.repeat(40,);

/**
 The status a program ends with when it carried its work through.
 */
const OK_STATUS = 0;

/**
 The status `git` ends with when it refuses the comparison.
 */
const FAILED_STATUS = 128;

/**
 The status a linter ends with when a package could not be checked, which is what one processing failure answers.
 */
const LINT_FAILURE_STATUS = 2;

/**
 The status a linter ends with when it printed error findings and no processing failure, which is also the status the
 step answers for any error finding.
 */
const LINT_ERROR_FINDING_STATUS = 1;

/**
 The status a program the shell cannot find ends with.
 */
const COMMAND_NOT_FOUND_STATUS = 127;

//endregion The words the fixtures use

//region Reading what the selection asked Git

/**
 One request the selection made, with the words it asked for.
 */
type RecordedRequest = {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
};

/**
 A stand-in Git that answers one fixed listing and records what it was asked.

 @param listing - the NUL-terminated listing it answers with

 @param status - the status it ends with

 @returns the runner and the requests it recorded

 @example
 ```ts
 const { run, requests } = recordingGit({ listing: 'a.md\0', status: 0 });
 ```
 */
function recordingGit({
  listing,
  status = OK_STATUS,
}: {
  readonly listing: string;
  readonly status?: number;
},): {
  readonly run: GitRunner;
  readonly requests: RecordedRequest[]
} {
  /**
   What the selection asked for, in the order it asked.
   */
  const requests: RecordedRequest[] = [];
  return {
    requests,
    run: async function answer(request: RecordedRequest,): Promise<GitAnswer> {
      requests.push(request,);
      return {
        status,
        stdout: status === OK_STATUS ? listing : '',
      };
    },
  };
}

/**
 A stand-in Git that answers one listing per request, in the order it is asked.

 The whole-tree arm asks Git three questions, so a fixture with one answer cannot say what it asked.

 @param listings - the NUL-terminated listings, one per request, the last one repeated

 @returns the runner and the requests it recorded

 @example
 ```ts
 const { run } = sequenceGit({ listings: ['a.md\0', '', ''] });
 ```
 */
function sequenceGit({ listings, }: { readonly listings: readonly string[]; },): {
  readonly run: GitRunner;
  readonly requests: RecordedRequest[]
} {
  /**
   What the selection asked for, in the order it asked.
   */
  const requests: RecordedRequest[] = [];
  return {
    requests,
    run: async function answer(request: RecordedRequest,): Promise<GitAnswer> {
      requests.push(request,);
      /**
       The listing for this request, or the last one once the answers run out.
       */
      const listing = listings[Math.min(
        requests.length - 1,
        listings.length - 1,
      )] ?? '';
      return {
        status: OK_STATUS,
        stdout: listing,
      };
    },
  };
}

//endregion Reading what the selection asked Git

await describe({
  name: 'the lint check\'s file selection',
  children: [
    //region The pathspecs
    describe({
      name: 'STATIC_PATHSPECS',
      children: [
        it({
          name: 'names the Markdown, Rust and workflow files the linter reads, and the composite actions beside them',
          fn: async () => {
            expect(STATIC_PATHSPECS,).toContain('*.md',);
            expect(STATIC_PATHSPECS,).toContain('*.mdx',);
            expect(STATIC_PATHSPECS,).toContain('*.rs',);
            expect(STATIC_PATHSPECS,).toContain('.github/workflows/*.yml',);
            expect(STATIC_PATHSPECS,).toContain('.github/workflows/*.yaml',);
            expect(STATIC_PATHSPECS,).toContain('.github/actions/**/action.yml',);
            expect(STATIC_PATHSPECS,).toContain('.github/actions/**/action.yaml',);
          },
        },),
      ],
    },),
    //endregion The pathspecs
    //region The range
    describe({
      name: staticFilesOf.name,
      children: [
        it({
          name: 'diffs from the range\'s commit to the head over the static pathspecs, when the check chooser gave a commit',
          fn: async () => {
            /**
             The stand-in Git and what it was asked.
             */
            const { run, requests } = recordingGit({ listing: 'doc/a.md\0src/b.rs\0', },);
            /**
             The files the selection answered.
             */
            const files = await staticFilesOf({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              run,
            },);
            expect(files,).toStrictEqual(['doc/a.md', 'src/b.rs',],);
            expect(requests.length,).toBe(1,);
            expect(requests[0]?.file,).toBe('git',);
            expect(requests[0]?.args,).toStrictEqual([
              'diff',
              '--name-only',
              '--no-renames',
              '--diff-filter=ACMRT',
              '-z',
              SINCE_COMMIT,
              'HEAD',
              '--',
              ...STATIC_PATHSPECS,
            ],);
            expect(requests[0]?.cwd,).toBe('/checkout',);
          },
        },),
        it({
          name: 'fails rather than reporting a clean lint of no files when Git cannot list the range',
          fn: async () => {
            /**
             What the selection threw.
             */
            let caught: unknown;
            try {
              await staticFilesOf({
                since: SINCE_COMMIT,
                cwd: '/checkout',
                run: recordingGit({
                  listing: '',
                  status: FAILED_STATUS,
                },).run,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(LintSelectionError,);
            expect((caught as Error).message,).toContain(String(FAILED_STATUS,),);
          },
        },),
      ],
    },),
    //endregion The range
    //region The whole tree's coverage
    describe({
      name: staticCoverageOf.name,
      children: [
        it({
          name: 'asks Git what the pathspecs name, what an ignore source hides, and what is untracked, and counts each',
          fn: async () => {
            /**
             The stand-in Git, answering a tracked list, one ignored tracked file and two untracked files.
             */
            const { run, requests } = sequenceGit({
              listings: ['doc/a.md\0src/b.rs\0.github/workflows/ci.yml\0', 'package-paused/a.md\0', 'new.md\0draft.mdx\0',],
            },);
            expect(await staticCoverageOf({
              cwd: '/checkout',
              run,
            },),).toStrictEqual({
              tracked: 3,
              ignoredTracked: 1,
              untracked: 2,
            },);
            expect(requests.map(function argsOf(request,) {
              return request.args;
            },),).toStrictEqual([
              [
                'ls-files',
                '-z',
                '--',
                ...STATIC_PATHSPECS,
              ],
              [
                'ls-files',
                '-z',
                '-i',
                '-c',
                '--exclude-standard',
                '--',
                ...STATIC_PATHSPECS,
              ],
              [
                'ls-files',
                '-z',
                '--others',
                '--exclude-standard',
                '--',
                ...STATIC_PATHSPECS,
              ],
            ],);
          },
        },),
        it({
          name: 'fails rather than claiming coverage when Git cannot answer',
          fn: async () => {
            /**
             What the measurement threw.
             */
            let caught: unknown;
            try {
              await staticCoverageOf({
                cwd: '/checkout',
                run: recordingGit({
                  listing: '',
                  status: FAILED_STATUS,
                },).run,
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(LintSelectionError,);
          },
        },),
      ],
    },),
    //endregion The whole tree's coverage
    //region The listing
    describe({
      name: listedPathsOf.name,
      children: [
        it({
          name: 'reads one path per NUL, keeps the first of a repeat and drops the empty tail a listing ends with',
          fn: async () => {
            expect(listedPathsOf({ text: 'a.md\0b.rs\0a.md\0\0', },),).toStrictEqual(['a.md', 'b.rs',],);
            expect(listedPathsOf({ text: '', },),).toStrictEqual([],);
          },
        },),
      ],
    },),
    //endregion The listing
    //region The linter call
    describe({
      name: lintChangedFiles.name,
      children: [
        it({
          name: 'lints the selected files of a short range and reports a clean range without starting the linter',
          fn: async () => {
            /**
             What the linter stand-in was asked, or nothing when it was never started.
             */
            const linted: RecordedRequest[] = [];
            /**
             The status the lint answered for a range of two files, whose linter printed one error finding.
             */
            const found = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit: recordingGit({ listing: 'a.md\0b.rs\0', },).run,
              runLinter: async function lint(request,) {
                linted.push(request,);
                return {
                  status: LINT_ERROR_FINDING_STATUS,
                  stdout: printedOf({ lines: [OTHER_ERROR_FINDING], },),
                };
              },
            },);
            expect(found,).toBe(LINT_ERROR_FINDING_STATUS,);
            expect(linted[0]?.file,).toBe('monochromatic-lint',);
            expect(linted[0]?.args,).toStrictEqual([
              'a.md',
              'b.rs',
            ],);
            /**
             What the linter was asked for a range with no file in it, which must start nothing.
             */
            const empty = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit: recordingGit({ listing: '', },).run,
              runLinter: async function never(request,) {
                linted.push(request,);
                return {
                  status: OK_STATUS,
                  stdout: '',
                };
              },
            },);
            expect(empty,).toBe(OK_STATUS,);
            expect(linted.length,).toBe(1,);
          },
        },),
        it({
          name: 'lints the whole tree with no path argument when the plan\'s range is the whole tree',
          fn: async () => {
            /**
             What the linter stand-in was asked.
             */
            const linted: RecordedRequest[] = [];
            /**
             The stand-in Git, which answers the tracked list and then the two coverage questions.
             */
            const { run, requests } = sequenceGit({ listings: ['doc/a.md\0src/b.rs\0', '', '',], },);
            /**
             The status the lint answered.
             */
            const status = await lintChangedFiles({
              since: 'whole-tree',
              cwd: '/checkout',
              runGit: run,
              runLinter: async function lint(request,) {
                linted.push(request,);
                return {
                  status: OK_STATUS,
                  stdout: '',
                };
              },
            },);
            expect(status,).toBe(OK_STATUS,);
            expect(requests.length,).toBe(3,);
            expect(linted.length,).toBe(1,);
            expect(linted[0]?.file,).toBe('monochromatic-lint',);
            expect(linted[0]?.args,).toStrictEqual(WALK_WITHOUT_GAMES,);
          },
        },),
        it({
          name: 'lints the whole tree when the kernel refuses the changed files\' argument list, so every file it names is still linted',
          fn: async () => {
            /**
             What the linter stand-in was asked.
             */
            const linted: RecordedRequest[] = [];
            /**
             The stand-in Git, which answers that the range changed nothing about the linter, then the diff and then the
             whole-tree arm's own questions.
             */
            const { run } = sequenceGit({ listings: ['', 'a.md\0b.rs\0', '', '',], },);
            /**
             The status the lint answered.
             */
            const status = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit: run,
              runLinter: async function lint(request,) {
                linted.push(request,);
                if (linted.length === 1)
                  return {
                    status: COMMAND_NOT_FOUND_STATUS,
                    stdout: '',
                    startErrorCode: ARGUMENT_LIST_REFUSED,
                  };
                return {
                  status: LINT_ERROR_FINDING_STATUS,
                  stdout: printedOf({ lines: [OTHER_ERROR_FINDING], },),
                };
              },
            },);
            expect(status,).toBe(LINT_ERROR_FINDING_STATUS,);
            expect(linted.length,).toBe(2,);
            expect(linted[0]?.args,).toStrictEqual([
              'a.md',
              'b.rs',
            ],);
            expect(linted[1]?.args,).toStrictEqual(WALK_WITHOUT_GAMES,);
          },
        },),
        it({
          name: 'ends with the program\'s own status when the linter cannot be started for another reason',
          fn: async () => {
            /**
             What the linter stand-in was asked.
             */
            const linted: RecordedRequest[] = [];
            /**
             The status the lint answered.
             */
            const status = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit: recordingGit({ listing: 'a.md\0', },).run,
              runLinter: async function lint(request,) {
                linted.push(request,);
                return {
                  status: COMMAND_NOT_FOUND_STATUS,
                  stdout: '',
                  startErrorCode: 'ENOENT',
                };
              },
            },);
            expect(status,).toBe(COMMAND_NOT_FOUND_STATUS,);
            expect(linted.length,).toBe(1,);
          },
        },),
        //region Every error finding fails
        it({
          name: 'fails when the linter prints the git wrapper\'s layout findings, and the error line names them',
          fn: async (context,) => {
            /**
             What the step wrote to standard error, which is where its failure line goes.
             */
            const errors = context.sinon
              .stub(process.stderr, 'write',)
              .returns(true,);
            // The progress lines go to standard output, which no case reads here.
            context.sinon.stub(process.stdout, 'write',)
              .returns(true,);
            /**
             The status the step answers for a run that printed the wrapper's layout findings only.
             */
            const status = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit: recordingGit({ listing: 'a.rs\0doc/a.md\0', },).run,
              runLinter: async function lint() {
                return {
                  status: LINT_ERROR_FINDING_STATUS,
                  stdout: printedOf({ lines: WRAPPER_LAYOUT_FINDINGS, },),
                };
              },
            },);
            expect(status,).toBe(LINT_ERROR_FINDING_STATUS,);
            expect(errors,).toHaveBeenCalledWith(expect.stringContaining(`rust/folder-uses-links ${WRAPPER_FILE}`),);
            expect(errors,).toHaveBeenCalledWith(expect.stringContaining(`rust/max-lines ${WRAPPER_FILE}`),);
          },
        },),
        it({
          name: 'fails a run in which the closure rule could not check its packages',
          fn: async () => {
            /**
             The status the step answers for a run whose only error findings are the closure rule's processing failures.
             */
            const status = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit: recordingGit({ listing: 'a.rs\0doc/a.md\0', },).run,
              runLinter: async function lint() {
                return {
                  status: LINT_FAILURE_STATUS,
                  stdout: printedOf({ lines: CLOSURE_FAILURES, },),
                };
              },
            },);
            expect(status,).toBe(LINT_ERROR_FINDING_STATUS,);
          },
        },),
        it({
          name: 'fails a whole-tree run whose error findings are the git wrapper\'s layout findings',
          fn: async () => {
            /**
             The stand-in Git, which answers the tracked list and then the two coverage questions.
             */
            const { run } = sequenceGit({ listings: ['doc/a.md\0src/b.rs\0', '', '',], },);
            /**
             The status the step answers.
             */
            const status = await lintChangedFiles({
              since: 'whole-tree',
              cwd: '/checkout',
              runGit: run,
              runLinter: async function lint() {
                return {
                  status: LINT_ERROR_FINDING_STATUS,
                  stdout: printedOf({ lines: WRAPPER_LAYOUT_FINDINGS, },),
                };
              },
            },);
            expect(status,).toBe(LINT_ERROR_FINDING_STATUS,);
          },
        },),
        it({
          name: 'fails when the git wrapper\'s findings stand beside another error finding',
          fn: async () => {
            /**
             The status the step answers for a run with the wrapper's two layout findings and one other error.
             */
            const status = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit: recordingGit({ listing: 'a.rs\0', },).run,
              runLinter: async function lint() {
                return {
                  status: LINT_ERROR_FINDING_STATUS,
                  stdout: printedOf({ lines: [...WRAPPER_LAYOUT_FINDINGS, OTHER_ERROR_FINDING], },),
                };
              },
            },);
            expect(status,).toBe(LINT_ERROR_FINDING_STATUS,);
          },
        },),
        it({
          name: 'fails rather than passing a run whose linter output it cannot read as findings',
          fn: async () => {
            /**
             What the step threw.
             */
            let caught: unknown;
            try {
              await lintChangedFiles({
                since: SINCE_COMMIT,
                cwd: '/checkout',
                runGit: recordingGit({ listing: 'a.rs\0', },).run,
                runLinter: async function lint() {
                  return {
                    status: OK_STATUS,
                    stdout: 'error: could not compile\n',
                  };
                },
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(LintOutputError,);
            expect((caught as Error).message,).toContain('not JSON',);
          },
        },),
        //endregion Every error finding fails
      ],
    },),
    //endregion The linter call
    //region The lines the step says
    describe({
      name: wholeTreeLinesOf.name,
      children: [
        it({
          name: 'says a whole-tree lint hands the linter no path, and names what the pathspecs cover',
          fn: async () => {
            expect(wholeTreeLinesOf({
              coverage: {
                tracked: 11_914,
                ignoredTracked: 0,
                untracked: 0,
              },
            },),).toStrictEqual([
              WHOLE_TREE_LINE,
              "The check's pathspecs name 11914 tracked static file(s)",
            ],);
          },
        },),
        it({
          name: 'names the tracked files an ignore source hides and the untracked files the walk reads too',
          fn: async () => {
            expect(wholeTreeLinesOf({
              coverage: {
                tracked: 11_914,
                ignoredTracked: 67,
                untracked: 3,
              },
            },),).toStrictEqual([
              WHOLE_TREE_LINE,
              "The check's pathspecs name 11914 tracked static file(s)",
              "67 of them match an ignore source, so the linter's walk skips them",
              "3 static file(s) are untracked and not ignored, so the linter's walk reads them too",
            ],);
          },
        },),
      ],
    },),
    describe({
      name: refusedArgumentListLineOf.name,
      children: [
        it({
          name: 'names the kernel\'s refusal, the count it refused, and the whole tree that covers it',
          fn: async () => {
            expect(refusedArgumentListLineOf({ count: 11_914, },),).toContain('11914',);
            expect(refusedArgumentListLineOf({ count: 11_914, },),).toContain(ARGUMENT_LIST_REFUSED,);
            expect(refusedArgumentListLineOf({ count: 11_914, },),).toContain('lints the whole tree',);
          },
        },),
      ],
    },),
    //endregion The lines the step says
  ],
},);
