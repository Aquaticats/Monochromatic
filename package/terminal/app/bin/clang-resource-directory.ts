// Chooses the clang resource directory bindgen passes to libclang on the host.
// Why: Fedora installs libclang in /usr/lib64 and the resource headers under /usr/lib/clang/<major>,
// so clang's derived resource dir misses stdbool.h; this single owner keeps the host build and its
// task.ts mirror on one rule (see doc/troubleshooting/desktop-app-host-build.md).

import { globSync } from 'node:fs';

const clangHeaderGlob = '/usr/lib/clang/*/include/stdbool.h';
const clangHeaderSuffix = '/include/stdbool.h';
const versionedClangHeader = /\/clang\/(\d+)(?:\.[^/]+)?\/include\/stdbool\.h$/;

/**
 * The newest versioned clang resource directory whose include/stdbool.h exists.
 *
 * The major version is compared numerically, so clang 16 beats clang 9; the glob only matches
 * real header files, so clang's analyzer driver scripts beside the version directory can never win.
 *
 * @param options - `headerPaths` overrides the glob for tests.
 * @returns The resource directory path, without `/include/stdbool.h`.
 * @throws Error naming the searched glob when no header matches, or naming the paths when none is versioned.
 */
export function clangResourceDirectory({ headerPaths = globSync(clangHeaderGlob) }: { readonly headerPaths?: readonly string[]; } = {}): string {
  if (headerPaths.length === 0) {
    throw new Error(`No clang resource directory found: ${clangHeaderGlob} matched no files. Install clang headers or set BINDGEN_EXTRA_CLANG_ARGS explicitly.`);
  }
  const candidates = headerPaths.flatMap((headerPath) => {
    const match = versionedClangHeader.exec(headerPath);
    const majorText = match?.[1];
    if (majorText === undefined) { return []; }
    const major = Number.parseInt(majorText, 10);
    return Number.isFinite(major) ? [{ headerPath, major }] : [];
  });
  const first = candidates[0];
  if (first === undefined) {
    throw new Error(`No versioned clang resource directory among ${headerPaths.join(', ')}; expected a path under /usr/lib/clang/<major>/include/stdbool.h.`);
  }
  const newest = candidates.reduce((best, candidate) => candidate.major > best.major ? candidate : best);
  return newest.headerPath.slice(0, -clangHeaderSuffix.length);
}

/**
 * The bindgen environment entries pointing libclang at the newest clang resource directory.
 *
 * @param options - `headerPaths` overrides the glob for tests.
 * @returns An object holding BINDGEN_EXTRA_CLANG_ARGS.
 */
export function clangResourceEnvironment(options: { readonly headerPaths?: readonly string[]; } = {}): { readonly BINDGEN_EXTRA_CLANG_ARGS: string; } {
  return { BINDGEN_EXTRA_CLANG_ARGS: `-resource-dir=${clangResourceDirectory(options)}` };
}
