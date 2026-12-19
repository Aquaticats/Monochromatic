#!/usr/bin/env node

/**
 Creates the node_modules link trees a Pants sandbox needs from
 `sandbox-deps.json`, then runs the wrapped command with the workspace
 `.bin` directories on `PATH`.

 This file runs inside the Pants sandbox (with Node's type stripping), not
 inside the generator build.
 */

/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable typescript/no-unsafe-type-assertion -- scoped suppression justified in README.md */
/* oxlint-disable eslint/max-lines -- scoped suppression justified in README.md */
/* oxlint-disable stylistic/argument-per-line -- single-pass manifest helper: the rule and its justification are in README.md, section Lint suppressions. */

import {
  chmodSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  readlinkSync,
  symlinkSync,
  utimesSync,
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

/**
 One dependency entry from the sandbox manifest.

 */
type ManifestDep =
  | {
    readonly kind: 'workspace';
    readonly path: string;
  }
    | {
      readonly kind: 'store';
      readonly version: string;
    };

/**
 The whole sandbox dependency manifest.

 */
type Manifest = {
  readonly packages: Readonly<Record<string, Readonly<Record<string, ManifestDep>>>>;
};

/**
 Find the repository root that holds `sandbox-deps.json` above a starting
 directory.

 @param start - absolute directory inside the repository

 @returns absolute repository root
 */
function findMonorepoRoot(start: string,): string {
  /**
   Value used by this step.
   */
  let current = resolve(start,);
  while (!existsSync(join(current, 'sandbox-deps.json',))) {
    /**
     Value used by this step.
     */
    const parent = resolve(current, '..',);
    if (parent === current) {
      return resolve(start,);
    }
    current = parent;
  }
  return current;
}

/**
 Repository root resolved from the process working directory.
 */
const monorepoRoot = findMonorepoRoot(process.cwd(),);

/**
 Absolute path of the manifest copied into every sandbox.
 */
const manifestPath = join(
  monorepoRoot,
  'sandbox-deps.json',
);

/**
 Parsed manifest content.
 */
const manifest = JSON.parse(readFileSync(
  manifestPath,
  'utf8',
),) as Manifest;

/**
 Permissions for executable node_modules bins.
 */
const EXECUTABLE_MODE = 0o755;

/**
 Milliseconds in one day of cached oxlint output freshness.
 */
const ONE_DAY_MS = 86_400_000;

/**
 Store root used to resolve store dependency paths.
 */
const storeRoot = resolve(
  process.env
    .PNPM_STORE_DIR
    ?? join(
      homedir(),
      '.local/share/pnpm/store/v11/links',
    ),
);

/**
 Resolved package directory per package name and version.
 */
const resolvedStorePackages = new Map<string, string>();

/**
 Read the bin map of one installed package.

 @param packageDir - installed package directory

 @param name - package name

 @returns bin names to relative paths, when the package has bins
 */
function binOf({
  packageDir,
  name,
}: {
  readonly packageDir: string;
  readonly name: string;
},): Record<string, string> {
  /**
   Path of the installed package manifest.
   */
  const packageJsonPath = join(
    packageDir,
    'package.json',
  );
  if (!existsSync(packageJsonPath,)) {
    return {};
  }
  /**
   Value of packageJson.
   */
  const packageJson = JSON.parse(readFileSync(
    packageJsonPath,
    'utf8',
  ),) as {
    bin?: string | Record<string, string>;
  };
  if (packageJson.bin === undefined) {
    return {};
  }
  if ((typeof packageJson.bin) === 'string') {
    return { [name.split('/',)
      .at(-1,)
      ?? name]: packageJson.bin, };
  }
  return packageJson.bin;
}

/**
 Tell whether a resolved path lies inside a parent folder.

 @param parent - folder to test against

 @param child - resolved path to test

 @returns true when child is strictly inside parent
 */
function isInside({
  parent,
  child,
}: {
  readonly parent: string;
  readonly child: string;
},): boolean {
  /**
   Value of rel.
   */
  const rel = relative(
    parent,
    child,
  );
  return (rel !== '')
    && (!rel.startsWith('..',))
    && (!isAbsolute(rel,));
}

/**
 Check that every workspace link inside one virtual store slot resolves.

 @param slotNodeModules - node_modules folder of a store slot

 @returns true when no external symlink dangles
 */
function slotWorkspaceLinksResolve(slotNodeModules: string,): boolean {
  if (!existsSync(slotNodeModules,)) {
    return true;
  }
  /**
   Symbolic links found directly in the slot and one scope deep.
   */
  const links: string[] = [];
  for (const entry of readdirSync(
    slotNodeModules,
    { withFileTypes: true, },
  )) {
    /**
     Value of entryPath.
     */
    const entryPath = join(
      slotNodeModules,
      entry.name,
    );
    if (entry.isSymbolicLink()) {
      links.push(entryPath,);
    }
    else {
      /**
       Whether this slot entry is a directory.
       */
      const isDirectory = entry.isDirectory();
      if (!isDirectory) {
        continue;
      }
      /**
       Name of this slot entry.
       */
      const entryName = entry.name;
      /**
       Whether this slot entry is a scope folder.
       */
      const isScopeFolder = entryName.startsWith('@',);
      if (!isScopeFolder) {
        continue;
      }
      for (const child of readdirSync(
        entryPath,
        { withFileTypes: true, },
      )) {
        if (child.isSymbolicLink()) {
          links.push(join(
            entryPath,
            child.name,
          ),);
        }
      }
    }
  }
  for (const linkPath of links) {
    /**
     Value of target.
     */
    const target = readlinkSync(linkPath,);
    /**
     Value of resolvedTarget.
     */
    const resolvedTarget = isAbsolute(target,)
      ? target
      : resolve(
        dirname(linkPath,),
        target,
      );
    if (isInside({
      parent: storeRoot,
      child: resolvedTarget,
    },)) {
      continue;
    }
    if (!existsSync(resolvedTarget,)) {
      return false;
    }
  }
  return true;
}

/**
 Find one installed store package directory by name and lockfile version.

 @param name - package name

 @param version - lockfile version, with any peer suffix

 @param packagePath - importer path for diagnostics

 @returns absolute package directory inside the shared store
 */
function resolveStorePackage({
  name,
  version,
  packagePath,
}: {
  readonly name: string;
  readonly version: string;
  readonly packagePath: string;
},): string {
  /**
   Position of the peer suffix in a lockfile version, or -1.
   */
  const peerSuffixStart = version.indexOf('(',);
  /**
   Version folder name in the store without peer suffix.
   */
  const baseVersion = peerSuffixStart === (-1)
    ? version
    : version.slice(
      0,
      peerSuffixStart,
    );
  /**
   Cache key for this name and version.
   */
  const cacheKey = `${name}\0${baseVersion}`;
  /**
   Cached resolved package directory.
   */
  const cached = resolvedStorePackages.get(cacheKey,);
  if (cached !== undefined) {
    return cached;
  }
  /**
   Store folder holding every graph-hash slot for this package version.
   */
  const packageRoot = name.startsWith('@',)
    ? join(
      storeRoot,
      name,
      baseVersion,
    )
    : join(
      storeRoot,
      '@',
      name,
      baseVersion,
    );
  if (!existsSync(packageRoot,)) {
    throw new Error(`store folder for ${name}@${baseVersion} is missing under ${storeRoot} (for ${packagePath}); run pnpm install to restore it`,);
  }
  /**
   Slots whose package directory exists at this version.
   */
  const candidates: string[] = [];
  /**
   Slot folders under the package version folder, in stable order.
   */
  const slots = readdirSync(packageRoot,)
    .toSorted();
  for (const slot of slots) {
    /**
     Slot folder for one graph hash.
     */
    const slotDir = join(
      packageRoot,
      slot,
    );
    /**
     Installed package manifest path.
     */
    const packageJsonPath = join(
      slotDir,
      'node_modules',
      name,
      'package.json',
    );
    if (!existsSync(packageJsonPath,)) {
      continue;
    }
    /**
     Package version this slot holds.
     */
    const installedVersion = (JSON.parse(readFileSync(
      packageJsonPath,
      'utf8',
    ),) as { version?: string; }).version;
    if (installedVersion !== baseVersion) {
      continue;
    }
    candidates.push(slotDir,);
  }
  for (const slotDir of candidates) {
    if (slotWorkspaceLinksResolve(join(
      slotDir,
      'node_modules',
    ),)) {
      /**
       Installed package directory inside this slot.
       */
      const packageDir = join(
        slotDir,
        'node_modules',
        name,
      );
      resolvedStorePackages.set(
        cacheKey,
        packageDir,
      );
      return packageDir;
    }
  }
  /**
   First slot whose package exists.
   */
  const firstSlot = candidates.at(0,);
  if (firstSlot !== undefined) {
    /**
     Package directory in the first slot, used when no slot has live workspace links.
     */
    const packageDir = join(
      firstSlot,
      'node_modules',
      name,
    );
    resolvedStorePackages.set(
      cacheKey,
      packageDir,
    );
    return packageDir;
  }
  throw new Error(`store folder for ${name}@${baseVersion} is missing under ${storeRoot} (for ${packagePath}); run pnpm install to restore it`,);
}

/**
 Link one path to its target without replacing an existing link.

 @param linkPath - path to create

 @param target - symlink target
 */
function ensureLink({
  linkPath,
  target,
}: {
  readonly linkPath: string;
  readonly target: string;
},): void {
  mkdirSync(
    dirname(linkPath,),
    { recursive: true, },
  );
  try {
    lstatSync(linkPath,);
    return;
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
      throw error;
    }
  }
  try {
    symlinkSync(
      target,
      linkPath,
    );
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'EEXIST') {
      return;
    }
    throw error;
  }
}


