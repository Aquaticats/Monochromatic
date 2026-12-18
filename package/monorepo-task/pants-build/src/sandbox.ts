/**
 Building `sandbox-deps.json` from pnpm-lock.yaml and the installed node_modules
 links, and the root input metadata used by sandboxed Pants targets.

 @module
 */

/* oxlint-disable eslint/max-lines -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable eslint/no-magic-numbers -- scoped suppression justified in README.md */
/* oxlint-disable eslint/prefer-destructuring -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */

import {
  existsSync,
  readFileSync,
  realpathSync,
} from 'node:fs';
import {
  homedir,
} from 'node:os';
import {
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
} from 'node:path';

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
 Read the bin map of one installed package.

 @param packageDir - installed real directory

 @param name - package name

 @returns bin names to relative paths, when the package has bins
 */
function binOf({
  packageDir,
  name,
}: {
  readonly packageDir: string;
  readonly name: string;
},): Record<string, string> | undefined {
  /**
   Value of packageJson.
   */
  const packageJson = JSON.parse(readFileSync(
    join(
      packageDir,
      'package.json',
    ),
    'utf8',
  ),) as {
    bin?: string | Record<string, string>;
  };
  if (packageJson.bin === undefined) {
    return undefined;
  }
  if ((typeof packageJson.bin) === 'string') {
    return { [name.split('/',)
      .at(-1,)
      ?? name]: packageJson.bin, };
  }
  return packageJson.bin;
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
 Find the installed real directory of one external dependency.

 @param rootDir - repository root holding node_modules

 @param packagePath - importer path

 @param name - package name

 @param baseVersion - version without peer suffix

 @returns absolute real path
 */
function findInstalled({
  rootDir,
  packagePath,
  name,
  baseVersion,
}: {
  readonly rootDir: string;
  readonly packagePath: string;
  readonly name: string;
  readonly baseVersion: string;
},): string {
  /**
   Value of dir.
   */
  /* oxlint-disable-next-line no-restricted-syntax/no-function-root-let -- upward directory walk updates the search directory */
  let dir = packagePath === '.' ? '' : packagePath;
  for (;;) {
    const candidate = dir === '' ? join(
      'node_modules',
      name,
    ) : join(
      dir,
      'node_modules',
      name,
    );
    /**
     Value of absolute.
     */
    const absolute = join(
      rootDir,
      candidate,
    );
    if (existsSync(absolute,)) {
      /**
       Value of real.
       */
      const real = realpathSync(absolute,);
      /**
       Value of packageJsonPath.
       */
      const packageJsonPath = join(
        real,
        'package.json',
      );
      if (!existsSync(packageJsonPath,)) {
        throw new Error(`installed dependency ${name} from ${packagePath} has no package.json: ${real}`,);
      }
      /**
       Value of installedVersion.
       */
      const installedVersion = (JSON.parse(readFileSync(
        packageJsonPath,
        'utf8',
      ),) as { version?: string }).version;
      if (installedVersion === baseVersion) {
        return real;
      }
      throw new Error(`installed ${name} from ${packagePath} is ${String(installedVersion)}, lockfile asks ${baseVersion} at ${real}`,);
    }
    if (dir === '') {
      throw new Error(`cannot find installed ${name}@${baseVersion} for ${packagePath}`,);
    }
    /**
     Value of parent.
     */
    const parent = dirname(dir,);
    dir = parent === '.' ? '' : parent;
  }
}

/**
 Build the `sandbox-deps.json` object for a repository checkout.

 @param rootDir - repository root

 @returns manifest object, or null when the checkout has no lockfile or node_modules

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
  if ((!existsSync(lockPath,)) || (!existsSync(join(
    repoRoot,
    'node_modules',
  ),))) {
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
   Value of storeRoot.
   */
  const storeRoot = process.env
    .PNPM_STORE_DIR
    ?? join(
      homedir(),
      '.local/share/pnpm/store/v11/links',
    );
  /**
   Store root relative to the home folder, so a committed manifest holds no
   machine path; a store outside the home folder stays absolute.
   */
  const relativeStoreRoot = relative(
    homedir(),
    storeRoot,
  );
  /**
   Store root recorded in the manifest.
   */
  const recordedStoreRoot = ((relativeStoreRoot === '')
    || relativeStoreRoot.startsWith('..',)
    || isAbsolute(relativeStoreRoot,))
    ? storeRoot
    : relativeStoreRoot;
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
     Value of packageRoot.
     */
    const packageRoot = packagePath === '.' ? repoRoot : join(
      repoRoot,
      packagePath,
    );
    if (!existsSync(packageRoot,)) {
      continue;
    }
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
        /**
         Value of targetDir.
         */
        const targetDir = join(
          repoRoot,
          target,
        );
        /**
         Value of bin.
         */
        const bin = existsSync(join(
          targetDir,
          'package.json',
        ),) ? binOf({
          packageDir: targetDir,
          name,
        },) : undefined;
        out[name] = {
          kind: 'workspace',
          path: target,
          ...(bin === undefined ? {} : { bin, }),
        };
        continue;
      }
      /**
       Value of baseVersion.
       */
      const baseVersion = version.replace(
        /\(.*$/u,
        '',
      );
      /**
       Value of real.
       */
      const real = findInstalled({
        rootDir: repoRoot,
        packagePath,
        name,
        baseVersion,
      },);
      /**
       Value of relStore.
       */
      const relStore = relative(
        storeRoot,
        real,
      );
      if (relStore.startsWith('..',)) {
        throw new Error(`${name} resolves outside the shared store: ${real}`,);
      }
      /**
       Value of bin.
       */
      const bin = binOf({
        packageDir: real,
        name,
      },);
      out[name] = {
        kind: 'store',
        path: relStore,
        ...(bin === undefined ? {} : { bin, }),
      };
    }
    packages[packagePath] = out;
  }
  return {
    storeRoot: recordedStoreRoot,
    packages,
  };
}

