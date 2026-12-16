/**
 The file one sidecar follows, read from the three places the tree names a subject in.

 A `#[path]` line of a file of the sidecar's own folder names it, then a `mod` line of that folder's index at the index's
 own level, and then the sidecar's own name, which follows the longest module of its folder whose name it begins. A sidecar
 that two files' `#[path]` lines each name is refused rather than picked between, and so is one whose only `mod` line stands
 inside a body of its folder's index.

 @module
 */

import {
  dirname,
  join,
} from 'node:path';

import { modLinesOfAnIndex, } from './native-source-folder-placement-reading-the-mod-lines-of-an-index.ts';
import {
  isIndex,
  moduleOfFile,
} from './native-source-folder-placement-the-names-of-a-file.ts';
import type { SourceFile, } from './native-source-folder-placement.ts';

/**
 The sentinel of a sidecar that no place of the tree names.
 */
export const NOTHING_DECLARES_THE_SIDECAR: unique symbol = Symbol('a tree of files declares that sidecar nowhere');

/**
 The sentinel of a folder that holds no index of its own.
 */
const NO_INDEX_IN_THE_FOLDER: unique symbol = Symbol('a folder holds no index beside its files');

/**
 The module a sidecar follows, and how the reading found it.

 The tree names a subject in three places, and they are read in the order the command that counts the split reads them
 (`bin/the-crate-split-rounds-left-subjects-of-sidecars.ts`, whose `subjectsOfSidecars` reads the same three): a `#[path]`
 line of a file of the sidecar's own folder, then a `mod` line of that folder's index, and then the sidecar's own name.
 The name is the last reading because a `#[path]` line or a `mod` line names the subject whatever the sidecar is called.

 @param sidecar - the sidecar whose subject is looked for

 @param files - the files of the sidecar's folder

 @param declarations - the declaring file of every name a `#[path]` line gives

 @returns the subject module's name and how it was found, the sentence that refuses the sidecar, or
 {@link NOTHING_DECLARES_THE_SIDECAR} when nothing declares it

 @example
 ```ts
 subjectOf({ sidecar: { module: 'underlay_entry_immutable_guest_tests', path: 'a/underlay_entry_immutable_guest_tests.rs' }, files, declarations });
 ```
 */
export function subjectOf({
  sidecar,
  files,
  declarations,
}: {
  readonly sidecar: SourceFile;
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
},): {
  readonly module: string;
  readonly how: string;
} | { readonly refusal: string; } | typeof NOTHING_DECLARES_THE_SIDECAR {
  /**
   The files whose `#[path]` lines declare this sidecar, which two siblings each naming it make two.
   */
  const declaring: readonly string[] = sidecar.declaredBy;
  if (declaring.length > 1) {
    return {
      refusal: `'${sidecar.path}' is declared by more than one file's \`#[path]\` line (${declaring.join(', ')}), so the reading cannot say which of them it follows`,
    };
  }
  /**
   The one file whose `#[path]` line declares this sidecar, which is its subject whatever it is named: a value that names
   a file of another folder writes the walk to it (`../landing/<name>_tests.rs`), so the value's last segment is read too.
   */
  const declared = declarations.get(`${sidecar.module}.rs`,)
    ?? [...declarations,].find(function namesIt([declaredName,]: readonly [
      string,
      string,
    ],): boolean {
      return declaredName.endsWith(`/${sidecar.module}.rs`,);
    },)?.[1];
  if (declared !== undefined) {
    return {
      module: moduleOfFile({ file: declared, },),
      how: `its \`#[path]\` line in ${declared}`,
    };
  }
  /**
   The sentence a `mod` line of the sidecar's folder index gives, when that index declares the sidecar beside it.
   */
  const byTheIndex = theIndexThatDeclaresIt({
    files,
    sidecar,
  },);
  if (byTheIndex !== NOTHING_DECLARES_THE_SIDECAR) return byTheIndex;
  /**
   The sidecar's own module name, which the name rule compares with the name of each module of its folder.
   */
  const own: string = sidecar.module;
  /**
   The modules of the folder whose names this sidecar begins, which the name rule reads.
   */
  const beginnings: readonly SourceFile[] = files
    .filter(function isPrefix(candidate): boolean {
      if (candidate.sidecar) return false;
      return own.startsWith(`${candidate.module}_`,);
    },);
  /**
   The longest of them, which is the module the name rule follows.
   */
  const longest: readonly SourceFile[] = beginnings
    .toSorted(function longestFirst(
      left,
      right
    ): number {
      return right.module
        .length
        - left.module
          .length;
    },);
  /**
   The module itself, and none when the folder holds no module whose name this sidecar begins.
   */
  const [named,] = longest;
  if (named !== undefined) {
    return {
      module: named.module,
      how: `its name, which begins with ${named.module}`,
    };
  }
  /**
   The refusal for a sidecar whose only `mod` line stands inside a body of its folder's index, and nothing otherwise.
   */
  const fromABody = theBodyOfTheIndexThatNamesIt({
    files,
    sidecar,
  },);
  if (fromABody !== NOTHING_DECLARES_THE_SIDECAR) return fromABody;
  return NOTHING_DECLARES_THE_SIDECAR;
}