/**
 Check whether a filesystem error is an expected read-only or permission refusal.

 @param error - caught value

 @returns true when the failure should be ignored
 */
function isIgnoredFileError(error: unknown,): boolean {
  /**
   Filesystem error code from the caught failure.
   */
  const { code } = error as NodeJS.ErrnoException;
  return (code === 'ENOENT')
    || (code === 'EPERM')
    || (code === 'EROFS')
    || (code === 'EACCES');
}

/**
 Link executable bins from one installed package into node_modules/.bin.

 @param nodeModules - importer node_modules folder

 @param linkPath - importer link to the package

 @param packageDir - installed package directory

 @param name - dependency name
 */
function linkPackageBins({
  nodeModules,
  linkPath,
  packageDir,
  name,
}: {
  readonly nodeModules: string;
  readonly linkPath: string;
  readonly packageDir: string;
  readonly name: string;
},): void {
  /**
   Bin map read from the installed package manifest.
   */
  const bin = binOf({
    packageDir,
    name,
  },);
  for (const [binName, binPath] of Object.entries(bin,)) {
    /**
     Value of binLink.
     */
    const binLink = join(
      nodeModules,
      '.bin',
      binName,
    );
    /**
     Value of target.
     */
    const target = relative(
      dirname(binLink,),
      join(
        linkPath,
        binPath,
      ),
    );
    ensureLink({
      linkPath: binLink,
      target,
    },);
    try {
      chmodSync(
        join(
          linkPath,
          binPath,
        ),
        EXECUTABLE_MODE,
      );
    }
    catch (error) {
      if (!isIgnoredFileError(error,)) {
        throw error;
      }
    }
  }
}

