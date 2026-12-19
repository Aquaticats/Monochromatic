/**
 Building `sandbox-deps.json` from pnpm-lock.yaml, and the root input metadata
 used by sandboxed Pants targets.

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

import {
  NOT_A_GIT_CHECKOUT,
  type TrackedPaths,
  trackedPathKind,
} from './tracked-files.ts';
import type {
  SandboxConfig,
} from './types.ts';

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
function yamlScalar(raw: string): string {
  /**
   Value of value.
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
export function parseLockImporters(text: string): LockImporters {
  /**
   Value of importers.
   */
  const importers = new Map<string, Map<string, LockDependency>>();
  /**
   Value of importer.
   */
  let importer: string | null = null;
  /**
   Value of inImporters.
   */
  let inImporters = false;
  /**
   Value of kind.
   */
  let kind: string | null = null;
  /**
   Value of dependency.
   */
  let dependency: string | null = null;
  for (const line of text.split('\n',)) {
    if (line.startsWith('importers:')) {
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
     Value of indent.
     */
    const indent = line.length
      - line.trimStart()
        .length;
    /**
     Value of trimmed.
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
       Version value computed for this task.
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
   Collected values in output order.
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

 @example
 ```ts
 buildSandboxManifest('/repo');
 ```
 */
export function buildSandboxManifest(rootDir: string,): Record<string, unknown> | null {
  /**
   Value of repoRoot.
   */
  const repoRoot = resolve(rootDir,);
  /**
   Value of lockPath.
   */
  const lockPath = join(
    repoRoot,
    'pnpm-lock.yaml',
  );
  if (!existsSync(lockPath,)) {
    return null;
  }
  /**
   Value of importers.
   */
  const importers = parseLockImporters(readFileSync(
    lockPath,
    'utf8',
  ),);
  /**
   Value of packages.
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
     Collected values in output order.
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
       Value of version.
       */
      const version = info.version;
      if (version.startsWith('link:',)) {
        /**
         Value of target.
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

/**
 Root configuration files Git tracks and tasks read.

 @param rootDir - repository root

 @param trackedPaths - tracked paths from Git, or {@link NOT_A_GIT_CHECKOUT}

 @returns repository-relative paths
 */
export function existingRootInputs({
  rootDir,
  trackedPaths = NOT_A_GIT_CHECKOUT,
}: {
  readonly rootDir: string;
  readonly trackedPaths?: TrackedPaths;
},): string[] {
  /**
   Fixed root configuration files the generator names, never discovered from an ignored path.
   */
  const candidates = [
    '.gitignore',
    'oxlint.config.ts',
    'unit_test_exempt_packages.json',
    'pnpm-lock.yaml',
    'pnpm-workspace.yaml',
    '.browserslistrc',
    'browserslist-data.lock.json',
    'chromapm.lock.json',
    'chromapm.plan.jsonc',
    'mise.toml',
    'pants.toml',
  ];
  return candidates.filter(function isRootInput(path: string,) {
    if (trackedPaths !== NOT_A_GIT_CHECKOUT) {
      return trackedPaths.has(path,);
    }
    return existsSync(join(
      rootDir,
      path,
    ),);
  },);
}

/**
 Detect the root files and prebuilt tools sandboxed targets declare.

 @param rootDir - repository root

 @param trackedPaths - tracked paths from Git, or {@link NOT_A_GIT_CHECKOUT}

 @returns sandbox configuration
 */
export function sandboxConfigFor({
  rootDir,
  trackedPaths = NOT_A_GIT_CHECKOUT,
}: {
  readonly rootDir: string;
  readonly trackedPaths?: TrackedPaths;
},): SandboxConfig {
  /**
   Value of setupPath.
   */
  const setupPath = 'package/monorepo-task/pants-build/src/sandbox-setup.ts';
  /**
   Value of extras.
   */
  const extras = existingRootInputs({
    rootDir,
    trackedPaths,
  },);
  /**
   Value of hasManifest.
   */
  const hasManifest = trackedPathKind({
    repoRoot: rootDir,
    relativePath: 'pnpm-lock.yaml',
    trackedPaths,
  },) === 'file';
  /**
   Value of hasSetup.
   */
  const hasSetup = trackedPathKind({
    repoRoot: rootDir,
    relativePath: setupPath,
    trackedPaths,
  },) === 'file';
  /**
   Value of hasPrebuilt.
   */
  const hasPrebuilt = true;
  /**
   Value of hasOxlintHelpers.
   */
  const hasOxlintHelpers = (trackedPathKind({
    repoRoot: rootDir,
    relativePath: 'package/config/oxlint/src',
    trackedPaths,
  },) === 'directory')
    && (trackedPathKind({
      repoRoot: rootDir,
      relativePath: 'package/oxlint-plugin',
      trackedPaths,
    },) === 'directory');
  return {
    enabled: hasManifest && hasSetup,
    hasManifest,
    hasSetup,
    hasPrebuilt,
    hasOxlintHelpers,
    setupPath,
    extras,
  };
}
