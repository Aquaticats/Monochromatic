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
  NO_FILE_AT_THE_PATH,
} from './native-source-folder-move-types.ts';

/**
 One long sentence as the `///` lines the crate root writes it on, each break at a comma or a colon.

 The repository's markdown rule wants a long doc line broken at a prose break, and a shelf's purpose is one sentence of
 125 to 335 characters from the group file: written as one `///` line it is a line the rule reports, and written as
 several lines it is the shape every other doc line of the crate has.

 @param sentence - the one sentence the group file gives the folder

 @param limit - the characters a `///` line may carry between its marker and its end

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
  readonly limit?: number;
},): readonly string[] {
  /**
   The sentence's clauses, each ending at the comma or the colon that closed it.
   */
  const parts: readonly string[] =
    // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a break of this crate's prose stands after a comma or a colon and before whitespace, which only a lookbehind reads; input: one job sentence of a group file; backtracking: one character class and one run of whitespace, so no repetition can nest
    sentence.split(/(?<=[,:])\s+/u,)
      .filter(function isPart(part): boolean {
        return part !== '';
      },);
  /**
   The lines written so far, and the line being filled.
   */
  const lines: string[] = [];
  /**
   The line being filled, which a clause short enough to fit is added to.
   */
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
 The one sentence the crate root gives a level it declares, and an empty text when no file gives it one.

 @param placement - the file the level's own folder holds

 @param name - the level's own name

 @param group - the group file, which gives each shelf its purpose

 @returns the level's own sentence, and an empty text when no file gives it one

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
},): string {
  /**
   The sentence the group file gives the shelf of that name.
   */
  const shelf = group.shelves
    .get(name,)
    ?.purpose;
  if (shelf !== undefined) return shelf;
  /**
   The library the placement names, which carries its own sentence when the level is the library's folder.
   */
  const library = group.libraries
    .get(placement.crate,);
  if ((library !== undefined) && (library.spelled_as === name)) {
    return `The folders of the library '${name}', which the split lifts later.`;
  }
  return '';
}

/**
 The index file of each shelf this move creates or adds a child to, with its child lines in the group file's order.

 A group's `mod.rs` holds only its top doc, comments and `mod x;` lines, so the move writes the child lines and leaves
 every other line of an existing file as it stands. The top doc of a file the move creates is the shelf's own one-sentence
 purpose.

 @param crateRoot - the crate's root

 @param placements - the files the move places

 @param group - the group file, which gives each shelf its purpose and its child order

 @param texts - the texts the move already rewrote, keyed by the path under the crate's root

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
    /**
     The shelf the placed file's folder lands in, which a file placed outside every shelf does not name.
     */
    const {shelf} = placement;
    if (shelf === undefined) continue;
    /**
     The child folders the shelf already gains, which this move adds its own to.
     */
    const known: Set<string> = children.get(shelf,) ?? new Set();
    known.add(placement.targetFolder,);
    children.set(
      shelf,
      known,
    );
  }
  /**
   Each shelf of this move: its name, the index its child lines land in, and the child folders it gains.
   */
  const shelves: readonly {
    readonly shelf: string;
    readonly path: string;
    readonly folders: ReadonlySet<string>
  }[] = [...children,].flatMap(function indexOf(entry): readonly {
    readonly shelf: string;
    readonly path: string;
    readonly folders: ReadonlySet<string>
  }[] {
    /**
     The shelf's own name and the child folders it gains.
     */
    const [shelf, folders,] = entry;
    /**
     The first placement of the shelf, whose target path gives the shelf's own folder.
     */
    const placement = placements.find(function thatShelf(one): boolean {
      return one.shelf === shelf;
    },);
    if (placement === undefined) return [];
    /**
     The shelf's own folder, which is the module path of the folder under it with that folder's segment taken away.
     */
    const segments: readonly string[] = placement.modulePath
      .split('::',);
    return [{
      shelf,
      folders,
      path: `src/${segments.slice(
        0,
        -1,
      )
        .join('/',)}/mod.rs`,
    },];
  },);
  /**
   The indexes the move's own rewrites do not already hold, whose standing text is read from the tree.
   */
  const unread: readonly string[] = shelves.filter(function notRewritten(one): boolean {
    return !texts.has(one.path,);
  },)
    .map(function pathOf(one): string {
      return one.path;
    },);
  /**
   The text each unread index stands with, and nothing for an index the tree does not hold.
   */
  const read = await Promise.all(unread.map(function textOf(path) {
    return textOrNothing({ path: join(
      crateRoot,
      path,
    ), },);
  },),);
  /**
   The text each unread index holds before the move, keyed by its path.
   */
  const standings = new Map(unread.map(function pair(
    path,
    at
  ) {
    return [
      path,
      read[at],
    ] as const;
  },),);
  /**
   Each shelf index's path and its new text.
   */
  const written = new Map<string, string>();
  for (const [at, one,] of shelves.entries()) {
    /**
     The text the index stands with: the move's own rewrite, the file as it stands, and nothing when the move creates
     the file.
     */
    const standing = texts.get(one.path,)
      ?? standings.get(one.path,);
    /**
     The index's text once the move has written this shelf's child lines into it.
     */
    const next: string = (standing === NO_FILE_AT_THE_PATH) || (standing === undefined)
      ? aNewShelfIndexText({
        shelf: one.shelf,
        folders: one.folders,
        group,
      },)
      : shelfIndexText({
        before: standing,
        shelf: one.shelf,
        folders: one.folders,
        group,
      },);
    if (next !== standing) written.set(
      one.path,
      next,
    );
  }
  return written;
}

/**
 Whether one line of a shelf index declares a child module.

 @param line - one line of the index file

 @returns whether the line is a `pub mod` declaration, which the move reads every child folder's line as

 @example
 ```ts
 isAChildDeclaration('pub mod a_folder;'); // true
 ```
 */
