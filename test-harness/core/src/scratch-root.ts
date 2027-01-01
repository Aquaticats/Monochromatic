/**
 Node-only scratch root for module tests that create files.

 Which device backs the system temporary directory is unknowable: it can be a
 small tmpfs with a per-user quota, and when leaked fixtures filled one, every
 command in every session that wrote there failed. Tests therefore create their
 fixtures under `scratchRoot` instead of `tmpdir()`.

 The root lives in the user cache directory, outside every checkout, so a
 fixture is never inside a repository or under a project configuration file
 that a tool would find by walking upward.

 Import it by its own subpath, `@monochromatic-dev/test-harness-core/scratch-root`
 (the built Node entry) or `@monochromatic-dev/test-harness-core/ts/scratch-root.ts`
 (the TypeScript source entry).
 It is not re-exported from `index.ts`, because the platform-neutral build must
 load in browsers, where `node:` imports do not exist.

 @module
 */

import {
  mkdirSync,
  mkdtempSync,
  realpathSync,
  rmSync,
} from 'node:fs';
import {
  mkdtemp,
  realpath,
  rm,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

/**
 Times a removal is tried again when something was written in the folder meanwhile. A command a test ran can leave a
 background worker that writes its last files after the command has ended.
 */
const REMOVAL_RETRIES = 10;

/**
 Milliseconds the first pause before another removal takes; each later pause is longer by the same amount, so all of
 them give a late writer eleven seconds. One start of a command took 2.3 s on a GitHub machine (push run 52025319159).
 */
const REMOVAL_RETRY_MS = 200;

/**
 Name of the environment variable that moves the scratch root, for a run that
 wants its fixtures somewhere specific.
 */
const SCRATCH_ROOT_VARIABLE = 'MONOCHROMATIC_TEST_SCRATCH';

/**
 Picks where this run's fixtures live, without creating it.

 It does not ask `@monochromatic-dev/fs-path-tool-folders`, although that package holds this rule for our
 tools: many tests load this source file in a sandbox that holds only the files their target lists, and a
 package this file loads would be missing there.

 @returns The override from `MONOCHROMATIC_TEST_SCRATCH` when set, else
   `monochromatic-dev/test-scratch` under `XDG_CACHE_HOME`, else under
   `.cache` in the home directory
 */
function chooseScratchRoot(): string {
  /**
   Environment variables that may move this run's scratch root.
   */
  const environment = process.env;
  /**
   Explicit replacement root from the environment, when set.
   */
  const override = environment[SCRATCH_ROOT_VARIABLE];
  if ((override !== undefined) && (override !== '')) {
    return override;
  }
  /**
   User cache directory from the environment, when set.
   */
  const cacheHome = environment.XDG_CACHE_HOME;
  /**
   Directory under which this run's fixtures live.
   */
  const base = (cacheHome !== undefined) && (cacheHome !== '')
    ? cacheHome
    : join(
      homedir(),
      '.cache',
    );
  return join(
    base,
    'monochromatic-dev',
    'test-scratch',
  );
}

/**
 Directory that holds every fixture a module test creates, never the system
 temporary directory.

 Creates the directory on demand, so a caller can pass it straight to
 `mkdtemp(join(scratchRoot(), 'prefix-'))`.

 @returns Canonical absolute path of the existing scratch root, with symbolic links resolved

 @example
 ```ts
 const directory = await mkdtemp(join(scratchRoot(), 'fixture-',),);
 ```
 */
export function scratchRoot(): string {
  /**
   Directory chosen for this run's fixtures.
   */
  const root = chooseScratchRoot();
  /* oxlint-disable no-restricted-syntax/no-sync -- Structurally synchronous boundary: scratchRoot returns a usable string synchronously, and callers such as mkdtempSync need the directory to exist before they get the path; see DECISION.sync-scratch-root-and-native-then.md. */
  mkdirSync(
    root,
    { recursive: true, },
  );
  /* oxlint-enable no-restricted-syntax/no-sync */
  // The canonical path, because a home directory reached through a symbolic link (`/home` pointing at
  // `/var/home`) makes a fixture's real path differ from the one this function would otherwise return.
  /* oxlint-disable-next-line no-restricted-syntax/no-sync -- Structurally synchronous boundary: canonicalising the path synchronously is what lets scratchRoot return the canonical directory string; see DECISION.sync-scratch-root-and-native-then.md. */
  return realpathSync(root,);
}

/**
 Directory created for a scope and removed when the scope ends.
 */
export type TemporaryDirectory = AsyncDisposable & {
  /**
   Absolute path of the created directory.
   */
  readonly path: string;
};

/**
 Directory created synchronously for a scope and removed when the scope ends.
 */
export type SyncTemporaryDirectory = Disposable & {
  /**
   Absolute path of the created directory.
   */
  readonly path: string;
};

/**
 Resolves symbolic links in a newly created directory, removing it again when
 resolution throws so a setup failure leaves neither the path nor an error
 masked.

 @param created - directory just created

 @returns canonical path of the directory
 */
async function canonicalizeTempDirectory(created: string,): Promise<string> {
  try {
    return await realpath(created,);
  }
  catch (error) {
    await rm(
      created,
      {
        force: true,
        recursive: true,
      },
    );
    throw error;
  }
}

/**
 Synchronous counterpart of `canonicalizeTempDirectory`.

 @param created - directory just created

 @returns canonical path of the directory
 */
function canonicalizeTempDirectorySync(created: string,): string {
  try {
    /* oxlint-disable-next-line no-restricted-syntax/no-sync -- Structurally synchronous boundary: canonicalising the path synchronously keeps the returned string usable by the synchronous caller; see DECISION.sync-scratch-root-and-native-then.md. */
    return realpathSync(created,);
  }
  catch (error) {
    /* oxlint-disable-next-line no-restricted-syntax/no-sync -- Structurally synchronous boundary: a failed canonicalisation still removes the directory before rethrowing to the synchronous caller; see DECISION.sync-scratch-root-and-native-then.md. */
    rmSync(
      created,
      {
        force: true,
        recursive: true,
      },
    );
    throw error;
  }
}

/**
 Creates a private directory for a scope under `parent`; disposing removes it
 recursively with `force`, tries again while a late writer still adds files, and
 a removal that keeps failing rethrows instead of being swallowed.

 Canonicalising the path is a caller's choice because it changes the string a
 caller compares: pass `canonicalize: true` when the path is compared with real
 paths or comes from a symlinked parent such as macOS `/var` to `/private/var`.
 Directories created under `scratchRoot` already have that canonical parent.

 @param parent - existing parent directory, defaulting to `scratchRoot()`

 @param prefix - filename prefix of the new directory

 @param canonicalize - whether to resolve symbolic links in the returned path

 @returns disposable directory; removal failures propagate to the caller

 @example
 ```ts
 await using directory = await usingTempDirectory({ prefix: 'fixture-' });
 ```
 */
export async function usingTempDirectory({
  parent = scratchRoot(),
  prefix,
  canonicalize = false,
}: {
  readonly parent?: string;
  readonly prefix: string;
  readonly canonicalize?: boolean;
},): Promise<TemporaryDirectory> {
  /**
   Directory as created, before optional canonicalisation.
   */
  const created = await mkdtemp(join(
    parent,
    prefix,
  ),);
  /**
   Path returned to the caller, canonical when requested.
   */
  const path = canonicalize
    ? await canonicalizeTempDirectory(created,)
    : created;
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          force: true,
          maxRetries: REMOVAL_RETRIES,
          recursive: true,
          retryDelay: REMOVAL_RETRY_MS,
        },
      );
    },
  };
}

