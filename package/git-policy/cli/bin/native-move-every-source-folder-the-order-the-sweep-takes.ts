/**
 The graph one sweep's order is read from, and the order itself: each folder after every folder it uses.

 A link is a folder's own name, and the tree holds it under the source root: `src/<folder>/uses/<name>`. A name that
 matches no folder of the data is left out, and a name two folders share takes the one that stands at the source root. A
 folder under a group folder also names that group, because the group's own move rewrites the paths its children stand
 under.

 A folder already on the walk's own stack is left where the walk found it, because the tree holds one loop of folders and
 no order satisfies a loop. Every other folder comes after the folders it uses, so the bottom of the tree moves first.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { join, } from 'node:path';

import { entriesUnder, } from './native-move-every-source-folder-what-stands-at-one-path.ts';
import { segmentsOf, } from './native-move-every-source-folder-the-folders-standing-under-the-source-root.ts';

/**
 The folders each source folder's `uses/` links name, as the graph the move order is read from.

 @param crateRoot - the crate's root

 @param sourceRoot - the source root's path under `src/`

 @param folders - the folders of the data

 @returns the folders each folder uses, keyed by the folder's path under `src/`

 @example
 ```ts
 const uses = await folderUses({ crateRoot: '/repo/package/git-policy/cli', sourceRoot: 'native', folders });
 ```
 */
export async function folderUses({
  crateRoot,
  sourceRoot,
  folders,
}: {
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly folders: readonly string[];
},): Promise<ReadonlyMap<string, readonly string[]>> {
  /**
   The folder each link name stands for, which is the one folder of that name at the source root when two share it.
   */
  const byName = new Map<string, string>();
  for (const folder of folders) {
    /**
     The folder's own name, which a `uses/` link names it by.
     */
    const name: string = folder.slice(folder.lastIndexOf('/',) + 1,);
    /**
     The folder already known by that name, when one stands.
     */
    const known = byName.get(name,);
    if (known === undefined) {
      byName.set(
        name,
        folder,
      );
      continue;
    }
    if (segmentsOf({ path: folder, }) < segmentsOf({ path: known, })) byName.set(
      name,
      folder,
    );
  }
  /**
   The folders each folder uses.
   */
  const uses = new Map<string, readonly string[]>();
  /**
   The `uses/` link names of each folder, keyed by the folder whose `uses/` folder holds them.
   */
  const linkNamesOf: ReadonlyMap<string, readonly string[]> = new Map(
    await Promise.all(folders.map(async function linksOf(
      folder,
    ): Promise<readonly [
      string,
      readonly string[]
    ]> {
      return [
        folder,
        await entriesUnder({ path: join(
          crateRoot,
          'src',
          folder,
          'uses',
        ), },),
      ];
    },),),
  );
  for (const folder of folders) {
    /**
     The names this folder's `uses/` folder holds, and the group folder it stands under.
     */
    const names = new Set<string>();
    for (const name of linkNamesOf.get(folder,) ?? []) {
      /**
       The folder the link's name stands for, when the data names one.
       */
      const used = byName.get(name,);
      if (used !== undefined) names.add(used,);
    }
    /**
     The folder's own path, split at its separators.
     */
    const folderPath: readonly string[] = folder.split('/',);
    if ((folderPath.length > 2) && (folderPath[0] === sourceRoot)) {
      /**
       The group folder this folder stands under, which its own move rewrites the paths of.
       */
      const group: string = folderPath.slice(
        0,
        -1,
      )
        .join('/',);
      if (folders.includes(group,)) names.add(group,);
    }
    names.delete(folder,);
    uses.set(
      folder,
      [...names,].toSorted(),
    );
  }
  return uses;
}

/**
 The folders of one sweep in the order the plan gives: each folder after every folder it uses.

 @param folders - the folders to order

 @param uses - the folders each folder uses, as {@link folderUses} reads them

 @returns the folders, dependencies first, in code unit order where the graph allows

 @example
 ```ts
 foldersBottomFirst({ folders: ['a', 'b'], uses: new Map([['a', ['b']]]) });
 ```
 */
export function foldersBottomFirst({
  folders,
  uses,
}: {
  readonly folders: readonly string[];
  readonly uses: ReadonlyMap<string, readonly string[]>;
},): readonly string[] {
  /**
   The order the walk takes, dependencies first.
   */
  const order: string[] = [];
  /**
   The folders the walk has finished, and the ones it is inside now.
   */
  const done = new Set<string>();
  /**
   The folders the walk stands inside now, which a second arrival at one of them leaves where it stands.
   */
  const inside = new Set<string>();
  /**
   Walks one folder's uses before the folder itself.

   @param folder - the folder to place

   @example
   ```ts
   visit('lock');
   ```
   */
  function visit(folder: string,): void {
    if (done.has(folder,) || inside.has(folder,)) return;
    inside.add(folder,);
    for (const used of uses.get(folder,) ?? []) visit(used,);
    inside.delete(folder,);
    done.add(folder,);
    order.push(folder,);
  }
  for (const folder of [...folders,].toSorted()) visit(folder,);
  return order;
}
