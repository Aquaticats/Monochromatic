/**
 One old index's lines, each carried to the target folder the placement gives it and renamed to the name it takes there.

 A `mod` line is carried by the module it declares, a `use` item by the module it names first, and a list entry by the
 module its file belongs to. A line whose module or file the placement does not name is refused with the reason that says
 so, and never dropped: its own comment, doc and attribute lines ride beside it in the finding.
 */
import type {
  CarriedEntry,
  CarriedMod,
  CarriedUse,
  DeclaredModulePlacement,
  LineFinding,
  OldUseItem,
  ParsedOldIndex,
  UnsplitLine,
  UnsplitReason,
} from './native-one-index-per-target-folder-parts.ts';
import { pathValueIn, } from './native-one-index-per-target-folder-reading-the-lines.ts';
import { parseOldIndex, } from './native-one-index-per-target-folder-reading-an-old-index.ts';
import { reexportedNamesOf, } from './native-one-index-per-target-folder-reading-the-reexports.ts';
import {
  declarationRenamed,
  entryRenamed,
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
},): readonly { readonly module: string; readonly names: readonly string[]; }[] {
  /**
   The names each `use` item of the index makes available.
   */
  const items: { readonly module: string; readonly names: readonly string[]; }[] = [];
  for (const item of parseOldIndex({ text, },).items) {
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

 @param options - the line, the index's own folder path, and the placements

 @returns the line with its folder's segments rewritten, and the line itself when it names no placed module there

 @example
 ```ts
 absoluteUseRewritten({ line: 'pub use crate::outer::inner::item::Thing;', folderPath: 'outer::inner', placements }); // 'pub use crate::the_target::item::Thing;'
 ```
 */
function absoluteUseRewritten({ line, folderPath, placements }: {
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
  if (at < 0) return line;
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
  const placement: DeclaredModulePlacement | undefined = placements.get(module,);
  if (placement === undefined) return line;
  /**
   The segments the module's target folder is named by, which a caller that hands no placement path leaves as the
   folder's own name.
   */
  const target: string = placement.modulePath ?? placement.targetFolder;
  return `${line.slice(
    0,
    at,
  )}crate::${target}::${[module, ...after,].join('::',)}`;
}

//region The words one carried line is walked by

/**
 The extension every Rust file's name ends with.
 */
const RUST_EXTENSION = '.rs';

//endregion

//region The sentence a finding is written as

/**
 The sentence that says why one line cannot be split, for a reader who meets it.

 @param reason - one of the three reasons this reading answers

 @returns the reason as a clause a sentence reads

 @example
 ```ts
 reasonClause({ reason: 'names no placed module' }); // 'it names no placed module'
 ```
 */
function reasonClause({ reason, }: {
  readonly reason: UnsplitReason;
},): string {
  if (reason === 'code in the index') return 'it is code in the index, which an index may not hold';
  if (reason === 'names no placed module') return 'it names no placed module';
  return 'it is a line this reading cannot read';
}

/**
 One line this reading refuses, as the caller reads it.

 @param finding - the line, its block and the reason

 @param folder - the old index's folder, which the sentence names

 @returns the finding with the sentence that names the folder, the line, its text and the reason

 @example
 ```ts
 unsplitLine({ finding, folder: 'lock' });
 ```
 */
export function unsplitLine({
  finding,
  folder,
}: {
  readonly finding: LineFinding;
  readonly folder: string;
},): UnsplitLine {
  /**
   The reason, as the clause the sentence reads.
   */
  const clause = reasonClause({ reason: finding.reason, },);
  return {
    line: finding.line,
    text: finding.text,
    block: finding.block,
    reason: finding.reason,
    message: `The index of '${folder}' holds the line ${String(finding.line,)} that this reading cannot split, because ${clause}: ${finding.text}`,
  };
}

/**
 Every finding the reading answered, in the old index's line order.

 @param findings - every line the reading refused

 @param folder - the old index's folder, which every sentence names

 @returns the findings as the answer holds them

 @example
 ```ts
 findingsOf({ findings, folder: 'lock' });
 ```
 */
export function findingsOf({
  findings,
  folder,
}: {
  readonly findings: readonly LineFinding[];
  readonly folder: string;
},): readonly UnsplitLine[] {
  return findings
    .map(function sentence(finding): UnsplitLine {
      return unsplitLine({
        finding,
        folder,
      },);
    },)
    .toSorted(function inLineOrder(
      left,
      right,
    ): number {
      return left.line - right.line;
    },);
}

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
function pathOfBlock({ block, }: {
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

 @param options - the item and the placement of every module the index may name

 @returns the module the path names, and undefined when no segment is a placed module

 @example
 ```ts
 placedModuleOf({ item, placements }); // 'handler_mode_argument_refusals'
 ```
 */
function placedModuleOf({ item, placements, }: {
  readonly item: OldUseItem;
  readonly placements: ReadonlyMap<string, DeclaredModulePlacement>;
},): string | undefined {
  for (const line of item.lines) {
    /**
     The path the line's `use` names, when the line opens one.
     */
    const found: RegExpExecArray | null = /\buse\s+(?<path>[A-Za-z_][A-Za-z0-9_]*(?:::[A-Za-z_][A-Za-z0-9_]*)*)/u.exec(line.trim(),);
    const path: string | undefined = found?.groups?.['path'];
    if (path === undefined) continue;
    for (const segment of path.split('::',)) {
      if (segment === 'crate' || segment === 'self' || segment === 'super') continue;
      if (placements.has(segment,)) return segment;
    }
  }
  return undefined;
}

/**
 One old index's `mod` lines and `use` items, each carried to its target folder or refused by name.

 @param parsed - the old index, as the reading answered it

 @param placements - the placement of every module the index names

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
     The module the item's path names, which a path that spells the crate and the folder first names after them, and the
     placement of that module, or nothing when nothing places it.
     */
    const named: string = placements.has(item.module,)
      ? item.module
      : placedModuleOf({ item, placements, },) ?? item.module;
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
      const absoluteUse: boolean = itemText.trimStart().replace(/^(?:pub\s+)?use\s+/u, '',).startsWith('crate::',);
      if (absoluteUse && everyTargetFolder.length > 0) {
        /**
         The item's lines with a path that names the index's own folder rewritten to the folder its first placed module
         lands in. A nested folder's index re-exports an item at `crate::<outer>::<nested>::<module>::<item>`, and the old
         folder stands nowhere after the move: the line keeps its absolute shape, which stands in every target folder's
         index alike, and names the module's own target folder.
         */
        const absolute: readonly string[] = item.lines.map(function named(line): string {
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

/**
 The module each file of one old index is declared by, as its list would spell the file.

 @param parsed - the old index, as the reading answered it

 @returns the declared module name of each file a `mod` line of the index declares

 @example
 ```ts
 moduleOfFileOf({ parsed }); // new Map([['index_lock.rs', 'index_lock']])
 ```
 */
export function moduleOfFileOf({ parsed, }: {
  readonly parsed: ParsedOldIndex;
},): ReadonlyMap<string, string> {
  /**
   The declared module name of each file.
   */
  const moduleOfFile = new Map<string, string>();
  for (const item of parsed.items) {
    if (item.kind !== 'mod') continue;
    /**
     The `#[path]` value above the declaration, and empty when it names no file of its own.
     */
    const path = pathOfBlock({ block: item.block, },);
    if (path === '') {
      moduleOfFile.set(
        `${item.name}${RUST_EXTENSION}`,
        item.name,
      );
    }
    else {
      moduleOfFile.set(
        path,
        item.name,
      );
    }
  }
  return moduleOfFile;
}

/**
 One old index's list entries, each carried to the target folder of the file it names.

 @param parsed - the old index, as the reading answered it

 @param placements - the placement of every module the index names

 @param moduleOfFile - the module each file of the index is declared by

 @returns the carried list entries, in the old list's order, and every finding they gave

 @example
 ```ts
 carriedEntriesOf({ parsed, placements, moduleOfFile });
 ```
 */
export function carriedEntriesOf({
  parsed,
  placements,
  moduleOfFile,
}: {
  readonly parsed: ParsedOldIndex;
  readonly placements: ReadonlyMap<string, DeclaredModulePlacement>;
  readonly moduleOfFile: ReadonlyMap<string, string>;
},): {
  readonly carried: readonly CarriedEntry[];
  readonly findings: readonly LineFinding[];
} {
  /**
   The carried list entries.
   */
  const carried: CarriedEntry[] = [];
  /**
   The lines this reading refuses.
   */
  const findings: LineFinding[] = [];
  /**
   The old list's entries, in the order the old doc writes them.
   */
  const oldEntries = parsed.entries;
  for (const [at, entry,] of oldEntries.entries()) {
    /**
     The file the entry names, or nothing when it names none.
     */
    const { file, } = entry;
    /**
     Every line of the entry, its continuation lines included.
     */
    const entryLines = entry.lines;
    /**
     The entry's whole text, which its finding carries when the entry is refused.
     */
    const entryText = entryLines.join('\n',);
    if (file === undefined) {
      findings.push({
        line: entry.line,
        text: entryText,
        block: [],
        reason: 'cannot be read',
      },);
      continue;
    }
    /**
     An entry whose name ends with `/` names a folder of the index's own folder, which lists its files in its own index:
     the list holds files, so the entry is left out and nothing is refused.
     */
    if (file.endsWith('/',)) continue;
    /**
     The module the file is declared by in this index, and empty when no `mod` line declares it.
     */
    const declared = moduleOfFile.get(file,) ?? '';
    /**
     The module name the file carries itself, which is its name without its extension.
     */
    const own = file.slice(
      0,
      (file.length - RUST_EXTENSION.length),
    );
    /**
     The placement of the module the file belongs to, and nothing when nothing places it.
     */
    const placement = (declared === '' ? undefined : placements.get(declared,)) ?? placements.get(own,);
    if (placement === undefined) {
      findings.push({
        line: entry.line,
        text: entryText,
        block: [],
        reason: 'names no placed module',
      },);
      continue;
    }
    /**
     The entry's line, with the file it names renamed.
     */
    const head = entryRenamed({
      line: entry.lines[0] ?? '',
      file,
      targetModule: placement.targetModule,
    },);
    /**
     The entry's continuation lines, unchanged.
     */
    const tail = entryLines.slice(1,);
    carried.push({
      targetFolder: placement.targetFolder,
      order: at,
      lines: [
        head,
        ...tail,
      ],
    },);
  }
  return {
    carried,
    findings,
  };
}

//endregion
