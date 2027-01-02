/**
 Resolving post dates for a shallow clone through GitHub history and contents.

 @module
 */

import { readGitBlobs, } from './git-dates-blobs.ts';
import { ABSENT, } from './git-dates-command.ts';
import {
  getRepoRelativePath,
  ghApiCommitHistory,
  ghApiFileTextAtCommit,
} from './git-dates-github-api.ts';
import {
  dropSkippedCommits,
  gitLogChanges,
  type GitFileChange,
} from './git-dates-history.ts';
import { datesFromLocalHistory, } from './git-dates-local.ts';
import { collectBlobShas, } from './git-dates-local-text.ts';
import { datesWithMtimeFallback, } from './git-dates-mtime.ts';
import { authorOffsetMinutes, } from './git-dates-time.ts';
import type { PostDates, } from './git-dates-types.ts';
import { textChangedWords, } from './git-dates-words.ts';
import type { Logger, } from './types.ts';

//region GitHub blob reads for a shallow clone

/**
 Reports whether one GitHub history entry changed the post's words, reading
 blob texts from the clone first and GitHub contents only where missing.
 
 @param entry - GitHub commit entry, newest first candidate

 @param repoRelPath - repository-relative file path

 @param slug - GitHub `owner/repo` slug

 @param localBlobsByCommit - local raw changes by commit hash

 @param blobTexts - local blob texts already read

 @returns `true` when this commit counts as a word change
 */
async function ghCommitChangedWords(
  {
    entry,
    repoRelPath,
    slug,
    localBlobsByCommit,
    blobTexts,
  }: {
    readonly entry: {
      readonly sha?: string;
      readonly parents: readonly string[];
    };
    readonly repoRelPath: string;
    readonly slug: string;
    readonly localBlobsByCommit: ReadonlyMap<string, GitFileChange>;
    readonly blobTexts: ReadonlyMap<string, string>;
  },
): Promise<boolean> {
  /**
   Commit SHA, needed to locate blobs and ask GitHub.
   */
  const { sha, } = entry;
  if (sha === undefined)
    return true;
  /**
   Parent SHA before this commit, absent for an initial add.
   */
  const [parentSha,] = entry.parents;
  if (parentSha === undefined)
    return true;
  /**
   Local raw change record for this commit, when inside the shallow clone.
   */
  const localChange = localBlobsByCommit.get(sha,);
  /**
   Local blob hash of the text after this commit, or {@link ABSENT}.
   */
  const afterBlob = localChange === undefined
    ? ABSENT
    : localChange.newBlob;
  /**
   Local blob hash of the text before this commit, or {@link ABSENT} when it
   was not in the clone.
   */
  const beforeBlob = ((localChange === undefined)
    || (localChange.oldBlob === ''))
    ? ABSENT
    : localChange.oldBlob;
  /**
   Text after this commit, from the clone or GitHub.
   */
  const after = await textAtCommit({
    commitSha: sha,
    localBlob: afterBlob,
    blobTexts,
    repoRelPath,
    slug,
  },);
  /**
   Text before this commit, from the clone or GitHub.
   */
  const before = await textAtCommit({
    commitSha: parentSha,
    localBlob: beforeBlob,
    blobTexts,
    repoRelPath,
    slug,
  },);
  if ((after === ABSENT) || (before === ABSENT))
    return true;
  return textChangedWords({
    before,
    after,
  },);
}

/**
 Reads one file's text at a commit from the local clone when its blob is there
 and from GitHub contents otherwise.
 
 @param commitSha - commit whose file text is read

 @param localBlob - blob hash in the local clone, or {@link ABSENT}

 @param blobTexts - local blob texts already read

 @param repoRelPath - repository-relative file path

 @param slug - GitHub `owner/repo` slug

 @returns file text, or {@link ABSENT}
 */
async function textAtCommit(
  {
    commitSha,
    localBlob,
    blobTexts,
    repoRelPath,
    slug,
  }: {
    readonly commitSha: string;
    readonly localBlob: string | typeof ABSENT;
    readonly blobTexts: ReadonlyMap<string, string>;
    readonly repoRelPath: string;
    readonly slug: string;
  },
): Promise<string | typeof ABSENT> {
  if (localBlob !== ABSENT) {
    /**
     Local text already read for this blob.
     */
    const localText = blobTexts.get(localBlob,);
    if (localText !== undefined)
      return localText;
  }
  return await ghApiFileTextAtCommit({
    slug,
    repoRelPath,
    commit: commitSha,
  },);
}

//endregion GitHub blob reads for a shallow clone

//region Shallow resolution

/**
 Variable that lets a build without a sign-in at GitHub take the files' own times. The checks of the repository set it:
 there nobody reads the pages, and a rented machine has neither the full history nor a sign-in. The published site never
 sets it, because every page would carry the day of its build.
 */
const DATES_FROM_FILE_TIMES = 'SITE_DATES_FROM_FILE_TIMES';

/**
 Finds the newest GitHub history entry whose commit changed the post's words.
 
 @param ghHistory - GitHub history entries eligible after skip filtering

 @param repoRelPath - repository-relative file path

 @param slug - GitHub `owner/repo` slug

 @param localBlobsByCommit - local raw changes by commit hash

 @param blobTexts - local blob texts already read

 @returns author date of the newest word-changing entry, or {@link ABSENT}
 */
