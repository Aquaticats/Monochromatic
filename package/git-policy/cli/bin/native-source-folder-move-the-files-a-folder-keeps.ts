/**
 The files one folder keeps when a move takes some of them away, with the sidecars that follow their subject and the
 placement every staying file keeps at its own path.
 */

import {
  dirname,
} from 'node:path';
import type {
  FilePlacement,
  PlacementAnswer,
  SourceFile,
} from './native-source-folder-placement.ts';
import {
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';

/**
 Which files leave one folder, and every file that stays beside them.

 A move keyed by the file reads the row of every file where the file stands, so a row that changed since a folder's move
 carries the file again: the target is read from the row and never typed, and a file that stands where its row names moves
 nowhere.
 */
export type TheFilesLeaving = {
  /**
   The folder the files leave, as its path under `src/`, as in `native/lock`.
   */
  readonly folder: string;
  /**
   The folder's own name, which a path naming the folder spells.
   */
  readonly folderName: string;
  /**
   Each file that leaves, as its path under `src/`, in the order the walk found it.
   */
  readonly sources: readonly string[];
  /**
   Each module that leaves, in the order the walk found it.
   */
  readonly modules: readonly string[];
  /**
   Whether the folder itself goes: every file of it leaves, its index included.
   */
  readonly theFolderGoes: boolean;
  /**
   Every file of the folder, placed: a file that leaves at the path its row names, and a file that stays at the path it
   stands at.

   The rewrite of a `super::` path and of a `#[path]` attribute speaks of both, because a sibling that stays and one that
   leaves end in different folders whichever of the two files the rewrite is written for.
   */
  readonly everyPlacement: readonly FilePlacement[];
};

/**
 What placing the files of one folder that a move takes out of it answered.
 */
export type FilesLeavingAnswer = {
  /**
   What the move places: the files that leave, and the index of a folder left with no file beside it.
   */
  readonly answer: PlacementAnswer;
  /**
   Which files leave, and every file of the folder placed beside them.
   */
  readonly leaving: TheFilesLeaving;
};

/**
 Every sidecar that follows one file, and every sidecar that follows those in turn.

 A sidecar follows a subject two ways and no other: its name is its subject's with `_tests` on it, or a `#[path]` line of
 the subject names it (`bin/native-source-folder-placement.ts`, `theRowOfASidecar`). A test target's root ends in
 `_tests.rs` and follows no subject, because the crate's manifest names where it stands.

 @param files - the folder's files, each as the placement data reads them

 @param subject - the file whose sidecars are looked for

 @param followed - the sidecars a chain has already followed

 @returns each sidecar's path under `src/`, in the order the walk found it

 @example
 ```ts
 theSidecarsThatFollow({ files, subject }); // ['native/lock/index_lock_tests.rs']
 ```
 */
export function theSidecarsThatFollow({
  files,
  subject,
  followed = new Set(),
}: {
  readonly files: readonly SourceFile[];
  readonly subject: SourceFile;
  readonly followed?: ReadonlySet<string>;
},): readonly string[] {
  /**
   Every sidecar the chain has followed, the subject's own path among them.
   */
  const here: ReadonlySet<string> = new Set([
    ...followed,
    subject.path,
  ],);
  return files
    .filter(function follows(file): boolean {
      if (here.has(file.path,)) return false;
      if ((!file.sidecar) || file.testTarget) return false;
      return (file.module === `${subject.module}_tests`)
        || file.declaredBy
          .includes(subject.path,);
    },)
    .flatMap(function withItsOwn(file): readonly string[] {
      return [
        file.path,
        ...theSidecarsThatFollow({
          files,
          subject: file,
          followed: here,
        },),
      ];
    },);
}

/**
 One file of a folder placed at the path it already stands at, which a rewrite of a sibling's path reads.

 @param file - the file's own placement

 @param sourceRoot - the crate's source root under `src/`

 @param programCrate - the program crate's name

 @returns the file's placement, with its own path as its target and its folder's own crate path

 @example
 ```ts
 stayingPlacement({ file, sourceRoot: 'native', programCrate: 'cli' });
 ```
 */
export function stayingPlacement({
  file,
  sourceRoot,
  programCrate,
}: {
  readonly file: SourceFile;
  readonly sourceRoot: string;
  readonly programCrate: string;
},): FilePlacement {
  /**
   The folder the file stands in, as its path under `src/`.
   */
  const folderPath: string = dirname(file.path,);
  /**
   The folder's path without the source root's own level, which is what a `crate::` path spells.
   */
  const belowTheRoot: string = folderPath === sourceRoot
    ? ''
    : (sourceRoot === '') || (!folderPath.startsWith(`${sourceRoot}/`,))
      ? folderPath
      : folderPath.slice(sourceRoot.length + 1,);
  return {
    source: file.path,
    module: file.module,
    target: file.path,
    targetModule: file.module,
    targetFolder: lastSegment({ path: folderPath, },),
    modulePath: belowTheRoot.split('/',)
      .join('::',),
    crate: programCrate,
    rule: 'the file stays in its folder',
  };
}

/**
 The sentinel of a folder that keeps no file standing, whose every file leaves or whose files all stay where they stand.
 */
export const NO_FILES_KEPT: unique symbol = Symbol('a folder that keeps nothing standing in it');

/**
 The files one folder keeps, which a whole-folder move of it leaves where they stand, and the sentinel `NO_FILES_KEPT` when
 every file leaves.

 A folder a sweep meets already standing at one of its own target folders is one whose files' rows changed after its own
 move: some file's row names the folder it already stands in, and another's row sends a file out of it. Such a folder
 keeps standing, its own index with it, and that index loses the lines of the files that leave where it stands, which is
 the reading a move keyed by the file makes of the same folder (`readFilesLeaving`). A folder whose every file leaves goes,
 and the move's own placement answer carries the indexes a split writes.

 The two paths compared are the answer's own, before a level take writes every target with the source root's level gone: a
 target path never carries that level, so a file of a folder under the source root is never read as staying where it
 stands, and a level take moves the whole folder with no mix at all.

 @param answer - what placing the folder's files answered

 @param sourceFolder - the source folder's path under `src/`

 @returns the files that leave, the folder that stands beside them, and the whole folder's placements, or nothing when
 every file leaves or every file stays

 @example
 ```ts
 const leaving = theFilesAFolderKeeps({ answer, sourceFolder: 'making_and_mounting_a_worktree_clone/the_record' });
 ```
 */
export function theFilesAFolderKeeps({
  answer,
  sourceFolder,
}: {
  readonly answer: PlacementAnswer;
  readonly sourceFolder: string;
},): TheFilesLeaving | typeof NO_FILES_KEPT {
  /**
   The files of the folder that leave it.
   */
  const leaving: readonly FilePlacement[] = answer.placements
    .filter(function leaves(placement): boolean {
      return placement.source !== placement.target;
    },);
  /**
   Whether any file of the folder stays where it stands, which is what keeps the folder standing.
   */
  const stays: boolean = answer.placements
    .some(function staysHere(placement): boolean {
      return placement.source === placement.target;
    },);
  if (!stays) return NO_FILES_KEPT;
  if (leaving.length === 0) return NO_FILES_KEPT;
  return {
    folder: sourceFolder,
    folderName: lastSegment({ path: sourceFolder, },),
    sources: leaving.map(function pathOf(placement): string {
      return placement.source;
    },),
    modules: leaving.map(function moduleOf(placement): string {
      return placement.module;
    },),
    theFolderGoes: false,
    everyPlacement: answer.placements,
  };
}
