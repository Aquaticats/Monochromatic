/**
 Path names and the upload order of the Flatpak repository the release step
 publishes.

 Everything new that a client might read is uploaded before the summary that
 names it:
 content-addressed files first,
 then configuration, refs and the two root description files,
 then the legacy summary pair and the summary index signature,
 and `repo/summary.idx` last among the repository files.
 The index `repository-index.json`, which only the release step reads, is
 uploaded after everything else.

 @module
 */

/**
 Prefix under which the OSTree repository's files are stored.
 */
export const REPOSITORY_PREFIX = 'repo/';

/**
 Bucket key of the list of published files the release step reads and writes.
 */
export const REPOSITORY_INDEX_PATH = 'repository-index.json';

/**
 Bucket key of the summary index that tells modern Flatpak clients the current
 summary.
 */
export const SUMMARY_INDEX_PATH = 'repo/summary.idx';

/**
 Prefixes of content-addressed repository files: their name is their content,
 so a URL never changes meaning.
 */
export const IMMUTABLE_PREFIXES: readonly string[] = [
  'repo/objects/',
  'repo/deltas/',
  'repo/delta-indexes/',
  'repo/summaries/',
];

/**
 Legacy summary files in the order they are uploaded, before
 {@link SUMMARY_INDEX_PATH}.
 */
export const LEGACY_SUMMARY_PATHS: readonly string[] = [
  'repo/summary',
  'repo/summary.sig',
  'repo/summary.idx.sig',
];

/**
 Whether a repository path is content-addressed.

 @param path - bucket key of a repository file

 @returns `true` for a file under one of {@link IMMUTABLE_PREFIXES}

 @example
 ```ts
 isImmutableRepositoryPath('repo/objects/ab/cdef.filez'); // true
 isImmutableRepositoryPath('repo/summary.idx'); // false
 ```
 */
export function isImmutableRepositoryPath(path: string,): boolean {
  return IMMUTABLE_PREFIXES.some(function holds(prefix: string,): boolean {
    return path.startsWith(prefix,);
  },);
}

/**
 Whether a repository path is a mutable file: under `repo/` but not
 content-addressed (the summary files, `config` and the refs).

 @param path - bucket key of a repository file

 @returns `true` for a mutable repository file

 @example
 ```ts
 isMutableRepositoryPath('repo/summary'); // true
 isMutableRepositoryPath('repo/objects/ab/cdef.filez'); // false
 ```
 */
export function isMutableRepositoryPath(path: string,): boolean {
  return path.startsWith(REPOSITORY_PREFIX,) && (!isImmutableRepositoryPath(path,));
}

/**
 Rank of the content-addressed files, which go first.
 */
const RANK_IMMUTABLE = 0;

/**
 Rank of configuration, refs and the root description files.
 */
const RANK_OTHER = 1;

/**
 Rank of the legacy summary pair and summary index signature.
 */
const RANK_LEGACY_SUMMARY = 2;

/**
 Rank of `repo/summary.idx`, last among the repository files.
 */
const RANK_SUMMARY_INDEX = 3;

/**
 Rank of `repository-index.json`, after every repository file.
 */
const RANK_REPOSITORY_INDEX = 4;

/**
 Ordering rank of one changed path.

 @param path - bucket key of a changed file

 @returns smaller numbers upload earlier

 @example
 ```ts
 uploadRankOf('repo/objects/ab/cdef.filez'); // 0
 uploadRankOf('repository-index.json'); // 4
 ```
 */
function uploadRankOf(path: string,): number {
  if (path === REPOSITORY_INDEX_PATH) return RANK_REPOSITORY_INDEX;
  if (path === SUMMARY_INDEX_PATH) return RANK_SUMMARY_INDEX;
  if (LEGACY_SUMMARY_PATHS.includes(path,)) return RANK_LEGACY_SUMMARY;
  if (isImmutableRepositoryPath(path,)) return RANK_IMMUTABLE;
  return RANK_OTHER;
}

/**
 Order changed paths so the repository is never seen half-updated.

 Content-addressed files go first,
 then configuration, refs and the root description files,
 then the legacy summary files,
 then `repo/summary.idx`,
 and `repository-index.json` last.
 Paths of the same rank are sorted, so the order is deterministic.

 @param paths - changed bucket keys

 @returns the same keys in upload order

 @example
 ```ts
 flatpakRepositoryUploadOrder(['repo/summary.idx', 'repo/objects/ab/cdef.filez']);
 // ['repo/objects/ab/cdef.filez', 'repo/summary.idx']
 ```
 */
export function flatpakRepositoryUploadOrder(paths: readonly string[],): readonly string[] {
  return paths.toSorted(function compare(left: string, right: string,): number {
    const rankDifference = uploadRankOf(left,) - uploadRankOf(right,);
    if (rankDifference !== 0) return rankDifference;
    const leftSummary = LEGACY_SUMMARY_PATHS.indexOf(left,);
    const rightSummary = LEGACY_SUMMARY_PATHS.indexOf(right,);
    if ((leftSummary !== (-1)) && (rightSummary !== (-1)) && (leftSummary !== rightSummary)) {
      return leftSummary - rightSummary;
    }
    return left < right ? -1 : (left > right ? 1 : 0);
  },);
}
