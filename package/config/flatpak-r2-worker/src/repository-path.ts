/**
 Path validation, cache policy and content types for the Flatpak repository
 files this Worker serves.

 The repository tree is static: content-addressed files never change meaning,
 the summary pointers change on every release, and configuration and the two
 `.flatpakrepo`/`.flatpakref` files change only when the signing key does.

 @module
 */

/**
 Cache policy for content-addressed files: a year, and never revalidate.
 */
export const IMMUTABLE_CACHE_CONTROL = 'public, max-age=31536000, immutable';

/**
 Cache policy for the summary pointers and their signatures: never store them,
 so every client asks this Worker for the current ones.
 */
export const NO_STORE_CACHE_CONTROL = 'no-store';

/**
 Cache policy for the remaining repository files: store, but revalidate each use.
 */
export const NO_CACHE_CONTROL = 'no-cache';

/**
 Path prefixes of content-addressed files under the repository's `repo/`
 prefix, each ending in the slash that closes the section.
 */
const IMMUTABLE_PREFIXES: readonly string[] = [
  'repo/objects/',
  'repo/deltas/',
  'repo/delta-indexes/',
  'repo/summaries/',
];

/**
 The mutable summary files and their detached signatures.
 */
const SUMMARY_PATHS: ReadonlySet<string> = new Set([
  'repo/summary',
  'repo/summary.idx',
  'repo/summary.sig',
  'repo/summary.idx.sig',
]);

/**
 Characters a repository path may contain, besides letters and digits: the
 OSTree section separators, file-name dots, hyphens, underscores and the plus
 sign delta names carry.
 */
const PATH_CHARACTERS = 'abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ._-+/';

/**
 Whether a request path names a repository file this Worker may touch.

 Every segment must be non-empty, none may be `.` or `..`, and the whole path
 uses only {@link PATH_CHARACTERS}. A leading slash is not accepted: the caller
 strips the one URL pathnames begin with.

 @param path - URL pathname without its leading slash

 @returns `true` when every segment is safe and the path is non-empty

 @example
 ```ts
 isRepositoryPath('repo/objects/ab/cdef.filez'); // true
 isRepositoryPath('repo/../secret'); // false
 isRepositoryPath(''); // false
 ```
 */
export function isRepositoryPath(path: string,): boolean {
  if (path === '') {
    return false;
  }
  for (const character of path) {
    if (!PATH_CHARACTERS.includes(character,)) {
      return false;
    }
  }
  for (const segment of path.split('/',)) {
    if ((segment === '') || (segment === '.') || (segment === '..')) {
      return false;
    }
  }
  return true;
}

/**
 Cache-Control value for one repository path.

 @param path - repository path without a leading slash

 @returns the cache policy for that path

 @example
 ```ts
 cacheControlForPath('repo/objects/ab/cdef.filez'); // IMMUTABLE_CACHE_CONTROL
 cacheControlForPath('repo/summary.idx'); // NO_STORE_CACHE_CONTROL
 cacheControlForPath('repo/config'); // NO_CACHE_CONTROL
 ```
 */
export function cacheControlForPath(path: string,): string {
  if (IMMUTABLE_PREFIXES.some(function holds(prefix: string,): boolean {
    return path.startsWith(prefix,);
  },)) {
    return IMMUTABLE_CACHE_CONTROL;
  }
  if (SUMMARY_PATHS.has(path,)) {
    return NO_STORE_CACHE_CONTROL;
  }
  return NO_CACHE_CONTROL;
}

/**
 Content-Type for one repository path.

 @param path - repository path without a leading slash

 @returns the media type to answer with

 @example
 ```ts
 mediaTypeForPath('music-player.flatpakrepo'); // 'text/plain; charset=utf-8'
 mediaTypeForPath('repository-index.json'); // 'application/json'
 mediaTypeForPath('repo/objects/ab/cdef.filez'); // 'application/octet-stream'
 ```
 */
export function mediaTypeForPath(path: string,): string {
  if (path.endsWith('.json',)) {
    return 'application/json';
  }
  if (path.endsWith('.flatpakrepo',) || path.endsWith('.flatpakref',) || (path === 'repo/config')) {
    return 'text/plain; charset=utf-8';
  }
  return 'application/octet-stream';
}
