/**
 The folders standing under the crate's source root, and the data's own folder keys read against them.

 A `folder_placement` key is a path under `src/` of the tree the data was written for. A move that takes the source
 root's own level lifts every folder one level, and a folder a later move regrouped stands under a shelf, so the key's
 path no longer names it: the folder of that name that stands under the source root is the one the key is about, and a
 name two folders share takes the one with the fewest segments.

 Unapproved and non-final: the owner declares completion.

 @module
 */
import { readdir, } from 'node:fs/promises';
import { join, } from 'node:path';

import { underSourceRoot, } from './source-root-paths.ts';

/**
 Every folder standing under the crate's source root that holds Rust files: each folder of the root, and each folder of
 those folders.

 @param crateRoot - the crate's root

 @param sourceRoot - the source root's path under `src/`

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 await foldersStanding({ crateRoot: '/repo/package/git-policy/cli', sourceRoot: 'native' });
 ```
 */
export async function foldersStanding({
  crateRoot,
  sourceRoot,
}: {
  readonly crateRoot: string;
  readonly sourceRoot: string;
},): Promise<readonly string[]> {
  /**
   The source root's own folder.
   */
  const root: string = join(
    crateRoot,
    'src',
    sourceRoot,
  );
  /**
   The source root's folders, whose own folders are read beside them.
   */
  const entries = (await readdir(
    root,
    { withFileTypes: true, },
  )).filter(function isFolder(entry): boolean {
    return entry.isDirectory();
  },);
  /**
   Each folder's own folders that hold a Rust file, each as a path under `src/`.
   */
  const below: readonly (readonly string[])[] = await Promise.all(entries.map(async function read(entry): Promise<readonly string[]> {
    /**
     The folder's own entries.
     */
    const children = await readdir(
      join(
        root,
        entry.name,
      ),
      { withFileTypes: true, },
    );
    /**
     The folder's own folders that hold a Rust file, each as a path under `src/`.
     */
    const deeper: readonly (readonly string[])[] = await Promise.all(children.filter(function isFolder(child): boolean {
      return child.isDirectory();
    },)
      .map(async function readDeeper(child): Promise<readonly string[]> {
      /**
       The folder's own folder's entries.
       */
        const inside = await readdir(
          join(
            root,
            entry.name,
            child.name,
          ),
          { withFileTypes: true, },
        );
        return holdsRust({ entries: inside, },) ? [underSourceRoot({
          sourceFolder: sourceRoot,
          path: `${entry.name}/${child.name}`,
        },),] : [];
      },),);
    return [
      ...holdsRust({ entries: children, },) ? [underSourceRoot({
        sourceFolder: sourceRoot,
        path: entry.name,
      },),] : [],
      ...deeper.flat(),
    ];
  },),);
  return below.flat()
    .toSorted();
}

/**
 Whether one folder's own entries hold a Rust file.

 @param entries - the folder's entries

 @returns whether the folder holds a Rust file of its own

 @example
 ```ts
 holdsRust({ entries: [] }); // false
 ```
 */
function holdsRust({ entries, }: {
  readonly entries: readonly {
    readonly name: string;
    readonly isFile: () => boolean
  }[];
},): boolean {
  return entries.some(function isRust(entry): boolean {
    return entry.isFile()
      && entry.name
        .endsWith('.rs',);
  },);
}

/**
 Every folder directly under the crate's source root that holds a Rust file the placement data has a row for.

 A folder that holds only an index and folders of its own is no source folder: the tree of another round already holds
 the target tree's group folders and its lifted crates' folders, and a sweep that read those as source folders would
 place their files at the names they already hold. A folder the data's own table names is queued whatever its files are,
 and this reading is what adds the folders the table does not know.

 @param crateRoot - the crate's root

 @param sourceRoot - the source root's path under `src/`

 @param placements - the data's placement rows, keyed by the module each places

 @returns each folder's path under `src/`, in code unit order

 @example
 ```ts
 await foldersHoldingPlacedRust({ crateRoot: '/repo/package/git-policy/cli', sourceRoot: 'native', placements });
 ```
 */
export async function foldersHoldingPlacedRust({
  crateRoot,
  sourceRoot,
  placements,
}: {
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly placements: ReadonlyMap<string, unknown>;
},): Promise<readonly string[]> {
  /**
   The source root's own folder.
   */
  const root: string = join(
    crateRoot,
    'src',
    sourceRoot,
  );
  /**
   The source root's own entries, whose folders are read beside them.
   */
  const entries = await readdir(
    root,
    { withFileTypes: true, },
  );
  /**
   The folders of the source root that hold a Rust file whose module the data places, each of them read one folder at
   a time.
   */
  const placedFolders: readonly (readonly string[])[] = await Promise.all(entries.map(async function read(
    entry,
  ): Promise<readonly string[]> {
    if (!entry.isDirectory()) return [];
    /**
     The folder's own entries.
     */
    const children = await readdir(
      join(
        root,
        entry.name,
      ),
      { withFileTypes: true, },
    );
    /**
     Whether a Rust file of this folder is a module the data places.
     */
    const placed: boolean = children.some(function isPlaced(child): boolean {
      return child.isFile()
        && child.name
          .endsWith('.rs',)
        && placements.has(child.name
          .slice(
          0,
          -'.rs'.length,
          ),);
    },);
    return placed ? [underSourceRoot({
      sourceFolder: sourceRoot,
      path: entry.name,
    },),] : [];
  },),);
  return placedFolders.flat()
    .toSorted();
}

/**
 The folders a data key names in this tree, and the keys this tree holds no folder for.

 @param keys - the folders the data names, each a path under `src/` of the tree the data was written for

 @param standing - every folder standing under the source root

 @returns the folders found, and the keys no folder answers

 @example
 ```ts
 resolvedSourceFolders({ keys: ['lock'], standing: ['lock'] }); // { folders: ['lock'], missing: [] }
 ```
 */
export function resolvedSourceFolders({
  keys,
  standing,
}: {
  readonly keys: readonly string[];
  readonly standing: readonly string[];
},): {
  readonly folders: readonly string[];
  readonly missing: readonly string[];
} {
  /**
   The folder each name stands for, which is the one with the fewest segments when two share a name.
   */
  const byName = new Map<string, string>();
  for (const folder of standing) {
    /**
     The folder's own name, which a data key may name it by.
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
   The folders found, and the keys nothing answers.
   */
  const folders: string[] = [];
  /**
   The data's keys this tree holds no folder for.
   */
  const missing: string[] = [];
  for (const key of keys) {
    /**
     The folder name the key's own last segment names.
     */
    const name: string = key.slice(key.lastIndexOf('/',) + 1,);
    /**
     The folder that answers the key, when this tree holds one.
     */
    const found = standing.includes(key,) ? key : byName.get(name,);
    if (found === undefined) {
      missing.push(key,);
      continue;
    }
    if (!folders.includes(found,)) folders.push(found,);
  }
  return {
    folders: folders.toSorted(),
    missing,
  };
}

/**
 How many segments one folder's path holds, which says how near the source root the folder stands.

 @param path - the folder's path under `src/`

 @returns the count of segments the path holds

 @example
 ```ts
 segmentsOf({ path: 'native/lock' }); // 2
 ```
 */
export function segmentsOf({ path, }: {
  readonly path: string;
},): number {
  return path.split('/',)
    .length;
}
