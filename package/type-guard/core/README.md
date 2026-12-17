# type-guard-core

Ready to publish.

Runtime type guards for values that arrive as `unknown`.

`@sindresorhus/is` supplies the primitive predicates;
this package owns the guards the library does not hold,
so a shape the repository narrows on has one body instead of one per module.
`isRecord` was copied into dozens of files,
`isErrnoException` into six modules that disagreed about what they accept,
the ENOENT-style guards into modules that narrowed the caught value in different ways,
and `isUnknownArray` into five packages with no owner.

## `isRecord`

Returns whether a value is a record:
an object that is neither `null`,
nor an array,
nor a function.
The narrowed type is `Readonly<Record<string, unknown>>`,
because a value that only passed "it is a record" has not been validated past
its shape,
so a caller that wants to change a field builds a new record.

Accepted:
plain objects,
objects with a `null` prototype,
class instances,
`Map`,
`Date`,
and errors.
Rejected:
`null`,
`undefined`,
arrays,
functions,
and every other primitive.

```ts
// package/type-guard/core/src/is-record.ts
isRecord({ field: 'value', }); // true
isRecord([]); // false
```

The function exclusion is deliberate:
`@sindresorhus/is`'s `object` predicate counts functions as objects,
while the copies this package replaces tested `typeof value === 'object'`,
which never matches a function.

## `isUnknownArray`

Returns whether a value is an array,
narrowing to `readonly unknown[]`.
The check is `@sindresorhus/is`'s `array` predicate,
which accepts exactly what `Array.isArray` accepts;
the library predicate narrows to the mutable `unknown[]`,
so this guard keeps the read-only view.
`null`,
records,
strings,
typed arrays,
sets and maps are rejected.

```ts
// package/type-guard/core/src/is-unknown-array.ts
isUnknownArray([1]); // true
isUnknownArray({}); // false
```

## `isErrnoException`

Returns whether a thrown value is an error carrying an errno `code`,
narrowing to `NodeJS.ErrnoException`.

```ts
// package/type-guard/core/src/is-errno-exception.ts
const error: NodeJS.ErrnoException = new Error('missing');
error.code = 'ENOENT';
isErrnoException(error); // true
isErrnoException({ code: 'ENOENT' }); // false
```

The body requires a real error as well as a code.
Node's filesystem and process functions throw genuine errors,
so a bare object shaped like an errno came from some other thrower,
and reading its `code` as a missing path would swallow that failure.
`package/wg/cli-quicker` settled this body and its test suite;
this package takes both over,
so the strict spelling is the one every caller reaches.

## `hasErrorCode`

Returns whether a thrown value is an error whose `code` equals the named code.
The code is the caller's argument,
so `ENOENT` for a missing entry and `ENOTDIR` for a path component that is a file stay explicit decisions
at each call site.
The Error requirement comes from `isErrnoException`,
so an errno-shaped plain object never matches.

```ts
// package/type-guard/core/src/has-error-code.ts
const error: NodeJS.ErrnoException = Object.assign(new Error('missing'), { code: 'ENOENT' });
hasErrorCode({ error, code: 'ENOENT' }); // true
hasErrorCode({ error, code: 'ENOTDIR' }); // false
```

## `errorCodeIn`

Returns whether a thrown value is an error whose string `code` is in the caller's set.
The set is the caller's argument,
so a decision that treats `ENOENT` and `ENOTDIR` alike names both,
while a code outside the set remains a failure to rethrow.
A non-string `code` never matches.

```ts
// package/type-guard/core/src/error-code-in.ts
const absentCodes: ReadonlySet<string> = new Set(['ENOENT', 'ENOTDIR']);
const error: NodeJS.ErrnoException = Object.assign(new Error('missing'), { code: 'ENOENT' });
errorCodeIn({ error, codes: absentCodes }); // true
```

## Absence sentinels are not owned here

A module that reports "the value is absent" declares its own `unique symbol`
marker,
because TypeScript gives no way to build one:
a function cannot return `unique symbol` (`TS1335`),
and a call result cannot initialize a `unique symbol` constant (`TS2322`).
`doc/howto/absence-marker-sentinel.md` states the convention,
and why this package exports no factory for it.

## Usage

```ts
import {
  errorCodeIn,
  hasErrorCode,
  isErrnoException,
  isRecord,
  isUnknownArray,
} from '@monochromatic-dev/type-guard-core/ts';

declare const payload: unknown;

if (!isRecord(payload,)) {
  throw new Error('response body is not a record',);
}

const { result, } = payload;
```

Source imports use the package's `/ts` subpath,
per `doc/decision/workspace-ts-source-imports.md`.
