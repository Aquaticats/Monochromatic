/**
 Which files under `dist/` a visitor is served, and in what order the manifest
 lists them.

 Split from `publish-manifest.ts` so the walk and its exclusions are readable
 apart from the manifest's shape: this module answers "what does a visitor get"
 and the manifest module answers "what is written about it".

 The exclusions are the ones the fingerprinting stage already keeps out of its
 own way, plus the manifest itself and the compression companions:

 - a `.zst` companion, because the origin's `precompressed` picks it for a
   request that accepts `zstd` and no visitor asks for one by name;
 - `site-build.json`, which is the manifest;
 - `final/`, the package's own built artifact directory, which sits inside
   `dist/` because the Node bundle is written there;
 - `node_modules/`, hidden directories, `*.tsbuildinfo` and `*.jsonl`, which are
   build leftovers rather than pages.

 @module
 */

import { readdir, } from 'node:fs/promises';
import {
  join,
  relative,
  sep,
} from 'node:path';

import { containsHiddenDirectory, } from './postprocess-excludes.ts';

//region Exclusions

/**
 File name of the build manifest, which the walk leaves out because the manifest
 is written from the walk's own result.
 
 The constant lives here rather than beside the manifest's shape, so the walk
 does not import the module it feeds.
 */
export const SITE_BUILD_MANIFEST_FILE = 'site-build.json';

/**
 Suffix that marks a compression companion of a served file.
 */
const COMPRESSION_COMPANION_SUFFIX = '.zst';

/**
 Suffixes of build leftovers that are never a page.
 */
const LEFTOVER_SUFFIXES = [
  '.tsbuildinfo',
  '.jsonl',
] as const;

/**
 Directory segments whose contents are never a page a visitor fetches.
 */
const NON_SERVED_SEGMENTS = [
  'node_modules/',
  'final/',
] as const;

/**
 Report whether a path under `dist/` is a file a visitor may fetch.

 @internal

 @param relativePath - path under `dist/`, with `/` separators

 @returns true when the manifest should list that path

 @example
 ```ts
 isServedToVisitors('en/about.html'); // true
 isServedToVisitors('en/about.html.zst'); // false
 ```
 */
export function isServedToVisitors(relativePath: string,): boolean {
  if (relativePath === SITE_BUILD_MANIFEST_FILE)
    return false;
  if (relativePath.endsWith(COMPRESSION_COMPANION_SUFFIX,))
    return false;
  if (LEFTOVER_SUFFIXES.some(function endsWithLeftoverSuffix(suffix: string,) {
    return relativePath.endsWith(suffix,);
  },))
    return false;
  if (NON_SERVED_SEGMENTS.some(function holdsNonServedSegment(segment: string,) {
    return `${relativePath}/`.includes(`/${segment}`,);
  },))
    return false;
  return !containsHiddenDirectory(relativePath,);
}

//endregion Exclusions

//region The walk

/**
 Every file under `dist/` that a visitor is served, sorted by path.

 The sort is on the path as written, so a walk of the same tree twice yields the
 same order and the manifest's own key order is a fact about the build rather
 than about the filesystem.

 @internal

 @param distDir - build output directory

 @returns served paths, relative to `distDir`, with `/` separators

 @example
 ```ts
 const paths = await siteBuildServedPaths({ distDir: 'dist' });
 // ['404.html', 'en/about.html', 'index.html', ...]
 ```
 */
export async function siteBuildServedPaths({ distDir, }: { readonly distDir: string; },): Promise<readonly string[]> {
  /**
   Every directory entry under the tree, files and directories alike.
   */
  const entries = await readdir(
    distDir,
    {
      recursive: true,
      withFileTypes: true,
    },
  );
  /**
   Served files, as paths relative to `distDir` with `/` separators.
   */
  const servedPaths = entries
    .filter(function isFile(entry,) {
      return entry.isFile();
    },)
    .map(function toRelativePath(entry,) {
      return relative(
        distDir,
        join(
          entry.parentPath,
          entry.name,
        ),
      )
        .split(sep,)
        .join('/',);
    },)
    .filter(isServedToVisitors,);
  return servedPaths.toSorted(function byPath(
    left: string,
    right: string,
  ) {
    return (left < right) ? (-1) : 1;
  },);
}

//endregion The walk
