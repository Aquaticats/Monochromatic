/**
 One line of the allow list, rewritten for the move by the branch its first word names, and the proof each line a fan-out adds
 owes.
 */

import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  aMissingLinkBesideTheMovedFolder,
  aMissingLinkThatUsesTheMovedFolder,
  aMissingLinkTheMovedFolderUses,
} from './native-source-folder-move-a-missing-link-in-the-allow-list.ts';
import {
  aGlobLineOfTheMovedFolder,
  aLinkIntoTheMovedFolder,
  aLinkOutOfTheMovedFolder,
} from './native-source-folder-move-a-link-in-the-allow-list.ts';
import {
  aGroupFileLineOfTheMovedFolder,
  aNamesGroupLineOfTheMovedFolder,
  aNamesGroupLineThatNamesTheMovedFolder,
  aSummaryMissingLineThatNamesTheMovedFolder,
} from './native-source-folder-move-a-group-line-in-the-allow-list.ts';
import {
  aTwoEndedLineWithANestedEnd,
} from './native-source-folder-move-a-two-ended-line-in-the-allow-list.ts';
import {
  namesGroupOfAFolderInsideTheMovedOne,
  NOT_A_LINE_OF_THIS_BRANCH,
} from './native-source-folder-move-a-folder-named-in-the-allow-list.ts';
import {
  splitUseLine,
  useProof,
  namesGroupProof,
} from './native-source-folder-move-a-use-that-proves-a-line.ts';
import {
  wordOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import {
  summaryMissingLines,
} from './native-source-folder-move-summary-missing-lines.ts';
import {
  targetUsesFolder,
  shelvesOfTheMove,
} from './native-source-folder-move-the-folders-a-line-names.ts';
import {
  foldersUsed,
  usesFolder,
} from './native-source-folder-move-the-links-of-a-move.ts';
import {
  folderAfterTheMove,
  targetsOf,
  lastSegment,
} from './native-source-folder-move-the-path-of-each-move.ts';
import { anAllowListLineTheMoveCannotWrite, } from './native-source-folder-move-the-proof-of-an-allow-list-line.ts';
import {
  NO_ALLOW_LINE_ANSWER,
  type AllowLineAnswer,
  type AllowLineContext,
  type AllowLineOptions,
  SourceFolderMoveRefusalError,
} from './native-source-folder-move-types.ts';

//region The words of an allow-list line

/**
 The index of an allow-list line's third word, which a `missing-link` line writes its arrow or its old folder at.
 */
const THIRD_WORD = 3;

/**
 The count of words a two-ended line writes: its keyword, its two ends and the arrow between them.
 */
const WORDS_OF_A_TWO_ENDED_LINE = 4;

//endregion The words of an allow-list line


/**
 One line of the allow list, rewritten for the move by the branch its first word names, and the proof each line a fan-out adds
 owes.

 A line names the folder only as a whole path segment of its own words, so `link
 src/worktree_clone_removal_cancel/uses/testing` names the folder `worktree_clone_removal_cancel` and no part of it is the
 folder `worktree`.

 @param options - the line, the old folder's name, the placement, the links, both readings of the sources, the group
 record and the indexes a split answered

 @returns the lines it becomes, with the added ones and their proofs, or nothing when it names neither the folder nor a
 file of it

 @throws SourceFolderMoveRefusalError when the line names the folder in a shape the tool does not rewrite

 @example
 ```ts
 const next = allowLine({ line, oldFolder, placements, links, oldSourceText, newSourceText, folderPaths, modulePaths, crateRoot, sourceRoot, group, splitIndexes, levelTake });
 ```
 */
export function allowLine(options: AllowLineOptions,): AllowLineAnswer | typeof NO_ALLOW_LINE_ANSWER {
  /**
   The line and every reading its branches rewrite it by.
   */
  const {
    line,
    sourceFolder,
    oldFolder,
    placements,
    links,
    oldSourceText,
    newSourceText,
    folderPaths,
    modulePaths,
    crateRoot,
    sourceRoot,
    group,
    splitIndexes,
    levelTake,
  } = options;
  /**
   The old folder's path as the allow list spells it, which is relative to the package.
   */
  const oldPath: string = `src/${sourceFolder}`;
  /**
   Whether one of the line's own words is the folder's path or stands under it.
   */
  if (!line.split(' ',)
    .some(function namesTheFolder(word): boolean {
      return (word === oldPath) || word.startsWith(`${oldPath}/`,);
    },)) return NO_ALLOW_LINE_ANSWER;
  /**
   The line's own words, which each branch reads its kind and its ends from.
   */
  const words: readonly string[] = line.split(' ',);
  /**
   Whether both ends of a two-ended line are the moved folder itself: the rule reads a use inside one folder as no folder
   dependency at all, so no line can tolerate it and the split writes none for it.
   */
  if (((words[0] === 'uses') || (words[0] === 'missing-link'))
    && (wordOf({
      words,
      position: 1,
    },) === oldPath)
    && (words.at(-1,) === oldPath)) return {
      lines: [],
      added: [],
    };
  /**
   The target folders this move writes, each once.
   */
  const eachTarget: readonly string[] = targetsOf({ placements, },);
  /**
   The folders each target folder's moved files use after the move, which a `missing-link` line is rewritten by.
   */
  const usedByTarget: ReadonlyMap<string, ReadonlySet<string>> = foldersUsed({
    placements,
    newSourceText,
    oldFolder,
  },);
  /**
   The line's second word, which each kind of line reads as its folder or its file.
   */
  const second: string = words.length > 1 ? wordOf({
    words,
    position: 1,
  },) : '';
  /**
   What one branch of the line's kind reads: its words, its ends, the target folders and the proof each reads.
   */
  const context: AllowLineContext = {
    ...options,
    words,
    oldPath,
    second,
    eachTarget,
    usedByTarget,
  };
  if ((words[0] === 'missing-link') && (words[2] === '->')
    && (words[THIRD_WORD] === oldPath)) return aMissingLinkTheMovedFolderUses(context,);
  if ((words[0] === 'missing-link') && (words[2] === '->')
    && (words[1] === oldPath)) return aMissingLinkThatUsesTheMovedFolder(context,);
  if ((words[0] === 'missing-link') && (words[2] === oldPath)) return aMissingLinkBesideTheMovedFolder(context,);
  if ((words[0] === 'link') && second.startsWith(`${oldPath}/uses/`,)) return aLinkOutOfTheMovedFolder(context,);
  if ((words[0] === 'link') && second.endsWith(`/uses/${oldFolder}`,)) return aLinkIntoTheMovedFolder(context,);
  if ((words[0] === 'uses') && (words.length === WORDS_OF_A_TWO_ENDED_LINE)
    && (wordOf({
      words,
      position: 2,
    },) === '->')
    && (wordOf({
      words,
      position: THIRD_WORD,
    },) === oldPath)) {
    return splitUseLine({
      other: second,
      placements,
      oldSourceText,
      movedEnd: 'right',
      folderPaths,
      splitIndexes,
      sourceRoot,
      levelTake,
    },);
  }
  if ((words[0] === 'uses') && (words.length === WORDS_OF_A_TWO_ENDED_LINE)
    && (wordOf({
      words,
      position: 2,
    },) === '->')
    && (second === oldPath)) {
    return splitUseLine({
      other: wordOf({
        words,
        position: THIRD_WORD,
      },),
      placements,
      oldSourceText,
      movedEnd: 'left',
      folderPaths,
      splitIndexes,
      sourceRoot,
      levelTake,
    },);
  }
  if ((words[0] === 'names-group') && second.startsWith(`${oldPath}/`,)) {
    /**
     The answer the line's own folder end reads, and nothing when no file that lands in a target folder names the group.
     */
    const answer = namesGroupOfAFolderInsideTheMovedOne({
      words,
      oldPath,
      sourceFolder,
      placements,
      newSourceText,
      folderPaths,
      sourceRoot,
      levelTake,
    },);
    if (answer !== NOT_A_LINE_OF_THIS_BRANCH) return answer;
  }
  if ((words[0] === 'names-group') && (second === oldPath)) {
    return aNamesGroupLineOfTheMovedFolder(context,);
  }
  if ((words[0] === 'names-group') && (wordOf({
    words,
    position: 2,
  },) === oldPath)) {
    /**
     The answer the group line's nested-folder branch reads.
     */
    const answer = aNamesGroupLineThatNamesTheMovedFolder(context,);
    if (answer !== NO_ALLOW_LINE_ANSWER) return answer;
  }
  if ((words[0] === 'summary-missing') && (second === oldPath)) {
    /**
     The answer the summary line's branch reads, and nothing when it names no entry the group's summary owes.
     */
    const answer = aSummaryMissingLineThatNamesTheMovedFolder(context,);
    if (answer !== NO_ALLOW_LINE_ANSWER) return answer;
  }
  if ((words[0] === 'summary-missing') && (words[2] === oldPath)) {
    return summaryMissingLines({
      words,
      group: words[1] ?? '',
      placements,
      oldSourceText,
      folderPaths,
      crateRoot,
      sourceRoot,
      groupRecord: group,
      splitIndexes,
      levelTake,
    },);
  }
  if ((words[0] === 'group-file') && (second === oldPath)) return aGroupFileLineOfTheMovedFolder(context,);
  if ((words[0] === 'unused-link') && second.startsWith(`${oldPath}/uses/`,)) {
    /**
     A link the moved folder held and nothing used. The move writes a link only where a target folder's files use its
     entry, so no target folder carries an unused one.
     */
    return {
      lines: [],
      added: [],
    };
  }
  if ((words[0] === 'glob') && second.startsWith(`${oldPath}/`,)) return aGlobLineOfTheMovedFolder(context,);
  if (((words[0] === 'uses') || (words[0] === 'missing-link')) && (words[2] === '->')
    && (words.length === WORDS_OF_A_TWO_ENDED_LINE)) {
    /**
     The answer a line whose two ends are folders inside the moved one reads.
     */
    const answer = aTwoEndedLineWithANestedEnd(context,);
    if (answer !== NO_ALLOW_LINE_ANSWER) return answer;
  }
  throw new SourceFolderMoveRefusalError(
    anAllowListLineTheMoveCannotWrite({
      line,
      word: oldPath,
    }),
  );
}
