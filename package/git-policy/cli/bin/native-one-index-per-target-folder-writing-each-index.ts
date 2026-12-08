/**
 Each target folder's new index, built from the lines the reading carried and from the sentence the caller handed for the
 folder, and every target folder the writing reports.

 One index's top doc opens with the caller's own sentence, stands the linter's marker under it, lists the entries that
 belong to this folder, and ends with the old top doc's fence with this folder's name in it. Its body holds this folder's
 `mod` lines and `use` items in the old order. A target folder the caller handed no sentence for gets the marker first and
 is reported, and one that receives no carried line gets no index at all and is reported as that.
 */
import {
  MARKER_LINES,
  type CarriedEntry,
  type CarriedMod,
  type CarriedUse,
  type ParsedOldIndex,
  type ReportedTargetFolder,
  type TargetFolderIndex,
} from './native-one-index-per-target-folder-parts.ts';
import { linesOf, } from './native-one-index-per-target-folder-reading-an-old-index.ts';
import { fenceFor, } from './native-one-index-per-target-folder-renaming-a-carried-line.ts';

//region The words one index is written with

/**
 The one `//!` line that separates a top doc's paragraphs.
 */
const DOC_BLANK_LINE = '//!';

/**
 The one empty line that separates a top doc from the body below it.
 */
const BLANK_LINE = '';

/**
 The one character that ends every index's last line.
 */
const LINE_END = '\n';

//endregion

//region Writing one index

/**
 What the writing answered: one index for each target folder that receives material, and every target folder it reports.
 */
export type WrittenIndexes = {
  /**
   One index for each target folder that receives material, in code unit order by the folder's name.
   */
  readonly indexes: readonly TargetFolderIndex[];
  /**
   Every target folder the writing reports, in code unit order by the folder's name.
   */
  readonly reportedTargetFolders: readonly ReportedTargetFolder[];
};

/**
 Each carried line's group of lines, with one blank line between any two groups.

 @param groups - the carried lines, one group for each item

 @returns the lines, one blank line between any two groups and none at either end

 @example
 ```ts
 apart({ groups: [['/// docs', 'pub mod a;'], ['pub mod b;']] });
 ```
 */
function apart({ groups, }: {
  readonly groups: readonly (readonly string[])[];
},): readonly string[] {
  /**
   The lines written so far.
   */
  const lines: string[] = [];
  for (const group of groups) {
    if (lines.length > 0) lines.push(BLANK_LINE,);
    lines.push(...group,);
  }
  return lines;
}

/**
 One target folder's new index.

 @param folder - the old index's folder, as its path under `src/`

 @param parsed - the old index, as the reading answered it

 @param targetFolder - the target folder whose index this is

 @param preamble - the sentence the caller handed for the target folder, and empty when it handed none

 @param mods - every carried `mod` line of the old body

 @param uses - every carried `use` item of the old body

 @param entries - every carried list entry of the old list

 @returns the index's text and what a caller counts of it

 @example
 ```ts
 indexOf({ folder: 'native/command', parsed, targetFolder: 'what_each_git_command_accepts', preamble, mods, uses, entries });
 ```
 */
function indexOf({
  folder,
  parsed,
  targetFolder,
  preamble,
  mods,
  uses,
  entries,
}: {
  readonly folder: string;
  readonly parsed: ParsedOldIndex;
  readonly targetFolder: string;
  readonly preamble: readonly string[];
  readonly mods: readonly CarriedMod[];
  readonly uses: readonly CarriedUse[];
  readonly entries: readonly CarriedEntry[];
},): TargetFolderIndex {
  /**
   The carried list entries of this target folder, in the old list's order.
   */
  const here = entries.filter(function landsHere(carried): boolean {
    return carried.targetFolder === targetFolder;
  },);
  /**
   Every carried item of this target folder, in the old body's order.
   */
  const items = [
    ...mods,
    ...uses,
  ]
    .filter(function landsHere(carried): boolean {
      return carried.targetFolder === targetFolder;
    },)
    .map(function linesOfItem(carried): readonly string[] {
      return carried.lines;
    },);
  /**
   The lines this index's top doc holds.
   */
  const doc: string[] = [];
  if (preamble.length > 0) {
    doc.push(
      ...preamble,
      DOC_BLANK_LINE,
    );
  }
  doc.push(...MARKER_LINES,);
  if (here.length > 0) {
    doc.push(
      DOC_BLANK_LINE,
      ...here.flatMap(function linesOfEntry(carried): readonly string[] {
        return carried.lines;
      },),
    );
  }
  /**
   The old top doc's fence, which every new index carries with its own folder's name in it.
   */
  const oldFence = parsed.fence;
  if (oldFence.length > 0) {
    /**
     The old folder's own name, which the fence's contract spells.
     */
    const oldFolderName = folder.slice((folder.lastIndexOf('/',) + 1),);
    /**
     The fence's lines, naming this target folder.
     */
    const fence = fenceFor({
      fence: oldFence,
      oldFolderName,
      targetFolder,
    },);
    doc.push(
      DOC_BLANK_LINE,
      ...fence,
    );
  }
  /**
   The lines the index's body holds.
   */
  const body = apart({ groups: items, },);
  /**
   The index's whole text.
   */
  const text = `${[
    ...doc,
    ...body,
  ].join(LINE_END,)}${LINE_END}`;
  /**
   The lines the index's text holds.
   */
  const textLines = linesOf({ text, },);
  return {
    targetFolder,
    text,
    entries: here.length,
    lines: textLines.length,
    reexportedNames: uses
      .filter(function landsHere(carried): boolean {
        return carried.targetFolder === targetFolder;
      },)
      .flatMap(function namesOf(carried): readonly string[] {
        return carried.reexportedNames;
      },),
  };
}

