/**
 One old index read as one index for each target folder that receives a module of it, and every line it cannot split.

 Round 7 of the crate split moves every source file of the program crate into a folder the placement data names
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "How round 7 runs: one placement table and one mover").
 A folder whose files go to several target folders holds a `mod.rs` whose `mod` lines, `pub use` items and file list name
 files of every one of them, and one index cannot stand in several folders: each target folder owes its own index, holding
 the lines that belong to it (`AGENTS.md` rule `LYF`).

 So this module reads the whole text of one old index and answers the whole text of one index per target folder, without
 writing, moving or renaming anything: its caller writes the files. It also answers every item it could not split, each
 with the number of the item's first line, the whole text of the item and one of three reasons, so no line of a refused
 item is lost (`AGENTS.md` rule `SGO`: unapproved and non-final, the owner declares completion).

 ## What a new index's top doc holds

 The first line is one plain sentence that says what the target folder holds, and this module is handed it by its caller:
 it reads no file, and a target folder the caller hands no sentence for is reported and gets no invented line
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "Round 7: what the index of a target folder opens with, and
 what becomes of an old index's top doc"). After it stand the linter's marker and the carried list entries
 (`package/linter/monochromatic-lint/README.md`, section "Index files hold only the index").

 The old index's `What:`/`Why:` paragraph is carried into no new index, because it speaks of a folder that no longer
 stands; this module gives it back, every line whole and unchanged, so its caller can keep it. The pseudocode fence the
 old top doc ends with is carried into every new index, with the old folder's name rewritten to the target folder's, and
 a folder whose old top doc held no fence carries none.

 ## What it does not do

 It writes no file, moves no path and rewrites no path outside the index text it answers. It reads nothing: the old
 index's text, the placement of every module the index names and the target folders' sentences are its caller's, so a
 target folder the records give no sentence for is reported and never invented.

 @module
 */
import type {
  OneIndexPerTargetFolderAnswer,
  OneIndexPerTargetFolderOptions,
} from './native-one-index-per-target-folder-parts.ts';
import {
  carriedEntriesOf,
  carriedItemsOf,
  findingsOf,
  moduleOfFileOf,
} from './native-one-index-per-target-folder-carrying-the-lines.ts';
import { parseOldIndex, } from './native-one-index-per-target-folder-reading-an-old-index.ts';
import { writeEachIndex, } from './native-one-index-per-target-folder-writing-each-index.ts';

export type {
  DeclaredModulePlacement,
  OneIndexPerTargetFolderAnswer,
  OneIndexPerTargetFolderOptions,
  ReportedTargetFolder,
  TargetFolderIndex,
  UnsplitLine,
  UnsplitReason,
} from './native-one-index-per-target-folder-parts.ts';

//region Splitting one old index

/**
 Splits one old index across its target folders and answers one index for each.

 @param text - the old index's whole text

 @param folder - the old index's folder, as its path under `src/`, as in `command`

 @param placements - the placement of every module the index names, keyed by the module name the index looks it up by

 @param preambles - each target folder's own top-doc lines, keyed by the target folder's name

 @returns one index for each target folder that receives material, every line it could not split, every target folder
 it reports, and the old top doc's paragraph and note, whole and unchanged

 @example
 ```ts
 const answer = oneIndexPerTargetFolder({ text, folder: 'command', placements, preambles });
 for (const index of answer.indexes) console.log(index.targetFolder, index.entries, index.lines);
 ```
 */
export function oneIndexPerTargetFolder({
  text,
  folder,
  placements,
  preambles,
}: OneIndexPerTargetFolderOptions,): OneIndexPerTargetFolderAnswer {
  /**
   The old index, read into the parts a new index is built from.
   */
  const parsed = parseOldIndex({ text, },);
  /**
   Each carried `mod` line, each carried `use` item, and the findings the body gave.
   */
  const items = carriedItemsOf({
    parsed,
    placements,
    everyTargetFolder: [...new Set([...placements.values(),].map(function folderOf(placement): string {
      return placement.targetFolder;
    },),),],
    folderPath: folder.split('/',)
      .join('::',),
  },);
  /**
   Each carried list entry, and the findings the list gave.
   */
  const entries = carriedEntriesOf({
    parsed,
    placements,
    moduleOfFile: moduleOfFileOf({ parsed, },),
  },);
  /**
   The old top doc's paragraph, every line whole and unchanged.
   */
  const oldParagraph = parsed.paragraph;
  /**
   The old top doc's note after its list, every line whole and unchanged.
   */
  const oldNote = parsed.noteAfterTheList;
  /**
   Each target folder's index, and every target folder the writing reports.
   */
  const written = writeEachIndex({
    folder,
    parsed,
    mods: items.mods,
    uses: items.uses,
    entries: entries.carried,
    preambles,
  },);
  return {
    indexes: written.indexes,
    unsplit: findingsOf({
      findings: [
        ...items.findings,
        ...entries.findings,
        ...parsed.findings,
      ],
      folder,
    },),
    reportedTargetFolders: written.reportedTargetFolders,
    oldParagraph: oldParagraph.join('\n',),
    oldNoteAfterTheList: oldNote.join('\n',),
  };
}

//endregion
