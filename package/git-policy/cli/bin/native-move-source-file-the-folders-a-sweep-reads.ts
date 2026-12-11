/**
 The folders one file-keyed sweep reads: every folder under the source root that holds a Rust file, each once, in code
 unit order.

 A sweep reads the folders that hold no file too, and a move of them finds nothing to move: the walk is the source
 tree's own, so no folder the data names and the tree does not hold is read as one.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import {
  dirname,
  join,
  relative,
} from 'node:path';

import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 Every folder under the source root that holds a Rust file, each once, in code unit order.

 @param root - the crate's root

 @param sourceRoot - the source root's path under `src/`

 @returns each folder's path under `src/`

 @example
 ```ts
 await foldersThatHoldRust({ root: '/repo/package/git-policy/cli', sourceRoot: 'native' });
 ```
 */
export async function foldersThatHoldRust({
  root,
  sourceRoot,
}: {
  readonly root: string;
  readonly sourceRoot: string;
},): Promise<readonly string[]> {
  /**
   The folders of the source root that hold a Rust file, read from the tree a move left.
   */
  const folders = new Set<string>();
  /**
   Every path the source root's tree holds, read once.
   */
  const paths: readonly string[] = await sourceTreeFiles({ root: join(
    root,
    'src',
    sourceRoot,
  ), },);
  for (const path of paths) {
    if (!path.endsWith('.rs',)) continue;
    /**
     The folder this Rust file stands in, as a path under `src/`.
     */
    const folder: string = relative(
      join(
        root,
        'src',
      ),
      dirname(path,),
    );
    if ((folder === sourceRoot) || (folder === '')) continue;
    folders.add(folder,);
  }
  return [...folders,].toSorted();
}
