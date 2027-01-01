/**
 Promise-or-thenable guard for the `rejects` and `resolves` modifiers,
 refusing a non-promise subject instead of asserting on the raw value.

 Split from `expect.ts` so that module stays under the line limit.

 @module
 */

/**
 Whether a value can be awaited as a promise,
 so a non-promise subject is refused instead of asserted on as-is.

 @param value - subject passed to `rejects` or `resolves`

 @returns true when the value exposes a callable `then`
 */
function isPromiseLike(value: unknown,): value is PromiseLike<unknown> {
  if (value === null)
    return false;
  if (((typeof value) !== 'object') && ((typeof value) !== 'function'))
    return false;
  /**
   Possible then member of the candidate promise,
   read once so the membership test cannot mix operators.
   */
  const { then, } = value as { readonly then?: unknown, };
  return (typeof then) === 'function';
}

/**
 Returns the promise or thenable a promise modifier may await,
 or throws a TypeError naming the modifier that received a non-promise.

 @param subject - Subject passed to `expect(...)` before `rejects` or `resolves`

 @param modifier - Promise modifier that rejected the subject

 @returns the same subject narrowed to awaitable promise-like shape

 @throws TypeError when the subject has no callable `then`

 @example
 ```ts
 promiseSubjectOf({ subject: Promise.resolve(1), modifier: 'resolves', });
 ```
 */
export function promiseSubjectOf({
  subject,
  modifier,
}: {
  readonly subject: unknown;
  readonly modifier: 'rejects' | 'resolves';
},): PromiseLike<unknown> {
  if (!isPromiseLike(subject,)) {
    throw new TypeError(
      `expect(...).${modifier} requires a promise or thenable, but the received value has no callable then method; await the value and assert on it directly.`,
    );
  }
  return subject;
}
