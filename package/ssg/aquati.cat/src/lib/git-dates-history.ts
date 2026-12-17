/**
 Local git history lookups for post content-changing commits.
 
 @module
 */

import { resolve, } from 'node:path';

import { runGit, } from './git-dates-command.ts';

//region Local git lookups

/**
 Index `String.prototype.indexOf` reports when the searched text is absent.
 */
const NOT_FOUND_INDEX = -1;

/**
 One commit that changed a file's content: its full hash and its author date.
 
 The hash is what the skip list names, and the author date is what a post shows,
 so both travel together from the one `git log` query.
 */
export type CommitAuthorDate = {
  /**
   Full 40-hex commit hash, as `git rev-parse` writes it.
   */
  readonly hash: string;
  /**
   ISO-8601 author date with its offset, as `git log --format=%aI` writes it.
   */
  readonly authorDate: string;
};

/**
 Splits one `git log --format='%H %aI'` line into its hash and author date.
 
 Split once on the first space rather than on every space, because an ISO-8601
 author date carries a space nowhere but the hash's separator, and a hash is
 never the part a reader should have to guess.
 
 @param line - one line of that format's output, the hash first
 
 @returns the line's commit hash and its ISO-8601 author date
 
 @throws when the line holds no space, so nothing separates a hash from a date
 
 @example
 ```ts
 splitCommitAuthorDate('616bd6a8d521194264147c5148264c26516a9f41 2025-02-02T17:32:03-05:00');
 // { hash: '616bd6a8d5...', authorDate: '2025-02-02T17:32:03-05:00' }
 ```
 */
export function splitCommitAuthorDate(line: string,): CommitAuthorDate {
  /**
   Index of the space between the hash and the author date, the only space the
   format writes.
   */
  const separator = line.indexOf(' ',);
  if (separator === NOT_FOUND_INDEX) {
    throw new Error(
      `git log printed a line with no author date after the commit hash: ${
        JSON.stringify(line,)
      }`,
    );
  }
  return {
    hash: line.slice(
      0,
      separator,
    ),
    authorDate: line.slice(separator + 1,),
  };
}

/**
 Runs `git log --follow --diff-filter=AM` and returns each commit that changed
 the file's content, with its author date, newest first.
 
 `--follow` traces the file across renames so a post that moved directories
 still reports its original first-commit date, and `--diff-filter=AM` keeps only
 the commits that added or modified a path, so the commit that only moved the
 file is not a date of its own. A commit that both moved the file and changed it
 scores as a rename (`R0xx`) and is dropped too; see `./updated-date-skips.ts`.
 
 Intentionally fetches the full history rather than combining `--reverse`
 with `-n 1`: git applies `-n` during traversal before `--reverse` reverses
 the already-limited set, so `--reverse -n 1` silently returns no lines.
 For blog posts with modest commit counts, fetching all lines is negligible.
 
 @param filePath - path to the file whose history to query
 
 @param repoDir - directory to run git in, absent for the repository root
 
 @returns array of commit hashes with author dates, newest first; empty when no
   commit changed the file's content
 
 @example
 ```ts
 const commits = await gitLogDates({ filePath: 'post.mdx' });
 // commits[0] is newest, commits.at(-1) is oldest
 ```
 */
export async function gitLogDates(
  {
    filePath,
    repoDir,
  }: {
    readonly filePath: string;
    readonly repoDir?: string;
  },
): Promise<CommitAuthorDate[]> {
  /**
   Absolute file path passed to git so `--follow` can trace renames consistently.
   */
  const absolute = resolve(
    repoDir ?? process.cwd(),
    filePath,
  );
  /**
   Captured stdout: newline-separated `hash author-date` lines, newest first.
   */
  const { stdout, } = await runGit({
    args: [
      'log',
      '--follow',
      '--diff-filter=AM',
      '--format=%H %aI',
      '--',
      absolute,
    ],
    ...(repoDir === undefined ? {} : { repoDir, }),
  },);
  return stdout.split('\n',)
    .filter(function keepNonEmpty(line,) {
      return line.trim()
        .length
        > 0;
    },)
    .map(function splitLine(line,) {
      return splitCommitAuthorDate(line,);
    },);
}

/**
 Drops every commit the skip list names, keeping the rest in their order.
 
 A listed commit is dropped wherever it sits, so a mechanical commit newer than
 every content change leaves the next older unlisted commit to give `updated`.
 
 @param commits - commits that changed the file's content, newest first
 
 @param skipHashes - full hashes of the commits to drop
 
 @returns the commits whose hash `skipHashes` does not hold, in their order
 
 @example
 ```ts
 dropSkippedCommits({ commits, skipHashes: new Set(['ece5b7553f59...']) });
 ```
 */
export function dropSkippedCommits(
  {
    commits,
    skipHashes,
  }: {
    readonly commits: readonly CommitAuthorDate[];
    readonly skipHashes: ReadonlySet<string>;
  },
): CommitAuthorDate[] {
  return commits.filter(function keepUnlisted(commit,) {
    return !skipHashes.has(commit.hash,);
  },);
}

//endregion Local git lookups
