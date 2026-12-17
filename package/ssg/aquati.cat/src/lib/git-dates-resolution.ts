/**
 Resolution of a post's publication and update dates from git history.
 
 @module
 */

import { stat, } from 'node:fs/promises';

import type { Logger, } from './types.ts';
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
import {
  detectShallow,
  getGithubSlug,
  getHeadSha,
} from './git-dates-probes.ts';
import { authorOffsetMinutes, } from './git-dates-time.ts';
import { textChangedWords, } from './git-dates-words.ts';
import { UPDATED_DATE_SKIP_HASH_SET, } from './updated-date-skips.ts';

//region Public API types

/**
 Dates derived for a single post from git history, with fallbacks.
 */
type PostDates = {
  /**
   Author date of the oldest commit that changed the file's content.
   */
  published: Date;
  /**
   Minutes east of UTC the oldest commit was authored in.
   */
  publishedOffsetMinutes: number;
  /**
   Author date of the newest commit that changed the post's words and that no
   skip-list entry names.
   */
  updated: Date;
  /**
   Minutes east of UTC the newest commit was authored in.
   */
  updatedOffsetMinutes: number;
};

//endregion Public API types

//region Local history evaluation

/**
 Reports whether one change altered words or code, rather than only white space
 outside fenced code blocks.
 
 An added file always counts: there was no earlier text to compare, and its
 author date is the post's first date.
 
 @param change - commit and blob pair from `git log --raw`

 @param blobTexts - texts read from the clone's object database

 @returns `true` when the change counts as a word change
 */
function changeChangedWords(
  {
    change,
    blobTexts,
  }: {
    readonly change: GitFileChange;
    readonly blobTexts: ReadonlyMap<string, string>;
  },
): boolean {
  if (change.added)
    return true;
  /**
   Text before the commit, or `undefined` when the blob is not in this clone.
   */
  const before = blobTexts.get(change.oldBlob,);
  /**
   Text after the commit, or `undefined` when the blob is not in this clone.
   */
  const after = blobTexts.get(change.newBlob,);
  if ((before === undefined) || (after === undefined))
    return true;
  return textChangedWords({
    before,
    after,
  },);
}

/**
 Collects the blob SHAs that must be read to compare every modification in the
 supplied histories.
 
 Added entries need no blob read because they always count, and a listed commit
 already dropped never needs its text.
 
 @param changesByFile - skip-filtered histories, newest first

 @returns unique blob SHAs to read through one `git cat-file --batch`
 */
function collectBlobShas(
  changesByFile: readonly (readonly GitFileChange[])[],
): string[] {
  /**
   Unique blob SHAs gathered from every history.
   */
  const shas = new Set<string>();
  for (const changes of changesByFile) {
    for (const change of changes) {
      if (change.added)
        continue;
      if (change.oldBlob.length > 0)
        shas.add(change.oldBlob,);
      if (change.newBlob.length > 0)
        shas.add(change.newBlob,);
    }
  }
  return [...shas,];
}

/**
 Builds mtime-backed dates for fields git history could not supply.
 
 @param filePath - post file whose modification time is read

 @param publishedIso - published date from git or GitHub, or {@link ABSENT}

 @param updatedIso - updated date from git, or {@link ABSENT}

 @param l - logger for the incomplete-history diagnostic

 @returns resolved dates, using mtime for whichever fields are absent
 */
async function datesWithMtimeFallback(
  {
    filePath,
    publishedIso,
    updatedIso,
    l,
  }: {
    readonly filePath: string;
    readonly publishedIso: string | typeof ABSENT;
    readonly updatedIso: string | typeof ABSENT;
    readonly l: Logger;
  },
): Promise<PostDates> {
  /**
   File statistics read for the mtime fallback.
   */
  const stats = await stat(filePath,);
  /**
   Date-typed mtime used to fill in whichever field is missing from git history.
   */
  const mtime = new Date(stats.mtimeMs,);
  /**
   Names of fields filled in from mtime, surfaced in the diagnostic log line.
   */
  const missing: string[] = [];
  if (publishedIso === ABSENT)
    missing.push('published',);
  if (updatedIso === ABSENT)
    missing.push('updated',);
  l.info(
    `git history incomplete for ${filePath} (missing ${
      missing.join(', ',)
    }); falling back to file mtime for missing fields`,
  );
  /**
   Zone the build machine reports for the mtime fallback, in minutes east of UTC.
   
   An mtime carries no zone of its own, so the machine that reads it supplies
   one; only files with no git history at all reach this branch.
   */
  const mtimeOffsetMinutes = -mtime.getTimezoneOffset();

  return {
    published: publishedIso !== ABSENT ? new Date(publishedIso,) : mtime,
    publishedOffsetMinutes: publishedIso !== ABSENT
      ? authorOffsetMinutes(publishedIso,)
      : mtimeOffsetMinutes,
    updated: updatedIso !== ABSENT ? new Date(updatedIso,) : mtime,
    updatedOffsetMinutes: updatedIso !== ABSENT
      ? authorOffsetMinutes(updatedIso,)
      : mtimeOffsetMinutes,
  };
}

