/**
 One old index's file list, each entry carried to the target folder of the file it names, and the module each file of the
 index is declared by.

 An entry names a file whose module the index's own `mod` lines declare, so the list is read after them: a file a
 `#[path]` attribute mounts carries its module's name from that attribute, and every other file carries its own name.
 */
import type {
  CarriedEntry,
  DeclaredModulePlacement,
  LineFinding,
  ParsedOldIndex,
} from './native-one-index-per-target-folder-parts.ts';
import { entryRenamed, } from './native-one-index-per-target-folder-renaming-a-carried-line.ts';
import { pathOfBlock, } from './native-one-index-per-target-folder-carrying-the-lines-of-the-body.ts';

/**
 The extension every Rust file's name ends with.
 */
const RUST_EXTENSION = '.rs';

//region Carrying the list's entries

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