/**
 Materialize the package node_modules tree for one manifest package.

 @param packagePath - manifest package key

 @param deps - dependency names mapped to manifest entries
 */
function linkPackageDeps({
  packagePath,
  deps,
}: {
  readonly packagePath: string;
  readonly deps: Readonly<Record<string, ManifestDep>>;
},): void {
  /**
   Value of packageRoot.
   */
  const packageRoot = packagePath === '.' ? monorepoRoot : join(
    monorepoRoot,
    packagePath,
  );
  if (!existsSync(packageRoot,)) {
    return;
  }
  /**
   Value of nodeModules.
   */
  const nodeModules = join(
    packageRoot,
    'node_modules',
  );
  mkdirSync(
    join(
      nodeModules,
      '.bin',
    ),
    { recursive: true, },
  );
  for (const [name, dep] of Object.entries(deps,)) {
    /**
     Value of linkPath.
     */
    const linkPath = join(
      nodeModules,
      name,
    );
    if (dep.kind === 'workspace') {
      /**
       Installed package directory holding this dependency.
       */
      const packageDir = join(
        monorepoRoot,
        dep.path,
      );
      /**
       Value of target.
       */
      const target = relative(
        dirname(linkPath,),
        packageDir,
      );
      ensureLink({
        linkPath,
        target,
      },);
      linkPackageBins({
        nodeModules,
        linkPath,
        packageDir,
        name,
      },);
      continue;
    }
    /**
     Installed package directory holding this store dependency.
     */
    const packageDir = resolveStorePackage({
      name,
      version: dep.version,
      packagePath,
    },);
    ensureLink({
      linkPath,
      target: packageDir,
    },);
    linkPackageBins({
      nodeModules,
      linkPath,
      packageDir,
      name,
    },);
  }
}

