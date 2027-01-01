/**
 Classify a failed canonical path lookup as an absent path or one that cannot be resolved.

 @module
 */

//region Path failure classification

/**
 Decide why canonicalizing a store path failed.

 Node reports an absent path or dangling link target as ENOENT; any other failure means the path exists or cannot be inspected, so it cannot be resolved to a canonical path.

 @param error - caught canonicalization failure

 @returns `missing` for an absent path, otherwise `unresolvable`

 @example
 ```ts
 pathFailureReason(Object.assign(new Error('gone'), { code: 'ENOENT' }));
 ```
 */
export function pathFailureReason(error: unknown,): 'missing' | 'unresolvable' {
  if (Error.isError(error,)
    && ('code' in error)
    && (error.code === 'ENOENT'))
    return 'missing';
  return 'unresolvable';
}

//endregion Path failure classification
