/**
 The lines a shelf's index opens with: the folder's job sentence broken under the line limit, and the child line a move writes
 in the shelf's own index.
 */

import {
  join,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import type {
  TheGroupOfEachTargetFolder,
} from './the-group-of-each-target-folder.ts';
import {
  textOrNothing,
} from './native-source-folder-move-applying-a-move.ts';
import {
  DOC_LINE_TEXT_LIMIT,
} from './native-source-folder-move-types.ts';

/**
 One long sentence as the `///` lines the crate root writes it on, each break at a comma or a colon.

 The repository's markdown rule wants a long doc line broken at a prose break, and a shelf's purpose is one sentence of
 125 to 335 characters from the group file: written as one `///` line it is a line the rule reports, and written as
 several lines it is the shape every other doc line of the crate has.

 @param options - the sentence, and the characters a line may carry between its marker and its end

 @returns the sentence's parts, each short enough for one `///` line

 @example
 ```ts
 docLinesOf({ sentence: 'The folders of the commit, which read what a commit holds, and which write it.' });
 ```
 */
export function docLinesOf({
  sentence,
  limit = DOC_LINE_TEXT_LIMIT,
}: {
  readonly sentence: string;
  readonly limit?: number | undefined;
},): readonly string[] {
  /**
   The sentence's clauses, each ending at the comma or the colon that closed it.
   */
  const parts: readonly string[] = sentence.split(/(?<=[,:])\s+/u,)
    .filter(function isPart(part): boolean {
      return part !== '';
    },);
  /**
   The lines written so far, and the line being filled.
   */
  const lines: string[] = [];
  let line = '';
  for (const part of parts) {
    /**
     The line with this clause added, which stays one line while it fits.
     */
    const joined: string = line === '' ? part : `${line} ${part}`;
    if (joined.length <= limit) {
      line = joined;
      continue;
    }
    if (line !== '') lines.push(line,);
    /**
     The clause as it still has to be written, which a clause longer than one line is broken at its spaces.
     */
    let rest: string = part;
    while (rest.length > limit) {
      /**
       The position of the last space that still leaves a line short enough, and -1 when the clause holds none.
       */
      const at: number = rest.lastIndexOf(
        ' ',
        limit,
      );
      if (at <= 0) break;
      lines.push(rest.slice(
        0,
        at,
      ),);
      rest = rest.slice(at + 1,);
    }
    line = rest;
  }
  if (line !== '') lines.push(line,);
  return lines;
}

/**
 The one sentence the crate root gives a level it declares.

 @param options - a placement, the level's name and the group file

 @returns the level's own sentence, or nothing when no file gives it one

 @example
 ```ts
 levelSentence({ placement, name: 'a_group', group });
 ```
 */
export function levelSentence({
  placement,
  name,
  group,
}: {
  readonly placement: FilePlacement;
  readonly name: string;
  readonly group: TheGroupOfEachTargetFolder;
},): string | undefined {
  const shelf: string | undefined = group.shelves
    .get(name,)
    ?.purpose;
  if (shelf !== undefined) return shelf;
  const library = group.libraries
    .get(placement.crate,);
  if ((library !== undefined) && (library.spelled_as === name)) {
    return `The folders of the library '${name}', which the split lifts later.`;
  }
  return undefined;
}

/**
 The index file of each shelf this move creates or adds a child to, with its child lines in the group file's order.

 A group's `mod.rs` holds only its top doc, comments and `mod x;` lines, so the move writes the child lines and leaves
 every other line of an existing file as it stands. The top doc of a file the move creates is the shelf's own one-sentence
 purpose.

 @param options - the crate's root, the placements, the group file and the texts the move already rewrote

 @returns each shelf index's path under the crate's root, with its new text, where the text changes

 @example
 ```ts
 await shelfTexts({ crateRoot, placements, group, texts });
 ```
 */
export async function shelfTexts({
  crateRoot,
  placements,
  group,
  texts,
}: {
  readonly crateRoot: string;
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
  readonly texts: ReadonlyMap<string, string>;
},): Promise<ReadonlyMap<string, string>> {
  /**
   The child folders each shelf gains, by the shelf's name.
   */
  const children = new Map<string, Set<string>>();
  for (const placement of placements) {
    const shelf: string | undefined = placement.shelf;
    if (shelf === undefined) continue;
    const known: Set<string> = children.get(shelf,) ?? new Set();
    known.add(placement.targetFolder,);
    children.set(
      shelf,
      known,
    );
  }
  /**
   Each shelf index's path and its new text.
   */
  const written = new Map<string, string>();
  for (const [shelf, folders] of children) {
    /**
     The first placement of the shelf, whose target path gives the shelf's own folder.
     */
    const placement: FilePlacement | undefined = placements.find(function thatShelf(entry): boolean {
      return entry.shelf === shelf;
    },);
    if (placement === undefined) continue;
    /**
     The shelf's own folder, which is the module path of the folder under it with that folder's segment taken away.
     */
    const segments: readonly string[] = placement.modulePath
      .split('::',);
    const path: string = `src/${segments.slice(
      0,
      -1,
    )
      .join('/',)}/mod.rs`;
    /**
     The file as the move already rewrote it, or as it stands, or nothing when the shelf has no file yet.
     */
    const before: string | undefined = texts.get(path,)
      ?? await textOrNothing({ path: join(
        crateRoot,
        path,
      ), },)
      ?? undefined;
    const next: string = shelfIndexText({
      before,
      shelf,
      folders,
      group,
    },);
    if (next !== before) written.set(
      path,
      next,
    );
  }
  return written;
}

/**
 One shelf index's text, with its child lines in the order the group file's `children` gives.

 @param options - the text the file holds or nothing, the shelf's name, the child folders it gains and the group file

 @returns the file's text

 @example
 ```ts
 shelfIndexText({ before: undefined, shelf: 'a_group', folders: new Set(['a_folder']), group });
 ```
 */
function shelfIndexText({
  before,
  shelf,
  folders,
  group,
}: {
  readonly before: string | undefined;
  readonly shelf: string;
  readonly folders: ReadonlySet<string>;
  readonly group: TheGroupOfEachTargetFolder;
},): string {
  /**
   The order the shelf's own row gives its children.
   */
  const order: readonly string[] = group.shelves
    .get(shelf,)
    ?.children
    ?? [];
  /**
   The child folders the index already declares, read from its own `pub mod` lines.

   A second move into one shelf must keep the children an earlier move wrote: the shelf's index is the one place the
   crate's module tree learns that a child folder is a module, so an index rewritten with only this move's children
   leaves every earlier child declared by no `mod` line and outside the module tree.
   */
  const standing: readonly string[] = before === undefined
    ? []
    : before.split('\n',)
      .flatMap(function declared(line): readonly string[] {
        const name: string | undefined = /^\s*pub mod ([a-z0-9_]+);$/u.exec(line,)?.[1];
        return name === undefined ? [] : [name,];
      },);
  /**
   The child lines, in the group file's order, and in code unit order after it for a child the file does not name.
   */
  const sorted: readonly string[] = [...new Set([
    ...standing,
    ...folders,
  ],),].toSorted(function inTheFilesOrder(
    left,
    right
  ): number {
    const leftAt: number = order.indexOf(left,);
    const rightAt: number = order.indexOf(right,);
    if ((leftAt === (-1)) && (rightAt === (-1))) return left < right ? -1 : 1;
    if (leftAt === (-1)) return 1;
    if (rightAt === (-1)) return -1;
    return leftAt - rightAt;
  },);
  const declarations: readonly string[] = sorted.map(function one(folder): string {
    return `pub mod ${folder};`;
  },);
  if (before === undefined) {
    /**
     The one-sentence doc a file the move creates opens with: the shelf's purpose, or a library folder's own sentence.
     */
    const purpose: string | undefined = group.shelves
      .get(shelf,)
      ?.purpose
      ?? `The folders of the library '${shelf}', which the split lifts later.`;
    return [
      `//! ${purpose}`,
      '',
      ...declarations,
      '',
    ].join('\n',);
  }
  /**
   The file as it stands, with the declarations placed where its first one stood and everything else kept.
   */
  const lines: string[] = [];
  let placed = false;
  for (const line of before.split('\n',)) {
    if (/^\s*pub mod [a-z0-9_]+;$/u.test(line,)) {
      if (!placed) {
        lines.push(...declarations,);
        placed = true;
      }
      continue;
    }
    lines.push(line,);
  }
  if (!placed) lines.push(...declarations,);
  return lines.join('\n',);
}
