/**
 The \`names-group\`, \`summary-missing\` and \`group-file\` lines of the folder rule's allow list, rewritten for the move: the
 line a folder that names a group becomes, the line the group folder becomes, the summary a shelf owes, and the line a moved
 group file answers.
 */

import {
  wordOf,
} from './native-source-folder-move-reading-the-target-blocks.ts';
import {
  folderAfterTheMove,
  targetsOf,
  lastSegment
} from './native-source-folder-move-the-path-of-each-move.ts';
import { namesGroupProof, } from './native-source-folder-move-a-use-that-proves-a-line.ts';
import { summaryMissingLines, } from './native-source-folder-move-summary-missing-lines.ts';
import { shelvesOfTheMove, } from './native-source-folder-move-the-folders-a-line-names.ts';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import {
  NO_ALLOW_LINE_ANSWER,
  type AddedAllowLine,
  type AllowLineAnswer,
  type AllowLineContext,
} from './native-source-folder-move-types.ts';

//region The words and the prefix of an allow-list line

/**
 The front every path under the crate's sources carries, which a line of the list writes and a module path does not.
 */
const SOURCE_PREFIX = 'src/';

/**
 The position of the first word after a `names-group` or `summary-missing` line's action and its group path.
 */
const KEPT_FROM_POSITION = 2;

/**
 The position of the first word after a `names-group` line's action, its other end and its group path.
 */
const AFTER_THE_GROUP_PATH = 3;

//endregion The words and the prefix of an allow-list line

/**
 One path under the crate's sources without the front the list writes it with.

 @param path - the path a line of the list names

 @returns the path as a module path spells it, which carries no `src/`

 @example
 ```ts
 withoutTheSrcPrefix('src/invocation'); // 'invocation'
 ```
 */
function withoutTheSrcPrefix(path: string,): string {
  return path.startsWith(SOURCE_PREFIX,) ? path.slice(SOURCE_PREFIX.length,) : path;
}

/**
 One branch of the folder rule's allow list, rewritten for the move.

 @param placements - the files the move places

 @param oldSourceText - every source file's text before the move

 @param folderPaths - the path each target folder has after the move


 @param sourceRoot - the source root the crate's sources stand below

 @param words - the line's own words

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aNamesGroupLineOfTheMovedFolder(context); // the line the move keeps, or nothing
 ```
 */
export function aNamesGroupLineOfTheMovedFolder({
  placements,
  oldSourceText,
  folderPaths,

  sourceRoot,
  words,
}: AllowLineContext,): AllowLineAnswer | typeof NO_ALLOW_LINE_ANSWER {
    /**
     The group the line's folder names, as its path under `src/`.
     */
  const groupPath: string = withoutTheSrcPrefix(wordOf({
    words,
    position: 2,
  },),);
    /**
     The one target the folder takes, whose own path the line is renamed to.
     */
  const each: readonly string[] = targetsOf({ placements, },);
  /**
   The one target folder this move writes, and nothing when it writes several.
   */
  const only = each.length === 1 ? each[0] : undefined;
  if (only !== undefined) {
    return {
      lines: [[
        `names-group`,
        `src/${folderPaths.get(only,) ?? only}`,
        ...words.slice(2,),
      ].join(' ',),],
      added: [],
    };
  }
    /**
     One line for each target folder whose moved files name the group itself, each with the file that named it.

     A folder that names a group is a finding of its own, so a target folder whose files name the group keeps the
     finding under its own name, and a target folder whose files do not name it carries none.
     */
  const kept: string[] = [];
  /**
   Each line the fan-out adds, with the file pair that proves it.
   */
  const proofs: AddedAllowLine[] = [];
  for (const target of each) {
    /**
     The files of this target folder that name the group, and the moved files they stood in.
     */
    const proof: {
      readonly usedBy: readonly string[];
      readonly stoodBefore: readonly string[]
    } = namesGroupProof({
      placements,
      oldSourceText,
      target,
      groupPath,

      sourceRoot,
    },);
    if (proof.usedBy
      .length
      === 0) continue;
    /**
     The line this target folder's own finding takes.
     */
    const next: string = [
      `names-group`,
      `src/${folderPaths.get(target,) ?? target}`,
      ...words.slice(KEPT_FROM_POSITION,),
    ].join(' ',);
    kept.push(next,);
    proofs.push({
      line: next,
      usedBy: proof.usedBy,
      stoodBefore: proof.stoodBefore,
    },);
  }
  return {
    lines: kept,
    added: proofs,
  };
}

