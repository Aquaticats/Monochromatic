/**
 The summaries a shelf owes for the groups whose folders its files landed in.
 */

import type {
  FilePlacement,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  useProof,
} from './native-source-folder-move-a-use-that-proves-a-line.ts';
import {
  groupPathsOf,
  entryOf,
} from './native-source-folder-move-the-folders-a-line-names.ts';
import {
  targetsOf,
} from './native-source-folder-move-the-path-of-each-move.ts';
import type {
  AddedAllowLine,
} from './native-source-folder-move-types.ts';

/**
 The count of words a `summary-missing` line writes before the words its new lines keep: its own name, the group and the
 entry it names.
 */
const WORDS_BEFORE_THE_KEPT_WORDS = 3;

/**
 The lines one `summary-missing` line becomes: one line for each entry the group's summary now owes a link to.

 A group's summary links each entry a folder inside the group uses. A folder the move splits into several target folders
 is used through each target folder that a folder inside the group names, and the entry of a target folder is the outermost
 group above it, or the folder itself outside every group. So the old line becomes one line per entry, each proved by the
 file that used the moved folder and the moved file it named, and no line stands for an entry the group's folders do not
 use.

 @param words - the line's own words

 @param group - the group's path under `src/`, whose folders inside it make the uses a summary records

 @param placements - the placements the move writes

 @param oldSourceText - every source file's text before the move

 @param folderPaths - the path each target folder has after the move

 @param crateRoot - the crate's root

 @param sourceRoot - the source root the crate's sources stand below

 @param groupRecord - the group each target folder belongs to

 @param splitIndexes - the indexes a split folder answered

 @param levelTake - whether the move lifts the source root's whole level

 @returns the lines it becomes, each with the file pair that proves the use stood before the move

 @example
 ```ts
 const next = summaryMissingLines({ words, group: 'src/invocation', sourceFolder: 'command', placements, oldSourceText, folderPaths, crateRoot, sourceRoot: '', groupRecord: group, splitIndexes });
 ```
 */
export function summaryMissingLines({
  words,
  group,
  placements,
  oldSourceText,
  folderPaths,
  crateRoot,
  sourceRoot,
  groupRecord,
  splitIndexes,
  levelTake,
}: {
  readonly words: readonly string[];
  readonly group: string;
  readonly placements: readonly FilePlacement[];
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly folderPaths: ReadonlyMap<string, string>;
  readonly crateRoot: string;
  readonly sourceRoot: string;
  readonly groupRecord: TheGroupOfEachTargetFolder;
  readonly splitIndexes: readonly SplitIndexPlacement[];
  readonly levelTake: boolean;
},): {
  readonly lines: readonly string[];
  readonly added: readonly AddedAllowLine[]
} {
  /**
   The group's path under `src/`, whose folders inside it make the uses a summary records.
   */
  const groupFolder: string = group.startsWith('src/',)
    ? group.slice('src/'.length,)
    : group;
  /**
   Every group folder the move's target folders may stand under, each as a path under `src/`.
   */
  const groups: readonly string[] = groupPathsOf({
    group: groupRecord,
    sourceRoot,
    levelTake,
  },);
  /**
   The proof of each entry the summary owes a link to, keyed by the entry's path under `src/`.
   */
  const proofs = new Map<string, {
    readonly usedBy: string[];
    readonly stoodBefore: string[]
  }>();
  for (const target of targetsOf({ placements, },)) {
    /**
     The files that use a module of this target folder, and the moved files they named.
     */
    const proof: {
      readonly usedBy: readonly string[];
      readonly stoodBefore: readonly string[]
    } = useProof({
      placements,
      oldSourceText,
      folder: groupFolder,
      target,
      movedEnd: 'right',
      crateRoot,
      splitIndexes,
      sourceRoot,
      belowOnly: true,
    },);
    if (proof.usedBy
      .length
      === 0) continue;
    /**
     The entry the target folder belongs to after the move.
     */
    const entry: string = entryOf({
      path: folderPaths.get(target,) ?? target,
      groups,
    },);
    /**
     The proof this entry already holds, or an empty one.
     */
    const known: {
      readonly usedBy: string[];
      readonly stoodBefore: string[]
    } = proofs.get(entry,) ?? {
      usedBy: [],
      stoodBefore: [],
    };
    for (const path of proof.usedBy) if (!known.usedBy
      .includes(path,)) known.usedBy
        .push(path,);
    for (const path of proof.stoodBefore) if (!known.stoodBefore
      .includes(path,)) known.stoodBefore
        .push(path,);
    proofs.set(
      entry,
      known,
    );
  }
  /**
   One line for each entry, in code unit order of its path.
   */
  const written: string[] = [];
  /**
   Each entry's line, with the proof the file pair of the use it records gives.
   */
  const added: AddedAllowLine[] = [];
  /**
   Each entry the summary owes a line to, in code unit order of its path.
   */
  const entries: readonly string[] = [...proofs.keys(),].toSorted();
  for (const entry of entries) {
    /**
     The proof this entry's line stands on, which the loop above wrote for every entry it kept.
     */
    const proof = proofs.get(entry,)
      ?? {
        usedBy: [],
        stoodBefore: [],
      };
    /**
     The line the entry's finding takes.
     */
    const next: string = [
      `summary-missing`,
      words[1],
      `src/${entry}`,
      ...words.slice(WORDS_BEFORE_THE_KEPT_WORDS,),
    ].join(' ',);
    written.push(next,);
    added.push({
      line: next,
      usedBy: proof.usedBy,
      stoodBefore: proof.stoodBefore,
    },);
  }
  return {
    lines: written,
    added,
  };
}
