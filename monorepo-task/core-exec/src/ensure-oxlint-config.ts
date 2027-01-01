#!/usr/bin/env node

/**
 Builds the shared Oxlint configuration into the checkout when it is missing or
 older than the sources it bundles.

 The program finds the repository root from the working directory, compares
 the built configuration and its sidecar plugin outputs with the package and
 lock sources they come from, and runs the package's own Rolldown build only
 when a build is needed.

 Concurrent invocations in one checkout share one writer: the kernel lock on
 `.cache/oxlint-config-build.lock` covers only this checkout's shared Oxlint
 configuration, and the lock holder rechecks freshness after taking the lock,
 so a caller that waited on another writer's complete build does no work.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- startup/repository-root and mtime checks are short synchronous filesystem probes. */
/* oxlint-disable stylistic/argument-per-line -- helper script keeps call arguments on a compact line beside their names. */
/* oxlint-disable stylistic/chain-per-line -- helper script keeps short member chains compact beside their names. */
/* oxlint-disable stylistic/param-per-line -- helper script keeps callback parameter lists compact beside their names. */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  type Dirent,
  existsSync,
  mkdirSync,
  readdirSync,
  statSync,
} from 'node:fs';
import {
  dirname,
  join,
  resolve,
} from 'node:path';

/**
 File whose presence marks a repository root.
 */
const ROOT_MARKER = 'pants.toml';

/**
 Source file suffix removed before a sidecar output gets its `.mjs` suffix.
 */
const TYPESCRIPT_SUFFIX = '.ts';

/**
 Lock file that gives this checkout's shared Oxlint configuration one writer.
 */
const LOCK_FILE = '.cache/oxlint-config-build.lock';

/**
 Environment variable that tells a child started under the lock not to lock again.
 */
const LOCKED_MODE_ENVIRONMENT_VARIABLE = 'MONOCHROMATIC_OXLINT_CONFIG_LOCKED';

/**
 Value of {@link LOCKED_MODE_ENVIRONMENT_VARIABLE} inside the lock holder.
 */
const LOCKED_MODE_VALUE = '1';

/**
 Exit status of a command that finished without failure.
 */
const SUCCESS_EXIT_CODE = 0;

/**
 Exit status of a command interrupted because its caller ended.
 */
const INTERRUPTED_EXIT_CODE = 1;

/**
 Find the repository root above a starting directory.

 @param start - absolute directory inside the repository

 @returns absolute repository root
 */
function findRepositoryRoot(start: string,): string {
  /**
   Directory being checked.
   */
  let current = resolve(start,);
  while (!existsSync(join(current, ROOT_MARKER,))) {
    /**
     Directory one level above the current one.
     */
    const parent = dirname(current,);
    if (parent === current) {
      return resolve(start,);
    }
    current = parent;
  }
  return current;
}

/**
 Read the newest modification time under one path.

 @param path - file or directory path

 @returns newest modification time in milliseconds
 */
function newestMtime(path: string,): number {
  /**
   Filesystem metadata of the path.
   */
  const stats = statSync(path,);
  if (!stats.isDirectory()) {
    return stats.mtimeMs;
  }
  return readdirSync(path, { withFileTypes: true, },)
    .reduce(function newestEntry(newest: number, entry: Dirent,): number {
      /**
       Path of the child entry.
       */
      const entryPath = join(path, entry.name,);
      if (entry.isDirectory()) {
        return Math.max(newest, newestMtime(entryPath,),);
      }
      if (entry.isFile()) {
        return Math.max(newest, statSync(entryPath,).mtimeMs,);
      }
      return newest;
    }, stats.mtimeMs,);
}

/**
 Decide whether the shared Oxlint configuration needs a build.

 @param monorepoRoot - absolute repository root

 @returns true when an output is missing or older than a source
 */
