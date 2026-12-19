/**
 What git says about the Markdown and Rust files a run's branch changed and about the files the worktree holds uncommitted changes
 to: the files the step after a run's unit ended is about, read from the branch's own commits against the commit it began at.

 @module
 */

import {
  failureOf,
  oneLineOf,
} from './one-line-of-a-programs-output.ts';
import type { GitRunner, } from './worktree-of-a-run.ts';

/**
 How many characters of a status record come before the path it names.
 */
const STATUS_PREFIX_CHARACTERS = 3;

/**
 The index of the second column of a status record, whose `R` or `C` names a rename or a copy.
 */
const STATUS_SECOND_COLUMN = 1;

/**
 What reading the branch's changed Markdown files gave.
 */
export type MarkdownFilesChanged =
  | {
    readonly listed: true;
    readonly paths: readonly string[];
  }
    | {
      readonly listed: false;
      readonly problem: string;
    };

/**
 What reading the worktree's uncommitted paths gave.
 */
export type UncommittedPaths =
  | {
    readonly listed: true;
    readonly paths: ReadonlySet<string>;
  }
    | {
      readonly listed: false;
      readonly problem: string;
    };

/**
 What finding the commit where a branch began gave.
 */
type BranchStart =
  | {
    readonly found: true;
    readonly commit: string;
  }
    | {
      readonly found: false;
      readonly problem: string;
    };

/**
 Says whether a path is a file whose line breaks the linter checks.

 The linter runs `markdown/semantic-line-breaks` over Markdown and MDX files and over the doc comments of Rust files, which it
 extracts as virtual Markdown files. A GitHub Actions workflow or action file is linted for shell rules alone, so its line breaks
 are not checked.

 @param path - the file's path relative to the worktree
 

 @returns whether its name ends in `.md`, `.mdx` or `.rs`
 

 @example
 ```ts
 const checked = isFileTheLinterChecksForLineBreaks('src/lib.rs'); // true
 ```
 */
function isFileTheLinterChecksForLineBreaks(path: string,): boolean {
  return path.endsWith('.md',)
    || path.endsWith('.mdx',)
    || path.endsWith('.rs',);
}

/**
 Finds the commit where the run's branch began, the merge base of its base and its HEAD.

 @param git - how one git question is asked

 @param worktree - the worktree the run worked in

 @param base - the commit or branch the run's branch began at
 

 @returns the commit's id, or why it could not be read
 

 @example
 ```ts
 const start = await branchStartOf({ git, worktree: '/repo/.claude/worktrees/pi-a', base: 'main', });
 ```
 */
async function branchStartOf({
  git,
  worktree,
  base,
}: {
  readonly git: GitRunner;
  readonly worktree: string;
  readonly base: string;
},): Promise<BranchStart> {
  /**
   What git answered about the branch's start.
   */
  const answered = await git({
    folder: worktree,
    words: [
      'merge-base',
      base,
      'HEAD',
    ],
  },);
  if (answered.status !== 0) {
    return {
      found: false,
      problem: `git merge-base ${base} HEAD answered status ${String(answered.status,)}: ${failureOf({ answered, },)}`,
    };
  }
  /**
   The commit the branch began at.
   */
  const commit = oneLineOf({ text: answered.stdout, },);
  return (commit === '')
    ? {
      found: false,
      problem: `git merge-base ${base} HEAD named no commit`,
    }
    : {
      found: true,
      commit,
    };
}

/**
 Lists the Markdown, MDX and Rust files the branch changed among its own commits, against the commit it began at, which are the
 files whose line breaks the linter checks.

 @param git - how one git question is asked

 @param worktree - the worktree the run worked in

 @param base - the commit or branch the run's branch began at
 

 @returns the files' paths relative to the worktree, or why they could not be listed
 

 @example
 ```ts
 const files = await markdownFilesTheBranchChangedIn({ git, worktree: '/repo/.claude/worktrees/pi-a', base: 'main', });
 ```
 */
export async function markdownFilesTheBranchChangedIn({
  git,
  worktree,
  base,
}: {
  readonly git: GitRunner;
  readonly worktree: string;
  readonly base: string;
},): Promise<MarkdownFilesChanged> {
  /**
   Where the branch began.
   */
  const start = await branchStartOf({
    git,
    worktree,
    base,
  },);
  if (!start.found) {
    return {
      listed: false,
      problem: start.problem,
    };
  }
  /**
   What git answered about the paths the branch's commits changed.
   */
  const answered = await git({
    folder: worktree,
    words: [
      'diff',
      '--name-only',
      '--diff-filter=ACMR',
      '-z',
      `${start.commit}...HEAD`,
    ],
  },);
  if (answered.status !== 0) {
    return {
      listed: false,
      problem: `git diff answered status ${String(answered.status,)}: ${failureOf({ answered, },)}`,
    };
  }
  return {
    listed: true,
    paths: answered.stdout
      .split('\0',)
      .filter(function isAPath(path,) {
        return path !== '';
      },)
      .filter(isFileTheLinterChecksForLineBreaks,),
  };
}

/**
 Reads the paths the worktree holds changes to that no commit covers, staged, unstaged and untracked alike.

 @param git - how one git question is asked

 @param worktree - the worktree the run worked in
 

 @returns the paths, or why git could not list them
 

 @example
 ```ts
 const dirty = await uncommittedPathsIn({ git, worktree: '/repo/.claude/worktrees/pi-a', });
 ```
 */
export async function uncommittedPathsIn({
  git,
  worktree,
}: {
  readonly git: GitRunner;
  readonly worktree: string;
},): Promise<UncommittedPaths> {
  /**
   What git answered about the worktree's files.
   */
  const answered = await git({
    folder: worktree,
    words: [
      '--no-optional-locks',
      'status',
      '--porcelain=v1',
      '-z',
      '--untracked-files=normal',
    ],
  },);
  if (answered.status !== 0) {
    return {
      listed: false,
      problem: `git status answered status ${String(answered.status,)}: ${failureOf({ answered, },)}`,
    };
  }
  /**
   The records git printed, one per entry of the status output.
   */
  const records = answered.stdout
    .split('\0',);
  /**
   Every path a status record names.
   */
  const paths: Set<string> = new Set<string>();
  for (let index = 0; index < records.length; index += 1) {
    /**
     One record of git's status output.
     */
    const record = records[index] ?? '';
    if (record.length <= STATUS_PREFIX_CHARACTERS) {
      continue;
    }
    paths.add(record.slice(STATUS_PREFIX_CHARACTERS,),);
    /**
     Whether the record names a rename or a copy, whose next record is the path it came from.
     */
    const renamed = record.startsWith('R',)
      || record.startsWith('C',)
      || record.startsWith(
        'R',
        STATUS_SECOND_COLUMN,
      )
      || record.startsWith(
        'C',
        STATUS_SECOND_COLUMN,
      );
    if (renamed) {
      /**
       The path the rename or copy came from, which holds uncommitted changes too.
       */
      const cameFrom = records[index + 1];
      if (cameFrom !== undefined) {
        paths.add(cameFrom,);
        index += 1;
      }
    }
  }
  return {
    listed: true,
    paths,
  };
}
