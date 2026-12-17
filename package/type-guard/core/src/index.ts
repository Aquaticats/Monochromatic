/**
 Runtime type guards for values that arrive as `unknown`.

 Every guard here answers one question the type system cannot: whether a value
 read from JSON, a network response or a caught throw matches a shape the
 caller may then use. `@sindresorhus/is` supplies the primitive predicates;
 this package owns only the guards the library does not hold, so the shapes
 this repository narrows on stay one spelling each instead of one per module.

 `is-record.ts` and `is-unknown-array.ts` import only from `@sindresorhus/is`;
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
