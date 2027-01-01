/**
 Selecting the files the lint check reads as static text: the repository pathspecs, the changed files of a range, and
 what a whole-tree lint covers.

 @module
 */

import { isCiPath, } from './ci-repository-paths.ts';
import { WHOLE_TREE_START, } from './ci-push-checks-types.ts';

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
 The files one commit range changed, of those the linter reads.

 A whole-tree range has no arm here on purpose: it builds no list at all, and what it covers is
 {@link staticCoverageOf}.

 @param since - the commit the range starts at

 @param cwd - the checkout

 @param run - what runs the `git` the selection reads

 @returns each repository-relative path, in the order Git listed them, without repeats

 @throws {@link LintSelectionError} When Git cannot list the files, because a lint that read nothing is not a lint

 @example
 ```ts
 await staticFilesOf({ since: '0123456789abcdef', cwd, run });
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
  return await listedFilesOf({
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
    run,
  },);
}

/**
 What the check's pathspecs name, and the two ways the linter's own walk over the checkout differs from that list.

 The walk reads what Git does not track, and skips what an ignore source matches, so the step says both counts instead of
 claiming the two selections are the same.
 */
export type StaticCoverage = {
  /**
   How many tracked files the pathspecs name.
   */
  readonly tracked: number;
  /**
   How many of those Git reports as matching an ignore source, which the linter's walk skips.
   */
  readonly ignoredTracked: number;
  /**
   How many files the pathspecs name that are untracked and not ignored, which the linter's walk reads too.
   */
  readonly untracked: number;
};

/**
 The static paths Git reports for the whole tree, split by how the linter's walk treats each group.
 */
export type StaticListing = {
  /**
   The tracked static files the pathspecs name.
   */
  readonly tracked: readonly string[];
  /**
   The tracked static files an ignore source matches, which a whole-checkout walk leaves out.
   */
  readonly ignoredTracked: readonly string[];
  /**
   The static files that are untracked and not ignored, which a whole-checkout walk reads and the pathspecs do not name.
   */
  readonly untracked: readonly string[];
};

/**
 Lists the static paths Git reports for the whole tree, split by how the linter's walk treats each group.

 @param cwd - the checkout

 @param run - what runs the `git` the listing reads

 @returns the tracked, ignored and untracked static paths

 @throws {@link LintSelectionError} When Git cannot answer, because a listing that read nothing is not a listing

 @example
 ```ts
 const listing = await staticListingOf({ cwd, run });
 ```
 */
export async function staticListingOf({
  cwd,
  run,
}: {
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<StaticListing> {
  /**
   The tracked static files the pathspecs name.
   */
  const tracked = await listedFilesOf({
    args: [
      'ls-files',
      '-z',
      '--',
      ...STATIC_PATHSPECS,
    ],
    cwd,
    run,
  },);
  /**
   The tracked static files an ignore source matches, which a whole-checkout walk leaves out.
   */
  const ignoredTracked = await listedFilesOf({
    args: [
      'ls-files',
      '-z',
      '-i',
      '-c',
      '--exclude-standard',
      '--',
      ...STATIC_PATHSPECS,
    ],
    cwd,
    run,
  },);
  /**
   The static files that are untracked and not ignored, which a whole-checkout walk reads and the pathspecs do not name.
   */
  const untracked = await listedFilesOf({
    args: [
      'ls-files',
      '-z',
      '--others',
      '--exclude-standard',
      '--',
      ...STATIC_PATHSPECS,
    ],
    cwd,
    run,
  },);
  return {
    tracked,
    ignoredTracked,
    untracked,
  };
}

/**
 Measures what the whole-tree lint covers beside what the check's pathspecs name.

 @param cwd - the checkout

 @param run - what runs the `git` the measurement reads

 @returns the pathspecs' own count and the two differences from a whole-checkout walk

 @throws {@link LintSelectionError} When Git cannot answer, because a coverage line that read nothing would claim one

 @example
 ```ts
 const coverage = await staticCoverageOf({ cwd, run });
 ```
 */
export async function staticCoverageOf({
  cwd,
  run,
}: {
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<StaticCoverage> {
  /**
   The listing Git returned for the whole tree.
   */
  const listing = await staticListingOf({
    cwd,
    run,
  },);
  return {
    tracked: listing.tracked
      .length,
    ignoredTracked: listing.ignoredTracked
      .length,
    untracked: listing.untracked
      .length,
  };
}

/**
 The paths one Git listing answers.

 @param args - the query, whose first word names the Git verb the failure line reports

 @param cwd - the checkout

 @param run - what runs the `git` the selection reads

 @returns each repository-relative path, in the order Git listed them, without repeats

 @throws {@link LintSelectionError} When Git cannot list the files, because a lint that read nothing is not a lint

 @example
 ```ts
 await listedFilesOf({ args: ['ls-files', '-z'], cwd, run });
 ```
 */
async function listedFilesOf({
  args,
  cwd,
  run,
}: {
  readonly args: readonly string[];
  readonly cwd: string;
  readonly run: GitRunner;
},): Promise<readonly string[]> {
  /**
   What Git answered.
   */
  const answer = await run({
    file: 'git',
    args,
    cwd,
  },);
  if (answer.status !== 0) {
    throw new LintSelectionError(
      `git ${args[0] ?? ''} ended with status ${String(answer.status,)}, so the lint would have read no file`,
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
    if ((path !== '') && isCiPath(path,)) seen.add(path,);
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
