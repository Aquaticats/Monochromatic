/**
 Where the account's cache folder is, and where this package keeps its own folder in it.

 The owner's answer of 2026-11-29 moved the builder's output out of a checkout and into the cache folder
 (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
 "The VM builder's output"): "the builder writes its output under `$XDG_CACHE_HOME`", "in a folder named for the
 package", "from any checkout or worktree".

 The cache home is resolved the way the XDG Base Directory Specification states it and the way this repository's
 other tools place theirs: `$XDG_CACHE_HOME` when it names an absolute path, `<home>/.cache` when it is unset,
 empty, or relative. The four sibling tools that keep a cache folder for themselves
 (`package/wg/cli-quicker/src/scratch-parent.ts`, `package/config/pnpr/src/scratch-parent.ts`,
 `package/mutation-test/cli/src/scratch-parent.ts`, `package/git-clone-size/cli/src/temp-dir.ts`) resolve the same
 home and accept a relative value, so only their shape is followed here and their code is not reused.

 The folder names follow those same four tools: a folder named for the repository family, then one named for the
 tool, which is why the family name is a segment and not a prefix of the tool's name.
 */
import {
  isAbsolute,
  join,
} from 'node:path';

//region Folder names

/**
 Family folder this repository's tools keep their caches under, the segment right below the cache home.

 The four sibling tools above use the same name for the same purpose, so a person who finds one of their cache
 folders recognises this one too.
 */
export const CACHE_FAMILY_FOLDER_NAME = 'monochromatic-dev';

/**
 This package's own folder under {@link CACHE_FAMILY_FOLDER_NAME}, named for `package/vm-builder/cli`.

 A stranger who finds `~/.cache/monochromatic-dev/vm-builder` reads which tool made it and what it holds.
 */
export const PACKAGE_CACHE_FOLDER_NAME = 'vm-builder';

//endregion Folder names

//region Resolution

/**
 Resolves the account's cache home.

 A declared `$XDG_CACHE_HOME` counts only when it is an absolute path: the XDG Base Directory Specification says a
 relative value must be ignored, and the builder writes several gigabytes, so resolving one against a working
 directory would put a disk image wherever the run happened to start.

 @param env - environment to read, normally `process.env`; a test passes a fixture instead

 @param homeDirectory - the account's home as the runtime knows it, which is where an unset or ignored override falls back to

 @returns Absolute path of the cache home

 @example
 ```ts
 const cacheHome = resolveCacheHome({ env: process.env, homeDirectory: homedir() });
 ```
 */
export function resolveCacheHome(
  {
    env,
    homeDirectory,
  }: {
    readonly env: Readonly<NodeJS.ProcessEnv>;
    readonly homeDirectory: string;
  },
): string {
  /**
   Declared cache home, empty when the variable is unset, which the specification treats as unset.
   */
  const declared = env['XDG_CACHE_HOME'] ?? '';
  if ((declared !== '') && isAbsolute(declared,))
    return declared;
  return join(
    homeDirectory,
    '.cache',
  );
}

/**
 Places this package's folder inside a resolved cache home.

 @param cacheHome - absolute cache home {@link resolveCacheHome} answered

 @returns Absolute path of the folder this package owns under the cache home

 @example
 ```ts
 const directory = packageCacheDirectory({ cacheHome: '/home/user/.cache' });
 // '/home/user/.cache/monochromatic-dev/vm-builder'
 ```
 */
export function packageCacheDirectory(
  { cacheHome, }: { readonly cacheHome: string; },
): string {
  return join(
    cacheHome,
    CACHE_FAMILY_FOLDER_NAME,
    PACKAGE_CACHE_FOLDER_NAME,
  );
}

//endregion Resolution