/**
 Root configuration files read by tasks, when they exist in the checkout.

 @param rootDir - repository root

 @returns existing repository-relative paths
 */
export function existingRootInputs(rootDir: string,): string[] {
  /**
   Value of candidates.
   */
  const candidates = [
    '.gitignore',
    'oxlint.config.ts',
    'unit_test_exempt_packages.json',
    'pnpm-lock.yaml',
    'pnpm-workspace.yaml',
    '.browserslistrc',
    '.browserslistrc.resolved.local.json',
    'browserslist-data.lock.json',
    'chromapm.lock.json',
    'chromapm.plan.jsonc',
    'mise.toml',
    'pants.toml',
  ];
  return candidates.filter(function existsInRoot(path: string,) {
    return existsSync(join(
      rootDir,
      path,
    ),);
  },);
}

/**
 Detect the root files and prebuilt tools sandboxed targets declare.

 @param rootDir - repository root

 @returns sandbox configuration
 */
export function sandboxConfigFor(rootDir: string,): SandboxConfig {
  /**
   Value of setupPath.
   */
  const setupPath = 'package/monorepo-task/pants-build/src/sandbox-setup.ts';
  /**
   Value of extras.
   */
  const extras = existingRootInputs(rootDir,);
  /**
   Value of hasManifest.
   */
  const hasManifest = existsSync(join(
    rootDir,
    'pnpm-lock.yaml',
  ),)
    && existsSync(join(
      rootDir,
      'node_modules',
    ),);
  /**
   Value of hasSetup.
   */
  const hasSetup = existsSync(join(
    rootDir,
    setupPath,
  ),);
  /**
   Value of hasPrebuilt.
   */
  const hasPrebuilt = true;
  /**
   Value of hasOxlintHelpers.
   */
  const hasOxlintHelpers = existsSync(join(
    rootDir,
    'package/config/oxlint/src',
  ),)
    && existsSync(join(
      rootDir,
      'package/oxlint-plugin',
    ),);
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
