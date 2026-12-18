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

import {
  chmodSync,
  existsSync,
  lstatSync,
  mkdirSync,
  readdirSync,
  readFileSync,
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
type ManifestDep = {
  readonly kind: 'workspace' | 'store';
  readonly path: string;
  readonly bin?: Readonly<Record<string, string>>;
};

/**
 The whole sandbox dependency manifest.

 */
type Manifest = {
  readonly storeRoot?: string;
  readonly packages: Readonly<Record<string, Readonly<Record<string, ManifestDep>>>>;
};

/**
 Repository root resolved from the process working directory.
 */
const monorepoRoot = resolve(
  process.cwd(),
  process.env
    .MISE_MONOREPO_ROOT
    ?? '../../..',
);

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
 Store root recorded in the manifest.
 */
const manifestStoreRoot = manifest.storeRoot ?? '';
/**
 Store root used to resolve store dependency paths.
 */
const storeRoot = process.env
  .PNPM_STORE_DIR
  ?? (manifestStoreRoot === ''
    ? ''
    : (isAbsolute(manifestStoreRoot,)
      ? manifestStoreRoot
      : join(
        homedir(),
        manifestStoreRoot,
      )));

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
       Value of target.
       */
      const target = relative(
        dirname(linkPath,),
        join(
          monorepoRoot,
          dep.path,
        ),
      );
      ensureLink({
        linkPath,
        target,
      },);
    }
    else {
      /**
       Value of storePath.
       */
      const storePath = resolve(
        storeRoot,
        dep.path,
      );
      if (!existsSync(storePath,)) {
        throw new Error(`store folder named by sandbox-deps.json is missing: ${storePath} (for ${name} from ${packagePath})`,);
      }
      ensureLink({
        linkPath,
        target: storePath,
      },);
    }
    if (dep.bin !== undefined) {
      for (const [binName, binPath] of Object.entries(dep.bin,)) {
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
  const configRoot = resolve(
    process.cwd(),
    process.env
      .MISE_CONFIG_ROOT
      ?? '.',
  );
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
