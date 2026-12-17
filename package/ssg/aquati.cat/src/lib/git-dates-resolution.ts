/**
 Resolution of a post's publication and update dates from git history.
 
 @module
 */

import { stat, } from 'node:fs/promises';

import type { Logger, } from './types.ts';
import { ABSENT, } from './git-dates-command.ts';
import {
  getRepoRelativePath,
  ghApiFirstCommitDate,
} from './git-dates-github-api.ts';
import {
  dropSkippedCommits,
  gitLogDates,
} from './git-dates-history.ts';
import {
  detectShallow,
  getGithubSlug,
  getHeadSha,
} from './git-dates-probes.ts';
import { authorOffsetMinutes, } from './git-dates-time.ts';
import { UPDATED_DATE_SKIP_HASH_SET, } from './updated-date-skips.ts';

//region Public API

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
   Author date of the newest commit that changed the file's content and that no
   skip-list entry names.
   */
  updated: Date;
  /**
   Minutes east of UTC the newest commit was authored in.
   */
  updatedOffsetMinutes: number;
};

/**
 Resolves `published` and `updated` dates for a single post.
 
 Strategy:
 - `updated`: newest commit that added or modified the file's content and that
   the skip list does not name, from local `git log --follow`
 - `published`: oldest such commit from the same query, or the GitHub REST API
   when the clone is shallow
 - Fallback on both; file mtime when no such commit exists (the file is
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
   Newest-first list of the commits that changed the file's content, with the
   skip list's mechanical commits dropped.
   */
  const localHistory = dropSkippedCommits({
    commits: await gitLogDates({
      filePath,
      ...(repoDir === undefined ? {} : { repoDir, }),
    },),
    skipHashes: skipHashes ?? UPDATED_DATE_SKIP_HASH_SET,
  },);
  /**
   Author date of the most recent such commit; {@link ABSENT} when the file has
   no such commit.
   */
  const latestIso = localHistory[0]
    ?.authorDate
    ?? ABSENT;

  /**
   Final `published` ISO string, resolved through shallow/gh fallback when needed.
   Shallow clones omit the true first commit, so the local oldest is unreliable
   when `isShallow` is set; the gh-api fallback replaces it in that case.
   */
  const publishedIso =
    await (async function resolvePublishedIso(): Promise<string | typeof ABSENT> {
      if (!isShallow)
        return localHistory.at(-1,)
          ?.authorDate
          ?? ABSENT;
      if (latestIso === ABSENT)
        return ABSENT;
      if (githubSlug === ABSENT) {
        throw new Error(
          `Shallow clone detected but no GitHub remote configured; cannot resolve published date for ${filePath}. Fetch with --unshallow or configure an origin on github.com.`,
        );
      }
      /**
       Repo-relative form required by the GitHub commits API `path` query param.
       */
      const repoRelPath = await getRepoRelativePath(filePath,);
      /**
       ISO date returned by the gh-api fallback; {@link ABSENT} when the API has no commits for the path.
       */
      const ghIso = await ghApiFirstCommitDate({
        slug: githubSlug,
        repoRelPath,
      },);
      if (ghIso !== ABSENT) {
        l.info(
          `shallow clone: resolved published date for ${filePath} via gh api`,
        );
      }
      return ghIso;
    })();

  if ((latestIso !== ABSENT) && (publishedIso !== ABSENT)) {
    return {
      published: new Date(publishedIso,),
      publishedOffsetMinutes: authorOffsetMinutes(publishedIso,),
      updated: new Date(latestIso,),
      updatedOffsetMinutes: authorOffsetMinutes(latestIso,),
    };
  }

  /**
   File mtime fallback for untracked or uncommitted files.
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
  if (latestIso === ABSENT)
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
    updated: latestIso !== ABSENT ? new Date(latestIso,) : mtime,
    updatedOffsetMinutes: latestIso !== ABSENT
      ? authorOffsetMinutes(latestIso,)
      : mtimeOffsetMinutes,
  };
}

/**
 Pre-resolved repository-level context shared across all post-date lookups.
 
 One instance is built at the start of a build and threaded through
 `loadContent` and cache-overlay paths so per-file work is bounded
 to at most two git invocations plus one optional `gh api` call.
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
