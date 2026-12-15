/**
 TypeScript fork of [`p-memoize`](https://github.com/sindresorhus/p-memoize) by
 Sindre Sorhus (MIT): memoize promise-returning and async functions.
 
 Rewritten to this repository's TypeScript standards with the upstream
 `p-memoize` 9.0.0 memoization semantics preserved (see the package README
 for what changed since 8.0.0, which the fork was first derived from): cache
 keys derive from the argument tuple, the cache holds only fulfilled values, concurrent
 calls on one key share one promise, `shouldCache` gates writes after
 fulfillment, and rejections are never cached. The lint-mandated API-shape
 deviations are: `pMemoize` takes one destructured `{ fn, options }` object
 instead of upstream's positional parameters, and a memoized call passes
 an `args` tuple instead of a rest parameter. Clearing and decoration
 validation throw named `TypeError` subclasses instead of bare `TypeError`
 values; the package README lists the classes.
 
 @example
 ```ts
 import { pMemoize, } from '\@monochromatic-dev/upstream-fork-p-memoize';
 
 const memoized = pMemoize({
   fn: async function fetchUser(id: string): Promise<string> {
     return `user-${id}`;
   },
 },);
 
 const results = await Promise.all([
   memoized({ args: ['a'], },),
   memoized({ args: ['a'], },),
 ]);
 ```
 
 @packageDocumentation
 */

export {
  CacheDisabledError,
  NonMethodDecorationError,
  NotMemoizedError,
  PropertyDescriptorMissingError,
  PrivateMethodDecorationError,
  UnclearableCacheError,
} from './errors.ts';

export {
  type AnyAsyncFunction,
  type CacheStorage,
  type ShouldCache,
} from './cache-storage.ts';

export {
  type MemoizedCall,
  type MemoizedFunction,
  type MemoizeOptions,
  pMemoize,
} from './p-memoize.ts';

export {
  pMemoizeDecorator,
} from './p-memoize-decorator.ts';

export {
  pMemoizeClear,
} from './p-memoize-clear.ts';

// Exported for built-artifact tests: the function-identity copy's legal,
// skipped, and default-flag paths are only observable with hand-crafted
// source and target properties.
export {
  mimicFunction,
} from './mimic-function.ts';

// Exported for built-artifact tests: the marker a caching-disabled memoized
// function is registered under carries a description that consumers reaching
// it through the `./ts/*` subpath can read.
export {
  CACHE_DISABLED,
} from './memoized-cache-store.ts';
