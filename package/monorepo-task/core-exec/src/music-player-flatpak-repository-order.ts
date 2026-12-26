/**
 Path names and upload order of the Flatpak repository.

 Everything new a client may read is uploaded before the summary that names
 it: content-addressed files first, then configuration, refs and the two root
 description files, then the legacy summary pair and summary index signature,
 and `repo/summary.idx` last.

 @module
 */

/**
 Prefix under which the OSTree repository's files are stored.
 */
export const REPOSITORY_PREFIX = 'repo/';

/**
 Bucket key of the summary index modern Flatpak clients read.
 */
export const SUMMARY_INDEX_PATH = 'repo/summary.idx';

/**
 Prefixes of content-addressed files: their name is their content.
 */
export const IMMUTABLE_PREFIXES: readonly string[] = [
  'repo/objects/',
  'repo/deltas/',
  'repo/delta-indexes/',
  'repo/summaries/',
];

/**
 Legacy summary files, before {@link SUMMARY_INDEX_PATH}.
 */
export const LEGACY_SUMMARY_PATHS: readonly string[] = [
  'repo/summary',
  'repo/summary.sig',
  'repo/summary.idx.sig',
];

/**
 Whether a path is content-addressed.

 @param path - bucket key

 @returns `true` under {@link IMMUTABLE_PREFIXES}

 @example
 ```ts
 isImmutableRepositoryPath('repo/objects/ab/cdef.filez'); // true
 ```
 */
export function isImmutableRepositoryPath(path: string,): boolean {
  return IMMUTABLE_PREFIXES.some(function holds(prefix: string,): boolean {
    return path.startsWith(prefix,);
  },);
}

/**
 Whether a path is a mutable repository file: under `repo/` but not
 content-addressed.

 @param path - bucket key

 @returns `true` for summary files, `config` and refs

 @example
 ```ts
 isMutableRepositoryPath('repo/summary'); // true
 ```
 */
export function isMutableRepositoryPath(path: string,): boolean {
  return path.startsWith(REPOSITORY_PREFIX,) && (!isImmutableRepositoryPath(path,));
}

/**
 Rank of content-addressed files, uploaded first.
 */
const RANK_IMMUTABLE = 0;

/**
 Rank of configuration, refs and root description files.
 */
const RANK_OTHER = 1;

/**
 Rank of legacy summary files.
 */
const RANK_LEGACY_SUMMARY = 2;

/**
 Rank of `repo/summary.idx`, uploaded last.
 */
const RANK_SUMMARY_INDEX = 3;

/**
 Ordering rank of one changed path.

 @param path - bucket key

 @returns smaller numbers upload earlier

 @example
 ```ts
 uploadRankOf('repo/objects/ab/cdef.filez'); // 0
 ```
 */
function uploadRankOf(path: string,): number {
  if (path === SUMMARY_INDEX_PATH) return RANK_SUMMARY_INDEX;
  if (LEGACY_SUMMARY_PATHS.includes(path,)) return RANK_LEGACY_SUMMARY;
  if (isImmutableRepositoryPath(path,)) return RANK_IMMUTABLE;
  return RANK_OTHER;
}

/**
 Order changed paths so the repository is never seen half-updated.

 Content-addressed files first, then configuration, refs and root description
 files, then legacy summary files, then `repo/summary.idx` last. Same-rank
 paths are sorted for a deterministic order.

 @param paths - changed bucket keys

 @returns the same keys in upload order

 @example
 ```ts
 flatpakRepositoryUploadOrder(['repo/summary.idx', 'repo/objects/ab/cdef.filez']);
 // ['repo/objects/ab/cdef.filez', 'repo/summary.idx']
 ```
 */
export function flatpakRepositoryUploadOrder(paths: readonly string[],): readonly string[] {
  return paths.toSorted(function compare(
    left: string,
    right: string,
  ): number {
    /**
     Rank difference between the two keys.
     */
    const rankDifference = uploadRankOf(left,) - uploadRankOf(right,);
    if (rankDifference !== 0) return rankDifference;
    /**
     Position of the left key among legacy summary files.
     */
    const leftSummary = LEGACY_SUMMARY_PATHS.indexOf(left,);
    /**
     Position of the right key among legacy summary files.
     */
    const rightSummary = LEGACY_SUMMARY_PATHS.indexOf(right,);
    if ((leftSummary !== (-1)) && (rightSummary !== (-1))
      && (leftSummary !== rightSummary)) {
      return leftSummary - rightSummary;
    }
    return left < right ? -1 : (left > right ? 1 : 0);
  },);
}