/**
 One branch of the folder rule's allow list, rewritten for the move.

 @param placements - the files the move places

 @param folderPaths - the path each target folder has after the move

 @param sourceRoot - the source root the crate's sources stand below

 @param levelTake - whether the move takes the source root's level

 @param words - the line's own words

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aNamesGroupLineThatNamesTheMovedFolder(context); // one line per shelf the group folder becomes
 ```
 */
export function aNamesGroupLineThatNamesTheMovedFolder({
  placements,
  folderPaths,
  sourceRoot,
  levelTake,
  words,
}: AllowLineContext,): AllowLineAnswer | typeof NO_ALLOW_LINE_ANSWER {
    /**
     The one folder each target folder this move writes stands under, which is a shelf the group folder becomes. A group
     folder whose files land under several shelves becomes each of them, so the line becomes one per shelf.
     */
  const groupShelves: readonly string[] = shelvesOfTheMove({
    placements,
    folderPaths,
  },);
  if (groupShelves.length > 0) {
      /**
       The line's other end, which follows the source root's level as every other folder line does.
       */
    const otherAfter: string = folderAfterTheMove({
      path: wordOf({
        words,
        position: 1,
      },),
      levelTake,
      sourceRoot,
    },);
    return {
      lines: groupShelves.map(function each(shelf): string {
        return [
          'names-group',
          otherAfter,
          `src/${shelf}`,
          ...words.slice(AFTER_THE_GROUP_PATH,),
        ].join(' ',);
      },),
      added: [],
    };
  }
  return NO_ALLOW_LINE_ANSWER;
}

/**
 One branch of the folder rule's allow list, rewritten for the move.

 @param placements - the files the move places

 @param folderPaths - the path each target folder has after the move

 @param words - the line's own words

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aSummaryMissingLineThatNamesTheMovedFolder(context); // one line per shelf the group folder becomes
 ```
 */
export function aSummaryMissingLineThatNamesTheMovedFolder({
  placements,
  folderPaths,
  words,
}: AllowLineContext,): AllowLineAnswer | typeof NO_ALLOW_LINE_ANSWER {
    /**
     The shelves the group folder becomes, which is one line each: the summary of a shelf that took the group's files owes
     its own link, and a group whose files land under two shelves leaves two summaries.
     */
  const shelves: readonly string[] = shelvesOfTheMove({
    placements,
    folderPaths,
  },);
  if (shelves.length > 0) {
    return {
      lines: shelves.map(function each(shelf): string {
        return [
          'summary-missing',
          `src/${shelf}`,
          ...words.slice(KEPT_FROM_POSITION,),
        ].join(' ',);
      },),
      added: [],
    };
  }
  return NO_ALLOW_LINE_ANSWER;
}

/**
 One branch of the folder rule's allow list, rewritten for the move.

 @param line - the line as the list holds it

 @param sourceFolder - the folder the move was handed, as its path under `src/`

 @param placements - the files the move places

 @param words - the line's own words

 @returns the lines the list keeps and each line the fan-out adds, or nothing when this branch is not the line's

 @example
 ```ts
 aGroupFileLineOfTheMovedFolder(context); // the line the move keeps, or none
 ```
 */
export function aGroupFileLineOfTheMovedFolder({
  line,
  sourceFolder,
  placements,
  words,
}: AllowLineContext,): AllowLineAnswer | typeof NO_ALLOW_LINE_ANSWER {
    /**
     The file the group folder holds, as the line names it.
     */
  const file: string = wordOf({
    words,
    position: 2,
  },);
    /**
     Where the move sends that file, and nothing when the file is no part of this move.
     */
  const placement = placements.find(function isFile(entry): boolean {
    return entry.source === `${sourceFolder}/${file}`;
  },);
  if ((placement === undefined) || (placement.source === placement.target)) {
    return {
      lines: [line,],
      added: [],
    };
  }
  return {
    lines: [],
    added: [],
  };
}