/**
 Each target folder that receives a carried line, in code unit order.

 @param mods - every carried `mod` line of the old body

 @param uses - every carried `use` item of the old body

 @param entries - every carried list entry of the old list

 @returns the target folders that receive material

 @example
 ```ts
 receivingOf({ mods, uses, entries });
 ```
 */
function receivingOf({
  mods,
  uses,
  entries,
}: {
  readonly mods: readonly CarriedMod[];
  readonly uses: readonly CarriedUse[];
  readonly entries: readonly CarriedEntry[];
},): readonly string[] {
  return [...new Set([
    ...mods.map(function folderOf(carried): string {
      return carried.targetFolder;
    },),
    ...uses.map(function folderOf(carried): string {
      return carried.targetFolder;
    },),
    ...entries.map(function folderOf(carried): string {
      return carried.targetFolder;
    },),
  ],),].toSorted();
}

/**
 Every target folder the writing reports: one the caller handed a sentence for and that receives nothing, and one that
 receives material with no sentence handed for it.

 @param folder - the old index's folder, as its path under `src/`

 @param receiving - the target folders that receive material, in code unit order

 @param preambles - every sentence the caller handed, keyed by the target folder's name

 @returns the reports, in code unit order by target folder

 @example
 ```ts
 reportsOf({ folder: 'native/command', receiving, preambles });
 ```
 */
function reportsOf({
  folder,
  receiving,
  preambles,
}: {
  readonly folder: string;
  readonly receiving: readonly string[];
  readonly preambles: ReadonlyMap<string, readonly string[]>;
},): readonly ReportedTargetFolder[] {
  /**
   Every target folder the caller named a sentence for, beside every one that receives material.
   */
  const mentioned = new Set([
    ...preambles.keys(),
    ...receiving,
  ]);
  /**
   Those target folders, in code unit order.
   */
  const targets = [...mentioned,].toSorted();
  /**
   The reports written so far.
   */
  const reports: ReportedTargetFolder[] = [];
  for (const targetFolder of targets) {
    /**
     The sentence the caller handed for this target folder, and empty when it handed none.
     */
    const preamble = preambles.get(targetFolder,) ?? [];
    if (!receiving.includes(targetFolder,)) {
      reports.push({
        targetFolder,
        because: 'receives no declared module',
        message: `The target folder '${targetFolder}' of '${folder}' receives no declared module, so it gets no index`,
      },);
      continue;
    }
    if (preamble.length > 0) continue;
    reports.push({
      targetFolder,
      because: 'no preamble',
      message: `The target folder '${targetFolder}' of '${folder}' receives material and the caller handed it no sentence for its top doc, so its index opens with the marker`,
    },);
  }
  return reports;
}

/**
 Each target folder's new index, and every target folder this writing reports.

 @param folder - the old index's folder, as its path under `src/`

 @param parsed - the old index, as the reading answered it

 @param mods - every carried `mod` line of the old body

 @param uses - every carried `use` item of the old body

 @param entries - every carried list entry of the old list

 @param preambles - every sentence the caller handed, keyed by the target folder's name

 @returns one index for each target folder that receives material, and every target folder reported

 @example
 ```ts
 const written = writeEachIndex({ folder: 'native/command', parsed, mods, uses, entries, preambles });
 ```
 */
export function writeEachIndex({
  folder,
  parsed,
  mods,
  uses,
  entries,
  preambles,
}: {
  readonly folder: string;
  readonly parsed: ParsedOldIndex;
  readonly mods: readonly CarriedMod[];
  readonly uses: readonly CarriedUse[];
  readonly entries: readonly CarriedEntry[];
  readonly preambles: ReadonlyMap<string, readonly string[]>;
},): WrittenIndexes {
  /**
   The target folders that receive material.
   */
  const receiving = receivingOf({
    mods,
    uses,
    entries,
  },);
  return {
    indexes: receiving.map(function one(targetFolder): TargetFolderIndex {
      return indexOf({
        folder,
        parsed,
        targetFolder,
        preamble: preambles.get(targetFolder,) ?? [],
        mods,
        uses,
        entries,
      },);
    },),
    reportedTargetFolders: reportsOf({
      folder,
      receiving,
      preambles,
    },),
  };
}

//endregion
