/**
 One old index read into one index for each target folder that receives a module of it, and the index that stands whole in
 a folder of one target.

 A folder whose files go to several target folders owes one index to each of them, because each index carries the `mod`
 lines, the `use` items and the list entries of the files that stand beside it and of no other (`AGENTS.md` rule `LYF`). A
 line the splitting module cannot place, and a target folder no record gives a sentence for, refuse the folder before any
 file moves.

 @module
 */

import { dirname, } from 'node:path';

import { oneIndexPerTargetFolder, } from './native-one-index-per-target-folder.ts';
import { placementRowOfOneFile, } from './native-source-folder-placement-one-files-placement.ts';
import {
  carriedLinesOf,
  declaredModulesOf,
  indexCarriesNothingButChildFolders,
  NOT_AN_INDEX_TO_RETIRE,
  preamblesOf,
} from './native-source-folder-placement-the-modules-an-old-index-declares.ts';
import { targetOf, } from './native-source-folder-placement-the-path-a-placed-file-takes.ts';
import type {
  PlacementRow,
  PlacementData,
  SourceFile,
  FilePlacement,
  SplitIndexPlacement,
  OneFilesPlacement,
} from './native-source-folder-placement.ts';
import type { TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';

/**
 Where one folder's own index goes, and what it becomes.

 A folder the data gives one target keeps its index as a file of its own, renamed to `mod` in that target folder. A folder
 whose declared modules go to several target folders owes one index to each of them, and the splitting module answers each
 one's whole text (`bin/native-one-index-per-target-folder.ts`). A folder whose index the module cannot split is refused by
 the module's own sentence, naming the line and the reason, and no index of it reaches the answer.

 @param data - the planning data

 @param folder - the folder's path under `src/`

 @param decided - every row under `layout-placement/decided/`, keyed by the path its round wrote

 @param files - the folder's files

 @param placements - each file of the folder that a row or a rule places

 @param group - the group file, which names the shelf of each target folder

 @param programCrate - the program crate's name, which the placement data spells `cli`

 @param sourceFolder - the source root's path under `src/`

 @param file - the folder's own index file

 @returns the index's one placement, the indexes it was split into with the folders a split reported, or the sentences
 that refuse the folder

 @example
 ```ts
 const answer = placeIndexFile({ data, decided, folder: 'command', files, placements, group, programCrate: 'cli', sourceFolder: 'native', file });
 ```
 */
export function placeIndexFile({
  data,
  decided,
  folder,
  files,
  placements,
  group,
  programCrate,
  sourceFolder,
  file,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly file: SourceFile;
},):
  | { readonly placement: FilePlacement; }
    | {
      readonly indexes: readonly SplitIndexPlacement[];
      readonly reported: readonly string[];
    }
    | {
      readonly retired: true;
      readonly children: readonly string[]
    }
    | { readonly refusals: readonly string[]; } {
  /**
   The index as a folder of its own, and nothing when it carries a line any target folder's index holds: a folder whose
   every `mod` line declares a child folder that already stands at its own target leaves no line to carry, so its file is
   retired and its top doc kept on the page of replaced top docs.
   */
  const children = indexCarriesNothingButChildFolders({
    data,
    file,
    placements,
  },);
  if (children !== NOT_AN_INDEX_TO_RETIRE) return {
    retired: true,
    children,
  };
  /**
   Where the mover places this index: one row of the folder's one target, the several targets a split writes, or the
   sentence that refuses it.
   */
  const answer: OneFilesPlacement = placementRowOfOneFile({
    data,
    decided,
    folder,
    files,
    file,
    group,
    programCrate,
    sourceFolder,
  },);
  if ('byItsOwnRules' in answer) {
    return {
      refusals: [
        `'${file.path}' is an index, and the rules of its own module place an index nowhere it could be split from, so this reading cannot say where it goes`,
      ],
    };
  }
  if ('refusal' in answer) return { refusals: [answer.refusal,], };
  if ('splitsInto' in answer) {
    return splitIndex({
      file,
      placements,
      group,
      data,
    },);
  }
  /**
   The index as one file of the folder's one target, placed by the row the data or the folder's own rows give it.
   */
  const placement: FilePlacement | string = targetOf({
    file,
    row: answer.row,
    rule: answer.rule,
    group,
    programCrate,
    sourceFolder,
  },);
  if ((typeof placement) === 'string') return { refusals: [placement,], };
  return { placement, };
}

/**
 One old index read into one index for each target folder that receives a module of it.

 The module reads the old index's whole text, the placement of each module that text declares and each target folder's own
 sentence, and answers one index's text for each folder plus every line it cannot split. A line it cannot split, or a
 target folder whose sentence no record holds, refuses the folder by the module's own sentence before any file moves.

 @param file - the old index's file

 @param placements - each placed file of its folder

 @param group - the group file

 @param data - the planning data

 @returns one index for each target folder that receives material, each target folder the module reported without
 refusing, the old index's paragraph, or the sentences that refuse the folder

 @example
 ```ts
 const answer = splitIndex({ file, placements, group, data });
 ```
 */
export function splitIndex({
  file,
  placements,
  group,
  data,
}: {
  readonly file: SourceFile;
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
  readonly data: PlacementData;
},):
  | {
    readonly indexes: readonly SplitIndexPlacement[];
    readonly reported: readonly string[];
    readonly oldParagraph: string
  }
    | { readonly refusals: readonly string[]; } {
  /**
   One index for each target folder that receives a module of the old index, and each target folder the module reports.
   */
  const answer = oneIndexPerTargetFolder({
    text: file.text,
    folder: dirname(file.path,),
    placements: declaredModulesOf({
      file,
      placements,
      data,
    },),
    preambles: preamblesOf({
      placements,
      group,
    },),
  },);
  /**
   The sentences that refuse the folder: every line the module cannot split, and every target folder no record gives a
   sentence for its first line.
   */
  const refusals: readonly string[] = [
    ...answer.unsplit
      .map(function sentence(finding): string {
        return finding.message;
      },),
    ...answer.reportedTargetFolders
      .filter(function isNoPreamble(report): boolean {
        return report.because === 'no preamble';
      },)
      .map(function sentence(report): string {
        return report.message;
      },),
  ];
  if (refusals.length > 0) return { refusals, };
  /**
   The placement of one file of each target folder that receives material, which the new index's path is read from.
   */
  const thenThere = new Map<string, FilePlacement>();
  for (const placement of placements) {
    if (thenThere.has(placement.targetFolder,)) continue;
    thenThere.set(
      placement.targetFolder,
      placement,
    );
  }
  /**
   One index for each target folder that receives material.
   */
  const indexes: SplitIndexPlacement[] = [];
  for (const index of answer.indexes) {
    /**
     A file of the folder that lands in this target folder, which names the folder's own path under `src/` and the
     segments a `crate::` path names it by.
     */
    const there = thenThere.get(index.targetFolder,);
    if (there === undefined) return {
      refusals: [`The index of '${dirname(file.path,)}' would write the target folder '${index.targetFolder}', and no placed file of the folder lands there`],
    };
    indexes.push({
      source: file.path,
      targetFolder: index.targetFolder,
      target: `${dirname(there.target,)}/mod.rs`,
      modulePath: there.modulePath,
      text: index.text,
      carried: carriedLinesOf({ text: index.text, },),
      reexportedNames: index.reexportedNames,
      oldParagraph: answer.oldParagraph,
      oldNoteAfterTheList: answer.oldNoteAfterTheList,
    },);
  }
  return {
    indexes,
    reported: answer.reportedTargetFolders
      .map(function sentence(report): string {
        return report.message;
      },),
    oldParagraph: answer.oldParagraph,
  };
}
