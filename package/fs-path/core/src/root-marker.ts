/**
 Root markers shipped with the package: the two repository kinds this
 monorepo uses as presets, and factories for the common shapes (a file, a
 directory, a `package.json` with a given name). Each is a value for
 `findRoot`; a new kind of root is a new value, not a new function.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { matchesValidGitMarker, } from './git-marker.ts';
import { ABSENT, } from './root-filesystem-contract.ts';
import type {
  RootMarker,
  RootMatcherArgs,
} from './root-marker-contract.ts';

//region Constants

/**
 Tagged logger for marker probes that skip a candidate for a reason worth
 seeing (unreadable manifest, malformed JSON).
 */
const rootMarkerLogger = tagged({ tag: 'rootMarker', },);

/**
 Manifest name read by {@link packageNamed}.
 */
const PACKAGE_MANIFEST = 'package.json';

//endregion Constants

//region Git repository

/**
 Nearest ancestor with a structurally usable `.git` directory or gitfile:
 HEAD, objects, refs, relative gitfile targets, and linked-worktree
 `commondir` pointers are validated, and an invalid nearer marker is
 skipped in favour of a valid outer one.

 @example
 ```ts
 const root = await findRoot({ cwd, marker: GIT_REPOSITORY });
 ```
 */
export const GIT_REPOSITORY: RootMarker = {
  matches: matchesValidGitMarker,
  name: 'git repository',
};

//endregion Git repository

//region Factories

/**
 Marker for the nearest ancestor holding a regular file with this name.

 @param name - file name probed at each ancestor

 @returns marker named after the file

 @example
 ```ts
 const root = await findRoot({ marker: fileNamed('deno.json') });
 ```
 */
export function fileNamed(name: string,): RootMarker {
  return {
    matches: function matchesFile({
      dir,
      fs,
    }: RootMatcherArgs,): Promise<boolean> {
      return fs.isFile(`${dir}/${name}`,);
    },
    name: `file ${name}`,
  };
}

/**
 Marker for the nearest ancestor holding a directory with this name.

 @param name - directory name probed at each ancestor

 @returns marker named after the directory

 @example
 ```ts
 const root = await findRoot({ marker: directoryNamed('node_modules') });
 ```
 */
export function directoryNamed(name: string,): RootMarker {
  return {
    matches: function matchesDirectory({
      dir,
      fs,
    }: RootMatcherArgs,): Promise<boolean> {
      return fs.isDirectory(`${dir}/${name}`,);
    },
    name: `directory ${name}`,
  };
}

/**
 Marker for the nearest ancestor whose `package.json` declares this `name`.

 Matching by name is defensive: a missing or corrupted local manifest is
 skipped instead of silently landing on a parent workspace manifest, and
 the walk from `src/` and from a bundled `dist/` subdirectory ends at the
 same root.

 @param name - expected `name` field of the manifest

 @returns marker named after the package

 @example
 ```ts
 const root = await findRootCached({
   cwd: import.meta.dirname,
   marker: packageNamed('@monochromatic-dev/fs-path-core'),
 });
 ```
 */
export function packageNamed(name: string,): RootMarker {
  return {
    matches: async function matchesPackage({
      dir,
      fs,
    }: RootMatcherArgs,): Promise<boolean> {
      /**
       Manifest path tested at this ancestor.
       */
      const manifestPath = `${dir}/${PACKAGE_MANIFEST}`;
      /**
       Manifest text; {@link ABSENT} when this ancestor has none.
       */
      const content = await fs.readTextFile(manifestPath,);
      if (content === ABSENT)
        return false;
      try {
        /* oxlint-disable typescript-eslint/no-unsafe-type-assertion -- JSON.parse returns `any`; only the optional `name` field is read, and `===` tolerates its absence. */
        /**
         Parsed manifest exposing the optional `name` field.
         */
        const parsed = JSON.parse(content,) as { name?: string; };
        /* oxlint-enable typescript-eslint/no-unsafe-type-assertion */
        return parsed.name === name;
      }
      catch (error: unknown) {
        rootMarkerLogger.debug(`skipping unparsable manifest ${manifestPath}: ${caughtValueText(error,)}`,);
        return false;
      }
    },
    name: `package ${name}`,
  };
}

//endregion Factories

//region pnpm workspace

/**
 Nearest ancestor holding a `pnpm-workspace.yaml` file.

 @example
 ```ts
 const root = await findRoot({ marker: PNPM_WORKSPACE });
 ```
 */
export const PNPM_WORKSPACE: RootMarker = fileNamed('pnpm-workspace.yaml',);

//endregion pnpm workspace
