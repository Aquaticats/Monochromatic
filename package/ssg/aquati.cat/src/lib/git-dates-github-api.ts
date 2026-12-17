/**
 The GitHub REST API fallback for a post's oldest commit date.
 
 @module
 */

import { resolve, } from 'node:path';

import {
  findRootCached,
  MISE_MONOREPO,
} from '@monochromatic-dev/fs-path-core/ts';

import {
  ABSENT,
  runCapture,
} from './git-dates-command.ts';

//region GitHub API fallback

/**
 Resolves the repository-relative path for a file, as required by the
 GitHub REST API's `path` query parameter.
 
 @param filePath - absolute or cwd-relative path to the file
 
 @returns path relative to the repository root using forward slashes
 
 @example
 ```ts
 const rel = await getRepoRelativePath('src/content/en/post.mdx');
 // → 'package/ssg/aquati.cat/src/content/en/post.mdx'
 ```
 */
export async function getRepoRelativePath(filePath: string,): Promise<string> {
  /**
   Repository root cached lookup pinning the git cwd.
   */
  const root = await findRootCached({ marker: MISE_MONOREPO, },);
  /**
   Absolute path normalised before handing to `git ls-files --full-name`.
   */
  const absolute = resolve(
    process.cwd(),
    filePath,
  );
  /**
   Captured stdout containing the repo-relative path with forward slashes.
   */
  const { stdout, } = await runCapture({
    cmd: 'git',
    args: [
      'ls-files',
      '--full-name',
      '--',
      absolute,
    ],
    cwd: root,
  },);
  return stdout.trim();
}

/**
 Fetches the oldest commit author date for a file via the GitHub REST API.
 
 Pages through `GET /repos/{owner}/{repo}/commits?path=<path>` with
 `--paginate --slurp`; the response is ordered newest-first, so the last entry
 is the oldest commit that touched the path.
 
 @param slug - GitHub `owner/repo` identifier
 
 @param repoRelPath - path relative to the repository root
 
 @returns ISO-8601 author date string, or {@link ABSENT} when the API returns
 no commits for the path (e.g., path exists only in a local branch)
 
 @example
 ```ts
 const first = await ghApiFirstCommitDate({
   slug: 'Aquaticat/Monochromatic',
   repoRelPath: 'package/ssg/aquati.cat/src/content/en/post.mdx',
 });
 ```
 */
export async function ghApiFirstCommitDate(
  {
    slug,
    repoRelPath,
  }: {
    readonly slug: string;
    readonly repoRelPath: string;
  },
): Promise<string | typeof ABSENT> {
  /**
   Captured stdout from `gh api` containing concatenated JSON pages.
   */
  const { stdout, } = await runCapture({
    cmd: 'gh',
    args: [
      'api',
      '--paginate',
      '--slurp',
      `repos/${slug}/commits?path=${encodeURIComponent(repoRelPath,)}&per_page=100`,
    ],
  },);

  /* `--slurp` wraps every page's JSON array in one outer array, so the text is
   * valid JSON even when a commit message or signature holds `][`. */
  /**
   Trimmed JSON payload returned from `gh api --paginate --slurp`.
   */
  const raw = stdout.trim();
  if (raw.length
    === 0)
    return ABSENT;

  /**
   Each commit object from the GitHub REST API exposes the relevant
   `commit.author.date` field; other fields are ignored.
   */
  type GhCommit = { readonly commit: { readonly author: { readonly date: string; }; }; };

  /* oxlint-disable no-unsafe-type-assertion -- `gh api` JSON output is untyped; GhCommit mirrors the documented GitHub REST commits response and is read structurally below via `last?.commit.author.date`. */
  /**
   Pages returned by `gh api --paginate --slurp`, each an array of commit objects.
   */
  const pages = JSON.parse(raw,) as GhCommit[][];
  /**
   Flat list of commits across all returned pages.
   */
  const commits: GhCommit[] = pages.flat();
  /* oxlint-enable no-unsafe-type-assertion */

  /**
   Oldest commit in the API response (last entry per GitHub's newest-first ordering).
   */
  const last = commits.at(-1,);
  return last?.commit
    .author
    .date
    ?? ABSENT;
}

//endregion GitHub API fallback
