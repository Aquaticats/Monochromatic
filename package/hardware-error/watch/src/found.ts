// One way to say "a value, or nothing" without a nullish union, which this repository models with a
// discriminated pair: the caller narrows on `found` and every later read is the value alone.

/**
 A value that may be absent.
 The found branch carries the value and the other branch carries nothing, so a reader narrows once and
 then works with `T`; the type holds no `null` and no `undefined`.
 */
export type Found<T> =
  | Readonly<{
    found: true;
    value: T
  }>
    | Readonly<{
      found: false;
      /**
       Whether the operating system refused the read, rather than the file or folder being absent.
       */
      denied?: boolean
    }>;

/**
 The absent branch, as one shared value.
 
 @example
 ```ts
 const missing = NOT_FOUND;
 ```
 */
export const NOT_FOUND: Readonly<{ found: false }> = { found: false, };

/**
 The absent branch a refused read takes, so a caller can tell "this machine does not have it" from
 "this account may not read it".
 
 @example
 ```ts
 const refused = DENIED; // { found: false, denied: true }
 ```
 */
export const DENIED: Readonly<{
  found: false;
  denied: true;
}> = {
  found: false,
  denied: true,
};

/**
 Wraps a value that is there.
 
 @param value - the value
 
 @returns the found branch carrying it

 @example
 ```ts
 found(3,).value; // 3
 ```
 */
export function found<T,>(value: T,): Found<T> {
  return {
    found: true,
    value,
  };
}

/**
 Whether a caught value is the operating system's "no such file or directory".
 The watcher reads many files a kernel or a device may not publish, so this answer decides between
 "this source is absent" and "this source is there and refused", which are different facts.
 
 @param error - a caught value
 
 @returns true when the error is `ENOENT`

 @example
 ```ts
 const error = new Error('ENOENT: no such file',);
 error.code = 'ENOENT';
 isMissingFile(error,); // true
 ```
 */
export function isMissingFile(error: unknown,): boolean {
  return (Error.isError(error,))
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 Whether a caught value is the operating system refusing this account the read.
 
 @param error - a caught value
 
 @returns true when the error is `EACCES` or `EPERM`

 @example
 ```ts
 const error = new Error('EACCES: permission denied',);
 error.code = 'EACCES';
 isDenied(error,); // true
 ```
 */
export function isDenied(error: unknown,): boolean {
  return (Error.isError(error,))
    && ('code' in error)
    && ((error.code === 'EACCES') || (error.code === 'EPERM'));
}

/**
 One entry of a counted record, as a deeply readonly pair, so a callback's parameter is readonly without
 naming a mutable tuple.
 
 @param record - a record of numbers, such as the counters keyed by name
 
 @returns one readonly pair per key, in the record's own order

 @example
 ```ts
 pairsOf({ MCE: 0, }); // [['MCE', 0]]
 ```
 */
export function pairsOf(record: Readonly<Record<string, number>>,): readonly (readonly [
  string,
  number
])[] {
  return Object.keys(record,)
    .map(function toPair(name,) {
      return [
        name,
        record[name] ?? 0,
      ] as const;
    },);
}
