/**
 Resolves one specifier against one directory with Node's ESM resolver.
 
 Node's `import.meta.resolve` accepts a parent URL only under an experimental flag, so a short
 synchronous resolver hook redirects its parent URL to a synthetic file under the given base
 directory.
 */
import {
  isBuiltin,
  registerHooks,
} from 'node:module';
import { join, } from 'node:path';
import { pathToFileURL, } from 'node:url';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for cli-fy after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'cli-fy', },);

/**
 Sentinel marking "not found here", returned by the resolution helpers below.
 
 A unique `Symbol` is the genuine-sentinel form the no-nullish-union rule allows: it lets a
 helper signal absence without a `string | undefined` return type, and callers test identity
 against it instead of a nullish check.
 */
export const NOT_FOUND: unique symbol = Symbol('module specifier resolution candidate not found',);

/**
 Result the resolver hook's next step returns; only the URL is read here.
 */
type ResolveHookUrl = {
  /**
   Resolved file URL or built-in module name.
   */
  readonly url: string;
};

/**
 Next resolver step supplied by Node, accepting the parent URL this package substitutes.
 */
type NextResolveWithParentUrl = (
  specifier: string,
  context?: { readonly parentURL: string; },
) => ResolveHookUrl;

/**
 Attempts to resolve a specifier from a given base directory with Node's ESM resolver,
 so a package whose exports map offers only an `import` condition resolves and a dual package
 resolves to its ESM entry.
 
 @param specifier - ESM import specifier (e.g. `lodash`, `@scope/pkg/sub`)
 
 @param baseDir - Directory to resolve from
 
 @returns Resolved file URL string (or the built-in name), or {@link NOT_FOUND} on failure
 
 @example
 ```ts
 resolveFrom({ specifier: 'lodash', baseDir: '/home/user/project' });
 // => 'file:///home/user/project/node_modules/lodash/index.js'
 ```
 */
export function resolveFrom(
  {
    specifier,
    baseDir,
  }: {
    readonly specifier: string;
    readonly baseDir: string;
  },
): string | typeof NOT_FOUND {
  /**
   Tagged logger scoped to this function so log lines identify the call site.
   */
  const rl = tagged({
    tag: resolveFrom.name,
    l,
  },);
  rl.info(`trying base ${baseDir}`,);
  if (isBuiltin(specifier,)) {
    rl.info(`resolved to ${specifier}`,);
    return specifier;
  }
  /**
   Parent URL the temporary resolver hook swaps in for the importing module of this CLI.
   */
  const parentUrl = pathToFileURL(join(
    baseDir,
    'noop.js',
  ),)
    .href;
  /**
   Synchronous hook redirecting only the resolution started below; disposed when this call returns.
   */
  const hooks = registerHooks({
    resolve: function resolve(
      specifierToResolve: string,
      _context: unknown,
      nextResolve: NextResolveWithParentUrl,
    ) {
      return nextResolve(
        specifierToResolve,
        { parentURL: parentUrl, },
      );
    },
  },);
  /**
   Disposes the temporary hook when this call returns, so no other resolution sees its override.
   */
  using cleanup = {
    [Symbol.dispose]: function disposeResolveHook(): void {
      hooks.deregister();
    },
  };
  try {
    /**
     Resolved file URL or built-in name returned by Node's ESM resolver; logged before return for traceability.
     */
    const resolved = import.meta.resolve(specifier,);
    rl.info(`resolved to ${resolved}`,);
    return resolved;
  }
  catch (resolutionError: unknown) {
    rl.info(`not found in ${baseDir}: ${String(resolutionError,)}`,);
    return NOT_FOUND;
  }
}
