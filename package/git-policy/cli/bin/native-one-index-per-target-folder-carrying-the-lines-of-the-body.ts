/**
 One old index's body, each `mod` line and `use` item carried to the target folder the placement gives it, and the names
 the index re-exports through those items.

 A `mod` line is carried by the module it declares and a `use` item by the module it names first. A line whose module the
 placement does not name is refused with the reason that says so, and never dropped: its own comment, doc and attribute
 lines ride beside it in the finding.
 */
import type {
  CarriedMod,
  CarriedUse,
  DeclaredModulePlacement,
  LineFinding,
  OldUseItem,
  ParsedOldIndex,
} from './native-one-index-per-target-folder-parts.ts';
import { pathValueIn, } from './native-one-index-per-target-folder-reading-the-lines.ts';
import { parseOldIndex, } from './native-one-index-per-target-folder-reading-an-old-index.ts';
import { reexportedNamesOf, } from './native-one-index-per-target-folder-reading-the-reexports.ts';
import {
  declarationRenamed,
  pathRenamed,
  useRenamed,
} from './native-one-index-per-target-folder-renaming-a-carried-line.ts';

//region The names one old index re-exports

/**
 Every name an old index's `pub use` items re-export, each with the module its item names first.

 A folder's index re-exports an item a user may name through the folder's own path, and a nested folder's index does the
 same at its own path: `<outer>::<nested>::<item>`. The names answer which path a move must rewrite, and the module answers
 the first segment the item's own line writes.

 @param text - the old index's whole text

 @returns each `use` item that re-exports at least one name, in the order the index writes it

 @example
 ```ts
 reexportedItemsOf({ text: 'pub use check::Check;\n' }); // [{ module: 'check', names: ['Check'] }]
 ```
 */
export function reexportedItemsOf({ text, }: {
  readonly text: string;
},): readonly {
  readonly module: string;
  readonly names: readonly string[]
}[] {
  /**
   The names each `use` item of the index makes available.
   */
  const items: {
    readonly module: string;
    readonly names: readonly string[]
  }[] = [];
  for (const item of parseOldIndex({ text, },)
    .items) {
    if (item.kind !== 'use') continue;
    /**
     The names this item re-exports, and nothing when it re-exports none.
     */
    const names = reexportedNamesOf({
      lines: item.lines,
      module: item.module,
    },);
    if (names.length === 0) continue;
    items.push({
      module: item.module,
      names,
    },);
  }
  return items;
}

//endregion

/**
 One line whose `crate::` path names the index's own folder, with the folder's segments given to the target folder the
 line's first placed module lands in.

 `crate::<folder>::<module>::<item>` names a folder that stands nowhere after the move. The first module after the
 folder is the one whose placement says where the line's path goes, and the folder path that placement gives is written
 in its place; a path that names no placed module is left as it stands, because nothing tells where it would go.

 @param line - the line of the old index whose `crate::` path may name the index's own folder

 @param folderPath - the index's own folder, as a `crate::` path spells its segments

 @param placements - the placement of every module the index names

 @returns the line with its folder's segments rewritten, and the line itself when it names no placed module there

 @example
 ```ts
 absoluteUseRewritten({ line: 'pub use crate::outer::inner::item::Thing;', folderPath: 'outer::inner', placements }); // 'pub use crate::the_target::item::Thing;'
 ```
 */
function absoluteUseRewritten({
  line,
  folderPath,
  placements
}: {
  readonly line: string;
  readonly folderPath: string;
  readonly placements: ReadonlyMap<string, DeclaredModulePlacement>;
},): string {
  if (folderPath === '') return line;
  /**
   The prefix a path that names the index's own folder writes, which no other path holds.
   */
  const prefix = `crate::${folderPath}::`;
  /**
   The position the prefix stands at, and -1 when the line names no such path.
   */
  const at = line.indexOf(prefix,);
  if (at === (-1)) return line;
  /**
   Everything after the prefix: the module the line names first, and the rest of the path.
   */
  const rest: string = line.slice(at + prefix.length,);
  /**
   The module the rest names first, and everything it writes after that module's name.
   */
  const [module, ...after] = rest.split('::',);
  if (module === undefined) return line;
  /**
   The placement of that module, and nothing when this move places no module of that name.
   */
  const placement = placements.get(module,);
  if (placement === undefined) return line;
  /**
   The segments the module's target folder is named by, which a caller that hands no placement path leaves as the
   folder's own name.
   */
  const target: string = placement.modulePath ?? placement.targetFolder;
  return `${line.slice(
    0,
    at,
  )}crate::${target}::${[
    module,
    ...after,
  ].join('::',)}`;
}

//region The words one carried line is walked by

/**
 The module a `use` item's path names no placement for, which no module name can be.
 */
