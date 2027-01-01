/**
 Predicates that filter the leaf-asset set during fingerprinting.
 
 Extracted from `postprocess.ts` to keep the orchestrator under the
 max-lines limit. The historical implementation was a `RegExp[]`; this
 module provides equivalent suffix, substring, and hidden-directory
 predicates with no regex usage.
 
 @module
 */

import {
  join,
  relative,
} from 'node:path';

import { SITE_FOLDER, } from './site-build-folder.ts';

/**
 Suffix-match exclusions; paths ending in any of these are skipped.
 */
const LEAF_EXCLUDE_SUFFIXES = [
  '.html',
  'styles.css',
  'manifest.webmanifest',
  'robots.txt',
  'rss.xml',
  '.mdx',
  '.tsbuildinfo',
  '.jsonl',
  '.zst',
  '.pdf',
] as const;

/**
 Substring-match exclusions; paths containing any of these are skipped.
 */
const LEAF_EXCLUDE_SUBSTRINGS = [
  'pagefind/',
  'node_modules/',
  'final/',
] as const;

/**
 Returns true when `filePath` contains a hidden-directory segment such
 as `/.git/` or `/.cache/`. Slash-bounded so a leading dotfile basename
 (no slash before) does not match.
 
 @param filePath - path to inspect
 
 @returns true when a slash-bounded hidden segment is present
 
 @example
 ```ts
 containsHiddenDirectory('a/.git/HEAD');   // true
 containsHiddenDirectory('.envrc');        // false (no leading slash)
 containsHiddenDirectory('a/./b');         // false (`.` is followed by `/`)
 ```
 */
export function containsHiddenDirectory(filePath: string,): boolean {
  /**
   Index of the first `/.` candidate; -1 means no hidden segment exists.
   */
  const dotSlashIdx = filePath.indexOf('/.',);
  if (dotSlashIdx === (-1))
    return false;
  /**
   Character immediately after `/.`; an empty char or `/` means it is `/./`, not `/.name/`.
   */
  const charAfterDot = filePath.charAt(dotSlashIdx + 2,);
  if ((charAfterDot === '') || (charAfterDot === '/'))
    return containsHiddenDirectory(filePath.slice(dotSlashIdx + 1,),);
  /**
   Position of the slash that closes the segment; segment is hidden only if a slash follows.
   */
  const closingSlash = filePath.indexOf(
    '/',
    dotSlashIdx + 2,
  );
  if (closingSlash === (-1))
    return containsHiddenDirectory(filePath.slice(dotSlashIdx + 1,),);
  return true;
}

/**
 Predicate matching the historical `LEAF_EXCLUDES` regex array: returns
 true when {@link filePath} should be skipped during leaf fingerprinting.
 
 @param filePath - candidate asset path
 
 @returns true when the path is excluded
 
 @example
 ```ts
 isLeafExcluded('dist/foo.html');       // true (suffix)
 isLeafExcluded('dist/node_modules/x'); // true (substring)
 isLeafExcluded('dist/foo.avif');       // false
 ```
 */
export function isLeafExcluded(filePath: string,): boolean {
  if (LEAF_EXCLUDE_SUFFIXES.some(function endsWithSuffix(suffix,) {
    return filePath.endsWith(suffix,);
  },))
    return true;
  if (LEAF_EXCLUDE_SUBSTRINGS.some(function includesSubstring(needle,) {
    return filePath.includes(needle,);
  },))
    return true;
  return containsHiddenDirectory(filePath,);
}

/**
 The path a file has in the site, `dist/` in front, wherever the folder the build writes into is.

 The exclusions above are about the site's own folders. Judged on a full path, a checkout under a hidden folder
 (a worktree under `.claude/`) or a build collected in one had every file excluded, so nothing was fingerprinted.

 @param filePath - file, as a full path or one from the working folder

 @param siteFolder - folder the build writes into

 @returns the file's path as the deployed site has it

 @example
 ```ts
 pathInTheSite({ filePath: '/repo/.dist.building-1-x/a.css', siteFolder: '.dist.building-1-x' }); // 'dist/a.css' from /repo
 ```
 */
export function pathInTheSite({
  filePath,
  siteFolder,
}: {
  readonly filePath: string;
  readonly siteFolder: string;
},): string {
  return join(
    SITE_FOLDER,
    relative(
      siteFolder,
      filePath,
    ),
  );
}
