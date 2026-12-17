// Chooses the clang resource directory bindgen passes to libclang on the host.
// Why: Fedora installs libclang in /usr/lib64 and the resource headers under /usr/lib/clang/<major>,
// so clang's derived resource dir misses stdbool.h; this single owner keeps the host build and its
// task.ts mirror on one rule (see doc/troubleshooting/desktop-app-host-build.md).

import { glob, } from 'node:fs/promises';

/**
 Glob finding every clang version directory's stdbool.h header.
 */
const clangHeaderGlob = '/usr/lib/clang/*/include/stdbool.h';

/**
 Suffix removed from a header path to give its resource directory.
 */
const clangHeaderSuffix = '/include/stdbool.h';

/**
 One clang header path and its numeric major version.
 */
type Candidate = {
  readonly headerPath: string;
  readonly major: number;
};

/**
 Versioned clang resource header paths; one anchored linear match per path.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed clang resource path grammar from bindgen's probe; one anchored linear match per path
const versionedClangHeader = /\/clang\/(?<major>\d+)(?:\.[^/]+)?\/include\/stdbool\.h$/u;

/**
 Header paths found when the module loads, used when the caller passes none.
 */
const defaultHeaderPaths: readonly string[] = await Array.fromAsync(glob(clangHeaderGlob,),);

/**
 The newest versioned clang resource directory whose include/stdbool.h exists.

 The major version is compared numerically, so clang 16 beats clang 9; the glob only matches
 real header files, so clang's analyzer driver scripts beside the version directory can never win.

 @param headerPaths - `headerPaths` overrides the glob for tests.

 @returns The resource directory path, without `/include/stdbool.h`.

 @throws Error naming the searched glob when no header matches, or naming the paths when none is versioned.

 @example
 ```ts
 clangResourceDirectory({ headerPaths: ['/usr/lib/clang/16/include/stdbool.h',] });
 ```
 */
export function clangResourceDirectory({
  headerPaths = defaultHeaderPaths,
}: {
  readonly headerPaths?: readonly string[];
} = {},): string {
  if (headerPaths.length === 0) {
    throw new Error(
      `No clang resource directory found: ${clangHeaderGlob} matched no files. Install clang headers or set BINDGEN_EXTRA_CLANG_ARGS explicitly.`,
    );
  }
  /**
   Versioned candidates among the header paths.
   */
  const candidates: readonly Candidate[] = headerPaths.flatMap(
    function candidateOf(headerPath: string,): readonly Candidate[] {
      /**
       Match of the header path against the versioned resource directory grammar.
       */
      const match = versionedClangHeader.exec(headerPath,);
      if (match === null) {
        return [];
      }
      /**
       Named captures of the path match.
       */
      const {groups} = match;
      if (groups === undefined) {
        return [];
      }
      /**
       Major version captured from the path.
       */
      const majorText = groups.major;
      if (majorText === undefined) {
        return [];
      }
      /**
       Numeric major version of the path.
       */
      const major = Math.trunc(Number(majorText,),);
      if (!Number.isFinite(major,)) {
        return [];
      }
      return [
        {
          headerPath,
          major,
        },
      ];
    },
  );
  /**
   First candidate, absent when no path was versioned.
   */
  const [first,] = candidates;
  if (first === undefined) {
    throw new Error(
      `No versioned clang resource directory among ${headerPaths.join(', ',)}; expected a path under /usr/lib/clang/<major>/include/stdbool.h.`,
    );
  }
  /**
   Candidate with the highest major version.
   */
  const newest = candidates.reduce(
    function newer(
      best: Candidate,
      candidate: Candidate,
    ): Candidate {
      return (candidate.major > best.major) ? candidate : best;
    },
  );
  /**
   Header path of the newest candidate.
   */
  const headerPath: string = newest.headerPath;
  return headerPath.slice(
    0,
    -clangHeaderSuffix.length,
  );
}

/**
 The bindgen environment entries pointing libclang at the newest clang resource directory.

 @param headerPaths - `headerPaths` overrides the glob for tests.

 @returns An object holding BINDGEN_EXTRA_CLANG_ARGS.

 @example
 ```ts
 clangResourceEnvironment({ headerPaths: ['/usr/lib/clang/16/include/stdbool.h',] });
 ```
 */
export function clangResourceEnvironment({
  headerPaths,
}: {
  readonly headerPaths?: readonly string[];
} = {},): { readonly BINDGEN_EXTRA_CLANG_ARGS: string; } {
  return {
    BINDGEN_EXTRA_CLANG_ARGS: `-resource-dir=${clangResourceDirectory(headerPaths === undefined ? {} : { headerPaths, },)}`,
  };
}
