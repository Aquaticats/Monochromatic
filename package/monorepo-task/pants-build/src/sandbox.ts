/**
 Builds `sandbox-deps.json` from pnpm-lock.yaml for the sandbox setup script.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-magic-numbers -- scoped suppression justified in README.md */
/* oxlint-disable eslint/prefer-destructuring -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */

import {
  existsSync,
  readFileSync,
} from 'node:fs';
import {
  join,
  resolve,
} from 'node:path';

/**
 Direct dependencies of one pnpm-lock importer.
 */
type LockDependency = {
  readonly version: string;
};

/**
 Direct dependencies by importer path and name.
 */
type LockImporters = ReadonlyMap<string, ReadonlyMap<string, LockDependency>>;

/**
 Unquote one scalar from pnpm-lock.yaml.

 @param raw - scalar text after the colon

 @returns unquoted value
 */
function yamlScalar(raw: string,): string {
  /**
   Value used by this step.
   */
  const value = raw.trim();
  if ((value.startsWith("'",) && value.endsWith("'",))
    || (value.startsWith('"',) && value.endsWith('"',))) {
    return value.slice(
      1,
      -1,
    );
  }
  return value;
}

/**
 Parse the dependency names and versions of every importer in pnpm-lock.yaml.

 The lockfile's importers table has a fixed indentation shape, so this reads
 only the lines it needs instead of adding a YAML runtime dependency.

 @param text - pnpm-lock.yaml contents

 @returns importer dependencies keyed by importer path
 */
export function parseLockImporters(text: string,): LockImporters {
  /**
   Value used by this step.
   */
  const importers = new Map<string, Map<string, LockDependency>>();
  /**
   Value used by this step.
   */
  let importer: string | null = null;
  /**
   Value used by this step.
   */
  let inImporters = false;
  /**
   Value used by this step.
   */
  let kind: string | null = null;
  /**
   Value used by this step.
   */
  let dependency: string | null = null;
  for (const line of text.split('\n',)) {
    if (line.startsWith('importers:',)) {
      inImporters = true;
      continue;
    }
    if (!inImporters) {
      continue;
    }
    if (/^\S/u.test(line,)) {
      break;
    }
    /**
     Value used by this step.
     */
    const indent = line.length
      - line.trimStart()
        .length;
    /**
     Value used by this step.
     */
    const trimmed = line.trim();
    if (trimmed === '') {
      continue;
    }
    if ((indent === 2) && trimmed.endsWith(':',)) {
      importer = yamlScalar(trimmed.slice(
        0,
        -1,
      ),);
      if (!importers.has(importer,)) {
        importers.set(
          importer,
          new Map(),
        );
      }
      kind = null;
      dependency = null;
      continue;
    }
    if (importer === null) {
      continue;
    }
    if ((indent === 4) && trimmed.endsWith(':',)) {
      kind = yamlScalar(trimmed.slice(
        0,
        -1,
      ),);
      dependency = null;
      continue;
    }
    if ((indent === 6) && trimmed.endsWith(':',)
      && ((kind === 'dependencies') || (kind === 'devDependencies')
        || (kind === 'optionalDependencies'))) {
      dependency = yamlScalar(trimmed.slice(
        0,
        -1,
      ),);
      continue;
    }
    if ((indent === 8) && (dependency !== null)
      && trimmed.startsWith('version:',)) {
      /**
       Value used by this step.
       */
      const version = yamlScalar(trimmed.slice('version:'.length,),);
      importers.get(importer,)
        ?.set(
        dependency,
        { version, },
        );
    }
  }
  return importers;
}

/**
 Normalize a POSIX path relative to the repository root.

 @param parts - path parts

 @returns normalized path
 */
function normalize(parts: readonly string[],): string {
  /**
   Value used by this step.
   */
  const out: string[] = [];
  for (const part of parts) {
    if (part === '..') {
      out.pop();
    }
    else if ((part !== '.') && (part !== '')) {
      out.push(part,);
    }
  }
  return out.join('/',);
}

/**
 Build the `sandbox-deps.json` object from pnpm-lock.yaml alone.

 @param rootDir - repository root

 @returns manifest object, or null when the checkout has no lockfile
 */
export function buildSandboxManifest(rootDir: string,): Record<string, unknown> | null {
  /**
   Value used by this step.
   */
  const repoRoot = resolve(rootDir,);
  /**
   Value used by this step.
   */
  const lockPath = join(
    repoRoot,
    'pnpm-lock.yaml',
  );
  if (!existsSync(lockPath,)) {
    return null;
  }
  /**
   Value used by this step.
   */
  const importers = parseLockImporters(readFileSync(
    lockPath,
    'utf8',
  ),);
  /**
   Value used by this step.
   */
  const packages: Record<string, Record<string, unknown>> = {};
  for (const [packagePath, deps] of [...importers.entries()].toSorted(function compareImporters(
    left: readonly [
      string,
      unknown
    ],
    right: readonly [
      string,
      unknown
    ],
  ) { return left[0]
    .localeCompare(right[0],); },)) {
    /**
     Value used by this step.
     */
    const out: Record<string, unknown> = {};
    for (const [name, info] of [...deps.entries()].toSorted(function compareDeps(
      left: readonly [
        string,
        unknown
      ],
      right: readonly [
        string,
        unknown
      ],
    ) { return left[0]
      .localeCompare(right[0],); },)) {
      /**
       Value used by this step.
       */
      const version = info.version;
      if (version.startsWith('link:',)) {
        /**
         Value used by this step.
         */
        const target = normalize([
          ...(packagePath === '.' ? [] : packagePath.split('/',)),
          ...version.slice('link:'.length,)
            .split('/',),
        ],);
        out[name] = {
          kind: 'workspace',
          path: target,
        };
        continue;
      }
      out[name] = {
        kind: 'store',
        version,
      };
    }
    packages[packagePath] = out;
  }
  return { packages, };
}