const NO_PLACED_MODULE: unique symbol = Symbol('use path names a module the move places nowhere',);

/* oxlint-disable no-restricted-syntax/no-regex -- why: the path of one `use` item is a word inside a line, and the boundary before the keyword, the spacing after it and the identifiers the `::` joins are what no string API answers as one path; input: one line of one index file, bounded by the line's own length; backtracking: every step takes one identifier and one `::`, so no character is matched by two steps and no repetition nests */
/**
 The whole path one line's `use` names: every identifier of it, joined by `::`, past the keyword and its spacing.
 */
const USE_PATH_IN_LINE
  = /\buse\s+(?<path>[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*)/u;
/* oxlint-enable no-restricted-syntax/no-regex */

/* oxlint-disable no-restricted-syntax/no-regex -- why: the opening of an item is a visibility word, a keyword and the whitespace after either, and a scan reads it only by listing every character `\s` covers; input: the trimmed text of one `use` item, bounded by the item's own length; backtracking: two fixed literals and one whitespace run each, so no step can match a character another step takes and nothing nests */
/**
 The opening of one `use` item: the `pub` visibility a caller may give it, its keyword, and the whitespace after either.
 */
const USE_ITEM_OPENING = /^(?:pub\s+)?use\s+/u;
/* oxlint-enable no-restricted-syntax/no-regex */

//endregion

//region Carrying the body's lines

/**
 The `#[path]` value one declaration's block carries, and empty when it carries none.

 @param block - every comment, doc and attribute line above a declaration

 @returns the attribute's value, and empty when the block carries no attribute

 @example
 ```ts
 pathOfBlock({ block: ['#[path = "odd_guest_tests.rs"]'] }); // 'odd_guest_tests.rs'
 ```
 */
export function pathOfBlock({ block, }: {
  readonly block: readonly string[];
},): string {
  /**
   Every value the block's lines carry.
   */
  const values = block.map(function valueOf(line): string {
    return pathValueIn({ line, },);
  },);
  /**
   The first value the block carries, and empty when it carries none.
   */
  const named = values.find(function isFile(value): boolean {
    return value !== '';
  },);
  return named ?? '';
}

/**
 The module one `use` item's path names, when the item's first identifier is no module of the crate's path.

 A `use` item may spell the whole path, `pub use crate::<folder>::<module>::Item;`, and the reading that takes the first
 identifier after `use` names `crate`: this reading walks the path's segments instead, past `crate`, `self` and `super`, and
 answers the first segment a placement names.

 @param item - the `use` item whose path may spell the crate and the folder before its module

 @param placements - the placement of every module the index may name

 @returns the module the path names, and `NO_PLACED_MODULE` when no segment is a placed module

 @example
 ```ts
 placedModuleOf({ item, placements }); // 'handler_mode_argument_refusals'
 ```
 */
function placedModuleOf({
  item,
  placements,
}: {
  readonly item: OldUseItem;
  readonly placements: ReadonlyMap<string, DeclaredModulePlacement>;
},): string | typeof NO_PLACED_MODULE {
  for (const line of item.lines) {
    /**
     The words the line's `use` names, when the line opens one.
     */
    const found = USE_PATH_IN_LINE.exec(line.trim(),);
    /**
     The path those words spell, and nothing when the line opens no `use` item.
     */
    const path = found?.groups
      ?.path;
    if (path === undefined) continue;
    for (const segment of path.split('::',)) {
      if ((segment === 'crate') || (segment === 'self')
        || (segment === 'super')) continue;
      if (placements.has(segment,)) return segment;
    }
  }
  return NO_PLACED_MODULE;
}

/**
 One old index's `mod` lines and `use` items, each carried to its target folder or refused by name.

 @param parsed - the old index, as the reading answered it

 @param placements - the placement of every module the index names

 @param everyTargetFolder - every target folder the move writes, which an absolute `use` item is carried into

 @param folderPath - the old index's own folder, as a `crate::` path spells its segments

 @returns the carried `mod` lines, the carried `use` items, both in the old body's order, and every finding they gave

 @example
 ```ts
 carriedItemsOf({ parsed, folder: 'lock', placements });
 ```
 */
export function carriedItemsOf({
  parsed,
  placements,
  everyTargetFolder = [],
  folderPath = '',
}: {
  readonly parsed: ParsedOldIndex;
  readonly placements: ReadonlyMap<string, DeclaredModulePlacement>;
  readonly everyTargetFolder?: readonly string[];
  readonly folderPath?: string;
},): {
  readonly mods: readonly CarriedMod[];
  readonly uses: readonly CarriedUse[];
  readonly findings: readonly LineFinding[];
} {
  /**
   The carried `mod` lines.
   */
  const mods: CarriedMod[] = [];
  /**
   The carried `use` items.
   */
  const uses: CarriedUse[] = [];
  /**
   The lines this reading refuses.
   */
  const findings: LineFinding[] = [];
  /**
   The old body's items, in the order the old index writes them.
   */
  const oldItems = parsed.items;
  for (const [at, item,] of oldItems.entries()) {
    if (item.kind === 'mod') {
      /**
       The placement of the module this line declares, or nothing when nothing places it.
       */
      const placement = placements.get(item.name,);
      if (placement === undefined) {
        findings.push({
          line: item.line,
          text: item.declaration,
          block: item.block,
          reason: 'names no placed module',
        },);
        continue;
      }
      /**
       Whether the line declares a folder of the old index's own folder rather than a file beside it: a folder's target
       folder is declared by the shelf's index or by the crate root, so this line is dropped.
       */
      if (placement.aFolderOfItsOwn === true) continue;
      /**
       The `#[path]` value above the declaration, and empty when it names no file of its own.
       */
      const path = pathOfBlock({ block: item.block, },);
      /**
       The module name this line declares after the move: the placement's own name for a file the placement names by its
       module, and the name this declaration gives for a file a `#[path]` mounts. A module a `#[path]` declares is named
       by that line alone, so the file it reads may take another name while the module keeps this one; a user's
       `crate::<folder>::<name>` path names the module, and renaming it would break every such path.
       */
      const targetModule: string = path === '' ? placement.targetModule : item.name;
      /**
       The block above the declaration, with a `#[path]` value following the file's new name.
       */
      const blockLines = item.block;
      /**
       The block above the declaration, with a `#[path]` value following the file's new name.
       */
      const block = blockLines.map(function pathFollows(line): string {
        if (path === '') return line;
        return pathRenamed({
          line,
          targetModule: placement.targetModule,
        },);
      },);
      mods.push({
        targetFolder: placement.targetFolder,
        order: at,
        lines: [
          ...block,
          declarationRenamed({
            declaration: item.declaration,
            name: item.name,
            targetModule,
          },),
        ],
      },);
      continue;
    }
    /**
     The module the item's path names, which a path that spells the crate and the folder first names after them.
     */
    const walked = placedModuleOf({
      item,
      placements,
    },);
    /**
     The first segment of the item's path that a placement names, and the item's own first module when none is placed.
     */
    const walkedOrOwn: string = walked === NO_PLACED_MODULE ? item.module : walked;
    /**
     The module name the placement is looked up by: the item's own first module where a placement names it, and the
     placed segment of its path otherwise.
     */
    const named: string = placements.has(item.module,) ? item.module : walkedOrOwn;
    /**
     The placement of that module, and nothing when nothing places it.
     */
    const placement = placements.get(named,);
    /**
     The item's own lines.
     */
    const itemLines = item.lines;
    /**
     The item's whole text, which its finding carries when nothing places the module it names.
     */
    const itemText = itemLines.join('\n',);
    if (placement === undefined) {
      /**
       A `use` item whose whole path is written and names no module of this move re-exports something of a folder this move
       does not carry: its path needs no renaming, and the item stays in each index so no public name is lost.
       */
      const absoluteUse: boolean = itemText.trimStart()
        .replace(
        USE_ITEM_OPENING,
        '',
        )
        .startsWith('crate::',);
      if (absoluteUse && (everyTargetFolder.length > 0)) {
        /**
         The item's lines with a path that names the index's own folder rewritten to the folder its first placed module
         lands in. A nested folder's index re-exports an item at `crate::<outer>::<nested>::<module>::<item>`, and the old
         folder stands nowhere after the move: the line keeps its absolute shape, which stands in every target folder's
         index alike, and names the module's own target folder.
         */
        const absolute: readonly string[] = item.lines
          .map(function pathRewritten(line): string {
            return absoluteUseRewritten({
              line,
              folderPath,
              placements,
            },);
          },);
        for (const every of everyTargetFolder) {
          uses.push({
            targetFolder: every,
            order: at,
            lines: [
              ...item.block,
              ...absolute,
            ],
            reexportedNames: [],
          },);
        }
        continue;
      }
      findings.push({
        line: item.line,
        text: itemText,
        block: item.block,
        reason: 'names no placed module',
      },);
      continue;
    }
    /**
     The item's own lines, its first module renamed.
     */
    const renamed = useRenamed({
      lines: itemLines.map(function namedWhole(line): string {
        return absoluteUseRewritten({
          line,
          folderPath,
          placements,
        },);
      },),
      module: named,
      targetModule: placement.targetModule,
    },);
    uses.push({
      targetFolder: placement.targetFolder,
      order: at,
      lines: [
        ...item.block,
        ...renamed,
      ],
      reexportedNames: reexportedNamesOf({
        lines: item.lines,
        module: item.module,
      },),
    },);
  }
  return {
    mods,
    uses,
    findings,
  };
}

//endregion
