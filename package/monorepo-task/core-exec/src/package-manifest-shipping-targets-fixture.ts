/**
 Reads a package manifest's shipping targets: the folders its exports, main, module and bin entries answer with build
 products, and the target its own package name resolves to.

 @module
 */

//region Constants and types

/**
 Build output root that always counts as a package's own artifact.
 */
const ARTIFACT_PREFIX = 'dist';

/**
 Bundle output root some plugins commit rather than gitignore; its shipping folder comes from the manifest.
 */
const BUNDLE_PREFIX = 'bundle';

/**
 Source target prefix discarded from shipping directories, so an import of source is not mistaken for an artifact.
 */
const SOURCE_PREFIX = 'src/';

/**
 Suffixes naming TypeScript source; a target ending in one outside a build folder is source, not a build product.
 */
const SOURCE_SUFFIXES = ['.ts', '.tsx', '.mts', '.cts',] as const;

/**
 Shipping targets a package manifest names, reduced to the folders that hold build products.
 */
export type ManifestFacts = {
  /** The package's name, for a bare own-name import. */
  readonly name: string;
  /** Folders a build product lives in, relative to the package root. */
  readonly artifactDirs: readonly string[];
  /** The package's `exports` value, when it declares one. */
  readonly exports: unknown;
  /** The package's `main` value, when it declares one. */
  readonly main: string | undefined;
};

//endregion

//region Reading exports

/**
 The first string target inside an `exports` value, following nested conditions and alternatives.

 @param value - an `exports` target or condition table

 @returns the first string target, or undefined when none exists

 @example
 ```ts
 firstStringTarget({ default: './dist/final/index.mjs' });
 ```
 */
function firstStringTarget(value: unknown,): string | undefined {
  if (typeof value === 'string') return value;
  if (Array.isArray(value,)) {
    for (const item of value) {
      const found = firstStringTarget(item,);
      if (found !== undefined) return found;
    }
    return undefined;
  }
  if ((value !== null) && (typeof value === 'object')) {
    for (const item of Object.values(value,)) {
      const found = firstStringTarget(item,);
      if (found !== undefined) return found;
    }
  }
  return undefined;
}

/**
 Every string target in an `exports` value except the source subpaths.

 @param value - an `exports` value

 @returns every shipping target it names

 @example
 ```ts
 shippingTargets('./dist/final/node/index.mjs');
 ```
 */
function shippingTargets(value: unknown,): readonly string[] {
  if (typeof value === 'string') return [value,];
  if (Array.isArray(value,)) {
    return value.flatMap(function targetsOf(item,) {
      return shippingTargets(item,);
    },);
  }
  if ((value !== null) && (typeof value === 'object')) {
    return Object.entries(value,).flatMap(function targetsOfEntry([key, target,],) {
      if ((key === './ts') || key.startsWith('./ts/',)) return [];
      return shippingTargets(target,);
    },);
  }
  return [];
}

/**
 The target an `exports` table answers for a subpath.

 @param options - the manifest's `exports` value and the subpath

 @returns the target string, or undefined when the subpath is not exported

 @example
 ```ts
 exportTargetFor({ exportsField: { '.': './dist/index.mjs' }, subpath: '.' });
 ```
 */
export function exportTargetFor({
  exportsField,
  subpath,
}: {
  readonly exportsField: unknown;
  readonly subpath: string;
},): string | undefined {
  if (typeof exportsField === 'string') return subpath === '.' ? exportsField : undefined;
  if ((exportsField === null) || (typeof exportsField !== 'object') || Array.isArray(exportsField,)) {
    return undefined;
  }
  const entries = Object.entries(exportsField,);
  const conditionalAtRoot = entries.every(function lacksSubpathKey([key,],) {
    return !key.startsWith('.',);
  },);
  if (conditionalAtRoot) return subpath === '.' ? firstStringTarget(exportsField,) : undefined;
  for (const [key, target,] of entries) {
    if (key === subpath) return firstStringTarget(target,);
  }
  return undefined;
}

/**
 Whether a manifest target names source rather than a build product.

 @param target - a target string from `exports`, `main`, `module` or `bin`

 @returns true when the target is source

 @example
 ```ts
 isSourceTarget('./src/index.ts'); // true
 ```
 */
export function isSourceTarget(target: string | undefined,): boolean {
  if (target === undefined) return true;
  const cleaned = target.startsWith('./',) ? target.slice(2,) : target;
  if (cleaned.startsWith(SOURCE_PREFIX,)) return true;
  if (cleaned.startsWith(`${ARTIFACT_PREFIX}/`,) || cleaned.startsWith(`${BUNDLE_PREFIX}/`,)) return false;
  return SOURCE_SUFFIXES.some(function endsWithSource(suffix,) {
    return cleaned.endsWith(suffix,);
  },);
}

//endregion

//region Reading the manifest

/**
 The manifest facts the scan reads: package name, shipping folders and own-name resolution.

 @param manifest - the parsed `package.json`

 @returns the facts

 @example
 ```ts
 manifestFacts({ name: '@scope/x' });
 ```
 */
export function manifestFacts(manifest: Record<string, unknown>,): ManifestFacts {
  const targets: string[] = [];
  for (const field of ['main', 'module', 'bin',]) {
    const value = manifest[field];
    if (typeof value === 'string') targets.push(value,);
    if ((value !== null) && (typeof value === 'object')) {
      for (const entry of Object.values(value,)) {
        if (typeof entry === 'string') targets.push(entry,);
      }
    }
  }
  targets.push(...shippingTargets(manifest['exports'],),);
  const dirs = new Set<string>();
  for (const target of targets) {
    if (isSourceTarget(target,)) continue;
    const cleaned = target.startsWith('./',) ? target.slice(2,) : target;
    const slash = cleaned.lastIndexOf('/');
    const dir = slash === -1 ? cleaned : cleaned.slice(0, slash,);
    // A bare dist root is never an artifact folder: one font asset there would make all of dist an artifact.
    if ((dir !== '') && (dir !== ARTIFACT_PREFIX)) dirs.add(dir,);
  }
  const mainValue = manifest['main'];
  return {
    name: typeof manifest['name'] === 'string' ? manifest['name'] : '',
    artifactDirs: [...dirs,],
    exports: manifest['exports'],
    main: typeof mainValue === 'string' ? mainValue : undefined,
  };
}

//endregion
