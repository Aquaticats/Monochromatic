/**
 Repository probes for HEAD, shallow status, and the GitHub origin slug.
 
 @module
 */

import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  ABSENT,
  runGit,
} from './git-dates-command.ts';

/**
 Host marker searched in a remote URL.
 */
const GITHUB_HOST_MARKER = 'github.com';

/**
 Suffix stripped from a GitHub repository segment when a character remains before it.
 */
const GIT_SUFFIX = '.git';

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
 Parses `owner/repo` from the text after a GitHub host marker.
 
 Accepts exactly two slash-separated segments ending at the end of the text,
 stripping a trailing `.git` from the second only when that leaves at least
 one character. The second segment keeps dots, so `owner/next.js` stays whole.
 
 @param candidate - remote URL text after `github.com:` or `github.com/`
 
 @returns `owner/repo` identifier, or {@link ABSENT} when no two-segment slug ends the text
 */
function parseOwnerRepoFromMarker(candidate: string,): string | typeof ABSENT {
  /**
   Position of the only slash, or -1 when there is none.
   */
  const ownerEnd = candidate.indexOf('/',);
  if (ownerEnd <= 0)
    return ABSENT;
  if (candidate.includes(
    '/',
    ownerEnd + 1,
  ))
    return ABSENT;
  /**
   Repository segment after the slash, which must not be empty.
   */
  const repository = candidate.slice(ownerEnd + 1,);
  if (repository.length === 0)
    return ABSENT;
  /**
   Repository segment without its trailing `.git` when a non-empty stem precedes it.
   */
  const repositoryStem = (repository.endsWith(GIT_SUFFIX,)
    && (repository.length > GIT_SUFFIX.length))
    ? repository.slice(
      0,
      -GIT_SUFFIX.length,
    )
    : repository;
  return `${
    candidate.slice(
      0,
      ownerEnd,
    )
  }/${repositoryStem}`;
}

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
  for (let searchFrom = 0;;) {
    /**
     Next GitHub host marker at or after the search cursor, or -1 when none remains.
     */
    const markerIndex = url.indexOf(
      GITHUB_HOST_MARKER,
      searchFrom,
    );
    if (markerIndex === (-1))
      return ABSENT;
    /**
     Index of the separator immediately after the host marker.
     */
    const separatorIndex = markerIndex + GITHUB_HOST_MARKER.length;
    /**
     Character after the host marker, which must be `:` or `/`.
     */
    const separator = url.charAt(separatorIndex,);
    if ((separator === ':') || (separator === '/')) {
      /**
       Slug parsed from the text after the separator.
       */
      const slug = parseOwnerRepoFromMarker(url.slice(separatorIndex + 1,),);
      if (slug !== ABSENT)
        return slug;
    }
    searchFrom = markerIndex + 1;
  }
}

/**
 Reads `owner/repo` from the `origin` remote URL.
 
 @returns `owner/repo` identifier, or {@link ABSENT} when the remote is not GitHub
 
 @example
 ```ts
 const slug = await getGithubSlug(); // 'Aquaticat/Monochromatic'
 ```
 */
export async function getGithubSlug(): Promise<string | typeof ABSENT> {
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
