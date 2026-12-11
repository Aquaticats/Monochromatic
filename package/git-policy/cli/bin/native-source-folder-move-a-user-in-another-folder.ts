/**
 The users that reach a narrowed item from another target folder after the move, and the text the widening rewrites.
 */

import {
  dirname,
} from 'node:path';
import type {
  FilePlacement,
} from './native-source-folder-placement.ts';
import type {
  WidenedField,
  Widened,
} from './native-source-folder-move-types.ts';
import {
  narrowItemsOf,
  restrictedFieldsOf,
} from './native-source-folder-move-widening-the-visibility.ts';

/**
 The first file of another target folder that names one item, with the folder it stands in.

 The reading is the move's own proof, and it is a word match: a file names an item when its text holds the item's name as a
 whole word, with no letter, digit or underscore touching it. That reading is an upper bound a compiler would narrow: it
 counts a file that names another module's item of the same name. The move prints the user it took, so a reader checks the
 one line, and an item widened where no user needed it is one a later round narrows again.

 @param options - the item's name, the path of the file that declares it, the target folder each placed file goes to, the
 declaring file's own target folder, and every source file's text

 @returns the user's path under the crate's root and its folder after the move, and nothing when no file of another folder
 names the item

 @example
 ```ts
 const user = userInAnotherFolderOf({ item: 'read_text', declaring: 'src/a/b.rs', folderOf: new Map(), here: 'the_lock', oldSourceText: new Map() });
 ```
 */
function userInAnotherFolderOf({
  item,
  declaring,
  folderOf,
  here,
  oldSourceText,
  movedSources,
}: {
  readonly item: string;
  readonly declaring: string;
  readonly folderOf: ReadonlyMap<string, string>;
  readonly here: string;
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly movedSources?: ReadonlySet<string> | undefined;
}): {
  readonly usedBy: string;
  readonly folder: string
} | undefined {
  /**
   The item's own name as a whole word, with no letter, digit or underscore touching it.
   */
  const word: RegExp = new RegExp(
    `(?<![A-Za-z0-9_])${item}(?![A-Za-z0-9_])`,
    'u',
  );
  /**
   Every source file, in path order, so two runs name one user.
   */
  const paths: readonly string[] = [...oldSourceText.keys(),].toSorted();
  for (const path of paths) {
    if ((!path.endsWith('.rs',)) || (path === declaring)) continue;
    /**
     The file's own text, which the item's name is read from.
     */
    const text: string | undefined = oldSourceText.get(path,);
    if ((text === undefined) || (!word.test(text,))) continue;
    /**
     The file's path under `src/`.
     */
    const underSource: string = path.replace(
      /^src\//u,
      '',
    );
    /**
     The folder the user stands in after the move: the target folder this move gives it, and otherwise the folder it
     stands in now.
     */
    const folder: string = folderOf.get(path,) ?? (dirname(underSource,) === '.' ? '' : dirname(underSource,));
    if (folder === here) continue;
    /**
     A move of some files widens only a relation it changes: a file and its user that already stood in two folders are no
     subject of this move, and a folder's move reads every relation anew because the folder itself leaves.
     */
    if (movedSources !== undefined) {
      const hereBefore: string = dirname(declaring.replace(
        /^src\//u,
        '',
      ),);
      const userBefore: string = dirname(underSource,);
      if (userBefore !== hereBefore) continue;
    }
    return {
      usedBy: path,
      folder,
    };
  }
  return undefined;
}

/**
 A moved file's text with every item a user reaches from another target folder widened to `pub(crate)`.

 An item declared `pub(super)` or `pub(in <path>)` reaches only the subtree of the module that holds it, and a move that
 lands a user of it in another target folder puts that user outside the subtree: the compiler then refuses the item as
 private (thirteen `E0624` errors when the folder `index` was really moved). The move widens such an item and prints the
 proof, and a later round narrows it again.

 @param options - the file's text after its paths were rewritten, the file's path under the crate's root before the move,
 the placement of the file, the folder each placed file goes to, and the old text of every source file

 @returns the text with each proved item widened, and every item widened with its proof

 @example
 ```ts
 const { text, widened } = widenedTextOf({ text, source: 'src/lock/index_lock.rs', placement, folderOf, oldSourceText });
 ```
 */