function shouldBuildOxlintConfig(monorepoRoot: string,): boolean {
  /**
   Package holding the shared Oxlint configuration.
   */
  const oxlintConfigPackageDir = join(monorepoRoot, 'package', 'config', 'oxlint',);
  /**
   Directory holding the Oxlint plugin packages.
   */
  const oxlintPluginPackagesDir = join(monorepoRoot, 'package', 'oxlint-plugin',);
  /**
   Directories of the Oxlint plugin packages.
   */
  const oxlintPluginPackageDirs = existsSync(oxlintPluginPackagesDir,)
    ? readdirSync(oxlintPluginPackagesDir, { withFileTypes: true, },)
      .filter(function isDirectory(entry: Dirent,): boolean {
        return entry.isDirectory();
      },)
      .map(function packageDirectory(entry: Dirent,): string {
        return join(oxlintPluginPackagesDir, entry.name,);
      },)
      .filter(function hasPackageJson(packageDir: string,): boolean {
        return existsSync(join(packageDir, 'package.json',),);
      },)
    : [];
  /**
   Packages whose sources feed the shared configuration.
   */
  const oxlintPackageDirs = [
    oxlintConfigPackageDir,
    ...oxlintPluginPackageDirs,
  ];
  /**
   Built configuration directory.
   */
  const oxlintConfigDistDir = join(oxlintConfigPackageDir, 'dist', 'final', 'node',);
  /**
   Shared configuration source directory.
   */
  const oxlintConfigSrcDir = join(oxlintConfigPackageDir, 'src',);
  /**
   Sidecar plugin output files expected beside the shared configuration.
   */
  const oxlintSidecarOutputPaths = readdirSync(oxlintConfigSrcDir, { withFileTypes: true, },)
    .filter(function isPluginSidecar(entry: Dirent,): boolean {
      return entry.isFile()
        && entry.name.startsWith('plugin-',)
        && entry.name.endsWith(TYPESCRIPT_SUFFIX,);
    },)
    .map(function sidecarOutput(entry: Dirent,): string {
      return join(
        oxlintConfigDistDir,
        `${entry.name.slice(0, entry.name.length - TYPESCRIPT_SUFFIX.length)}.mjs`,
      );
    },);
  /**
   Files whose presence shows the shared configuration was built.
   */
  const outputPaths = [
    join(oxlintConfigDistDir, 'index.mjs',),
    ...oxlintSidecarOutputPaths,
  ];
  if (outputPaths.some(function missingOutput(outputPath: string,): boolean {
    return !existsSync(outputPath,);
  },)) {
    return true;
  }
  /**
   Inputs whose modification times decide staleness.
   */
  const sourcePaths = [
    ...oxlintPackageDirs.flatMap(function packageSources(packageDir: string,): string[] {
      return [
        join(packageDir, 'src',),
        join(packageDir, 'package.json',),
        join(packageDir, 'tsconfig.json',),
        join(packageDir, 'rolldown.node.config.ts',),
      ];
    },),
    join(monorepoRoot, 'pnpm-lock.yaml',),
    join(monorepoRoot, 'pnpm-workspace.yaml',),
  ].filter(function existingSource(path: string,): boolean {
    return existsSync(path,);
  },);
  /**
   Oldest build output modification time.
   */
  const oldestOutputMtime = Math.min(...outputPaths.map(function outputMtime(outputPath: string,): number {
    return statSync(outputPath,).mtimeMs;
  },),);
  /**
   Newest input source modification time.
   */
  const newestSourceMtime = Math.max(...sourcePaths.map(newestMtime,),);
  return newestSourceMtime > oldestOutputMtime;
}

/**
 Build the shared Oxlint configuration inside the lock holder, stopping the build when the caller that spawned the lock
 holder is gone.

 @param monorepoRoot - absolute repository root
 */
