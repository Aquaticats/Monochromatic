/**
 Wraps a resource's close method so `await using` closes it when the scope ends, as the repository's lint requires
 instead of `try...finally`.

 @module
 */

/**
 Wraps a close method so `await using` closes the resource when the scope ends.

 @param close - method returning the promise that closes the resource

 @returns disposable whose disposal awaits that close

 @example
 ```ts
 await using contextClosed = closeAResourceAtScopeEnd({ close: () => context.close(), });
 ```
 */
export function closeAResourceAtScopeEnd({ close, }: { readonly close: () => Promise<void>; },): AsyncDisposable {
  return {
    async [Symbol.asyncDispose](): Promise<void> {
      await close();
    },
  };
}
