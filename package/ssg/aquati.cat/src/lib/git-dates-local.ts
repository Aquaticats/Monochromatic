/**
 Resolving post dates from local git history and already-read blob texts.

 @module
 */

import { readGitBlobs, } from './git-dates-blobs.ts';
import { ABSENT, } from './git-dates-command.ts';
import {
  dropSkippedCommits,
  gitLogChanges,
  type GitFileChange,
} from './git-dates-history.ts';
import {
  changeChangedWords,
  collectBlobShas,
} from './git-dates-local-text.ts';
import { datesWithMtimeFallback, } from './git-dates-mtime.ts';
import { authorOffsetMinutes, } from './git-dates-time.ts';
import type { PostDates, } from './git-dates-types.ts';
import type { Logger, } from './types.ts';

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

 @example
 ```ts
 const dates = await datesFromLocalHistory({ filePath: 'post.mdx', changes, skipHashes, blobTexts, l });
 ```
 */
export async function datesFromLocalHistory(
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

/**
 Resolves dates for one post from local git history.
 
 @param filePath - post file being dated

 @param l - logger for mtime fallback diagnostics

 @param repoDir - directory to read git history in

 @param skipHashes - hashes of mechanical commits to drop from `updated`

 @returns resolved publication and update dates

 @example
 ```ts
 const dates = await resolveLocalPostDates({ filePath: 'post.mdx', l, skipHashes });
 ```
 */
export async function resolveLocalPostDates(
  {
    filePath,
    l,
    repoDir,
    skipHashes,
  }: {
    readonly filePath: string;
    readonly l: Logger;
    readonly repoDir?: string;
    readonly skipHashes: ReadonlySet<string>;
  },
): Promise<PostDates> {
  /**
   Local history for this post, before skip filtering.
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
    skipHashes,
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
    skipHashes,
    blobTexts,
    l,
  },);
}

/**
 Resolves dates for several posts from local git history in one batch.
 
 @param filePaths - post files to date

 @param l - logger for fallback diagnostics

 @param repoDir - directory to read git history in

 @param skipHashes - hashes of mechanical commits to drop from `updated`

 @returns dates keyed by the requested file path

 @example
 ```ts
 const dates = await resolveLocalPostDatesForFiles({ filePaths: ['post.mdx'], l, skipHashes });
 ```
 */
export async function resolveLocalPostDatesForFiles(
  {
    filePaths,
    l,
    repoDir,
    skipHashes,
  }: {
    readonly filePaths: readonly string[];
    readonly l: Logger;
    readonly repoDir?: string;
    readonly skipHashes: ReadonlySet<string>;
  },
): Promise<ReadonlyMap<string, PostDates>> {
  /**
   Dates keyed by requested file path.
   */
  const results = new Map<string, PostDates>();
  /**
   Histories fetched concurrently, one git log per post, before skip filtering
   so each post keeps its first commit date.
   */
  const histories = await Promise.all(filePaths.map(
    async function fetchHistory(filePath,) {
      return await gitLogChanges({
        filePath,
        ...(repoDir === undefined ? {} : { repoDir, }),
      },);
    },
  ),);
  /**
   One batch read of every blob any post's eligible history compares.
   */
  const blobTexts = await readGitBlobs({
    shas: collectBlobShas(histories.map(function eligibleHistory(changes,) {
      return dropSkippedCommits({
        commits: changes,
        skipHashes,
      },);
    },),),
    ...(repoDir === undefined ? {} : { repoDir, }),
  },);
  await Promise.all(filePaths.map(
    async function resolveOne(
      filePath,
      index,
    ) {
      /**
       Full history for this post, including listed commits for its first date.
       */
      const changes = histories[index] ?? [];
      results.set(
        filePath,
        await datesFromLocalHistory({
          filePath,
          changes,
          skipHashes,
          blobTexts,
          l,
        },),
      );
    },
  ),);
  return results;
}