export function widenedTextOf({
  text,
  source,
  placement,
  folderOf,
  oldSourceText,
  movedSources,
}: {
  readonly text: string;
  readonly source: string;
  readonly placement: FilePlacement;
  readonly folderOf: ReadonlyMap<string, string>;
  readonly oldSourceText: ReadonlyMap<string, string>;
  readonly movedSources?: ReadonlySet<string> | undefined;
}): {
  readonly text: string;
  readonly widened: readonly Widened[];
  readonly fields: readonly WidenedField[]
} {
  /**
   The file's own text before the rewrite, which the declarations and their users are read from.
   */
  const before: string = oldSourceText.get(source,) ?? text;
  /**
   The items this file declares narrowly.
   */
  const narrow: readonly {
    readonly line: number;
    readonly item: string
  }[] = narrowItemsOf({ text: before, },);
  if (narrow.length === 0) return {
    text,
    widened: [],
    fields: [],
  };
  /**
   The text's own lines, which a widened declaration is written on the line it stood on.
   */
  const lines: string[] = text.split('\n',);
  const widened: Widened[] = [];
  for (const item of narrow) {
    /**
     The user that reaches the item from another target folder after the move, and nothing when every user lands beside
     it.
     */
    const user = userInAnotherFolderOf({
      item: item.item,
      declaring: source,
      folderOf,
      here: placement.targetFolder,
      oldSourceText,
      ...(movedSources === undefined ? {} : { movedSources, }),
    },);
    if (user === undefined) continue;
    /**
     The line the declaration stands on, which the rewrite leaves at the same number.
     */
    const at: number = item.line - 1;
    /**
     The rewritten line, with the narrow visibility widened and the item's own name left as it stands.
     */
    const line: string | undefined = lines[at];
    if (line === undefined) continue;
    lines[at] = line.replace(
      /pub\(\s*(?:super|crate|in\s+[^)]*)\)/u,
      'pub(crate)',
    );
    if (lines[at] === line) continue;
    widened.push({
      file: source,
      line: item.line,
      item: item.item,
      usedBy: user.usedBy,
      folder: user.folder,
    },);
  }
  /**
   Every restricted field of a type this file writes `pub(crate)`, which takes that visibility too: a field is reached
   through the value of its type and no path names it, and after a move `super` is another module, so a user landing in
   another target folder would lose the field. A type that keeps a narrower visibility keeps its fields.
   */
  const fields: WidenedField[] = [];
  const widenedNames: ReadonlySet<string> = new Set(widened.map(function nameOf(one): string {
    return one.item;
  },),);
  for (const field of restrictedFieldsOf({ text: before, },)) {
    /**
     Whether the type the field belongs to is `pub(crate)` or wider: the one this rule widened, and the one the file
     already writes so. A type that keeps a narrower visibility keeps its fields.
     */
    const typeIsWide: boolean = widenedNames.has(field.type,)
      || (field.typeVisibility === 'pub(crate)')
      || (field.typeVisibility === 'pub');
    if (!typeIsWide) continue;
    const at: number = field.line - 1;
    const line: string | undefined = lines[at];
    if (line === undefined) continue;
    lines[at] = line.replace(
      /pub\(\s*(?:super|crate|in\s+[^)]*)\)/u,
      'pub(crate)',
    );
    if (lines[at] === line) continue;
    fields.push({
      file: source,
      line: field.line,
      type: field.type,
    },);
  }
  if ((widened.length === 0) && (fields.length === 0)) return {
    text,
    widened: [],
    fields: [],
  };
  return {
    text: lines.join('\n',),
    widened,
    fields,
  };
}
