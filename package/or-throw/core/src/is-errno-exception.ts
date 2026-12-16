/**
 `isErrnoException`: narrow a caught value to a Node error carrying an errno code.
 
 @module
 */

/**
 Returns whether a thrown value is an error whose `code` names an errno
 condition.
 
 Node's filesystem and process functions throw genuine `Error` instances
 whose `code` names the condition, so the code is read only from a real
 error: a bare object shaped like an errno comes from some other thrower,
 and reading its `code` as a missing path would swallow that failure.
 `Error.isError` accepts genuine errors from any realm and rejects
 error-shaped plain objects.
 
 @param error - Caught value, usually a `catch` binding.
 
 @returns Whether the value is an error carrying an errno code.
 
 @example
 ```ts
 const error: NodeJS.ErrnoException = new Error('missing');
 error.code = 'ENOENT';
 isErrnoException(error); // true
 isErrnoException({ code: 'ENOENT' }); // false
 ```
 */
export function isErrnoException(error: unknown,): error is NodeJS.ErrnoException {
  return Error.isError(error,)
    && ('code' in error);
}
