/**
 Git-derived publication and update dates for MDX posts.
 
 Probes `git log --follow` for the commits that changed each post file's
 content, and takes the oldest and the newest of them. A commit that only moved
 the file is dropped by git, and a mechanical commit named in
 `./updated-date-skips.ts` is dropped here, so neither re-dates a post nobody
 rewrote. Falls back to file mtime when the file is untracked or uncommitted.
 When the local repository is a shallow clone, the oldest commit is fetched via
 the GitHub REST API through `gh` because shallow history does not contain it.
 
 Authorship note: dev previews of pre-commit posts will show mtime-based
 dates; first commit snaps both dates to commit author timestamps.
 Authoring without committing is undefined behavior.
 */
import { stat, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import spawn, { type Result, } from 'nano-spawn';

import {
  findRootCached,
  MISE_MONOREPO,
} from '@monochromatic-dev/fs-path-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import type { Logger, } from './types.ts';
import { UPDATED_DATE_SKIP_HASH_SET, } from './updated-date-skips.ts';

//region Helpers

/**
 Sentinel marking a git or GitHub probe that produced no value: no GitHub
 remote, no commit date from the API, or no local commit history. A real,
 unique symbol rather than the empty string, so an absent value can never be
 confused with a genuine (if implausible) empty date or slug.
 */
export const ABSENT: unique symbol = Symbol('git dates probe returned nothing',);

/**
 Minutes in an hour, converting an ISO-8601 offset's hour field.
 */
const MINUTES_PER_HOUR = 60;

/**
 Length of a trailing `+HH:MM` or `-HH:MM` offset in an ISO-8601 timestamp.
 */
const ISO_OFFSET_LENGTH = 6;

/**
 Offset reported when a timestamp carries no author offset, as UTC timestamps
 from the GitHub API and from a file mtime's own ISO form do.
 */
const NO_OFFSET_MINUTES = 0;

/**
 Index of the sign character within a trailing ISO-8601 offset.
 */
const OFFSET_SIGN_INDEX = 0;

/**
 Index of the hour field's first digit within a trailing ISO-8601 offset.
 */
const OFFSET_HOURS_START = 1;

/**
 Index just past the hour field, exclusive, within a trailing ISO-8601 offset.
 */
const OFFSET_HOURS_END = 3;

/**
 Index of the colon separating hours from minutes in a trailing offset.
 */
const OFFSET_COLON_INDEX = 3;

/**
 Index of the minute field's first digit within a trailing ISO-8601 offset.
 */
const OFFSET_MINUTES_START = 4;

/**
 Checks a short string is entirely ASCII digits.
 
 @param value - candidate text
 
 @returns `true` when every character is a digit and the string is non-empty
 
 @example
 ```ts
 isDigits('08');
 // true
 ```
 */
function isDigits(value: string,): boolean {
  if (value.length === 0)
    return false;
  return value
    .split('',)
    .every(function isDigit(character,) {
      return (character >= '0') && (character <= '9');
    },);
}

/**
 Reads the UTC offset an ISO-8601 timestamp was written in.
 
 `git log --format=%aI` writes `2026-05-14T06:00:00+08:00`, and the offset is
 what makes that instant the 14th for its author and the 13th in UTC. Instants
 from the GitHub API are UTC (`Z`) and file mtimes carry no offset at all, so
 both report zero.
 
 @param timestamp - ISO-8601 timestamp as git or the GitHub API wrote it
 
 @returns minutes east of UTC, zero when the timestamp carries no offset
 
 @example
 ```ts
 authorOffsetMinutes('2026-05-14T06:00:00+08:00');
 // 480
 ```
 */
export function authorOffsetMinutes(timestamp: string,): number {
  /**
   Trailing `+HH:MM` or `-HH:MM`, or whatever else the string ends with.
   */
  const tail = timestamp.slice(-ISO_OFFSET_LENGTH,);
  /**
   Sign of the offset, the first character of the tail.
   */
  const sign = tail.charAt(OFFSET_SIGN_INDEX,);
  if ((sign !== '+') && (sign !== '-'))
    return NO_OFFSET_MINUTES;
  if (tail.charAt(OFFSET_COLON_INDEX,) !== ':')
    return NO_OFFSET_MINUTES;
  /**
   Hour field of the offset.
   */
  const hoursText = tail.slice(
    OFFSET_HOURS_START,
    OFFSET_HOURS_END,
  );
  /**
   Minute field of the offset.
   */
  const minutesText = tail.slice(OFFSET_MINUTES_START,);
  if ((!isDigits(hoursText,)) || (!isDigits(minutesText,)))
    return NO_OFFSET_MINUTES;
  /**
   Offset magnitude contributed by the hour field.
   */
  const hoursMinutes = Number(hoursText,) * MINUTES_PER_HOUR;
  /**
   Offset magnitude in minutes, before the sign is applied.
   */
  const magnitude = hoursMinutes + Number(minutesText,);

  return sign === '-' ? -magnitude : magnitude;
}

/**
 Result of running a git (or gh) command with stdout captured as UTF-8.
 */
type CommandResult = Pick<Result, 'stdout' | 'stderr'>;

/**
 Executes a command, returning captured stdout and stderr strings.
 
 Wraps `nano-spawn` so callers see a narrow return type containing only
 the stream fields they consume.
 
 @param cmd - executable name or absolute path
 
 @param args - argument vector passed without shell interpretation
 
 @returns captured stdout and stderr as strings
 
 @throws when the command exits with a non-zero status
 
 @example
 ```ts
 const { stdout } = await runCapture({ cmd: 'git', args: ['rev-parse', 'HEAD'] });
 ```
 */
async function runCapture(
  {
    cmd,
    args,
    cwd,
  }: {
    readonly cmd: string;
    readonly args: readonly string[];
    readonly cwd?: string;
  },
): Promise<CommandResult> {
  /**
   Destructured spawn result; only stdout and stderr are forwarded to the caller.
   */
  const {
    stdout,
    stderr,
  } = await spawn(
    cmd,
    args,
    { cwd, },
  );
  return {
    stdout,
    stderr,
  };
}

/**
 Runs git with the cwd pinned to the repository root, or to `repoDir`.
 
 `repoDir` exists so a test can ask about a throwaway repository: the build
 always lets the cached root lookup decide.
 
 @param args - git subcommand and arguments
 
 @param repoDir - directory to run git in, absent for the repository root
 
 @returns captured stdout and stderr
 
 @example
 ```ts
 const { stdout } = await runGit({ args: ['rev-parse', 'HEAD'] });
 ```
 */
async function runGit(
  {
    args,
    repoDir,
  }: {
    readonly args: readonly string[];
    readonly repoDir?: string;
  },
): Promise<CommandResult> {
  /**
   Directory git runs in: the caller's, or the cached repository root.
   */
  const cwd = repoDir
    ?? await findRootCached({ marker: MISE_MONOREPO, },);
  return runCapture({
    cmd: 'git',
    args,
    cwd,
  },);
}

//endregion Helpers

//region Repository probes

/**
 Reads the current `HEAD` commit SHA of the working repository.
 
 Used as a coarse invalidation key for cached git-derived dates: when the
 SHA matches the one stored in the build manifest, cached dates are still
 accurate and no per-file git probing is needed.
 
 @returns 40-character hexadecimal commit SHA
 
 @example
 ```ts
 const sha = await getHeadSha();
 ```
 */
export async function getHeadSha(): Promise<string> {
  /**
   Captured stdout from `git rev-parse HEAD` containing the 40-char SHA plus newline.
   */
  const { stdout, } = await runGit({ args: [
    'rev-parse',
    'HEAD',
  ], },);
  return stdout.trim();
}

/**
 Checks whether the current repository is a shallow clone.
 
 Shallow clones lack the oldest commits that `git log --reverse --follow`
 needs to derive the publication date. When shallow, {@link getPostDates} falls
 back to the GitHub REST API through `gh` for the "published" lookup.
 
 @returns `true` when the repository is shallow, `false` otherwise
 
 @example
 ```ts
 const shallow = await detectShallow();
 ```
 */
export async function detectShallow(): Promise<boolean> {
  /**
   Captured stdout from `git rev-parse --is-shallow-repository`; trimmed to `true`/`false`.
   */
  const { stdout, } = await runGit({ args: [
    'rev-parse',
    '--is-shallow-repository',
  ], },);
  return stdout.trim()
    === 'true';
}

/**
 Parses `owner/repo` from the `origin` remote URL.
 
 Accepts both SSH (`git@github.com:owner/repo.git`) and HTTPS
 (`https://github.com/owner/repo.git`) remotes. Strips the optional
 trailing `.git` suffix.
 
 @returns `owner/repo` identifier, or {@link ABSENT} when the remote is not GitHub
 
 @example
 ```ts
 const slug = await getGithubSlug(); // 'Aquaticat/Monochromatic'
 ```
 */
/**
 Parses `owner/repo` from a GitHub remote URL.
 
 Accepts both SSH (`git@github.com:owner/repo.git`) and HTTPS
 (`https://github.com/owner/repo.git`) remotes. Strips the optional
 trailing `.git` suffix, while keeping dots that belong to an owner or
 repository name such as `owner/next.js`.
 
 @param url - remote URL as `git remote get-url origin` reports it
 
 @returns `owner/repo` identifier, or {@link ABSENT} when the remote is not GitHub
 
 @example
 ```ts
 githubSlugFromRemoteUrl('git@github.com:owner/next.js.git'); // 'owner/next.js'
 ```
 */
export function githubSlugFromRemoteUrl(url: string,): string | typeof ABSENT {
  /* oxlint-disable no-restricted-syntax/no-regex -- anchored at `$` to parse the trailing `owner/repo[.git]` slug from either SSH or HTTPS GitHub URLs. Input is a bounded remote URL; `[^/]+` matches each path segment with no overlap and the non-greedy repository segment lets the optional trailing `.git` be stripped last. */
  /**
   Regex capture extracting `owner/repo` from either supported URL form.
   */
  const match = /github\.com[:/](?<slug>[^/]+\/[^/]+?)(?:\.git)?$/u.exec(url,);
  /* oxlint-enable no-restricted-syntax/no-regex */
  return match?.groups
    ?.slug
    ?? ABSENT;
}

/**
 Reads `owner/repo` from the `origin` remote URL.
 
 @returns `owner/repo` identifier, or {@link ABSENT} when the remote is not GitHub
 
 @example
 ```ts
 const slug = await getGithubSlug(); // 'Aquaticat/Monochromatic'
 ```
 */
async function getGithubSlug(): Promise<string | typeof ABSENT> {
  try {
    /**
     Captured stdout from `git remote get-url origin`; may be SSH or HTTPS form.
     */
    const { stdout, } = await runGit({ args: [
      'remote',
      'get-url',
      'origin',
    ], },);
    /**
     Trimmed remote URL fed to the slug parser.
     */
    const url = stdout.trim();
    return githubSlugFromRemoteUrl(url,);
  }
  catch (error) {
    tagged({
      tag: getGithubSlug.name,
      l: logger,
    },)
      .debug(`origin remote not resolvable as a GitHub slug; treating as absent (${String(error,)})`,);
    return ABSENT;
  }
}

//endregion Repository probes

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
async function gitLogDates(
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
async function getRepoRelativePath(filePath: string,): Promise<string> {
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
