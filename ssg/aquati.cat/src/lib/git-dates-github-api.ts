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
  GIT_REPOSITORY,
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
 Sentinel for a parent entry whose shape carries no SHA.
 */
const NO_PARENT_SHA: unique symbol = Symbol('GitHub parent entry carries no sha',);

/**
 Minimal contents response shape this package consumes.
 */
type GhContentsResponse = {
  readonly encoding?: unknown;
  readonly content?: unknown;
};

/**
 Sentinel for a GitHub API response that could not be read.
 */
const UNREADABLE_RESPONSE: unique symbol = Symbol('GitHub API response unreadable',);

/**
 Reads one parent entry's SHA from an untyped API value.
 
 @param parent - one element of the API response's `parents` array

 @returns the parent SHA, or {@link NO_PARENT_SHA}
 */
function parentShaOf(parent: unknown,): string | typeof NO_PARENT_SHA {
  if (((typeof parent) !== 'object') || (parent === null))
    return NO_PARENT_SHA;
  if (!('sha' in parent))
    return NO_PARENT_SHA;
  if ((typeof parent.sha) !== 'string')
    return NO_PARENT_SHA;
  return parent.sha;
}

/**
 Resolves the repository-relative path for a file, as required by the
 GitHub REST API's `path` query parameter.
 
 @param filePath - absolute or cwd-relative path to the file
 
 @param repoDir - repository root, absent for the cached repository root
 
 @returns path relative to the repository root using forward slashes
 
 @example
 ```ts
 const rel = await getRepoRelativePath({ filePath: 'src/content/en/post.mdx' });
 // → 'package/ssg/aquati.cat/src/content/en/post.mdx'
 ```
 */
export async function getRepoRelativePath(
  {
    filePath,
    repoDir,
  }: {
    readonly filePath: string;
    readonly repoDir?: string;
  },
): Promise<string> {
  /**
   Repository root the path is made relative to.
   */
  const root = repoDir
    ?? await findRootCached({ marker: GIT_REPOSITORY, },);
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
  if (raw.length === 0)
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
      if ((typeof authorDate) !== 'string')
        continue;
      /**
       Untyped parent entries from the response, narrowed before reading.
       */
      const rawParents: readonly unknown[] = Array.isArray(entry.parents,)
        ? entry.parents
        : [];
      /**
       Parent SHAs the response listed.
       */
      const parents = rawParents
        .map(function readParent(parent,) {
          return parentShaOf(parent,);
        },)
        .filter(function hasParentSha(sha,): sha is string {
          return sha !== NO_PARENT_SHA;
        },);
      if ((typeof entry.sha) === 'string') {
        commits.push({
          sha: entry.sha,
          authorDate,
          parents,
        },);
      }
      else {
        commits.push({
          authorDate,
          parents,
        },);
      }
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
 Reads the stdout of one gh contents request, reporting absence instead of
 throwing when GitHub has no file at that commit.
 
 @param argument - API path argument including the encoded ref

 @returns stdout text, or {@link ABSENT}
 */
async function ghContentsStdout(argument: string,): Promise<string | typeof ABSENT> {
  try {
    /**
     Captured stdout of the contents request.
     */
    const { stdout, } = await runCapture({
      cmd: 'gh',
      args: [
        'api',
        argument,
      ],
    },);
    return stdout;
  }
  catch (error) {
    tagged({
      tag: ghContentsStdout.name,
      l: logger,
    },)
      .debug(`gh api contents could not read ${argument}; treating as absent (${String(error,)})`,);
    return ABSENT;
  }
}

/**
 Parses a contents API JSON response into its encoding and content fields.
 
 @param raw - trimmed JSON payload

 @param context - request description used in the debug message

 @returns parsed response, or {@link UNREADABLE_RESPONSE}
 */
function parseContentsResponse(
  {
    raw,
    context,
  }: {
    readonly raw: string;
    readonly context: string;
  },
): GhContentsResponse | typeof UNREADABLE_RESPONSE {
  try {
    /* oxlint-disable no-unsafe-type-assertion -- `gh api` JSON output is untyped; the contents response fields are checked structurally by the caller. */
    return JSON.parse(raw,) as GhContentsResponse;
    /* oxlint-enable no-unsafe-type-assertion */
  }
  catch (error) {
    tagged({
      tag: parseContentsResponse.name,
      l: logger,
    },)
      .debug(`gh api contents returned unreadable JSON for ${context}; treating as absent (${String(error,)})`,);
    return UNREADABLE_RESPONSE;
  }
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
   API path argument naming the file at the commit.
   */
  const argument =
    `repos/${slug}/contents/${encodedPath}?ref=${encodeURIComponent(commit,)}`;
  /**
   Stdout of the contents request, or {@link ABSENT}.
   */
  const stdout = await ghContentsStdout(argument,);
  if (stdout === ABSENT)
    return ABSENT;
  /**
   Trimmed JSON payload.
   */
  const raw = stdout.trim();
  if (raw.length === 0)
    return ABSENT;
  /**
   Parsed contents response, or {@link UNREADABLE_RESPONSE}.
   */
  const response = parseContentsResponse({
    raw,
    context: `${repoRelPath} at ${commit}`,
  },);
  if (response === UNREADABLE_RESPONSE)
    return ABSENT;
  if ((typeof response.content) !== 'string')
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
