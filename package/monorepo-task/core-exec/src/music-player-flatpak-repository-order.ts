/**
 Path names and upload order of the Flatpak repository.

 Everything new a client may read is uploaded before the summary that names
 it: content-addressed files first, then configuration, refs and the two root
 description files, then `repo/summary.idx.sig`, `repo/summary.idx`,
 `repo/summary.sig`, and `repo/summary` last.

 @module
 */

/**
 Prefix under which the OSTree repository's files are stored.
 */
export const REPOSITORY_PREFIX = 'repo/';

/**
 Bucket key of the legacy summary that OSTree pulls read and that marks a
 complete publication.
 */
export const SUMMARY_PATH = 'repo/summary';

/**
 Bucket key of the legacy summary signature.
 */
export const SUMMARY_SIGNATURE_PATH = 'repo/summary.sig';

/**
 Bucket key of the summary index modern Flatpak clients read.
 */
export const SUMMARY_INDEX_PATH = 'repo/summary.idx';

/**
 Bucket key of the summary index signature.
 */
export const SUMMARY_INDEX_SIGNATURE_PATH = 'repo/summary.idx.sig';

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
 Rank of `repo/summary.idx.sig`.
 */
const RANK_INDEX_SIGNATURE = 2;

/**
 Rank of `repo/summary.idx`.
 */
const RANK_SUMMARY_INDEX = 3;

/**
 Rank of `repo/summary.sig`.
 */
const RANK_SUMMARY_SIGNATURE = 4;

/**
 Rank of `repo/summary`, uploaded last: its presence marks a complete
 publication and OSTree pulls read it.
 */
const RANK_SUMMARY = 5;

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
  if (path === SUMMARY_PATH) return RANK_SUMMARY;
  if (path === SUMMARY_SIGNATURE_PATH) return RANK_SUMMARY_SIGNATURE;
  if (path === SUMMARY_INDEX_PATH) return RANK_SUMMARY_INDEX;
  if (path === SUMMARY_INDEX_SIGNATURE_PATH) return RANK_INDEX_SIGNATURE;
  if (isImmutableRepositoryPath(path,)) return RANK_IMMUTABLE;
  return RANK_OTHER;
}

/**
 Order changed paths so the repository is never seen half-updated.

 Content-addressed files first, then configuration, refs and root description
 files, then `repo/summary.idx.sig`, `repo/summary.idx`, `repo/summary.sig`,
 and `repo/summary` last. Same-rank paths are sorted for a deterministic
 order.

 @param paths - changed bucket keys

 @returns the same keys in upload order

 @example
 ```ts
 flatpakRepositoryUploadOrder(['repo/summary', 'repo/objects/ab/cdef.filez']);
 // ['repo/objects/ab/cdef.filez', 'repo/summary']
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
    return left < right ? -1 : (left > right ? 1 : 0);
  },);
}