function isAChildDeclaration(line: string,): boolean {
  // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: a declaration is an indent, a keyword pair, a name and a semicolon, which a scan would restate as five index checks; input: one line of a shelf index; backtracking: `\s*` and one bounded name class, so no repetition can nest
  return /^\s*pub mod [a-z0-9_]+;$/u.test(line,);
}

/**
 The text of a shelf index the move creates: the shelf's own one-sentence purpose and this move's child lines.

 @param shelf - the shelf's name

 @param folders - the child folders the index declares

 @param group - the group file, which gives each shelf its purpose and its child order

 @returns the file's text

 @example
 ```ts
 aNewShelfIndexText({ shelf: 'a_group', folders: new Set(['a_folder']), group });
 ```
 */
function aNewShelfIndexText({
  shelf,
  folders,
  group,
}: {
  readonly shelf: string;
  readonly folders: ReadonlySet<string>;
  readonly group: TheGroupOfEachTargetFolder;
},): string {
  /**
   The one-sentence doc the file opens with: the shelf's purpose, or a library folder's own sentence.
   */
  const purpose = group.shelves
    .get(shelf,)
    ?.purpose
    ?? `The folders of the library '${shelf}', which the split lifts later.`;
  return [
    `//! ${purpose}`,
    '',
    ...declaredLines({
      folders,
      group,
      shelf,
    },),
    '',
  ].join('\n',);
}

/**
 The child lines one shelf index carries, in the group file's order and in code unit order after it for a child the file does
 not name.

 @param shelf - the shelf's name

 @param folders - the child folders the index declares

 @param group - the group file, which gives each shelf its child order

 @param standing - the child folders the index already declares, which a second move into one shelf keeps

 @returns each child's `pub mod` line

 @example
 ```ts
 declaredLines({ shelf: 'a_group', folders: new Set(['a_folder']), group, standing: [] });
 ```
 */
function declaredLines({
  shelf,
  folders,
  group,
  standing = [],
}: {
  readonly shelf: string;
  readonly folders: ReadonlySet<string>;
  readonly group: TheGroupOfEachTargetFolder;
  readonly standing?: readonly string[];
},): readonly string[] {
  /**
   The order the shelf's own row gives its children.
   */
  const order: readonly string[] = group.shelves
    .get(shelf,)
    ?.children
    ?? [];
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
    /**
     The position the shelf's own row gives the left child, and -1 for a child it does not name.
     */
    const leftAt: number = order.indexOf(left,);
    /**
     The position the shelf's own row gives the right child, and -1 for a child it does not name.
     */
    const rightAt: number = order.indexOf(right,);
    if ((leftAt === (-1)) && (rightAt === (-1))) return left < right ? -1 : 1;
    if (leftAt === (-1)) return 1;
    if (rightAt === (-1)) return -1;
    return leftAt - rightAt;
  },);
  /**
   Each child's own `pub mod` line.
   */
  const declarations: readonly string[] = sorted.map(function one(folder): string {
    return `pub mod ${folder};`;
  },);
  return declarations;
}

/**
 One shelf index's text, with this move's child lines where the file's first declaration stood and every other line as it
 stands.

 @param before - the text the file holds

 @param shelf - the shelf's name

 @param folders - the child folders this move adds to the index

 @param group - the group file, which gives each shelf its child order

 @returns the file's text

 @example
 ```ts
 shelfIndexText({ before: '//! The shelf.\n', shelf: 'a_group', folders: new Set(['a_folder']), group });
 ```
 */
function shelfIndexText({
  before,
  shelf,
  folders,
  group,
}: {
  readonly before: string;
  readonly shelf: string;
  readonly folders: ReadonlySet<string>;
  readonly group: TheGroupOfEachTargetFolder;
},): string {
  /**
   The child folders the index already declares, read from its own `pub mod` lines.

   A second move into one shelf must keep the children an earlier move wrote: the shelf's index is the one place the
   crate's module tree learns that a child folder is a module, so an index rewritten with only this move's children
   leaves every earlier child declared by no `mod` line and outside the module tree.
   */
  const standing: readonly string[] = before.split('\n',)
    .flatMap(function declared(line): readonly string[] {
      /**
       The line's declaration, read by the one pattern that names a child module.
       */
      // oxlint-disable-next-line no-restricted-syntax/no-regex -- why: the child's name is the one token between the keyword pair and the semicolon, which a scan would restate as three index checks; input: one line of a shelf index; backtracking: `\s*` and one bounded name class, so no repetition can nest
      const child = /^\s*pub mod (?<name>[a-z0-9_]+);$/u
        .exec(line,)
        ?.groups
        ?.name;
      return child === undefined ? [] : [child,];
    },);
  /**
   The child lines this move writes, with every child the index already declares.
   */
  const declarations: readonly string[] = declaredLines({
    shelf,
    folders,
    group,
    standing,
  },);
  /**
   The file's own lines.
   */
  const beforeLines: readonly string[] = before.split('\n',);
  /**
   The index of the file's first child declaration, and -1 when the file declares none.
   */
  const firstAt: number = beforeLines.findIndex(isAChildDeclaration,);
  if (firstAt === (-1)) {
    return [
      ...beforeLines,
      ...declarations,
    ].join('\n',);
  }
  /**
   The file as it stands, with the declarations placed where its first one stood and everything else kept.
   */
  const rebuilt: readonly string[] = beforeLines.flatMap(function withDeclarations(
    line,
    at
  ): readonly string[] {
    if (!isAChildDeclaration(line,)) return [line,];
    return at === firstAt ? declarations : [];
  },);
  return rebuilt.join('\n',);
}
