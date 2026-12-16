/**
 The file of a crate a module stands in, found by the file's own name rather than by the folder the file stands in.

 The compiler names a module after the `.rs` file that holds it, unless a `#[path]` attribute gives that file another
 name. The wrapper's split moves every source folder of its crate and keeps every file's own name, so the folder is what
 changes. This package reads the sources of the crates it plants defects in from outside those crates, so its planted
 table names a file by its crate and by that file's own name, and this finder answers the path the file stands at.

 A name that matches no source file of the crate, or more than one, is refused rather than guessed: either answer would
 edit nothing or edit another file's text.

 @module
 */

import { readdir, } from 'node:fs/promises';
import {
  basename,
  join,
  relative,
} from 'node:path';

import { NativeVerificationError, } from '../../cli/bin/native-verification-process.ts';

/**
 The `.rs` files of each crate's source folder read so far, keyed by the tree's root and then by the crate's folder: one
 run resolves the same crate's files once for every plant it applies.
 */
const sourceFilesByTree = new Map<string, Map<string, readonly string[]>>();

/**
 Every `.rs` file of a crate's source folder, as paths from the tree's root.

 @param root - the tree the crate stands in, which a real run makes a disposable copy of the repository

 @param crate - the crate's package folder

 @returns the files, in the order the walk reads them

 @throws NativeVerificationError when the source folder cannot be read
 */
async function sourceFilesOf({
  root,
  crate,
}: {
  readonly root: string;
  readonly crate: string;
},): Promise<readonly string[]> {
  /**
   Files found so far, as paths from the tree's root.
   */
  const files: string[] = [];
  /**
   Read one folder, then the folders below it together.

   @param folder - absolute path of the folder to read
   */
  async function walk(folder: string,): Promise<void> {
    /**
     The folder's entries.
     */
    const entries = await readdir(
      folder,
      { withFileTypes: true, },
    );
    /**
     The subfolders, read once this folder's own files are recorded.
     */
    const folders: string[] = [];
    for (const entry of entries) {
      /**
       The entry's absolute path.
       */
      const path = join(
        folder,
        entry.name,
      );
      if (entry.isDirectory())
        folders.push(path,);
      else if (entry.name
        .endsWith('.rs',))
        files.push(relative(
          root,
          path,
        ),);
    }
    await Promise.all(folders.map(walk),);
  }
  try {
    await walk(join(
      root,
      crate,
      'src',
    ),);
  }
  catch (error) {
    throw new NativeVerificationError(`Cannot read the sources of the crate ${crate} under ${root}, so the module cannot be found: ${String(error)}`,);
  }
  return files;
}

/**
 The one file of a module's name among a crate's source files.

 @param files - the crate's source files, as paths from the tree's root

 @param crate - the crate's package folder, which the refusal names

 @param module - the file's own name without `.rs`

 @returns the file's path from the tree's root

 @throws NativeVerificationError when no file carries the name, or several do
 */
function fileOfModule({
  files,
  crate,
  module,
}: {
  readonly files: readonly string[];
  readonly crate: string;
  readonly module: string;
},): string {
  /**
   Those files whose own name is the module's, in one order whatever order the folders were read in.
   */
  const matches = files.filter(function isTheModule(path,) {
    return basename(
      path,
      '.rs',
    )
      === module;
  },)
    .toSorted();
  /**
   The one file, when the name is the crate's own.
   */
  const [only, ...others] = matches;
  if ((only === undefined) || (others.length > 0))
    throw new NativeVerificationError(`The crate ${crate} holds ${String(matches.length,)} source files named ${module}.rs, so no one file can be read: ${matches.join(', ')}`,);
  return only;
}

/**
 The file a crate declares a module in.

 @param root - the tree the crate stands in, which a real run makes a disposable copy of the repository

 @param crate - the crate's package folder

 @param module - the file's own name without `.rs`; the module's name too, unless a `#[path]` attribute renames the
   module

 @returns the file's path from the tree's root

 @throws NativeVerificationError when the crate holds no source file of that name, or holds several

 @example
 ```ts
 const file = await sourceFileOfModule({ root: copy, crate: 'package/git-policy/cli', module: 'process_start' });
 ```
 */
export async function sourceFileOfModule({
  root,
  crate,
  module,
}: {
  readonly root: string;
  readonly crate: string;
  readonly module: string;
},): Promise<string> {
  /**
   The crate's files read so far in this tree, one entry per crate.
   */
  const byCrate = sourceFilesByTree.get(root,)
    ?? new Map<string, readonly string[]>();
  sourceFilesByTree.set(
    root,
    byCrate,
  );
  /**
   The crate's files, when this tree has read them already.
   */
  const known = byCrate.get(crate,);
  if (known !== undefined)
    return fileOfModule({
      files: known,
      crate,
      module,
    },);
  /**
   The crate's source files, read once for every module resolved in this tree.
   */
  const files = await sourceFilesOf({
    root,
    crate,
  },);
  byCrate.set(
    crate,
    files,
  );
  return fileOfModule({
    files,
    crate,
    module,
  },);
}
