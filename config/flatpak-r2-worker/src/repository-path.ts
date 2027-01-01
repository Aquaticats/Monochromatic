/**
 Path validation, cache policy and content types for the Flatpak repository
 files this Worker serves.

 The served tree is the OSTree repository under `repo/` plus the two root
 description files; no other path exists.

 @module
 */

/**
 Cache policy for content-addressed files: a year, never revalidate.
 */
export const IMMUTABLE_CACHE_CONTROL = 'public, max-age=31536000, immutable';

/**
 Cache policy for summary pointers and their signatures: never store.
 */
export const NO_STORE_CACHE_CONTROL = 'no-store';

/**
 Cache policy for the remaining repository files: store, revalidate each use.
 */
export const NO_CACHE_CONTROL = 'no-cache';

/**
 Prefixes of content-addressed files under `repo/`.
 */
const IMMUTABLE_PREFIXES: readonly string[] = [
  'repo/objects/',
  'repo/deltas/',
  'repo/delta-indexes/',
  'repo/summaries/',
];

/**
 Mutable summary files and their signatures.
 */
const SUMMARY_PATHS: ReadonlySet<string> = new Set([
  'repo/summary',
  'repo/summary.idx',
  'repo/summary.sig',
  'repo/summary.idx.sig',
]);

/**
 Root description files the repository publishes.
 */
const ROOT_PATHS: ReadonlySet<string> = new Set([
  'music-player.flatpakrepo',
  'music-player.flatpakref',
]);

/**
 Characters a repository path may contain.
 */
const PATH_CHARACTERS = 'abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ._-+/';

/**
 Whether a request path names a repository file this Worker may touch.

 Only `repo/...` paths and the two root description files are accepted; every
 segment must be non-empty and none `.` or `..`.

 @param path - URL pathname without its leading slash

 @returns `true` when the path is a served repository path

 @example
 ```ts
 isRepositoryPath('repo/objects/ab/cdef.filez'); // true
 isRepositoryPath('music-player.flatpakrepo'); // true
 isRepositoryPath('repository-index.json'); // false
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
    if (segment === '') return false;
    if (segment === '.') return false;
    if (segment === '..') return false;
  }
  return path.startsWith('repo/',) || ROOT_PATHS.has(path,);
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
 mediaTypeForPath('repo/objects/ab/cdef.filez'); // 'application/octet-stream'
 ```
 */
export function mediaTypeForPath(path: string,): string {
  if (path.endsWith('.flatpakrepo',)) return 'text/plain; charset=utf-8';
  if (path.endsWith('.flatpakref',)) return 'text/plain; charset=utf-8';
  if (path === 'repo/config') return 'text/plain; charset=utf-8';
  return 'application/octet-stream';
}