/**
 Resolves dates from local history and already-read blob texts.
 
 Published comes from the oldest commit whatever it changed. Updated comes
 from the newest eligible commit whose words changed; when none did, the first
 commit's date still gives the post a date.
 
 @param filePath - post file being dated

 @param changes - all content-changing commits, newest first

 @param skipHashes - hashes of mechanical commits to drop from `updated`

 @param blobTexts - texts of the blobs in those histories

 @param l - logger for mtime fallback diagnostics

 @returns resolved publication and update dates
 
 @throws when a post has no usable history and its file cannot be read
 */
async function datesFromLocalHistory(
  {
    filePath,
    changes,
    skipHashes,
    blobTexts,
    l,
  }: {
    readonly filePath: string;
    readonly changes: readonly GitFileChange[];
    readonly skipHashes: ReadonlySet<string>;
    readonly blobTexts: ReadonlyMap<string, string>;
    readonly l: Logger;
  },
): Promise<PostDates> {
  /**
   Oldest content-changing commit, which gives the published date whatever it
   changed.
   */
  const publishedChange = changes.at(-1,);
  /**
   Commits eligible to give the updated date after the skip list drops its
   mechanical entries.
   */
  const eligible = dropSkippedCommits({
    commits: changes,
    skipHashes,
  },);
  /**
   Newest eligible commit that changed words or code blocks.
   */
  const wordfulChange = eligible.find(function changedWords(change,) {
    return changeChangedWords({
      change,
      blobTexts,
    },);
  },);
  /**
   Newest commit left when no commit changed words, so the post still has its
   first commit's date rather than none.
   */
  const updatedChange = wordfulChange
    ?? publishedChange;
  /**
   Published ISO timestamp, or {@link ABSENT} when history is empty.
   */
  const publishedIso = publishedChange
    ?.authorDate
    ?? ABSENT;
  /**
   Updated ISO timestamp, or {@link ABSENT} when history is empty.
   */
  const updatedIso = updatedChange
    ?.authorDate
    ?? ABSENT;
  if ((publishedIso === ABSENT) || (updatedIso === ABSENT)) {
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

//endregion Local history evaluation

//region Shallow-clone evaluation through GitHub

/**
 Reports whether one GitHub history entry changed the post's words, reading
 blob texts from the clone first and GitHub contents only where missing.
 
 @param commit - GitHub commit entry, newest first candidate

 @param repoRelPath - repository-relative file path

 @param slug - GitHub `owner/repo` slug

 @param localBlobsByCommit - local raw changes by commit hash

 @param blobTexts - local blob texts already read

 @returns `true` when this commit counts as a word change
 */
async function ghCommitChangedWords(
  {
    commit,
    repoRelPath,
    slug,
    localBlobsByCommit,
    blobTexts,
  }: {
    readonly commit: {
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
  const sha = commit.sha;
  if (sha === undefined)
    return true;
  /**
   Parent SHA before this commit, or `undefined` for an initial add.
   */
  const parentSha = commit.parents[0];
  if (parentSha === undefined)
    return true;
  /**
   Local raw change record for this commit, when inside the shallow clone.
   */
  const localChange = localBlobsByCommit.get(sha,);

  /**
   Text after this commit, read locally first and from GitHub otherwise.
   */
  let after: string | typeof ABSENT | undefined;
  if ((localChange !== undefined)
    && blobTexts.has(localChange.newBlob,)) {
    after = blobTexts.get(localChange.newBlob,);
  }
  else {
    after = await ghApiFileTextAtCommit({
      slug,
      repoRelPath,
      commit: sha,
    },);
  }

  /**
   Text before this commit, read locally first and from GitHub otherwise.
   */
  let before: string | typeof ABSENT | undefined;
  if ((localChange !== undefined)
    && (localChange.oldBlob.length > 0)
    && blobTexts.has(localChange.oldBlob,)) {
    before = blobTexts.get(localChange.oldBlob,);
  }
  else {
    before = await ghApiFileTextAtCommit({
      slug,
      repoRelPath,
      commit: parentSha,
    },);
  }

  if ((after === ABSENT) || (after === undefined))
    return true;
  if ((before === ABSENT) || (before === undefined))
    return true;
  return textChangedWords({
    before,
    after,
  },);
}

/**
 Resolves dates for a shallow clone, asking GitHub for history and for any
 missing blob text so the answer matches a full clone.
 
 @param filePath - post file being dated

 @param isShallow - always true for this path; kept for symmetry with callers

 @param githubSlug - GitHub `owner/repo` slug

 @param l - logger for fallback diagnostics

 @param repoDir - directory to read local git history in

 @param skipHashes - hashes of mechanical commits to drop

 @returns resolved publication and update dates
 
 @throws when the clone is shallow and no GitHub slug is available
 */
async function resolveShallowPostDates(
  {
    filePath,
    githubSlug,
    l,
    repoDir,
    skipHashes,
  }: {
    readonly filePath: string;
    readonly isShallow: boolean;
    readonly githubSlug: string | typeof ABSENT;
    readonly l: Logger;
    readonly repoDir?: string;
    readonly skipHashes: ReadonlySet<string>;
  },
): Promise<PostDates> {
  if (githubSlug === ABSENT) {
    throw new Error(
      `Shallow clone detected but no GitHub remote configured; cannot resolve published date for ${filePath}. Fetch with --unshallow or configure an origin on github.com.`,
    );
  }

  /**
   Repository-relative form required by the GitHub commits API `path` query param.
   */
  const repoRelPath = await getRepoRelativePath(
    filePath,
    repoDir,
  );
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
  const ghHistory = dropSkippedCommits({
    commits: ghAllHistory,
    skipHashes,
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
      return [change.hash, change,] as const;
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
  let updatedIso: string | typeof ABSENT = ABSENT;
  for (const commit of ghHistory) {
    /**
     Whether this GitHub history entry changed words rather than white space.
     */
    const changed = await ghCommitChangedWords({
      commit,
      repoRelPath,
      slug: githubSlug,
      localBlobsByCommit,
      blobTexts,
    },);
    if (changed) {
      updatedIso = commit.authorDate;
      break;
    }
  }
  if ((updatedIso === ABSENT) && (publishedIso !== ABSENT))
    updatedIso = publishedIso;
  if (updatedIso === ABSENT) {
    /**
     Updated date from local history when GitHub returned no commits at all.
     */
    const localDates = await datesFromLocalHistory({
      filePath,
      changes: localChanges,
      skipHashes,
      blobTexts,
      l,
    },);
    updatedIso = localDates.updated.toISOString();
    if (publishedIso === ABSENT) {
      return await datesWithMtimeFallback({
        filePath,
        publishedIso,
        updatedIso,
        l,
      },);
    }
  }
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

//endregion Shallow-clone evaluation through GitHub

//region Public API

/**
 Resolves `published` and `updated` dates for a single post.
 
 Strategy:
 - `updated`: newest commit that changed the post's words or fenced code
   block content and that the skip list does not name, from local
   `git log --follow`; white-space-only rewraps outside code blocks are ignored
 - `published`: oldest content-changing commit from the same query, whatever it
   changed, or the GitHub REST API when the clone is shallow
 - Fallback on both; file mtime when no usable commit exists (the file is
   untracked, uncommitted, or only ever moved)
 
 @param filePath - absolute or cwd-relative path to the MDX file
 
 @param isShallow - pre-computed shallow-clone flag (from {@link detectShallow})
 
 @param githubSlug - pre-resolved `owner/repo` ({@link ABSENT} when origin is not GitHub); required when shallow
 
 @param l - tagged logger used for fallback diagnostics
 
 @param repoDir - directory to read git history in, absent for the repository root
 
 @param skipHashes - hashes of mechanical commits to drop, absent for the checked-in skip list
 
 @returns derived `published` and `updated` dates
 
 @throws when the repository is shallow but no GitHub slug is available
 
 @example
 ```ts
 const dates = await getPostDates({
   filePath: 'src/content/en/post.mdx',
   isShallow: false,
   githubSlug: ABSENT,
   l,
 });
 ```
 */
export async function getPostDates(
  {
    filePath,
    isShallow,
    githubSlug,
    l,
    repoDir,
    skipHashes,
  }: {
    readonly filePath: string;
    readonly isShallow: boolean;
    readonly githubSlug: string | typeof ABSENT;
    readonly l: Logger;
    readonly repoDir?: string;
    readonly skipHashes?: ReadonlySet<string>;
  },
): Promise<PostDates> {
  /**
   Hashes of mechanical commits to drop.
   */
  const effectiveSkip = skipHashes ?? UPDATED_DATE_SKIP_HASH_SET;
  if (isShallow) {
    return await resolveShallowPostDates({
      filePath,
      isShallow,
      githubSlug,
      l,
      ...(repoDir === undefined ? {} : { repoDir, }),
      skipHashes: effectiveSkip,
    },);
  }
  /**
   Local history for this one post, before the skip list drops any entry.
   */
  const changes = await gitLogChanges({
    filePath,
    ...(repoDir === undefined ? {} : { repoDir, }),
  },);
  /**
   Commits eligible to give the updated date.
   */
  const eligible = dropSkippedCommits({
    commits: changes,
    skipHashes: effectiveSkip,
  },);
  /**
   Blob texts needed to compare the post's revisions.
   */
  const blobTexts = await readGitBlobs({
    shas: collectBlobShas([eligible,],),
    ...(repoDir === undefined ? {} : { repoDir, }),
  },);
  return await datesFromLocalHistory({
    filePath,
    changes,
    skipHashes: effectiveSkip,
    blobTexts,
    l,
  },);
}

/**
 Resolves dates for every post in one build step, sharing one blob batch across
 all histories so each post still costs one git log query and no per-commit
 process.
 
 @param filePaths - post files to date

 @param isShallow - whether the clone is shallow

 @param githubSlug - GitHub `owner/repo` slug when origin is on github.com

 @param l - logger for diagnostics

 @param repoDir - directory to read git history in, absent for the repository root

 @param skipHashes - hashes of mechanical commits to drop, absent for the checked-in skip list

 @returns dates keyed by the file path each was requested with
 
 @throws when the clone is shallow and a post has no GitHub slug to ask
 */
export async function getPostDatesForFiles(
  {
    filePaths,
    isShallow,
    githubSlug,
    l,
    repoDir,
    skipHashes,
  }: {
    readonly filePaths: readonly string[];
    readonly isShallow: boolean;
    readonly githubSlug: string | typeof ABSENT;
    readonly l: Logger;
    readonly repoDir?: string;
    readonly skipHashes?: ReadonlySet<string>;
  },
): Promise<ReadonlyMap<string, PostDates>> {
  /**
   Hashes of mechanical commits to drop.
   */
  const effectiveSkip = skipHashes ?? UPDATED_DATE_SKIP_HASH_SET;
  /**
   Dates keyed by requested file path.
   */
  const results = new Map<string, PostDates>();
  if (isShallow) {
    await Promise.all(filePaths.map(async function resolveOne(filePath,) {
      results.set(
        filePath,
        await resolveShallowPostDates({
          filePath,
          isShallow,
          githubSlug,
          l,
          ...(repoDir === undefined ? {} : { repoDir, }),
          skipHashes: effectiveSkip,
        },),
      );
    },),);
    return results;
  }
  /**
   Histories fetched concurrently, one git log per post, before skip
   filtering so each post keeps its first commit date.
   */
  const histories = await Promise.all(filePaths.map(async function fetchHistory(filePath,) {
    return await gitLogChanges({
      filePath,
      ...(repoDir === undefined ? {} : { repoDir, }),
    },);
  },),);
  /**
   One batch read of every blob any post's eligible history compares.
   */
  const blobTexts = await readGitBlobs({
    shas: collectBlobShas(histories.map(function eligibleHistory(changes,) {
      return dropSkippedCommits({
        commits: changes,
        skipHashes: effectiveSkip,
      },);
    },),),
    ...(repoDir === undefined ? {} : { repoDir, }),
  },);
  await Promise.all(filePaths.map(async function resolveOne(filePath, index,) {
    /**
     Full history for this post, including listed commits for its first date.
     */
    const changes = histories[index] ?? [];
    results.set(
      filePath,
      await datesFromLocalHistory({
        filePath,
        changes,
        skipHashes: effectiveSkip,
        blobTexts,
        l,
      },),
    );
  },),);
  return results;
}

/**
 Pre-resolved repository-level context shared across all post-date lookups.
 
 One instance is built at the start of a build and threaded through
 `loadContent` and cache-overlay paths so per-file work is bounded
 to at most one git invocation per post plus one optional `gh api` call.
 */
export type GitDatesContext = {
  /**
   Current `HEAD` commit SHA.
   */
  readonly headSha: string;
  /**
   Whether the repository is a shallow clone.
   */
  readonly isShallow: boolean;
  /**
   GitHub `owner/repo` slug when origin is on github.com; {@link ABSENT} when origin is not GitHub.
   */
  readonly githubSlug: string | typeof ABSENT;
};

/**
 Resolves the shared git-dates context for the current build.
 
 Runs all repository-level probes concurrently.
 
 @returns populated git-dates context
 
 @example
 ```ts
 const ctx = await resolveGitDatesContext();
 ```
 */
export async function resolveGitDatesContext(): Promise<GitDatesContext> {
  /**
   Repository-level probes gathered concurrently into a single context object.
   */
  const [headSha, isShallow, githubSlug,] = await Promise.all([
    getHeadSha(),
    detectShallow(),
    getGithubSlug(),
  ],);
  return {
    headSha,
    isShallow,
    githubSlug,
  };
}

//endregion Public API
