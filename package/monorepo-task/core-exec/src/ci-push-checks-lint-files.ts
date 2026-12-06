/**
 The lint check of `.github/workflows/push-checks.yml`: the repository linter over the files of the check's range that the
 linter reads as static text, which are the Markdown, Rust and workflow files.

 The replaced `advisory-core.yml` selected those files in a step of shell whose pathspec words could be read back out of
 the workflow. This program holds the same selection, in one place a case can drive, because a new workflow file's step
 budget is two code lines and no shell construct.

 The range comes from the plan, which gives it as a commit or as `whole-tree`: a commit diffs from itself to the head, and
 `whole-tree` reads every tracked static file, which is what a manual dispatch and the daily run ask for.

 The entry beside this module, `ci-push-checks-lint-changed.ts`, reads the plan's `SINCE` value and turns the selection's
 status into the step's. Nothing here reads the environment, so a case drives the selection and the linter call itself.

 @module
 */

import { runProgram, say } from './github-actions-step-support.ts';
import { WHOLE_TREE_START } from './ci-push-checks-types.ts';

//region The files the linter reads as static text

/**
 The path patterns the linter's own configuration covers, as Git pathspecs.

 A workflow or composite action that changes is linted here, so a step that breaks a `shell/` rule fails the pull request
 that writes it instead of `main` (issue 6706: the wrapper's release smoke step held a third pipe for three days that way).

 Git matches a pathspec holding a wildcard against the whole path, with `*` crossing folder separators, so each of these
 reads its files at any depth; the bare wildcards are what the replaced step itself spelled.
 */
export const STATIC_PATHSPECS: readonly string[] = [
  '*.md',
  '*.mdx',
  '*.rs',
  '.github/workflows/*.yml',
  '.github/workflows/*.yaml',
  '.github/actions/**/action.yml',
  '.github/actions/**/action.yaml',
];

//endregion The files the linter reads as static text

//region Selecting the files

/**
 What one program the selection runs answered.
 */
export type GitAnswer = {
  /**
   The exit status the program ended with.
   */
  readonly status: number;
  /**
   Its standard output, which the file list is read out of.
   */
  readonly stdout: string;
};

/**
 Runs one program for the selection.

 Injection is how the tests reach the selection without a checkout: a stand-in answers instead of `git`.
 */
export type GitRunner = (request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
}) => Promise<GitAnswer>;

/**
 The files the linter must read for one range.

 @param since - a commit the range starts at, or {@link WHOLE_TREE_START}

 @param cwd - the checkout

 @param run - what runs the `git` the selection reads

 @returns each repository-relative path, in the order Git listed them, without repeats

 @throws {@link LintSelectionError} When Git cannot list the files, because a lint that read nothing is not a lint

 @example
 ```ts
 await staticFilesOf({ since: 'whole-tree', cwd, run });
 ```
 */
export async function staticFilesOf({
  since,
  cwd,
  run,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<readonly string[]> {
  /**
   The comparison each arm asks Git for: a diff from the range's start, or every tracked file.
   */
  const request = since === WHOLE_TREE_START
    ? {
      file: 'git',
      args: [
        'ls-files',
        '-z',
        '--',
        ...STATIC_PATHSPECS,
      ],
      cwd,
    }
    : {
      file: 'git',
      args: [
        'diff',
        '--name-only',
        '--no-renames',
        '--diff-filter=ACMRT',
        '-z',
        since,
        'HEAD',
        '--',
        ...STATIC_PATHSPECS,
      ],
      cwd,
    };
  /**
   What Git answered.
   */
  const answer = await run(request,);
  if (answer.status !== 0) {
    throw new LintSelectionError(
      `git ${request.args[0] ?? ''} ended with status ${String(answer.status,)}, so the lint would have read no file`,
    );
  }
  return listedPathsOf({ text: answer.stdout, },);
}

/**
 The paths one NUL-terminated Git listing holds.

 @param text - Git's standard output

 @returns each path, without repeats and without empty entries

 @example
 ```ts
 listedPathsOf({ text: 'a.md\0b.rs\0' }); // ['a.md', 'b.rs']
 ```
 */
export function listedPathsOf({ text, }: { readonly text: string; },): readonly string[] {
  /**
   The paths seen so far, in the order Git listed them.
   */
  const seen = new Set<string>();
  for (const path of text.split('\0',)) {
    if (path !== '') seen.add(path,);
  }
  return [...seen,];
}

/**
 Git could not list the files of the range, so there is nothing to lint and nothing to claim.

 The check fails rather than reporting a clean lint of no files: a selection that read nothing proves nothing.
 */
export class LintSelectionError extends Error {
  /**
   Creates the failure.

   @param message - What was asked and what answered
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'LintSelectionError';
  }
}

//endregion Selecting the files

//region The step

/**
 Runs one program whose standard output this check reads.

 Injection is how the tests reach the linter call without a task runner: a stand-in answers instead of `task-run`.
 */
export type LintRunner = (request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
}) => Promise<GitAnswer>;

/**
 Runs the linter over the files of this check's range.

 @param since - the plan's own range value for this check

 @param cwd - the checkout

 @param runGit - what runs the `git` the selection reads; a caller may give its own

 @param runLinter - what runs the linter; a caller may give its own

 @returns 0 when every selected file passed, or the linter's own status

 @example
 ```ts
 const status = await lintChangedFiles({ since: 'whole-tree', cwd: process.cwd(), runGit, runLinter });
 ```
 */
export async function lintChangedFiles({
  since,
  cwd,
  runGit = capturedProgram,
  runLinter = lintedProgram,
}: {
  readonly since: string;
  readonly cwd: string;
  readonly runGit?: GitRunner;
  readonly runLinter?: LintRunner;
},): Promise<number> {
  /**
   The files of the range the linter reads.
   */
  const files = await staticFilesOf({
    since,
    cwd,
    run: runGit,
  },);
  if (files.length === 0) {
    say('No changed static files',);
    return 0;
  }
  say(`Linting ${String(files.length,)} changed file(s)`,);
  /**
   What the linter left.
   */
  const outcome = await runLinter({
    file: 'task-run',
    args: [
      'lint:monochromatic-lint',
      '--',
      ...files,
    ],
    cwd,
  },);
  return outcome.status;
}

/**
 Runs one program with its standard output kept, which is how the `Git` reads answer.

 @param request - the program, its arguments and the checkout

 @returns its status and its standard output

 @example
 ```ts
 await capturedProgram({ file: 'git', args: ['ls-files'], cwd });
 ```
 */
async function capturedProgram(request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<GitAnswer> {
  return await runProgram({
    ...request,
    captureStdout: true,
  },);
}

/**
 Runs the linter with its own output shared with the step.

 @param request - the program, its arguments and the checkout

 @returns its status, and no captured standard output

 @example
 ```ts
 await lintedProgram({ file: 'task-run', args: ['lint:monochromatic-lint', '--', file], cwd });
 ```
 */
async function lintedProgram(request: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
},): Promise<GitAnswer> {
  /**
   What the linter left.
   */
  const outcome = await runProgram({
    ...request,
    captureStdout: false,
  },);
  return {
    status: outcome.status,
    stdout: outcome.stdout,
  };
}
