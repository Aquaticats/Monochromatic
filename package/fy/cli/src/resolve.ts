import {
  findRootCached,
  MISE_MONOREPO,
} from '@monochromatic-dev/fs-path-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  findGlobalResolutionLocations,
  globalBasesHoldingPackage,
} from './global-package-locations.ts';
import {
  NOT_FOUND,
  resolveFrom,
} from './resolve-from.ts';

/**
 Logger root for cli-fy after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'cli-fy', },);

/**
 Wraps {@link findRootCached} to swallow discovery errors and emit a single
 diagnostic log instead. Returns the cached root or {@link NOT_FOUND} when the helper throws
 (i.e. when no `mise.toml` with `[monorepo]` exists above CWD).
 
 @returns Cached monorepo root, or {@link NOT_FOUND} outside a monorepo
 
 @example
 ```ts
 const root = await tryFindMiseMonorepoRoot();
 // => '/home/user/Monochromatic' (or NOT_FOUND outside a workspace)
 ```
 */
async function tryFindMiseMonorepoRoot(): Promise<string | typeof NOT_FOUND> {
  /**
   Tagged logger scoped to this helper so the "no monorepo root" log identifies the call site.
   */
  const rl = tagged({
    tag: tryFindMiseMonorepoRoot.name,
    l,
  },);
  try {
    return await findRootCached({ marker: MISE_MONOREPO, },);
  }
  catch (discoveryError: unknown) {
    rl.info(`no monorepo root found: ${String(discoveryError,)}`,);
    return NOT_FOUND;
  }
}

/**
 Resolves an ESM specifier by searching CWD node_modules, monorepo root node_modules,
 and global package locations in that order.
 
 @param specifier - Bare import specifier to resolve
 
 @returns Resolved file URL string, or a built-in module name
 
 @throws When the specifier cannot be resolved from any location
 
 @example
 ```ts
 await resolveSpecifier({ specifier: 'lodash' });
 // => 'file:///home/user/project/node_modules/lodash/lodash.js'
 ```
 */
export async function resolveSpecifier(
  { specifier, }: { readonly specifier: string; },
): Promise<string> {
  /**
   Tagged logger scoped to this function so log lines identify the call site.
   */
  const rl = tagged({
    tag: resolveSpecifier.name,
    l,
  },);
  /**
   Process working directory; first resolution candidate, also reused in the not-found error message.
   */
  const cwd = process.cwd();

  //region CWD resolution
  rl.info(`resolving "${specifier}" from CWD: ${cwd}`,);
  /**
   Result of the CWD resolution attempt; returned eagerly when resolved so monorepo and global lookups are skipped.
   */
  const fromCwd = resolveFrom({
    specifier,
    baseDir: cwd,
  },);
  if (fromCwd !== NOT_FOUND)
    return fromCwd;
  //endregion CWD resolution

  //region Monorepo root resolution
  /**
   Cached monorepo root populated by {@link findRootCached}.
   
   Stays {@link NOT_FOUND} outside a monorepo or when discovery throws; reused below to
   render the diagnostic line for the not-found error.
   */
  const monorepoRoot = await tryFindMiseMonorepoRoot();
  if ((monorepoRoot !== NOT_FOUND) && (monorepoRoot !== cwd)) {
    rl.info(`trying monorepo root: ${monorepoRoot}`,);
    /**
     Result of resolution anchored at the monorepo root; tried only when the root differs from CWD.
     */
    const fromMonorepo = resolveFrom({
      specifier,
      baseDir: monorepoRoot,
    },);
    if (fromMonorepo !== NOT_FOUND)
      return fromMonorepo;
  }
  //endregion Monorepo root resolution

  //region Global resolution
  /**
   Detected global package locations; final fallback when project-local resolution fails.
   */
  const globalLocations = await findGlobalResolutionLocations();
  /**
   Every global resolution base that actually holds the package directory the specifier names.
   */
  const matchingBases = await globalBasesHoldingPackage({
    locations: globalLocations,
    specifier,
  },);
  for (const baseDir of matchingBases) {
    rl.info(`trying global: ${baseDir}`,);
    /**
     Result of resolution anchored where the global package directory stands.
     */
    const fromGlobal = resolveFrom({
      specifier,
      baseDir,
    },);
    if (fromGlobal !== NOT_FOUND)
      return fromGlobal;
  }
  //endregion Global resolution

  /**
   Diagnostic line included in the thrown error only when a monorepo root was discovered.
   */
  const monorepoLine = monorepoRoot !== NOT_FOUND
    ? `  - Monorepo root: ${monorepoRoot}\n`
    : '';
  /**
   Diagnostic lines included in the thrown error only for global locations that were detected.
   */
  const globalLine = globalLocations
    .map(function labelOfLocation(location,) {
      return `  - Global: ${location.label}\n`;
    },)
    .join('',);
  throw new Error(
    `Cannot resolve "${specifier}" from any of:\n  - CWD: ${cwd}\n${monorepoLine}${globalLine}Install the package first (e.g. pnpm add <package>)`,
  );
}
