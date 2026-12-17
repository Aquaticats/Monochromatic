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
 Separator between a raw diff line's metadata and the path it names.
 */
const TAB = '\t';

/**
 Field separator inside raw diff metadata.
 */
const SPACE = ' ';

/**
 Shortest raw diff metadata field list: modes, both blobs and status.
 */
const RAW_FIELD_COUNT = 5;

/**
 Index of the old blob SHA inside raw diff metadata fields.
 */
const OLD_BLOB_FIELD = 2;

/**
 Index of the new blob SHA inside raw diff metadata fields.
 */
const NEW_BLOB_FIELD = 3;

/**
 Index of the status field inside raw diff metadata fields.
 */
const STATUS_FIELD = 4;

/**
 Status letter for an added path.
 */
const ADDED_STATUS = 'A';

/**
 Status letter for a modified path.
 */
const MODIFIED_STATUS = 'M';

/**
 Sentinel for a raw diff line read before its commit header.
 */
const NO_PENDING: unique symbol = Symbol('git log raw change arrived without commit header',);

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
 One content-changing commit with the blob SHAs on both sides of its change.
 
 `added` marks a commit that introduced the path, where there is no before blob
 and the file's own content is the change.
 */
export type GitFileChange = CommitAuthorDate & {
  /**
   Blob SHA before the commit, all zeroes when the path was added.
   */
  readonly oldBlob: string;
  /**
   Blob SHA after the commit.
   */
  readonly newBlob: string;
  /**
   Whether the commit added the path rather than modifying it.
   */
  readonly added: boolean;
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
 Parses one `git log --raw` metadata line into the blobs on both sides.
 
 @param line - raw diff line beginning with `:`

 @param commit - commit header the raw line belongs to

 @returns the commit with its before and after blob SHAs

 @throws when the raw line is not a simple add or modify record
 */
function parseRawChange(
  {
    line,
    commit,
  }: {
    readonly line: string;
    readonly commit: CommitAuthorDate;
  },
): GitFileChange {
  /**
   Raw metadata before the tab that separates it from the path.
   */
  const tabIndex = line.indexOf(TAB,);
  if (tabIndex === NOT_FOUND_INDEX) {
    throw new Error(
      `git log --raw printed a line without a path separator: ${
        JSON.stringify(line,)
      }`,
    );
  }
  /**
   Mode, blob SHAs and status words before the path.
   */
  const fields = line.slice(
    1,
    tabIndex,
  )
    .split(SPACE,);
  /**
   Status word at the end of the metadata.
   */
  const status = fields[STATUS_FIELD];
  if ((fields.length < RAW_FIELD_COUNT)
    || ((status !== ADDED_STATUS) && (status !== MODIFIED_STATUS))) {
    throw new Error(
      `git log --raw printed an unexpected change record: ${
        JSON.stringify(line,)
      }`,
    );
  }
  return {
    ...commit,
    oldBlob: fields[OLD_BLOB_FIELD] ?? '',
    newBlob: fields[NEW_BLOB_FIELD] ?? '',
    added: status === ADDED_STATUS,
  };
}

/**
 Parses the output of `git log --follow --raw --diff-filter=AM --format=%H %aI`.
 
 @param stdout - captured git output

 @returns one change record per content-changing commit, newest first

 @throws when a raw line is malformed
 */
function parseRawLog(stdout: string,): GitFileChange[] {
  /**
   Change records parsed from the output, newest first.
   */
  const changes: GitFileChange[] = [];
  /**
   Parser state holding the commit header before its raw change line.
   */
  const state: {
    pending: CommitAuthorDate | typeof NO_PENDING;
  } = {
    pending: NO_PENDING,
  };
  for (const line of stdout.split('\n',)) {
    if (line.length === 0)
      continue;
    if (line.startsWith(':',)) {
      /**
       Commit header waiting for this raw change line.
       */
      const { pending, } = state;
      if (pending === NO_PENDING) {
        throw new Error(
          `git log --raw printed a change without a commit header: ${
            JSON.stringify(line,)
          }`,
        );
      }
      /**
       Change parsed from this raw line and its awaiting commit header.
       */
      const parsed = parseRawChange({
        line,
        commit: pending,
      },);
      changes.push(parsed,);
      state.pending = NO_PENDING;
      continue;
    }
    state.pending = splitCommitAuthorDate(line,);
  }
  return changes;
}

/**
 Runs `git log --follow --diff-filter=AM` and returns each commit that changed
 the file's content, with its author date and both blob SHAs, newest first.
 
 `--follow` traces the file across renames so a post that moved directories
 still reports its original first-commit date, and `--diff-filter=AM` keeps only
 the commits that added or modified a path, so the commit that only moved the
 file is not a date of its own. A commit that both moved the file and changed it
 scores as a rename (`R0xx`) and is dropped too; see `./updated-date-skips.ts`.
 
 @param filePath - path to the file whose history to query
 
 @param repoDir - directory to run git in, absent for the repository root
 
 @returns array of content-changing commits with blob SHAs, newest first; empty
   when no commit changed the file's content
 
 @example
 ```ts
 const changes = await gitLogChanges({ filePath: 'post.mdx' });
 // changes[0] is newest, changes.at(-1) is oldest
 ```
 */
export async function gitLogChanges(
  {
    filePath,
    repoDir,
  }: {
    readonly filePath: string;
    readonly repoDir?: string;
  },
): Promise<GitFileChange[]> {
  /**
   Absolute file path passed to git so `--follow` can trace renames consistently.
   */
  const absolute = resolve(
    repoDir ?? process.cwd(),
    filePath,
  );
  /**
   Captured stdout: commit headers interleaved with raw change lines, newest
   first.
   */
  const { stdout, } = await runGit({
    args: [
      'log',
      '--follow',
      '--diff-filter=AM',
      '--raw',
      '--no-abbrev',
      '--format=%H %aI',
      '--',
      absolute,
    ],
    ...(repoDir === undefined ? {} : { repoDir, }),
  },);
  return parseRawLog(stdout,);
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
export function dropSkippedCommits<TCommit extends CommitAuthorDate>(
  {
    commits,
    skipHashes,
  }: {
    readonly commits: readonly TCommit[];
    readonly skipHashes: ReadonlySet<string>;
  },
): TCommit[] {
  return commits.filter(function keepUnlisted(commit,) {
    return !skipHashes.has(commit.hash,);
  },);
}

//endregion Local git lookups
