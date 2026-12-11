/**
 One target folder's block of the target tree's file-by-file page, read as the folder's job sentence, its `uses/` row and its
 files in the block's own order.
 */

import {
  readFile,
} from 'node:fs/promises';
import type {
  FilePlacement,
  SplitIndexPlacement,
} from './native-source-folder-placement.ts';
import {
  SourceFolderMoveRefusalError,
  type TargetBlock,
} from './native-source-folder-move-types.ts';

//region The page's own tokens

/**
 The opening a block's job sentence stands behind, which the page closes in parentheses.
 */
const JOB_SENTENCE_OPENS = '(new folder of this round: ';

/**
 The opening of a block's `uses/` row, which names every folder the block's files use.
 */
const USES_ROW_OPENS = 'uses/ -> ';

//endregion The page's own tokens

/**
 Each index a split answered, as a reader of the report meets it: both ends of the path under the crate's root.

 @param splitIndexes - the indexes a split answered, whose own paths stand under `src/`

 @returns each index with its old path and its new one under the crate's root

 @example
 ```ts
 reportedIndexes({ splitIndexes }); // [{ source: 'src/lock/mod.rs', target: 'src/the_lock/mod.rs', ... }]
 ```
 */
export function reportedIndexes({ splitIndexes, }: {
  readonly splitIndexes: readonly SplitIndexPlacement[];
},): readonly SplitIndexPlacement[] {
  return splitIndexes.map(function underTheCrate(split): SplitIndexPlacement {
    return {
      ...split,
      source: `src/${split.source}`,
      target: `src/${split.target}`,
    };
  },);
}

/**
 One line of a text the caller split, or a throw naming the position it asked for.

 `noUncheckedIndexedAccess` reads every index as possibly absent, and a line the caller's own bound already proved is
 there is taken through this one place rather than a `!` (`AGENTS.md`, rule `PP5`).

 @param lines - the text's own lines

 @param position - the position asked for

 @returns the line at that position

 @throws SourceFolderMoveRefusalError when the text holds no line at that position

 @example
 ```ts
 lineOf({ lines: ['a', 'b'], position: 1 }); // 'b'
 ```
 */
export function lineOf({
  lines,
  position,
}: {
  readonly lines: readonly string[];
  readonly position: number;
},): string {
  /**
   The line at the position asked for, and nothing when the text holds none.
   */
  const line = lines[position];
  if (line === undefined) {
    throw new SourceFolderMoveRefusalError(`a text the mover read holds no line ${String(position,)}`);
  }
  return line;
}

/**
 One word of a line the caller cut, or a throw naming the line it cut.

 @param words - the line's own words

 @param position - the position asked for

 @returns the word at that position

 @throws SourceFolderMoveRefusalError when the line holds no word at that position

 @example
 ```ts
 wordOf({ words: ['uses', 'a', '->', 'b'], position: 2 }); // '->'
 ```
 */
export function wordOf({
  words,
  position,
}: {
  readonly words: readonly string[];
  readonly position: number;
},): string {
  /**
   The word at the position asked for, and nothing when the line holds none.
   */
  const word = words[position];
  if (word === undefined) {
    throw new SourceFolderMoveRefusalError(`the line '${words.join(' ',)}' holds no word ${String(position,)}`);
  }
  return word;
}

/**
 One placement of a list the caller has already proved is not empty.

 @param placements - the list's own placements

 @param position - the position asked for

 @returns the placement at that position

 @throws SourceFolderMoveRefusalError when the list holds no placement at that position

 @example
 ```ts
 placementOf({ placements: [one], position: 0 });
 ```
 */
function placementOf({
  placements,
  position,
}: {
  readonly placements: readonly FilePlacement[];
  readonly position: number;
},): FilePlacement {
  /**
   The placement at the position asked for, and nothing when the list holds none.
   */
  const placement = placements[position];
  if (placement === undefined) {
    throw new SourceFolderMoveRefusalError(`a placement list the mover read holds no entry ${String(position,)}`);
  }
  return placement;
}

/**
 Reads each target folder's block from the target tree's file-by-file page.

 A block starts at a line of two spaces, the folder's name and a slash, and runs until the next line that is not indented
 deeper. Its rows are the index line, an optional `uses/` row, an optional `(new folder of this round: ...)` sentence, and
 one row per file with the path it comes from and one line of explanation under it.

 @param path - the page, which is `doc/planning/cli-git-source-layout-target-tree-files.md`

 @returns each folder's block, keyed by the folder's name under `src`

 @example
 ```ts
 const blocks = await readTargetBlocks({ path: 'doc/planning/cli-git-source-layout-target-tree-files.md' });
 ```
 */
