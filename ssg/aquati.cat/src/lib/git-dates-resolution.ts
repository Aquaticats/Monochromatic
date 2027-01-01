/**
 Resolution of a post's publication and update dates from git history.
 
 @module
 */

import type { ABSENT, } from './git-dates-command.ts';
import {
  resolveLocalPostDates,
  resolveLocalPostDatesForFiles,
} from './git-dates-local.ts';
import {
  detectShallow,
  getGithubSlug,
  getHeadSha,
} from './git-dates-probes.ts';
import { resolveShallowPostDates, } from './git-dates-shallow.ts';
import type { PostDates, } from './git-dates-types.ts';
import { UPDATED_DATE_SKIP_HASH_SET, } from './updated-date-skips.ts';
import type { Logger, } from './types.ts';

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
      githubSlug,
      l,
      ...(repoDir === undefined ? {} : { repoDir, }),
      skipHashes: effectiveSkip,
    },);
  }
  return await resolveLocalPostDates({
    filePath,
    l,
    ...(repoDir === undefined ? {} : { repoDir, }),
    skipHashes: effectiveSkip,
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
 
 @example
 ```ts
 const dates = await getPostDatesForFiles({
   filePaths: ['src/content/en/post.mdx'],
   isShallow: false,
   githubSlug: ABSENT,
   l,
 });
 ```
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
  if (isShallow) {
    /**
     Dates keyed by requested file path.
     */
    const results = new Map<string, PostDates>();
    await Promise.all(filePaths.map(async function resolveOne(filePath,) {
      results.set(
        filePath,
        await resolveShallowPostDates({
          filePath,
          githubSlug,
          l,
          ...(repoDir === undefined ? {} : { repoDir, }),
          skipHashes: effectiveSkip,
        },),
      );
    },),);
    return results;
  }
  return await resolveLocalPostDatesForFiles({
    filePaths,
    l,
    ...(repoDir === undefined ? {} : { repoDir, }),
    skipHashes: effectiveSkip,
  },);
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