async function buildWhileHoldingLock(monorepoRoot: string,): Promise<void> {
  if (!shouldBuildOxlintConfig(monorepoRoot,)) {
    return;
  }
  /**
   Package holding the Rolldown build of the shared configuration.
   */
  const oxlintConfigPackageDir = join(monorepoRoot, 'package', 'config', 'oxlint',);
  /**
   Role of the lock holder, separate from the build child so the build can be stopped when its caller ends.
   */
  const state = { callerGone: false, };
  /**
   Rolldown build process.
   */
  const build = spawn(
    'rolldown',
    [
      '--configLoader',
      'native',
      '--config',
      'rolldown.node.config.ts',
    ],
    {
      cwd: oxlintConfigPackageDir,
      stdio: [
        'ignore',
        'inherit',
        'inherit',
      ],
    },
  );
  /**
   Stop the build once the caller's pipe to this lock holder closes, so an interrupted caller leaves no active writer
   behind the kernel lock.
   */
  function stopWhenCallerGone(): void {
    state.callerGone = true;
    build.kill('SIGKILL',);
  }
  process.stdin.resume();
  process.stdin.once('end', stopWhenCallerGone,);
  process.stdin.once('error', stopWhenCallerGone,);
  /**
   Removes the stdin listeners and closes stdin when this build ends or fails to start.
   */
  using _stdinCleanup = {
    [Symbol.dispose](): void {
      process.stdin.off('end', stopWhenCallerGone,);
      process.stdin.off('error', stopWhenCallerGone,);
      process.stdin.pause();
      process.stdin.destroy();
    },
  };
  /**
   Exit facts of the build child.
   */
  const ended: readonly unknown[] = await once(build, 'close',);
  /**
   Exit status the child reported, absent when a signal ended it.
   */
  const [code, signal,] = ended;
  if (state.callerGone) {
    process.exitCode = INTERRUPTED_EXIT_CODE;
    return;
  }
  if ((typeof code) === 'number') {
    if (code !== SUCCESS_EXIT_CODE) {
      process.exitCode = code;
    }
    return;
  }
  throw new Error(`rolldown ended with signal ${String(signal,)}`,);
}

/**
 Wait for the checkout's shared Oxlint configuration lock, then let its holder recheck freshness and build when needed.

 The lock holder is a child under a pipe from this process: if this process ends, the pipe closes and the holder stops its
 build before the kernel releases the lock.

 @param monorepoRoot - absolute repository root
 */
async function buildUnderCheckoutLock(monorepoRoot: string,): Promise<void> {
  /**
   Path of the lock file scoped to this checkout and this configuration output.
   */
  const lockPath = join(monorepoRoot, LOCK_FILE,);
  mkdirSync(
    dirname(lockPath,),
    { recursive: true, },
  );
  /**
   Kernel-locked holder that rechecks freshness and runs the build.
   */
  const holder = spawn(
    'flock',
    [
      '--exclusive',
      lockPath,
      process.execPath,
      import.meta.filename,
    ],
    {
      cwd: process.cwd(),
      env: {
        ...process.env,
        [LOCKED_MODE_ENVIRONMENT_VARIABLE]: LOCKED_MODE_VALUE,
      },
      stdio: [
        'pipe',
        'inherit',
        'inherit',
      ],
    },
  );
  /**
   Closes the holder's stdin pipe when this function ends or fails to start.
   */
  using _holderInputCleanup = {
    [Symbol.dispose](): void {
      holder.stdin?.destroy();
    },
  };
  /**
   Exit facts of the lock holder.
   */
  const ended: readonly unknown[] = await once(holder, 'close',);
  /**
   Exit status the holder reported, absent when a signal ended it.
   */
  const [code, signal,] = ended;
  if ((typeof code) === 'number') {
    if (code !== SUCCESS_EXIT_CODE) {
      process.exitCode = code;
    }
    return;
  }
  throw new Error(`flock ended with signal ${String(signal,)}`,);
}

/**
 Build the shared Oxlint configuration when it is stale.
 */
async function main(): Promise<void> {
  /**
   Repository root found from the working directory.
   */
  const monorepoRoot = findRepositoryRoot(process.cwd(),);
  if (process.env[LOCKED_MODE_ENVIRONMENT_VARIABLE] === LOCKED_MODE_VALUE) {
    await buildWhileHoldingLock(monorepoRoot,);
    return;
  }
  if (!shouldBuildOxlintConfig(monorepoRoot,)) {
    return;
  }
  await buildUnderCheckoutLock(monorepoRoot,);
}

if (import.meta.main) {
  await main();
}