export async function readTargetBlocks({ path, }: {
  readonly path: string;
},): Promise<ReadonlyMap<string, TargetBlock>> {
  /**
   The page's own lines, which every block's header and rows are read from.
   */
  const lines: readonly string[] = (await readFile(
    path,
    'utf8',
  )).split('\n',);
  /**
   Each folder's block, keyed by the folder's name.
   */
  const blocks = new Map<string, TargetBlock>();
  for (let position = 0; position < lines.length; position += 1) {
    /**
     The block's header, read by the one pattern that names a folder the page indents twice.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a block's header is two spaces, a name and a slash, which a scan would restate as three index checks; input: one line of the page; backtracking: one name class between fixed tokens, so no repetition can nest
    const header = /^ {2}(?<name>\S+)\/$/u.exec(lineOf({
      lines,
      position,
    },),);
    if (header === null) continue;
    /**
     The folder's own name, which the header's two spaces and slash spell.
     */
    const name = header.groups
      ?.name;
    if (name === undefined) continue;
    /**
     The block's rows, each indented deeper than its header.
     */
    const rows: string[] = [];
    for (let deeper = position + 1; deeper < lines.length; deeper += 1) {
      if (!lineOf({
        lines,
        position: deeper,
      },)
        .startsWith('    ',)) break;
      rows.push(lineOf({
        lines,
        position: deeper,
      },),);
    }
    blocks.set(
      name,
      blockOf({ rows, },),
    );
  }
  return blocks;
}

/**
 One folder's block, read from the rows the page indents under its header.

 @param rows - the block's rows, in the page's order

 @returns the block's sentence, its `uses/` row and its file rows

 @example
 ```ts
 blockOf({ rows: ['    mod.rs  (index: ...)', '    a.rs  <- src/a_group/x/a.rs'] });
 ```
 */
function blockOf({ rows, }: {
  readonly rows: readonly string[];
},): TargetBlock {
  /**
   The folder's job sentence, as the page writes it in parentheses.
   */
  let jobSentence: TargetBlock['jobSentence'] = undefined;
  /**
   The folders the `uses/` row names.
   */
  let usesRow: TargetBlock['usesRow'] = undefined;
  /**
   The file rows, each with its explanation line.
   */
  const files: {
    name: string;
    sentence: string
  }[] = [];
  for (let position = 0; position < rows.length; position += 1) {
    /**
     The row's own text, without the page's indentation.
     */
    const row: string = lineOf({
      lines: rows,
      position,
    },)
      .trim();
    /**
     The job sentence the row writes, and nothing when the row writes none.
     */
    const sentence = row.startsWith(JOB_SENTENCE_OPENS,) && row.endsWith(')',)
      ? row.slice(
        JOB_SENTENCE_OPENS.length,
        -1,
      )
      : undefined;
    if (sentence !== undefined) {
      jobSentence = sentence;
      continue;
    }
    /**
     The folders the row's `uses/` entry names, and nothing when the row writes none.
     */
    const uses = row.startsWith(USES_ROW_OPENS,) ? row.slice(USES_ROW_OPENS.length,) : undefined;
    if (uses !== undefined) {
      usesRow = uses.split(',',)
        .map(function trimmed(name): string {
          return name.trim();
        },);
      continue;
    }
    /**
     The file row, read by the one pattern that names a file the page gives a source.
     */
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a file row is a name ending in `.rs`, two spaces and an arrow, which a scan would restate as three index checks; input: one row of a block; backtracking: one name class between fixed tokens, so no repetition can nest
    const file = /^(?<name>\S+\.rs) {2}<- /u.exec(row,);
    if (file === null) continue;
    /**
     The file's own name, which the row's two spaces and arrow follow.
     */
    const fileName = file.groups
      ?.name;
    if (fileName === undefined) continue;
    files.push({
      name: fileName,
      sentence: rows[position + 1]
        ?.trim()
        ?? '',
    },);
  }
  /**
   The block the page's rows write.
   */
  const block: TargetBlock = {
    ...(jobSentence === undefined ? {} : { jobSentence, }),
    ...(usesRow === undefined ? {} : { usesRow, }),
    files,
  };
  return block;
}
