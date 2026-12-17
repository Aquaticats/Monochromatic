/**
 The GitHub REST API fallback for post history in a shallow clone.

 @module
 */

import {
  relative,
  resolve,
  sep,
} from 'node:path';

import {
  findRootCached,
  MISE_MONOREPO,
} from '@monochromatic-dev/fs-path-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  ABSENT,
  runCapture,
} from './git-dates-command.ts';

//region GitHub API fallback

/**
 One commit object as the GitHub commits API returns it, keeping the fields the
 date lookup reads.
 */
export type GhApiCommit = {
  /**
   Full commit hash when the API response carries one.
   */
  readonly sha?: string;
  /**
   ISO-8601 author date from `commit.author.date`.
   */
  readonly authorDate: string;
  /**
   Parent commit hashes as the API lists them; the first is the commit before.
   */
  readonly parents: readonly string[];
};

/**
 Minimal commit shape read from a GitHub commits page.
 */
type GhCommitResponse = {
  readonly sha?: unknown;
  readonly parents?: unknown;
  readonly commit?: {
    readonly author?: {
      readonly date?: unknown;
    };
  };
};

/**
 Resolves the repository-relative path for a file, as required by the
 GitHub REST API's `path` query parameter.
 
 @param filePath - absolute or cwd-relative path to the file
 
 @param repoDir - repository root, absent for the cached workspace root
 
 @returns path relative to the repository root using forward slashes
 
 @example
 ```ts
 const rel = await getRepoRelativePath('src/content/en/post.mdx');
 // → 'package/ssg/aquati.cat/src/content/en/post.mdx'
 ```
 */
export async function getRepoRelativePath(
  filePath: string,
  repoDir?: string,
): Promise<string> {
  /**
   Repository root the path is made relative to.
   */
  const root = repoDir
    ?? await findRootCached({ marker: MISE_MONOREPO, },);
  /**
   Absolute path normalised before making it repository-relative.
   */
  const absolute = resolve(
    process.cwd(),
    filePath,
  );
  return relative(
    root,
    absolute,
  )
    .split(sep,)
    .join('/',);
}

/**
 Fetches the commit history touching a file via the GitHub REST API.
 
 Pages through `GET /repos/{owner}/{repo}/commits?path=<path>` with
 `--paginate --slurp`; the response is ordered newest-first, and each entry
 keeps its SHA when the API sends one and its author date.
 
 @param slug - GitHub `owner/repo` identifier
 
 @param repoRelPath - path relative to the repository root
 
 @returns commits newest first; empty when the API returns no commits
 
 @example
 ```ts
 const history = await ghApiCommitHistory({
   slug: 'Aquaticat/Monochromatic',
   repoRelPath: 'package/ssg/aquati.cat/src/content/en/post.mdx',
 });
 ```
 */
export async function ghApiCommitHistory(
  {
    slug,
    repoRelPath,
  }: {
    readonly slug: string;
    readonly repoRelPath: string;
  },
): Promise<readonly GhApiCommit[]> {
  /**
   Captured stdout from `gh api` containing slurped JSON pages.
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
    return [];

  /* oxlint-disable no-unsafe-type-assertion -- `gh api` JSON output is untyped; GhCommitResponse mirrors the documented GitHub REST commits response and is read structurally below. */
  /**
   Pages returned by `gh api --paginate --slurp`, each an array of commit objects.
   */
  const pages = JSON.parse(raw,) as GhCommitResponse[][];
  /* oxlint-enable no-unsafe-type-assertion */

  /**
   Commits mapped to the SHA and author-date fields this package consumes.
   */
  const commits: GhApiCommit[] = [];
  for (const page of pages) {
    for (const entry of page) {
      /**
       Author date the API returned for this commit.
       */
      const authorDate = entry.commit
        ?.author
        ?.date;
      if (typeof authorDate !== 'string')
        continue;
      /**
       Parent hashes the API listed for this commit.
       */
      const parents = Array.isArray(entry.parents,)
        ? entry.parents
          .map(function parentSha(parent,) {
            return (typeof parent === 'object') && (parent !== null) && ('sha' in parent) && (typeof parent.sha === 'string')
              ? parent.sha
              : undefined;
          },)
          .filter(function hasSha(sha,): sha is string {
            return sha !== undefined;
          },)
        : [];
      commits.push({
        ...(typeof entry.sha === 'string' ? { sha: entry.sha, } : {}),
        authorDate,
        parents,
      },);
    }
  }
  return commits;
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
   Full path history as the API answers it.
   */
  const history = await ghApiCommitHistory({
    slug,
    repoRelPath,
  },);
  return history.at(-1,)
    ?.authorDate
    ?? ABSENT;
}

/**
 Fetches one file's text at a commit through the GitHub contents API, decoding
 the base64 JSON form the API answers with.
 
 @param slug - GitHub `owner/repo` identifier
 
 @param repoRelPath - path relative to the repository root
 
 @param commit - commit SHA the file is read at
 
 @returns file text, or {@link ABSENT} when the response carries no content
 
 @example
 ```ts
 const text = await ghApiFileTextAtCommit({
   slug: 'Aquaticat/Monochromatic',
   repoRelPath: 'package/ssg/aquati.cat/src/content/en/post.mdx',
   commit: '616bd6a8d521194264147c5148264c26516a9f41',
 });
 ```
 */
export async function ghApiFileTextAtCommit(
  {
    slug,
    repoRelPath,
    commit,
  }: {
    readonly slug: string;
    readonly repoRelPath: string;
    readonly commit: string;
  },
): Promise<string | typeof ABSENT> {
  /**
   Path with each segment encoded for a URL.
   */
  const encodedPath = repoRelPath
    .split('/',)
    .map(function encodeSegment(segment,) {
      return encodeURIComponent(segment,);
    },)
    .join('/',);
  /**
   Captured JSON response from the contents API.
   */
  /**
   Captured JSON response from the contents API, or absent when GitHub has no
   such file at that commit.
   */
  let stdout: string;
  try {
    ({ stdout, } = await runCapture({
      cmd: 'gh',
      args: [
        'api',
        `repos/${slug}/contents/${encodedPath}?ref=${encodeURIComponent(commit,)}`,
      ],
    },));
  }
  catch (error) {
    tagged({
      tag: ghApiFileTextAtCommit.name,
      l: logger,
    },)
      .debug(`gh api contents could not read ${repoRelPath} at ${commit}; treating as absent (${String(error,)})`,);
    return ABSENT;
  }
  /**
   Trimmed JSON payload.
   */
  const raw = stdout.trim();
  if (raw.length === 0)
    return ABSENT;
  /**
   Parsed contents response object.
   */
  let response: {
    readonly encoding?: unknown;
    readonly content?: unknown;
  };
  try {
    /* oxlint-disable no-unsafe-type-assertion -- `gh api` JSON output is untyped; the contents response fields are checked structurally below. */
    response = JSON.parse(raw,) as {
      readonly encoding?: unknown;
      readonly content?: unknown;
    };
    /* oxlint-enable no-unsafe-type-assertion */
  }
  catch (error) {
    tagged({
      tag: ghApiFileTextAtCommit.name,
      l: logger,
    },)
      .debug(`gh api contents returned unreadable JSON for ${repoRelPath} at ${commit}; treating as absent (${String(error,)})`,);
    return ABSENT;
  }
  if (typeof response.content !== 'string')
    return ABSENT;
  return response.encoding === 'base64'
    ? Buffer.from(
      response.content,
      'base64',
    )
      .toString('utf8',)
    : response.content;
}

//endregion GitHub API fallback