/**
 Synchronous counterpart of {@link usingTempDirectory} for callers whose store
 API is synchronous; disposal removes the directory recursively with `force`,
 and a failed removal throws instead of being swallowed.

 @param parent - existing parent directory, defaulting to `scratchRoot()`

 @param prefix - filename prefix of the new directory

 @param canonicalize - whether to resolve symbolic links in the returned path

 @returns synchronous disposable directory

 @example
 ```ts
 using directory = usingTempDirectorySync({ prefix: 'store-' });
 ```
 */
export function usingTempDirectorySync({
  parent = scratchRoot(),
  prefix,
  canonicalize = false,
}: {
  readonly parent?: string;
  readonly prefix: string;
  readonly canonicalize?: boolean;
},): SyncTemporaryDirectory {
  /* oxlint-disable no-restricted-syntax/no-sync -- Structurally synchronous boundary: callers such as the upstream conf store constructor need the directory before the next statement; see DECISION.sync-scratch-root-and-native-then.md. */
  /**
   Directory as created, before optional canonicalisation.
   */
  const created = mkdtempSync(join(
    parent,
    prefix,
  ),);
  /* oxlint-enable no-restricted-syntax/no-sync */
  /**
   Path returned to the caller, canonical when requested.
   */
  const path = canonicalize
    ? canonicalizeTempDirectorySync(created,)
    : created;
  return {
    path,
    [Symbol.dispose](): void {
      /* oxlint-disable-next-line no-restricted-syntax/no-sync -- Structurally synchronous boundary: disposal follows the synchronous store scope that created the directory; see DECISION.sync-scratch-root-and-native-then.md. */
      rmSync(
        path,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}