/**
 Keep the prebuilt Oxlint configuration newer than its sources so the
 wrappers reuse the copy shipped into the sandbox.
 */
function keepOxlintConfigFresh(): void {
  /**
   Value of oxlintDist.
   */
  const oxlintDist = join(
    monorepoRoot,
    'package/config/oxlint/dist/final/node',
  );
  if (!existsSync(oxlintDist,)) {
    return;
  }
  /**
   Value of future.
   */
  const future = new Date(Date.now() + ONE_DAY_MS,);
  for (const entry of readdirSync(oxlintDist,)) {
    try {
      utimesSync(
        join(
          oxlintDist,
          entry,
        ),
        future,
        future,
      );
    }
    catch (error) {
      if (!isIgnoredFileError(error,)) {
        throw error;
      }
    }
  }
}

/**
 Run the command after the `--` marker with workspace bin folders on PATH.

 @param command - executable name

 @param args - arguments after the executable
 */
async function runWrapped({
  command,
  args,
}: {
  readonly command: string;
  readonly args: readonly string[];
},): Promise<void> {
  /**
   Loop binding for the surrounding operation.
   */
  const { spawn } = await import('node:child_process',);
  /**
   Loop binding for the surrounding operation.
   */
  const { once } = await import('node:events',);
  /**
   Value of configRoot.
   */
  const configRoot = process.cwd();
  /**
   Value of binDirs.
   */
  const binDirs = [
    join(
      monorepoRoot,
      'node_modules',
      '.bin',
    ),
    join(
      configRoot,
      'node_modules',
      '.bin',
    ),
    join(
      process.cwd(),
      'node_modules',
      '.bin',
    ),
  ];
  /**
   Value of env.
   */
  const env = {
    ...process.env,
    PATH: [
      ...binDirs,
      process.env
        .PATH
        ?? '',
    ].join(':',),
  };
  /**
   Value of executable.
   */
  const executable = command === 'node' ? process.execPath : command;
  /**
   Value of child.
   */
  const child = spawn(
    executable,
    [...args,],
    {
      stdio: 'inherit',
      env,
    },
  );
  /**
   Loop binding for the surrounding operation.
   */
  /**
   Exit result pair from the child process.
   */
  const result: readonly unknown[] = await once(
    child,
    'exit',
  );
  /**
   Exit status and signal from the child process.
   */
  const [code, signal] = result;
  if ((typeof signal) === 'string') {
    process.kill(
      process.pid,
      signal as NodeJS.Signals,
    );
  }
  process.exitCode = ((typeof code) === 'number') ? code : 1;
}

for (const [packagePath, deps] of Object.entries(manifest.packages,)) {
  linkPackageDeps({
    packagePath,
    deps,
  },);
}
keepOxlintConfigFresh();
/**
 Value of marker.
 */
const marker = process.argv
  .indexOf('--',);
if (marker !== (-1)) {
  /**
   Loop binding for the surrounding operation.
   */
  const [command, ...args] = process.argv
    .slice(marker + 1,);
  if (command !== undefined) {
    await runWrapped({
      command,
      args,
    },);
  }
}
