/**
 Reads the page paths a built tree serves, which is the list every sweep arm opens.

 The path of `index.html` is the folder's own path and every other `*.html` loses its extension,
 which is the clean URL the checked-in site block answers. `404.html` is left out: a visitor
 reaches it by asking for a path that does not exist, and `publish:verify` is what asks for one.

 The list is derived rather than checked in, because the design's step 13 sweeps whatever artifact
 the build produced, and a file the build gained or lost has to reach the sweep by itself.

 @module
 */

import { readdir } from 'node:fs/promises';
import { sep } from 'node:path';

/**
 The page a visitor reaches by asking for a path that does not exist, which is not a page to open.
 */
const NOT_FOUND_PAGE_FILE_NAME = '404.html';

/**
 The extension every page of the site carries.
 */
const PAGE_EXTENSION = '.html';

/**
 The file name that makes a folder's own page, whose path is the folder's.
 */
const FOLDER_PAGE_FILE_NAME = 'index.html';

/**
 Reads every page path a tree serves, in a stable order.

 @param tree - Absolute path of the built tree.

 @returns The page paths, each starting with `/`, in ascending order.

 @example
 ```ts
 const pages = await readPageList({ tree: 'dist' });
 ```
 */
export async function readPageList({ tree, }: { readonly tree: string; },): Promise<readonly string[]> {
  /**
   Every file of the tree, as a path relative to it.
   */
  const entries = await readdir(
    tree,
    {
      recursive: true,
      withFileTypes: false,
    },
  );
  /**
   The pages found, before the last ordering pass.
   */
  const pages: string[] = [];
  for (const entry of entries) {
    /**
     The file's path with forward slashes, whatever separator the system uses.
     */
    const relativePath = entry.split(sep,)
      .join('/',);
    if (!relativePath.endsWith(PAGE_EXTENSION,)) continue;
    if (relativePath === NOT_FOUND_PAGE_FILE_NAME) continue;
    if (relativePath.endsWith(FOLDER_PAGE_FILE_NAME,)) {
      /**
       The folder whose own page this file is, empty at the tree's root.
       */
      const folder = relativePath.slice(
        0,
        -FOLDER_PAGE_FILE_NAME.length,
      );
      pages.push(folder === '' ? '/' : `/${folder}`,);
      continue;
    }
    pages.push(`/${relativePath.slice(
      0,
      -PAGE_EXTENSION.length,
    )}`,);
  }
  return pages.map(function withoutTrailingSlash(path,) {
    return path.endsWith('/',) && (path !== '/') ? path.slice(
      0,
      -1,
    ) : path;
  },)
    .toSorted(function inOrder(
      one,
      other,
    ) {
      return one < other ? -1 : 1;
    },);
}
