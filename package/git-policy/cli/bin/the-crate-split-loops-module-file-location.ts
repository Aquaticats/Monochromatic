/**
 Where one `mod` declaration's file stands, by the compiler's own lookup: an attribute's own path, or the folder the
 declaring file keeps its children in.

 A `#[path = "..."]` declaration names a file whose module name is the declared one, never the file's own name, and a file
 keeps its children beside it when it is a folder's index or was reached through an attribute. So the lookup is asked of
 the declaration and the file that writes it, and a declaration that matches two files or none answers nothing rather than
 a guess.

 @module
 */

import type { Declaration, } from './the-crate-split-loops-module-declarations.ts';

/**
 The `.rs` ending every source file of the crate carries.
 */
const RUST_ENDING = '.rs';

/**
 The name of the file owning a folder's children, which a folder of modules keeps as its `mod.rs`.
 */
const FOLDER_INDEX_NAME = 'mod';

/**
 The folder part of a `/`-separated path under the crate's source folder.

 @param file - the path to take the folder of

 @returns the folder, and an empty text for a file at the source folder's top

 @example
 ```ts
 const folder = parentOf({ file: 'native/index/mod.rs' });
 ```
 */
function parentOf({ file, }: {
  readonly file: string;
},): string {
  /**
   Where the file's own name begins.
   */
  const cut = file.lastIndexOf('/',);
  return cut === (-1) ? '' : file.slice(
    0,
    cut,
  );
}

/**
 The file name of a `/`-separated path without its folder and its `.rs` ending.

 @param file - the path to take the stem of

 @returns the name without the folder or the ending

 @example
 ```ts
 const stem = stemOf({ file: 'native/the_background_commit_helper/landing_commits/index_reset_support.rs' });
 ```
 */
function stemOf({ file, }: {
  readonly file: string;
},): string {
  /**
   The file's own name.
   */
  const name = file.slice(file.lastIndexOf('/',) + 1,);
  return name.endsWith(RUST_ENDING,) ? name.slice(
    0,
    -RUST_ENDING.length,
  ) : name;
}

/**
 Join a folder and a path written inside it, folding `.` and `..` away.

 @param folder - the folder the path is written in, relative to the source folder

 @param part - the path as written

 @returns the joined path, with `/` between its names

 @example
 ```ts
 const joined = joinNames({ folder: 'native/index', part: '../testing/x.rs' });
 ```
 */
export function joinNames({
  folder,
  part,
}: {
  readonly folder: string;
  readonly part: string;
},): string {
  /**
   The names of the joined path, with `..` taking the name above away.
   */
  const names: string[] = [];
  for (const piece of [
    ...folder.split('/',),
    ...part.split('/',),
  ]) {
    if ((piece === '') || (piece === '.'))
      continue;
    if (piece === '..') {
      names.pop();
      continue;
    }
    names.push(piece,);
  }
  return names.join('/',);
}

/**
 The file a `mod` declaration names, by the compiler's own lookup: an attribute's own path, or the folder the declaring
 file keeps its children in.

 @param declaration - the declaration to place

 @param file - the declaring file, relative to the source folder

 @param ownsFolder - whether the declaring file keeps its children beside it rather than in a folder named after it

 @param known - every `.rs` file the walk found, relative to the source folder

 @returns the file's path, and whether that file keeps its own children beside it

 @example
 ```ts
 const placed = locate({ declaration: { name: 'lock', testOnly: false }, file: 'native/index/mod.rs', ownsFolder: true, known });
 ```
 */
export function locate({
  declaration,
  file,
  ownsFolder,
  known,
}: {
  readonly declaration: Declaration;
  readonly file: string;
  readonly ownsFolder: boolean;
  readonly known: ReadonlySet<string>;
},): {
  readonly path?: string;
  readonly ownsFolder: boolean
} {
  /**
   The folder the declaring file sits in.
   */
  const folder = parentOf({ file, },);
  if (declaration.pathAttribute !== undefined) {
    /**
     The file the attribute names.
     */
    const target = joinNames({
      folder,
      part: declaration.pathAttribute,
    },);
    return known.has(target,) ? {
      path: target,
      ownsFolder: true,
    } : { ownsFolder: false, };
  }
  /**
   The folder this declaration's name is looked for in.
   */
  const moduleFolder = ownsFolder ? folder : joinNames({
    folder,
    part: stemOf({ file, },),
  },);
  /**
   The two files a declaration may name, of which the compiler reads exactly one.
   */
  const plain = joinNames({
    folder: moduleFolder,
    part: `${declaration.name}${RUST_ENDING}`,
  },);
  /**
   The file a folder's own index would be.
   */
  const nested = joinNames({
    folder: moduleFolder,
    part: `${declaration.name}/${FOLDER_INDEX_NAME}${RUST_ENDING}`,
  },);
  if (known.has(plain,) && known.has(nested,))
    return { ownsFolder: false, };
  if (known.has(plain,))
    return {
      path: plain,
      ownsFolder: false,
    };
  if (known.has(nested,))
    return {
      path: nested,
      ownsFolder: true,
    };
  return { ownsFolder: false, };
}

/**
 The path of a file under the crate's source folder, with `/` between its names.

 @param sourceFolder - absolute path of the crate's source folder

 @param file - absolute path of a file under it

 @returns the file's path as a declaration names it

 @example
 ```ts
 const under = underSource({ sourceFolder: '/repo/package/git-policy/cli/src', file: '/repo/package/git-policy/cli/src/native/lib.rs' });
 ```
 */
export function underSource({
  sourceFolder,
  file,
}: {
  readonly sourceFolder: string;
  readonly file: string;
},): string {
  /**
   How the source folder is written before the file's own path.
   */
  const prefix = `${sourceFolder}/`;
  return file.startsWith(prefix,) ? file.slice(prefix.length,) : file;
}
