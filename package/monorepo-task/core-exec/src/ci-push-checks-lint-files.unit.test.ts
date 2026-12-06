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
  lintChangedFiles,
  listedPathsOf,
  LintSelectionError,
  STATIC_PATHSPECS,
  staticFilesOf,
  type GitAnswer,
  type GitRunner,
} from '../dist/final/node/ci-push-checks-testing.mjs';

//region The words the fixtures use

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
 The status a linter ends with when it finds something.
 */
const LINT_FAILURE_STATUS = 2;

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
      name: 'staticFilesOf',
      children: [
        it({
          name: 'diffs from the range\'s commit to the head over the static pathspecs, when the plan gave a commit',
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
          name: 'lists every tracked static file when the plan\'s range is the whole tree',
          fn: async () => {
            /**
             The stand-in Git and what it was asked.
             */
            const { run, requests } = recordingGit({ listing: '', },);
            expect(await staticFilesOf({
              since: 'whole-tree',
              cwd: '/checkout',
              run,
            },),).toStrictEqual([],);
            expect(requests[0]?.args,).toStrictEqual([
              'ls-files',
              '-z',
              '--',
              ...STATIC_PATHSPECS,
            ],);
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
    //region The listing
    describe({
      name: 'listedPathsOf',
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
      name: 'lintChangedFiles',
      children: [
        it({
          name: 'lints the selected files through the root task, and reports a clean range without starting the linter',
          fn: async () => {
            /**
             What the linter stand-in was asked, or nothing when it was never started.
             */
            const linted: RecordedRequest[] = [];
            /**
             The status the lint answered for a range of two files.
             */
            const found = await lintChangedFiles({
              since: SINCE_COMMIT,
              cwd: '/checkout',
              runGit: recordingGit({ listing: 'a.md\0b.rs\0', },).run,
              runLinter: async function lint(request,) {
                linted.push(request,);
                return {
                  status: LINT_FAILURE_STATUS,
                  stdout: 'A finding',
                };
              },
            },);
            expect(found,).toBe(LINT_FAILURE_STATUS,);
            expect(linted[0]?.file,).toBe('task-run',);
            expect(linted[0]?.args,).toStrictEqual([
              'lint:monochromatic-lint',
              '--',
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
      ],
    },),
    //endregion The linter call
  ],
},);
