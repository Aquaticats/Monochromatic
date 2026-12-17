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
  realpathSync,
} from 'node:fs';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

/**
 Name of the environment variable that moves the scratch root, for a run that
 wants its fixtures somewhere specific.
 */
const SCRATCH_ROOT_VARIABLE = 'MONOCHROMATIC_TEST_SCRATCH';

/**
 Picks where this run's fixtures live, without creating it.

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
