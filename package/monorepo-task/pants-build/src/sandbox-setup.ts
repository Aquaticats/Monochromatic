#!/usr/bin/env node

/**
 Creates the node_modules link trees a Pants sandbox needs from
 `sandbox-deps.json`, then runs the wrapped command with the workspace
 `.bin` directories on `PATH`. A store dependency is linked to the folder
 the checkout's own pnpm install links. One the install does not have is left
 out, named on one line of standard error, and the step goes on.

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
  symlinkSync,
  utimesSync,
  writeFileSync,
} from 'node:fs';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  checkoutOfSandbox,
} from './find-the-checkout-a-sandbox-was-made-from.ts';
import {
  type CheckoutInstall,
  openCheckoutInstall,
} from './the-packages-a-checkouts-own-install-uses.ts';

/**
 One store dependency the checkout's install does not have, so nothing is linked for it.
 */
type LeftOut = {
  readonly packagePath: string;
  readonly name: string;
  readonly version: string;
};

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
 The checkout's install once it is open.
 */
const opened: { install?: CheckoutInstall; } = {};

/**
 The install of the checkout this sandbox was made from, opened for the first store dependency asked for.

 @returns the install
 */
function checkoutInstall(): CheckoutInstall {
  opened.install ??= openCheckoutInstall({
    checkoutRoot: checkoutOfSandbox({
      sandboxRoot: monorepoRoot,
      startProcess: process.ppid,
    },),
    sandboxRoot: monorepoRoot,
    rootVersions: manifest.packages['.'] ?? {},
  },);
  return opened.install;
}

/**
 Store dependencies nothing was linked for.
 */
const leftOut: LeftOut[] = [];

/**
 What names one left out package: its name and version, or for an alias the package the alias stands for.

 @param name - name the importer takes it under

 @param version - version `sandbox-deps.json` gives it

 @returns the name without the peers of the version
 */
function labelOf({
  name,
  version,
}: LeftOut,): string {
  /**
   Version without its peer suffix.
   */
  const [plain = version,] = version.split('(',);
  return plain.includes('@',) ? plain : `${name}@${plain}`;
}

/**
 Keep Node from finding another version of a left out package in a folder above its importer, which would be used
 without a word: where one is linked there, the importer gets a folder of that name that only throws.
 */
function blockOtherVersionsAbove(): void {
  for (const dependency of leftOut) {
    /**
     Importer folder of the dependency.
     */
    const importerRoot = resolve(
      monorepoRoot,
      dependency.packagePath,
    );
    /**
     Folder above the importer that Node would look in next.
     */
    let above = importerRoot;
    while (above !== monorepoRoot) {
      above = dirname(above,);
      if (!existsSync(join(
        above,
        'node_modules',
        dependency.name,
      ),)) {
        continue;
      }
      writeThrowingPackage({
        folder: join(
          importerRoot,
          'node_modules',
          dependency.name,
        ),
        dependency,
      },);
      break;
    }
  }
}

/**
 Write a package that only throws, saying what is not installed.

 @param folder - folder the package would be linked at

 @param dependency - left out dependency
 */
function writeThrowingPackage({
  folder,
  dependency,
}: {
  readonly folder: string;
  readonly dependency: LeftOut;
},): void {
  /**
   Checkout whose install lacks the package.
   */
  const { checkoutRoot, } = checkoutInstall();
  /**
   What loading the package says.
   */
  const message = `sandbox setup: ${labelOf(dependency,)} is not installed in ${checkoutRoot}; run pnpm install in ${checkoutRoot}`;
  mkdirSync(
    folder,
    { recursive: true, },
  );
  writeFileSync(
    join(
      folder,
      'package.json',
    ),
    JSON.stringify({
      name: dependency.name,
      exports: {
        '.': './not-installed.cjs',
        './*': './not-installed.cjs',
      },
    },),
  );
  writeFileSync(
    join(
      folder,
      'not-installed.cjs',
    ),
    `throw new Error(${JSON.stringify(message,)});\n`,
  );
}

/**
 Say on one line of standard error which packages were not linked, and what links them. A step that loads one fails
 at its import, with this line above it.
 */
function sayWhatWasLeftOut(): void {
  if (leftOut.length === 0) {
    return;
  }
  /**
   Checkout whose install lacks them.
   */
  const { checkoutRoot, } = checkoutInstall();
  /**
   Each package once.
   */
  const once = [...new Set(leftOut.map(labelOf,),),];
  /**
   In the order of their names.
   */
  const sorted = once.toSorted();
  /**
   As the line names them.
   */
  const packages = sorted.join(', ',);
  process.stderr
    .write(`sandbox setup: not linked, because the install of ${checkoutRoot} does not have them as pnpm-lock.yaml names them: ${packages}; run pnpm install in ${checkoutRoot}\n`,);
}

/**
 The part of an installed package's manifest the bin links are made from.
 */
type InstalledManifest = {
  readonly bin?: string | Record<string, string>;
};

/**
 Manifests read so far by package directory: many importers ask for one package, and each file is read once.
 */
const installedManifests = new Map<string, InstalledManifest>();

/**
 Read the manifest of one installed package.

 @param packageDir - installed package directory

 @returns its manifest, empty when the directory holds none
 */
function installedManifestOf(packageDir: string,): InstalledManifest {
  /**
   The manifest when it was read before.
   */
  const known = installedManifests.get(packageDir,);
  if (known !== undefined) {
    return known;
  }
  /**
   Path of the installed package manifest.
   */
  const packageJsonPath = join(
    packageDir,
    'package.json',
  );
  /**
   What the file holds.
   */
  const read = existsSync(packageJsonPath,)
    ? JSON.parse(readFileSync(
      packageJsonPath,
      'utf8',
    ),) as InstalledManifest
    : {};
  installedManifests.set(
    packageDir,
    read,
  );
  return read;
}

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
   Manifest of the installed package.
   */
  const packageJson = installedManifestOf(packageDir,);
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
    const packageDir = checkoutInstall()
      .folderOf({
        importer: packagePath,
        name,
        version: dep.version,
      },);
    if ((typeof packageDir) === 'symbol') {
      leftOut.push({
        packagePath,
        name,
        version: dep.version,
      },);
      continue;
    }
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
sayWhatWasLeftOut();
blockOtherVersionsAbove();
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
