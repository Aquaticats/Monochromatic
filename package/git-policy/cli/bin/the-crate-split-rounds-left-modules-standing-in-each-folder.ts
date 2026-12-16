/**
 The modules that stand in each source folder of the crate, as the tree names them.

 The split rule of `layout-placement/README.md` places a new module in the target of the placed module in its own source
 folder whose name is its longest prefix, and the plan's data keys a row by a module's name rather than by the folder it
 stood in. So the folder a module stands in is a fact of the tree, and this reading is it.
 */
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import type { CrateSources, } from './the-crate-split-rounds-left-reading.ts';
import {
  folderOf,
  isPlacedByItsOwnRow,
  moduleOf,
} from './the-crate-split-rounds-left-source-paths.ts';

/**
 The modules of each source folder, keyed by the folder's path under the crate's `src` folder.

 An old folder index and a sidecar are no module here: the first is replaced rather than moved and the second follows its
 subject, so neither places a module that was split from it.
 */
export type ModulesStandingInFolders = ReadonlyMap<string, readonly string[]>;

/**
 Read the modules that stand in each source folder of the crate.

 @param sources - every file of the crate's sources, read once for every predicate

 @param sourceRoot - absolute path of the crate's `src` folder

 @returns the modules of each folder, keyed by the folder's path under that root

 @example
 ```ts
 const standing = modulesStandingInEachFolderOf({ sources, sourceRoot });
 ```
 */
export function modulesStandingInEachFolderOf({
  sources,
  sourceRoot,
}: {
  readonly sources: CrateSources;
  readonly sourceRoot: string;
},): ModulesStandingInFolders {
  /**
   The modules found so far, folder by folder.
   */
  const standing = new Map<string, string[]>();
  for (const file of sources.sources) {
    /**
     This file's path under the crate's `src` folder.
     */
    const under = nameInTree({
      root: sourceRoot,
      path: file,
    },);
    if (!isPlacedByItsOwnRow({ pathUnderSource: under, },))
      continue;
    /**
     The folder it stands in.
     */
    const folder = folderOf({ pathUnderSource: under, },);
    /**
     The modules already read of that folder.
     */
    const modules = standing.get(folder,)
      ?? [];
    modules.push(moduleOf({ pathUnderSource: under, },),);
    standing.set(
      folder,
      modules,
    );
  }
  return standing;
}
