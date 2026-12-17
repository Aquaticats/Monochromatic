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