/**
 The sentence that follows one sidecar's folder index, when a `mod` line at the index's own level declares the sidecar.

 Only an index file's `mod` line names a file of its own folder, and only one that stands at the index's own level declares
 a file beside it: one inside a body the index's own text opens names a file of that body, which
 `theBodyOfTheIndexThatNamesIt` answers with its own refusal.

 @param files - the files of the sidecar's folder

 @param sidecar - the sidecar, whose folder's index is read

 @returns the subject module and how the reading found it, or {@link NOTHING_DECLARES_THE_SIDECAR} when no index's own
 line declares the sidecar

 @example
 ```ts
 const byTheIndex = theIndexThatDeclaresIt({ files, sidecar });
 ```
 */
function theIndexThatDeclaresIt({
  files,
  sidecar,
}: {
  readonly files: readonly SourceFile[];
  readonly sidecar: SourceFile;
},): {
  readonly module: string;
  readonly how: string
} | typeof NOTHING_DECLARES_THE_SIDECAR {
  /**
   The index of the sidecar's own folder, and none when the folder holds no index.
   */
  const index = theIndexOfTheFolder({
    files,
    sidecar,
  },);
  if (index === NO_INDEX_IN_THE_FOLDER) return NOTHING_DECLARES_THE_SIDECAR;
  /**
   The names that index declares beside it.
   */
  const { declared, } = modLinesOfAnIndex({ text: index.text, },);
  if (!declared.has(sidecar.module,)) return NOTHING_DECLARES_THE_SIDECAR;
  return {
    module: index.module,
    how: `its \`mod\` line in ${index.path}`,
  };
}

/**
 The refusal for one sidecar, when the only line of its folder's index that names it stands inside a body of that index.

 @param files - the files of the sidecar's folder

 @param sidecar - the sidecar, whose folder's index is read

 @returns the refusal naming the sidecar, the index and the body, or {@link NOTHING_DECLARES_THE_SIDECAR} when no body of
 the index names it

 @example
 ```ts
 const fromABody = theBodyOfTheIndexThatNamesIt({ files, sidecar });
 ```
 */
function theBodyOfTheIndexThatNamesIt({
  files,
  sidecar,
}: {
  readonly files: readonly SourceFile[];
  readonly sidecar: SourceFile;
},): { readonly refusal: string; } | typeof NOTHING_DECLARES_THE_SIDECAR {
  /**
   The index of the sidecar's own folder, and none when the folder holds no index.
   */
  const index = theIndexOfTheFolder({
    files,
    sidecar,
  },);
  if (index === NO_INDEX_IN_THE_FOLDER) return NOTHING_DECLARES_THE_SIDECAR;
  /**
   The names only a body of that index's text declares.
   */
  const { insideABody, } = modLinesOfAnIndex({ text: index.text, },);
  if (!insideABody.has(sidecar.module,)) return NOTHING_DECLARES_THE_SIDECAR;
  return {
    refusal: `'${sidecar.path}' is named by a \`mod\` line that stands inside a body of ${index.path}, which declares a file of that body and no file of the folder beside the index, so no line declares its subject`,
  };
}

/**
 The index of one sidecar's own folder, and nothing when the folder holds none.

 @param files - the files of the sidecar's folder

 @param sidecar - the sidecar, whose folder's index is looked for

 @returns the folder's index file, whose own name is `mod`, or {@link NO_INDEX_IN_THE_FOLDER} when the folder holds none

 @example
 ```ts
 const index = theIndexOfTheFolder({ files, sidecar });
 ```
 */
function theIndexOfTheFolder({
  files,
  sidecar,
}: {
  readonly files: readonly SourceFile[];
  readonly sidecar: SourceFile;
},): SourceFile | typeof NO_INDEX_IN_THE_FOLDER {
  return files.find(function isTheIndexOfThatFolder(candidate): boolean {
    if (!isIndex({ module: candidate.module, },)) return false;
    return dirname(candidate.path,) === dirname(sidecar.path,);
  },) ?? NO_INDEX_IN_THE_FOLDER;
}

/**
 Whether a file follows a subject of its own, which is what a sidecar does and what a test target's root does not.

 A test target's root ends in `_tests.rs`, so its name reads as a sidecar's, and the crate's manifest names it where it
 stands: it follows no subject and the row of its own places it.

 @param file - the file

 @returns whether the file ends in `_tests.rs` and is no test target's root

 @example
 ```ts
 isASidecarThatFollowsASubject({ file: { module: 'lock_tests', testTarget: false, } }); // true
 ```
 */
export function isASidecarThatFollowsASubject({ file, }: {
  readonly file: SourceFile;
},): boolean {
  if (!file.sidecar) return false;
  return !file.testTarget;
}
