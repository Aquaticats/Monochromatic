/**
 Runtime type guards for values that arrive as `unknown`.

 Every guard here answers one question the type system cannot: whether a value
 read from JSON, a network response or a caught throw matches a shape the
 caller may then use. The checks use the language's own predicates, so loading a
 guard loads no library, and the shapes this repository narrows on stay one
 spelling each instead of one per module.

 `has-error-code.ts` and `error-code-in.ts` build on `is-errno-exception.ts`,
 so the requirement that a value be a real error has one body. This module
 re-exports all five.

 @module
 */

export { errorCodeIn, } from './error-code-in.ts';
export { hasErrorCode, } from './has-error-code.ts';
export { isErrnoException, } from './is-errno-exception.ts';
export { isRecord, } from './is-record.ts';
export { isUnknownArray, } from './is-unknown-array.ts';
