/**
 The row one sidecar takes, which is its subject's row with the sidecar's own file name.

 A sidecar's subject is the file whose `#[path]` line names it, the folder's index whose `mod` line names it, or the module
 its own name begins. A subject of the sidecar's own folder is followed to its own placement, a subject of another folder
 to the row the data holds for its module, and a sidecar no subject places to the placement the rules of its own module
 name.

 @module
 */

import {
  isASidecarThatFollowsASubject,
  NOTHING_DECLARES_THE_SIDECAR,
  subjectOf,
} from './native-source-folder-placement-reading-the-subject-of-a-sidecar.ts';
import { theFolderTheFileStandsIn, } from './native-source-folder-placement-reading-where-a-file-stands.ts';
import { isIndex, } from './native-source-folder-placement-the-names-of-a-file.ts';
import {
  theRowOfASubjectSidecar,
  theSubjectByTheCallersOrder,
  type TheSubjectFilesRow,
} from './native-source-folder-placement-the-row-of-a-subject-sidecar.ts';
import { indexTargetOf, } from './native-source-folder-placement-the-target-folders-of-an-index.ts';
import type {
  PlacementRow,
  TheFolderAFileStandsIn,
  TheCallersOrderForASubject,
  PlacementData,
  SourceFile,
  OneFilesPlacement,
} from './native-source-folder-placement.ts';
import type { TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';

/**
 The placement a sidecar takes, which is its subject's row with the sidecar's own file name.

 A sidecar's subject is a `#[path]` line of a file of the crate, a `mod` line of its folder's own index, or the module
 whose name the sidecar's own name begins (`bin/native-source-folder-placement.ts`'s `subjectOf`). A subject that is a file
 of the sidecar's own folder is followed to its own placement; a subject of another folder is followed to the row the data
 holds for its module; and a sidecar no subject places takes the placement its own module's rules name.

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`

 @param folder - the folder the walk was handed

 @param files - the files of the sidecar's folder

 @param declarations - the declaring file of every name a `#[path]` line gives

 @param file - the sidecar to place

 @param group - the group file, which names each target folder's shelf

 @param programCrate - the program crate's name

 @param sourceFolder - the source root's path under `src/`

 @param own - the folder the sidecar stands in, with the targets the data gives it

 @param chain - the sidecars this chain has followed so far, absent at its first step

 @param placeTheSubject - the caller's own order, absent when the caller handed none

 @param placeTheFile - the reading of one file's row, which a subject that is a sidecar asks

 @returns the sidecar's row and rule, the sentence that refuses it, or nothing when its own module's rules decide

 @example
 ```ts
 theRowOfASidecar({ data, decided, folder, files, declarations, file, group, programCrate: 'cli', sourceFolder: 'native', own, chain });
 ```
 */
export function theRowOfASidecar({
  data,
  decided,
  folder,
  files,
  declarations,
  file,
  group,
  programCrate,
  sourceFolder,
  own,
  chain,
  placeTheSubject,
  placeTheFile,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
  readonly file: SourceFile;
  readonly group?: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly own: TheFolderAFileStandsIn;
  readonly chain?: ReadonlySet<string>;
  readonly placeTheSubject?: TheCallersOrderForASubject;
  readonly placeTheFile: TheSubjectFilesRow;
}): OneFilesPlacement {
  /**
   The sidecar's subject and how the reading found it.
   */
  const subject = subjectOf({
    sidecar: file,
    files,
    declarations,
  },);
  if ((subject !== NOTHING_DECLARES_THE_SIDECAR) && ('refusal' in subject)) return { refusal: subject.refusal, };
  /**
   The subject's file, which the sidecar takes the folder and the file name of, and nothing when no file of the folder is
   the module the reading named.
   */
  const subjectFile = subject === NOTHING_DECLARES_THE_SIDECAR
    ? undefined
    : files.find(function isSubject(candidate): boolean {
      return candidate.module === subject.module;
    },);
  /**
   The targets the data gives the folder the subject stands in, which say whether the subject has a place at all.
   */
  const subjectOwn = subjectFile === undefined
    ? undefined
    : theFolderTheFileStandsIn({
      data,
      file: subjectFile,
      folder,
    },);
  /**
   Whether the subject is the index of a folder that has no one target folder, which no target folder holds as a single
   file: such a subject places no file that follows it.
   */
  const subjectIsAnIndexOfSeveralTargets: boolean = (subjectFile !== undefined)
    && (subjectOwn !== undefined)
    && isIndex({ module: subjectFile.module, },)
    && (!indexTargetOf({
      data,
      decided,
      files,
      folder: subjectOwn.folder,
      folderTargets: subjectOwn.targets,
      text: subjectFile.text,
    },)
      .found);
  /**
   The placement the subject's own module has in the data, when the subject is no file of this folder: a `#[path]`
   attribute of a file of another folder mounts the sidecar, and that file is its subject.
   */
  const subjectRow = (subject === NOTHING_DECLARES_THE_SIDECAR) || (subjectFile !== undefined)
    ? undefined
    : data.placements
      .get(subject.module,);
  if ((subjectRow !== undefined) && (subject !== NOTHING_DECLARES_THE_SIDECAR)) {
    /**
     The name the sidecar takes: its subject's new name with `_tests` on it where its own name is its subject's with
     `_tests` on it, and its own name otherwise.
     */
    const followsTheName: boolean = file.module === `${subject.module}_tests`;
    return {
      row: {
        crate: subjectRow.crate,
        folder: subjectRow.folder,
        file: followsTheName ? `${subjectRow.file}_tests` : file.module,
      },
      rule: `the sidecar rule, which follows ${subject.module} (${subject.how})`,
    };
  }
  if ((subject === NOTHING_DECLARES_THE_SIDECAR) || (subjectFile === undefined)
    || (subjectOwn === undefined)
    || (subjectIsAnIndexOfSeveralTargets && (subjectOwn.targets
      .length
      > 0))) {
    return { byItsOwnRules: true, };
  }
  /**
   The sidecars this chain has followed so far, which is none at its first step.
   */
  const followed: ReadonlySet<string> = chain ?? new Set();
  /**
   The subject's placement: a subject that follows a subject of its own is followed along its own chain, and every other
   is placed by the rules of its own module.
   */
  const placed: OneFilesPlacement = isASidecarThatFollowsASubject({ file: subjectFile, },)
    ? theRowOfASubjectSidecar({
      data,
      decided,
      folder,
      files,
      file,
      subjectFile,
      ...(group === undefined ? {} : { group, }),
      programCrate,
      sourceFolder,
      own,
      followed,
      ...(placeTheSubject === undefined ? {} : { placeTheSubject, }),
      placeTheFile,
    },)
    : (theSubjectByTheCallersOrder({
      ...(placeTheSubject === undefined ? {} : { ask: placeTheSubject, }),
      subject: subjectFile,
    },)
      .row
      ?? placeTheFile({
        file: {
          ...subjectFile,
          sidecar: false,
        },
      },));
  /**
   A subject whose own place is several files, or none, gives the sidecar no one folder to follow.
   */
  if ('refusal' in placed) return placed;
  if (('byItsOwnRules' in placed) || ('splitsInto' in placed)) return { byItsOwnRules: true, };
  /**
   The sidecar's new name. A sidecar whose name is its subject's with `_tests` on it follows the subject's new name, and
   its `#[path]` line follows with it. Every other sidecar keeps the name its own `#[path]` line gives, because 370 of
   this crate's `#[path]`-declared sidecars are declared by a file whose name is not their own prefix.
   */
  const followsTheName: boolean = (file.module === `${subject.module}_tests`)
    && (!isIndex({ module: subjectFile.module, },));
  return {
    row: {
      crate: placed.row
        .crate,
      folder: placed.row
        .folder,
      file: followsTheName ? `${placed.row
        .file}_tests` : file.module,
    },
    rule: `the sidecar rule, which follows ${subject.module} (${subject.how})`,
  };
}
