/**
 The three facts about a file's name that a placement is read from: its module name, whether it is a sidecar, and whether
 it is the index of its folder.

 A module's name is its file name without `.rs`, a sidecar's name ends in `_tests.rs` and follows its subject rather than a
 row of its own, and an index is the module a Rust folder names `mod`. Nearly every reading beside this one asks one of the
 three, which is why they stand here where nothing is asked in turn.

 @module
 */

import { basename, } from 'node:path';

/**
 The module name of a Rust file, which is its file name without the extension.

 @param file - the file's path, with or without folders in front of it

 @returns the module name the file declares

 @example
 ```ts
 moduleOfFile({ file: 'src/lock/index_lock.rs' }); // 'index_lock'
 ```
 */
export function moduleOfFile({ file, }: {
  readonly file: string;
},): string {
  return basename(
    file,
    '.rs',
  );
}

/**
 Whether a file is a sidecar, which follows its subject rather than a row of its own.

 A sidecar's name ends in `_tests.rs`, the one rule `layout-placement/README.md` gives for it.

 @param file - the file's path

 @returns whether the file ends in `_tests.rs`

 @example
 ```ts
 isSidecar({ file: 'waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence_tests.rs' }); // true
 ```
 */
export function isSidecar({ file, }: {
  readonly file: string;
},): boolean {
  return file.endsWith('_tests.rs',);
}

/**
 Whether a module is the index of its folder, which every Rust folder names `mod`.

 @param module - a module name

 @returns whether the module is the folder's index

 @example
 ```ts
 isIndex({ module: 'mod' }); // true
 ```
 */
export function isIndex({ module, }: {
  readonly module: string;
},): boolean {
  return module === 'mod';
}
