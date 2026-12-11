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
  SourceFolderMoveRefusal,
  type TargetBlock,
} from './native-source-folder-move-types.ts';

/**
 Each index a split answered, as a reader of the report meets it: both ends of the path under the crate's root.

 @param options - the indexes a split answered, whose own paths stand under `src/`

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

 @param options - the lines and the position asked for

 @returns the line at that position

 @throws SourceFolderMoveRefusal when the text holds no line at that position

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
  const line: string | undefined = lines[position];
  if (line === undefined) {
    throw new SourceFolderMoveRefusal(`a text the mover read holds no line ${String(position,)}`);
  }
  return line;
}

/**
 One word of a line the caller cut, or a throw naming the line it cut.

 @param options - the words and the position asked for

 @returns the word at that position

 @throws SourceFolderMoveRefusal when the line holds no word at that position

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
  const word: string | undefined = words[position];
  if (word === undefined) {
    throw new SourceFolderMoveRefusal(`the line '${words.join(' ',)}' holds no word ${String(position,)}`);
  }
  return word;
}

/**
 One placement of a list the caller has already proved is not empty.

 @param options - the placements and the position asked for

 @returns the placement at that position

 @throws SourceFolderMoveRefusal when the list holds no placement at that position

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
  const placement: FilePlacement | undefined = placements[position];
  if (placement === undefined) {
    throw new SourceFolderMoveRefusal(`a placement list the mover read holds no entry ${String(position,)}`);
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
  const lines: readonly string[] = (await readFile(
    path,
    'utf8',
  )).split('\n',);
  /**
   Each folder's block, keyed by the folder's name.
   */
  const blocks = new Map<string, TargetBlock>();
  for (let position = 0; position < lines.length; position += 1) {
    const header: RegExpExecArray | null = /^ {2}(\S+)\/$/u.exec(lineOf({
      lines,
      position,
    },),);
    if (header === null) continue;
    const name: string | undefined = header[1];
    if (name === undefined) continue;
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
  let jobSentence: string | undefined;
  /**
   The folders the `uses/` row names.
   */
  let usesRow: readonly string[] | undefined;
  /**
   The file rows, each with its explanation line.
   */
  const files: {
    name: string;
    sentence: string
  }[] = [];
  for (let position = 0; position < rows.length; position += 1) {
    const row: string = lineOf({
      lines: rows,
      position,
    },)
      .trim();
    const sentence: string | undefined = /^\(new folder of this round: (.*)\)$/u.exec(row,)?.[1];
    if (sentence !== undefined) {
      jobSentence = sentence;
      continue;
    }
    const uses: string | undefined = /^uses\/ -> (.*)$/u.exec(row,)?.[1];
    if (uses !== undefined) {
      usesRow = uses.split(',',)
        .map(function trimmed(name): string {
          return name.trim();
        },);
      continue;
    }
    const file: RegExpExecArray | null = /^(\S+\.rs) {2}<- /u.exec(row,);
    if (file === null) continue;
    const fileName: string | undefined = file[1];
    if (fileName === undefined) continue;
    files.push({
      name: fileName,
      sentence: rows[position + 1]
        ?.trim()
        ?? '',
    },);
  }
  return {
    jobSentence,
    usesRow,
    files,
  };
}