async function newestWordChangeInGitHubHistory(
  {
    ghHistory,
    repoRelPath,
    slug,
    localBlobsByCommit,
    blobTexts,
  }: {
    readonly ghHistory: readonly {
      readonly sha?: string;
      readonly authorDate: string;
      readonly parents: readonly string[];
    }[];
    readonly repoRelPath: string;
    readonly slug: string;
    readonly localBlobsByCommit: ReadonlyMap<string, GitFileChange>;
    readonly blobTexts: ReadonlyMap<string, string>;
  },
): Promise<string | typeof ABSENT> {
  /**
   Author date of the newest entry whose words changed, or {@link ABSENT}.
   */
  const result = await ghHistory.reduce<Promise<string | typeof ABSENT>>(
    async function checkEntry(
      previous,
      entry,
    ) {
      /**
       Date already found by an earlier entry, if any.
       */
      const found = await previous;
      if (found !== ABSENT)
        return found;
      /**
       Whether this GitHub history entry changed words rather than white space.
       */
      const changed = await ghCommitChangedWords({
        entry,
        repoRelPath,
        slug,
        localBlobsByCommit,
        blobTexts,
      },);
      return changed ? entry.authorDate : ABSENT;
    },
    Promise.resolve<string | typeof ABSENT>(ABSENT,),
  );
  return result;
}

/**
 Resolves dates for a shallow clone, asking GitHub for history and for any
 missing blob text so the answer matches a full clone.
 
 @param filePath - post file being dated

 @param githubSlug - GitHub `owner/repo` slug

 @param l - logger for fallback diagnostics

 @param repoDir - directory to read local git history in

 @param skipHashes - hashes of mechanical commits to drop from `updated`

 @returns resolved publication and update dates
 
 @throws when the clone is shallow and no GitHub slug is available

 @example
 ```ts
 const dates = await resolveShallowPostDates({ filePath: 'post.mdx', githubSlug: 'owner/repo', l, skipHashes });
 ```
 */
export async function resolveShallowPostDates(
  {
    filePath,
    githubSlug,
    l,
    repoDir,
    skipHashes,
  }: {
    readonly filePath: string;
    readonly githubSlug: string | typeof ABSENT;
    readonly l: Logger;
    readonly repoDir?: string;
    readonly skipHashes: ReadonlySet<string>;
  },
): Promise<PostDates> {
  if (process.env[DATES_FROM_FILE_TIMES] === 'true') {
    return await datesWithMtimeFallback({
      filePath,
      publishedIso: ABSENT,
      updatedIso: ABSENT,
      l,
    },);
  }
  if (githubSlug === ABSENT) {
    throw new Error(
      `Shallow clone detected but no GitHub remote configured; cannot resolve published date for ${filePath}. Fetch with --unshallow or configure an origin on github.com.`,
    );
  }

  /**
   Repository-relative form required by the GitHub commits API `path` query param.
   */
  const repoRelPath = await getRepoRelativePath({
    filePath,
    ...(repoDir === undefined ? {} : { repoDir, }),
  },);
  /**
   Full path history from GitHub, newest first, before the skip list drops any
   entry, so `published` still sees the file's first commit.
   */
  const ghAllHistory = await ghApiCommitHistory({
    slug: githubSlug,
    repoRelPath,
  },);
  /**
   GitHub history entries eligible to give the updated date.
   */
  const ghHistory = ghAllHistory.filter(function notSkipped(entry,) {
    return (entry.sha === undefined)
      || (!skipHashes.has(entry.sha,));
  },);
  /**
   All local content-changing commits, kept for the local fallback and blob
   lookups.
   */
  const localChanges = await gitLogChanges({
    filePath,
    ...(repoDir === undefined ? {} : { repoDir, }),
  },);
  /**
   Local commits whose blob text can be read inside the shallow clone.
   */
  const localEligible = dropSkippedCommits({
    commits: localChanges,
    skipHashes,
  },);
  /**
   Local changes by commit hash for quick lookup.
   */
  const localBlobsByCommit = new Map(
    localChanges.map(function keyByHash(change,) {
      return [
        change.hash,
        change,
      ] as const;
    },),
  );
  /**
   Local blob texts for commits the clone already holds.
   */
  const blobTexts = await readGitBlobs({
    shas: collectBlobShas([localEligible,],),
    ...(repoDir === undefined ? {} : { repoDir, }),
  },);
  /**
   Oldest GitHub history entry, which gives the published date whatever it
   changed.
   */
  const publishedIso = ghAllHistory.at(-1,)
    ?.authorDate
    ?? ABSENT;
  if (publishedIso !== ABSENT) {
    l.info(
      `shallow clone: resolved published date for ${filePath} via gh api`,
    );
  }
  /**
   Newest commit whose words changed, found from GitHub history newest first.
   */
  const githubUpdatedIso = await newestWordChangeInGitHubHistory({
    ghHistory,
    repoRelPath,
    slug: githubSlug,
    localBlobsByCommit,
    blobTexts,
  },);
  /**
   Updated date, falling back to the published date when no entry changed
   words.
   */
  const updatedIso = (githubUpdatedIso !== ABSENT)
    ? githubUpdatedIso
    : (publishedIso !== ABSENT)
      ? publishedIso
      : (await datesFromLocalHistory({
        filePath,
        changes: localChanges,
        skipHashes,
        blobTexts,
        l,
      },)).updated
        .toISOString();
  if (publishedIso === ABSENT) {
    return await datesWithMtimeFallback({
      filePath,
      publishedIso,
      updatedIso,
      l,
    },);
  }
  return {
    published: new Date(publishedIso,),
    publishedOffsetMinutes: authorOffsetMinutes(publishedIso,),
    updated: new Date(updatedIso,),
    updatedOffsetMinutes: authorOffsetMinutes(updatedIso,),
  };
}

//endregion Shallow resolution
