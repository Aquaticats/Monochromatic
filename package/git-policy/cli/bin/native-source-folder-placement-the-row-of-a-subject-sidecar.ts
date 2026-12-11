/**
 The row of a sidecar whose subject is itself a sidecar, followed to the file that a row places.

 A folder holds sidecars that a sidecar declares, as `binary_conflict_side_hardening_tests.rs` is declared by
 `binary_conflict_side_tests.rs`, which the crate's test target declares in turn. `MOST_SUBJECTS_IN_A_CHAIN` bounds the
 walk, and a chain that runs in a circle or outlasts that bound is refused rather than followed.

 The chain calls the reading of one file's row, and that reading calls the chain back for a subject that is a sidecar, so
 the module placing one file hands its own reading here as `TheSubjectFilesRow` and neither file imports the other.

 @module
 */

import { theFolderTheFileStandsIn, } from './native-source-folder-placement-reading-where-a-file-stands.ts';
import { rowByItsOwnModule, } from './native-source-folder-placement-the-row-of-a-files-own-module.ts';
import type {
  PlacementRow,
  TheFolderAFileStandsIn,
  TheCallersOrderForASubject,
  PlacementData,
  SourceFile,
  PlacementRowAnswer,
  OneFilesPlacement,
} from './native-source-folder-placement.ts';
import type { TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';

/**
 The sidecars one chain of subjects may follow before the mover refuses it.

 A sidecar's subject is normally one file, and a chain of two is the longest this crate holds, so a longer chain is a
 circle or a file that names itself rather than a shape of a moved tree. The command that counts the split bounds the
 same walk at the same number (`MOST_SUBJECTS_IN_A_CHAIN` in `bin/the-crate-split-rounds-left-subjects-of-sidecars.ts`).
 */
const MOST_SUBJECTS_IN_A_CHAIN = 8;

/**
 How a sidecar asks for the row of the file its subject is, which the reading of one file's row hands over.

 A sidecar's row is its subject's row, and a subject that is itself a sidecar follows its own subject in turn, so the
 reading of one file's row and the reading of a sidecar's row ask each other. The reading of one file's row is handed in
 here rather than imported, so that neither file imports the other.
 */
export type TheSubjectFilesRow = (step: {
  /**
   The file whose row the caller asks for.
   */
  readonly file: SourceFile;
  /**
   The folder the file stands in, when the caller already read it.
   */
  readonly own?: TheFolderAFileStandsIn;
  /**
   The sidecars the chain has followed so far, which the next step compares its subject with.
   */
  readonly chain?: ReadonlySet<string>;
},) => OneFilesPlacement;

/**
 The row a caller's own order names for a sidecar's subject, and nothing when the caller handed no order.

 @param ask - the caller's own order, absent when the caller handed none

 @param subject - the file that order is asked about

 @returns the row that order names, and nothing when it names none

 @example
 ```ts
 const named = theSubjectByTheCallersOrder({ ask: placeTheSubject, subject });
 ```
 */
export function theSubjectByTheCallersOrder({
  ask,
  subject,
}: {
  readonly ask?: TheCallersOrderForASubject;
  readonly subject: SourceFile;
},): { readonly row?: PlacementRowAnswer; } {
  if (ask === undefined) return {};
  return ask(subject,);
}

/**
 The row of a sidecar's subject when that subject is itself a sidecar, which follows its own subject in turn.

 A folder holds sidecars a sidecar declares, as `binary_conflict_side_hardening_tests.rs` is declared by
 `binary_conflict_side_tests.rs`, which the crate's test target declares in turn. The chain ends at the file a row places,
 and a chain that runs in a circle or outlasts `MOST_SUBJECTS_IN_A_CHAIN` is refused rather than followed.

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`

 @param folder - the folder the walk was handed

 @param files - the files of the sidecar's folder

 @param file - the sidecar whose chain of subjects is followed

 @param subjectFile - the file the sidecar's subject is

 @param group - the group file, which names each target folder's shelf

 @param programCrate - the program crate's name

 @param sourceFolder - the source root's path under `src/`

 @param own - the folder the sidecar stands in, with the targets the data gives it

 @param followed - the sidecars this chain has followed so far

 @param placeTheSubject - the caller's own order, absent when the caller handed none

 @param placeTheFile - the reading of one file's row, which the next step asks

 @returns the end of the chain's row, the sentence that refuses the chain, or nothing when the chain's subject has no place

 @example
 ```ts
 theRowOfASubjectSidecar({ data, decided, folder, files, declarations, file, subjectFile, group, programCrate: 'cli', sourceFolder: 'native', own, followed });
 ```
 */
export function theRowOfASubjectSidecar({
  data,
  decided,
  folder,
  files,
  file,
  subjectFile,
  group,
  programCrate,
  sourceFolder,
  own,
  followed,
  placeTheSubject,
  placeTheFile,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly file: SourceFile;
  readonly subjectFile: SourceFile;
  readonly group?: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly own: TheFolderAFileStandsIn;
  readonly followed: ReadonlySet<string>;
  readonly placeTheSubject?: TheCallersOrderForASubject;
  readonly placeTheFile: TheSubjectFilesRow;
}): OneFilesPlacement {
  if (followed.has(subjectFile.module,)) {
    return {
      refusal: `'${file.path}' follows ${subjectFile.module}, whose chain of subjects runs in a circle: its subject cannot be followed to a place`,
    };
  }
  if (followed.size >= MOST_SUBJECTS_IN_A_CHAIN) {
    return {
      refusal: `'${file.path}' follows a chain of subjects longer than ${String(MOST_SUBJECTS_IN_A_CHAIN,)} sidecars, so its subject cannot be followed to a place`,
    };
  }
  /**
   The step's own row, or nothing when the rules of its own module decide that step.
   */
  const placed: OneFilesPlacement = placeTheFile({
    file: subjectFile,
    own,
    chain: new Set([
      ...followed,
      subjectFile.module,
    ],),
  },);
  if (('byItsOwnRules' in placed) || ('splitsInto' in placed)) {
    /**
     The caller's own order for the end of the chain, when it reads a file's place differently: a reading that knows a
     file already standing where a row sends it places the subject where it stands.
     */
    const byTheCallersOrder: { readonly row?: PlacementRowAnswer; } = theSubjectByTheCallersOrder({
      ...(placeTheSubject === undefined ? {} : { ask: placeTheSubject, }),
      subject: subjectFile,
    },);
    if (byTheCallersOrder.row !== undefined) return byTheCallersOrder.row;
    return rowByItsOwnModule({
      data,
      decided,
      folder,
      files,
      file: subjectFile,
      ...(group === undefined ? {} : { group, }),
      programCrate,
      sourceFolder,
      own: own ?? theFolderTheFileStandsIn({
        data,
        file: subjectFile,
        folder,
      },),
    },);
  }
  return placed;
}
