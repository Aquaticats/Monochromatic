/**
 The placement of every line one old index holds, each target folder's first line, the lines a new index carries, and the
 child folders an index is retired for.

 A `mod` line is looked up by the module it declares, a `use` item by the module it names first, and a list entry by the
 module its file is declared by. A line naming a child folder the planning data gives a target of its own declares a folder
 that already stands elsewhere, and an index whose every line is such a declaration is retired rather than carried.

 @module
 */

import { dirname, } from 'node:path';

import {
  carriedEntriesOf,
  carriedItemsOf,
  moduleOfFileOf,
} from './native-one-index-per-target-folder-carrying-the-lines.ts';
import type {
  OldItem,
  OldModItem,
} from './native-one-index-per-target-folder-parts.ts';
import { parseOldIndex, } from './native-one-index-per-target-folder-reading-an-old-index.ts';
import { pathValueIn as declaredPathValueIn, } from './native-one-index-per-target-folder-reading-the-lines.ts';
import type { DeclaredModulePlacement, } from './native-one-index-per-target-folder.ts';
import { sourceFolderTargetsOf, } from './native-source-folder-placement-reading-where-a-file-stands.ts';
import {
  isIndex,
  moduleOfFile,
} from './native-source-folder-placement-the-names-of-a-file.ts';
import type {
  PlacementData,
  SourceFile,
  FilePlacement,
} from './native-source-folder-placement.ts';
import type { TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';

/**
 The placement of every module one old index looks up, keyed by the name the index gives it.

 The module reads three kinds of line and looks each up by its own name: a `mod` line by the module it declares, a `use`
 item by the module it names first, and a list entry by the module its file is declared by and then by the file's own name.
 A `mod` line that names a file by a `#[path]` attribute is keyed by the name it declares, because that is the name the
 line is read by, and its placement is the placed file the attribute names.

 @param file - the old index's file

 @param placements - each placed file of its folder

 @param data - the planning data

 @returns each name the index looks up, and where the file it names goes

 @example
 ```ts
 const placements = declaredModulesOf({ file, placements, data });
 ```
 */
export function declaredModulesOf({
  file,
  placements,
  data,
}: {
  readonly file: SourceFile;
  readonly placements: readonly FilePlacement[];
  readonly data: PlacementData;
},): ReadonlyMap<string, DeclaredModulePlacement> {
  /**
   The placement of each module of the folder, keyed by the module's own name.
   */
  const byModule: ReadonlyMap<string, FilePlacement> = new Map(placements.map(function pair(placement): [
    string,
    FilePlacement
  ] {
    return [
      placement.module,
      placement,
    ];
  },),);
  /**
   The placement of each name the old index looks up.
   */
  const declared = new Map<string, DeclaredModulePlacement>();
  for (const [module, placement] of byModule) {
    if (isIndex({ module, },)) continue;
    declared.set(
      module,
      {
        targetFolder: placement.targetFolder,
        targetModule: placement.targetModule,
        modulePath: placement.modulePath,
      },
    );
  }
  /**
   The folder the old index stands in, which a `mod` line's name is compared with to tell a folder of its own from a
   file beside the index.
   */
  const indexFolder: string = dirname(file.path,);
  for (const item of parseOldIndex({ text: file.text, },)
    .items) {
    if (item.kind !== 'mod') continue;
    /**
     The files of a folder of the old index's own folder whose last segment is this line's name, which say that the line
     declares a folder rather than a file beside the index.
     */
    const inAFolderOfItsOwn: readonly FilePlacement[] = placements.filter(function standsInThatFolder(placement): boolean {
      return placement.source
        .startsWith(`${indexFolder === '.' ? '' : `${indexFolder}/`}${item.name}/`,);
    },);
    /**
     The first of those files' placement, which names the target folder the folder itself goes to.
     */
    const [folderFile,] = inAFolderOfItsOwn;
    if (folderFile !== undefined) {
      declared.set(
        item.name,
        {
          targetFolder: folderFile.targetFolder,
          targetModule: item.name,
          modulePath: folderFile.modulePath,
          aFolderOfItsOwn: true,
        },
      );
      continue;
    }
    /**
     The file the declaration's `#[path]` attribute names, and empty when the block above it names none.
     */
    const named: string = item.block
      .map(function valueOf(line): string {
        return declaredPathValueIn({ line, },);
      },)
      .find(function isFile(value): boolean {
        return value !== '';
      },)
      ?? '';
    if (named === '') {
      /**
       The prefix every path of a file standing in the old index's own folder begins with.
       */
      const besideTheIndex: string = indexFolder === '.' ? '' : `${indexFolder}/`;
      /**
       Whether any file this move places stands where the declaration names one: the module's own file beside the index,
       or a file below the folder of its own name.
       */
      const standsHere: boolean = placements.some(function isNamed(placement): boolean {
        return (placement.source === `${besideTheIndex}${item.name}.rs`)
          || placement.source
            .startsWith(`${besideTheIndex}${item.name}/`,);
      },);
      /**
       Whether the planning data gives the folder this line names a target of its own, which says that the line declares a
       folder of the old index's own folder whose files stand somewhere else already: a child folder a sweep moved before
       its parent, whose declaration the parent's index still carries. Such a line belongs to no index this move writes,
       and is dropped as a folder standing inside the moved one is. A name the data does not hold is refused as ever, so a
       declaration that names nothing the tree or the data knows is never silently lost.
       */
      const oneOfItsOwn: boolean = sourceFolderTargetsOf({
        data,
        folder: `${besideTheIndex}${item.name}`,
      },)
        .length
        > 0;
      if ((!standsHere) && oneOfItsOwn) {
        declared.set(
          item.name,
          {
            targetFolder: item.name,
            targetModule: item.name,
            aFolderOfItsOwn: true,
          },
        );
      }
      continue;
    }
    /**
     The module name the file's own name gives, which its placement is keyed by.
     */
    const module: string = named.endsWith('.rs',) ? named.slice(
      0,
      -'.rs'.length
    ) : named;
    /**
     The placement of the file the attribute names, and nothing when no file of the folder is named that.
     */
    const placement = byModule.get(module,);
    if (placement === undefined) continue;
    declared.set(
      item.name,
      {
        targetFolder: placement.targetFolder,
        targetModule: placement.targetModule,
        modulePath: placement.modulePath,
      },
    );
  }
  return declared;
}

/**
 The sentinel of an old index that carries a line a target folder's index holds, so it is no index to retire.
 */
export const NOT_AN_INDEX_TO_RETIRE: unique symbol = Symbol('the index carries a line some target folder keeps');

/**
 The child folders one old index declares and nothing else, each a folder the planning data gives a target of its own.

 A parent folder a sweep visits after its child folder moved holds no file of that folder any more, and its index holds
 the one `mod` line that declares it. With the planning data's folder table saying that folder has a target of its own,
 the line belongs to no index this move writes, and no `use` item and no list entry is left beside it: the index is
 retired, its file removed and its top doc kept on the page of replaced top docs, rather than carried into a folder that
 already holds the index of the folder the child became.

 An index with any other line, with a `mod` line naming a file of this move, or with a `mod` line naming a name nothing
 places is no such index: the split or the refusal reads it as it always did.

 The planning data says where a folder goes, never that a walk reached it, so the mover confirms the tree holds none of
 these folders before it retires the index (`aRetiredIndexWhoseChildStillStands`).

 @param data - the planning data

 @param file - the old index's file

 @param placements - each placed file of its folder

 @returns the name of each child folder the index declares, or {@link NOT_AN_INDEX_TO_RETIRE} when it is no index to
 retire

 @example
 ```ts
 indexCarriesNothingButChildFolders({ data, file, placements }); // ['saving_files_so_a_crash_leaves_no_half_file']
 ```
 */
export function indexCarriesNothingButChildFolders({
  data,
  file,
  placements,
}: {
  readonly data: PlacementData;
  readonly file: SourceFile;
  readonly placements: readonly FilePlacement[];
},): readonly string[] | typeof NOT_AN_INDEX_TO_RETIRE {
  /**
   The index read into the items it declares and the list it writes.
   */
  const parsed = parseOldIndex({ text: file.text, },);
  /**
   The `mod` lines it declares, which is what it can carry to a target folder besides its `use` items and entries.
   */
  const mods: readonly OldItem[] = parsed.items
    .filter(function isAMod(item): boolean {
      return item.kind === 'mod';
    },);
  if (mods.length === 0) return NOT_AN_INDEX_TO_RETIRE;
  /**
   The placement of every name the index looks up, which says which of its lines declare a folder of its own that already
   left.
   */
  const declared: ReadonlyMap<string, DeclaredModulePlacement> = declaredModulesOf({
    file,
    placements,
    data,
  },);
  /**
   Whether every `mod` line declares a child folder the planning data gives a target of its own.
   */
  const everyLineIsAChildFolder: boolean = mods.every(function isAChildFolder(item): boolean {
    if (item.kind !== 'mod') return false;
    return declared.get(item.name,)
      ?.aFolderOfItsOwn
      === true;
  },);
  if (!everyLineIsAChildFolder) return NOT_AN_INDEX_TO_RETIRE;
  /**
   The `mod` lines and `use` items the index would carry, and the entries it would list.
   */
  const items = carriedItemsOf({
    parsed,
    placements: declared,
  },);
  /**
   The list entries the index would carry, each with the module its file belongs to.
   */
  const entries = carriedEntriesOf({
    parsed,
    placements: declared,
    moduleOfFile: moduleOfFileOf({ parsed, },),
  },);
  /**
   A line this reading cannot place is no line to retire: the split would have refused the folder with the sentence that
   names it, and a retired index that swallowed it would lose what the old index held.
   */
  if (parsed.findings
    .length
    > 0) return NOT_AN_INDEX_TO_RETIRE;
  if (items.findings
    .length
    > 0) return NOT_AN_INDEX_TO_RETIRE;
  if (entries.findings
    .length
    > 0) return NOT_AN_INDEX_TO_RETIRE;
  if ((items.mods
    .length
    > 0) || (items.uses
      .length
      > 0)
    || (entries.carried
      .length
      > 0)) return NOT_AN_INDEX_TO_RETIRE;
  return mods.filter(function isAModName(item): item is OldModItem {
    return item.kind === 'mod';
  },)
    .map(function nameOf(item): string {
      return item.name;
    },);
}

/**
 Each target folder's own sentence, as the first line of its new index, keyed by the folder's name.

 The sentence is the `what_it_holds` of the folder's row in `layout-placement/the-group-of-each-target-folder.json`, which
 every row holds, and it is data before anything moves. A folder no row gives a sentence for is handed an empty list, so
 the module reports it and no index is written with an invented first line.

 @param placements - each placed file of the folder

 @param group - the group file

 @returns each target folder's top-doc lines, and an empty list for a folder no row holds a sentence for

 @example
 ```ts
 const preambles = preamblesOf({ placements, group });
 ```
 */
export function preamblesOf({
  placements,
  group,
}: {
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
},): ReadonlyMap<string, readonly string[]> {
  /**
   The first line of each target folder's index, keyed by the folder's name.
   */
  const preambles = new Map<string, readonly string[]>();
  for (const placement of placements) {
    if (preambles.has(placement.targetFolder,)) continue;
    /**
     The sentence the target folder's own row gives, and nothing when no row holds the folder.
     */
    const sentence = group.rows
      .get(`${placement.crate}/${placement.targetFolder}`,)
      ?.what_it_holds;
    preambles.set(
      placement.targetFolder,
      sentence === undefined ? [] : [`//! ${sentence}`],
    );
  }
  return preambles;
}

/**
 The `mod` lines and `use` items one new index's text carries, each with the lines above it.

 The text's top doc is the run of `//!` lines it opens with, so the body begins at the first line that is no `//!` line,
 and its last empty line is the newline the text ends with.

 @param text - the new index's whole text

 @returns the body's lines, in the order the text writes them

 @example
 ```ts
 carriedLinesOf({ text }); // ['pub mod alpha;']
 ```
 */
export function carriedLinesOf({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The body's lines, in the order the text writes them.
   */
  const carried: string[] = [];
  /**
   Whether the walk has left the top doc, which ends at the first line that is no `//!` line.
   */
  let inTheBody = false;
  for (const line of text.split('\n',)) {
    if ((!inTheBody) && line.startsWith('//!',)) continue;
    inTheBody = true;
    carried.push(line,);
  }
  while (carried.at(-1,) === '') carried.pop();
  return carried;
}
