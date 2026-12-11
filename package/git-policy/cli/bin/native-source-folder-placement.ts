/**
 Where each file of one source folder goes, read from the placement data and the rows decided beside it.

 Round 7 of the crate split moves every source file of this crate into a target folder, and the placement of each file is
 data before any file moves (`doc/planning/cli-git-source-layout-target-tree.md`, section "How round 7 runs: one placement
 table and one mover"). The data lives in `doc/planning/cli-git-source-layout-groups.json` under `after_the_reformat`:
 its `placements` map holds one row for each module it knows, and its `folder_placement` map gives a source folder one
 target when all its files go to the same place. A file no row places is placed by the split rule, by the one-target rule
 for its folder, or by a row written into `layout-placement/decided/`
 (`package/git-policy/cli/layout-placement/README.md`, section "Where a file's placement comes from").

 A sidecar, a file whose name ends in `_tests.rs`, has no row: it follows its subject, and the tree names a subject in
 three places. A `#[path]` line of a file of the sidecar's own folder names it, which is how a module declares the controls
 beside it and how a file declares the modules it was split into; a plain `mod` line of the folder's own index names it,
 which is how a folder's index declares the controls of that folder; and the crate's manifest names it where the file is
 the root of a test target, which is no sidecar at all and takes a row of its own. A `#[path]` line is read before a `mod`
 line, and a sidecar whose name begins the name of a module of its folder follows that module when neither declares it. A
 `_tests.rs` file no place finds is refused, and so are two files whose `#[path]` lines each name one sidecar: the reading
 names both rather than picking one, and a `mod` line that stands only inside a body of the index declares a file of that
 body, which is refused with that reason.

 This module reads and decides; it writes nothing. `bin/native-source-folder-move.ts` is what moves the files and rewrites
 the paths that name them. The program crate's name and the crate's source root are handed in by the caller
 (`bin/native-source-layout.ts` reads them from the data, the libraries file and `Cargo.toml`), so no row is placed
 against a literal the data might stop spelling.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import { existsSync, } from 'node:fs';
import {
  readFile,
  readdir,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  relative,
} from 'node:path';

import {
  carriedEntriesOf,
  carriedItemsOf,
  moduleOfFileOf,
} from './native-one-index-per-target-folder-carrying-the-lines.ts';
import {
  type DeclaredModulePlacement,
  oneIndexPerTargetFolder,
} from './native-one-index-per-target-folder.ts';
import {
  type OldItem,
  type OldModItem,
} from './native-one-index-per-target-folder-parts.ts';
import {
  parseOldIndex,
  theTopDocWithoutTheList,
} from './native-one-index-per-target-folder-reading-an-old-index.ts';
import { pathValueIn as declaredPathValueIn, } from './native-one-index-per-target-folder-reading-the-lines.ts';
import { codeIn, } from './the-crate-split-rounds-left-byte-test-declarations.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';
import { underSourceRoot, } from './source-root-paths.ts';
import {
  keyOfStandingPath,
  levelOfDataPaths,
  standingTwiceUnder,
} from './the-crate-split-rounds-left-level-a-data-path-carries.ts';
import {
  linesOf,
  wordsOf,
} from './the-crate-split-rounds-left-lines.ts';
import { type TheGroupOfEachTargetFolder, } from './the-group-of-each-target-folder.ts';

/**
 The sidecars one chain of subjects may follow before the mover refuses it.

 A sidecar's subject is normally one file, and a chain of two is the longest this crate holds, so a longer chain is a
 circle or a file that names itself rather than a shape of a moved tree. The command that counts the split bounds the
 same walk at the same number (`MOST_SUBJECTS_IN_A_CHAIN` in `bin/the-crate-split-rounds-left-subjects-of-sidecars.ts`).
 */
const MOST_SUBJECTS_IN_A_CHAIN = 8;

/**
 One row of the planning data's `placements` map: the crate, the target folder and the new file name of one module.
 */
export interface PlacementRow {
  /** The plan's name for the crate the file goes to, and `cli` for the program. */
  readonly crate: string;
  /** The target folder, as a name under `src` for the program crate. */
  readonly folder: string;
  /** The new file name, without `.rs`. */
  readonly file: string;
}

/**
 One target a source folder's files go to, as the planning data's `folder_placement` map gives it.
 */
export interface FolderTarget {
  /** The target folder, with the crate's name in front of it, as in `cli/the_lock`. */
  readonly target: string;
  /** How many of the folder's files the row accounts for. */
  readonly files: number;
}

/**
 The folder one file of a walk stands in, and the targets the data gives that folder.
 */
export type TheFolderAFileStandsIn = {
  /**
   The folder's path under the crate's `src` folder.
   */
  readonly folder: string;
  /**
   The targets `folder_placement` names for that folder, each written `crate/folder`.
   */
  readonly targets: readonly FolderTarget[];
};

/**
 A caller's own order for a sidecar's subject, which a reading that knows a fact the move never asks hands over.

 The row a caller's order names for the subject, and nothing when that order places the subject nowhere: the mover's own
 rules then place it.
 */
export type TheCallersOrderForASubject = (subject: SourceFile,) => {
  /**
   The row the caller's order names for the subject, absent when that order places it nowhere.
   */
  readonly row?: PlacementRowAnswer;
};

/**
 Everything this module reads from the planning data.
 */
export interface PlacementData {
  /** The row for each module the data knows, keyed by module name. */
  readonly placements: ReadonlyMap<string, PlacementRow>;
  /** The targets each source folder has, keyed by the folder's path under `src/`, as in `lock`. */
  readonly folderPlacement: ReadonlyMap<string, readonly FolderTarget[]>;
  /** The folder's own job sentence, keyed by the crate and the target folder, as in `cli/the_zfs_kernel_gate`. */
  readonly newTargetFolders: ReadonlyMap<string, string>;
  /** The rows whose file the tree no longer holds, which the data records rather than places. */
  readonly rowsWhoseFileIsGone: readonly string[];
  /**
   The target folder each single item of a module is placed in, keyed as the data writes it, as in
   `index_writer_forward::CoordinatedForward`.

   A target of `(removed)` records an item a named code change takes away, so the row places nothing.
   */
  readonly itemPlacements: ReadonlyMap<string, string>;
}

/**
 One Rust source file of a source folder.
 */
export interface SourceFile {
  /** The file's path under `src/`, as in `lock/index_lock.rs`. */
  readonly path: string;
  /** The module name, which is the file name without `.rs`. */
  readonly module: string;
  /** The file's text, read once so the mover rewrites the same bytes it placed. */
  readonly text: string;
  /**
   Whether the file's name ends in `_tests.rs`.

   A test target's root ends in it too, and the manifest names it where it stands, so this fact alone does not say that a
   subject places the file (`isASidecarThatFollowsASubject` asks both).
   */
  readonly sidecar: boolean;
  /**
   Whether the crate's manifest names the file as a test target's root.

   A test target's root ends in `_tests.rs` like a sidecar and follows no subject: the manifest names where it stands, and
   the row a round of the placement data writes for it plans it.
   */
  readonly testTarget: boolean;
  /**
   The files whose `#[path]` lines name this file, by their paths under `src/`.

   One declaring file is what a sidecar follows. Two are a tree no reading can place: two siblings each name the one file,
   and the reading would have to pick one of them, which it refuses rather than guesses.
   */
  readonly declaredBy: readonly string[];
}

/**
 One file's placement: where it stands today, where it goes, and the rule of the data that put it there.
 */
export interface FilePlacement {
  /** The file's path under `src/`. */
  readonly source: string;
  /** Its module name today. */
  readonly module: string;
  /** Its path under `src/` after the move. */
  readonly target: string;
  /** The module name after the move, which differs from today's only where a row renames the file. */
  readonly targetModule: string;
  /** The target folder's name under `src`. */
  readonly targetFolder: string;
  /**
   The segments that name the file's folder after the move, as a `crate::` path writes them.

   A file of a group's folder takes the shelf's segment (`a_group::the_lock`), and a file of an entry or of the crate's
   root takes one (`the_lock`) or none. The source root is no part of it: no module path names `native`.
   */
  readonly modulePath: string;
  /**
   The shelf the file's target folder stands under, or nothing when the file stands in a folder of the source root itself.

   A group's shelf adds one segment to the module path (`crate::<shelf>::<folder>::<module>`), an entry adds none, and a
   file at the crate's root adds none either.
   */
  readonly shelf: string | undefined;
  /** The crate the file goes to, which this tool moves only while it is the program's own `cli`. */
  readonly crate: string;
  /** One sentence naming the rule that placed the file, for the dry run's own line. */
  readonly rule: string;
}

/**
 One file the data places nothing for, with the sentence that says what is wrong with it.
 */
export interface RefusedFile {
  /** The file's path under `src/`. */
  readonly source: string;
  /** The refusal, naming the file and what is wrong. */
  readonly message: string;
}

/**
 One index a folder's own index was split into, for one target folder that receives a module of it.

 A folder whose files go to several target folders holds one `mod.rs` and owes one index to each of them, and no one
 placement can name several targets. So the reading answers each new index here, with the whole text the splitting module
 gave, and the move writes it.
 */
export type SplitIndexPlacement = {
  /**
   The old index's path under `src/`, which the move removes.
   */
  readonly source: string;
  /**
   The target folder's name under `src`, as in `the_words_meant_for_this_wrapper`.
   */
  readonly targetFolder: string;
  /**
   The new index's path under `src/`, as in `the_words_meant_for_this_wrapper/mod.rs`.
   */
  readonly target: string;
  /**
   The segments that name the target folder as a `crate::` path writes them, as in `a_group::the_lock`.

   A path that named an item through the old index's re-exports takes these in the old folder's place.
   */
  readonly modulePath: string;
  /**
   The new index's whole text, as the splitting module answered it.
   */
  readonly text: string;
  /**
   Every `mod` line and `use` item the text carries, each with the lines above it, in the old body's order.
   */
  readonly carried: readonly string[];
  /**
   Every name the old index re-exported into this folder, an alias where the item renamed one.
   */
  readonly reexportedNames: readonly string[];
  /**
   The old index's `What:`/`Why:` paragraph, every line whole and unchanged, which no new index carries.

   The move appends it, under the old index's path, to the page that keeps the top docs the move replaced, so no sentence
   of an old index is lost.
   */
  readonly oldParagraph: string;
  /**
   The rest of the old top doc that no new index carries: the note some folders write after their list.
   */
  readonly oldNoteAfterTheList: string;
};

/**
 One old index a move retires, with the path it stood at and the whole top doc it held.

 A retired index carries no line into any target folder, so no new index holds its top doc: the paragraph, the note after
 its list and its pseudocode fence stand on the page of replaced top docs, under the path the index stood at.
 */
export interface RetiredIndexTopDoc {
  /** The index's path under the crate's `src/` before the move, as in `lock/mod.rs`, the spelling the page's other records take. */
  readonly source: string;
  /** The folder the index stood in, under `src/`, which each of its child folders' names follow. */
  readonly folder: string;
  /**
   The child folders its `mod` lines declared, each read as a folder of its own.

   The mover confirms against the tree that each of them left before it retires the index: a child folder that still stands
   would lose the module its parent's index declared.
   */
  readonly children: readonly string[];
  /** Its paragraph, note and pseudocode fence, each whole, one blank line between any two. */
  readonly topDoc: string;
}

/**
 What placing one source folder's files answered.
 */
export interface PlacementAnswer {
  /** Every file of the folder that a row or a rule places, in the order the walk listed them. */
  readonly placements: readonly FilePlacement[];
  /** Every file of the folder that nothing places. */
  readonly refused: readonly RefusedFile[];
  /** The target folders the placed files go to, in code unit order. */
  readonly targetFolders: readonly string[];
  /**
   Each index the folder's own index was split into, in code unit order by target folder, and nothing when the folder
   holds no index or its index goes to one target folder as a file of its own.
   */
  readonly splitIndexes: readonly SplitIndexPlacement[];
  /** Every old index a split replaced, whose removal the move stages beside its writes. */
  readonly removedIndexes: readonly string[];
  /**
   Each old index a move retires without carrying a line of it into any target folder, with the path it stood at.

   No new index holds such an index's paragraph, note or pseudocode fence, so the move keeps them on the page of replaced
   top docs rather than lose a sentence of the old index, and the path is what the page's record names the index by.
   */
  readonly retiredIndexTopDocs: readonly RetiredIndexTopDoc[];
  /**
   Every target folder a split reported without refusing the folder, in the module's own words.

   A target folder whose sentence no record holds refuses the folder, and its sentence stands in `refused` instead.
   */
  readonly reportedTargetFolders: readonly string[];
}

/**
 What the planning data itself could not answer, which no retry of a later step mends.
 */
export class PlacementDataError extends Error {
  /**
   Names the data file and the shape of it that this reading did not find.

   @param message - what is wrong with the data file
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'PlacementDataError';
  }
}

/**
 The module name of a Rust file, which is its file name without the extension.

 @param file - the file's path, with or without folders in front of it

 @returns the module name the file declares

 @example
 ```ts
 moduleOfFile({ file: 'src/lock/index_lock.rs' }); // 'index_lock'
 ```
 */
export function moduleOfFile({ file, }: {
  readonly file: string;
},): string {
  return basename(
    file,
    '.rs',
  );
}

/**
 Whether a file is a sidecar, which follows its subject rather than a row of its own.

 A sidecar's name ends in `_tests.rs`, the one rule `layout-placement/README.md` gives for it.

 @param file - the file's path

 @returns whether the file ends in `_tests.rs`

 @example
 ```ts
 isSidecar({ file: 'waiting_your_turn_to_change_git_files/gathering_the_evidence_about_a_foreign_index_lock/index_lock_evidence_tests.rs' }); // true
 ```
 */
export function isSidecar({ file, }: {
  readonly file: string;
},): boolean {
  return file.endsWith('_tests.rs',);
}

/**
 Whether a module is the index of its folder, which every Rust folder names `mod`.

 @param module - a module name

 @returns whether the module is the folder's index

 @example
 ```ts
 isIndex({ module: 'mod' }); // true
 ```
 */
export function isIndex({ module, }: {
  readonly module: string;
},): boolean {
  return module === 'mod';
}

/**
 The crate and target a `folder_placement` entry names, split at its one slash.

 @param target - the entry's target, as in `cli/the_lock`

 @returns the crate's name and the target folder

 @throws PlacementDataError when the entry does not name a crate and a folder

 @example
 ```ts
 folderNamed({ target: 'cli/the_lock' }); // { crate: 'cli', folder: 'the_lock' }
 ```
 */
function folderNamed({ target, }: {
  readonly target: string;
},): {
  readonly crate: string;
  readonly folder: string;
} {
  const slash: number = target.indexOf('/',);
  if (slash <= 0 || slash === target.length - 1) {
    throw new PlacementDataError(
      `The planning data's target '${target}' is not '<crate>/<folder>'.`,
    );
  }
  return {
    crate: target.slice(
      0,
      slash,
    ),
    folder: target.slice(slash + 1,),
  };
}

/**
 Whether a value is the three strings a placement row holds.

 @param value - the value read from the data file

 @returns whether the value is one row

 @example
 ```ts
 isPlacementRow(['cli', 'the_lock', 'the_lock']); // true
 ```
 */
function isPlacementRow(value: unknown,): value is readonly [string, string, string,] {
  return Array.isArray(value,)
    && value.length === 3
    && value.every(function isText(part: unknown): boolean {
      return typeof part === 'string';
    },);
}

/**
 Whether a value is one folder's list of targets.

 @param value - the value read from the data file

 @returns whether the value is a list of `{ target, files }` records

 @example
 ```ts
 isFolderTargets([{ target: 'cli/the_lock', files: 2 }]); // true
 ```
 */
function isFolderTargets(value: unknown,): value is readonly { readonly target: string; readonly files: number; }[] {
  return Array.isArray(value,)
    && value.every(function isTarget(entry: unknown): boolean {
      return typeof entry === 'object'
        && entry !== null
        && typeof (entry as { readonly target?: unknown; }).target === 'string'
        && typeof (entry as { readonly files?: unknown; }).files === 'number';
    },);
}

/**
 Reads the planning data's `after_the_reformat` section.

 @param path - the data file, which is `doc/planning/cli-git-source-layout-groups.json`

 @returns the rows, the folder targets, the folders' job sentences and the rows whose file is gone

 @throws PlacementDataError when the file cannot be read, is not JSON, or lacks a section this reading needs

 @example
 ```ts
 const data = await readPlacementData({ path: 'doc/planning/cli-git-source-layout-groups.json' });
 ```
 */
export async function readPlacementData({ path, }: {
  readonly path: string;
},): Promise<PlacementData> {
  const text: string = await readFile(
    path,
    'utf8',
  );
  const parsed: unknown = JSON.parse(text,);
  const after: unknown = (parsed as { readonly after_the_reformat?: unknown; }).after_the_reformat;
  if (typeof after !== 'object' || after === null) {
    throw new PlacementDataError(`The planning data '${path}' holds no 'after_the_reformat' section.`,);
  }
  const placements: unknown = (after as { readonly placements?: unknown; }).placements;
  const folderPlacement: unknown = (after as { readonly folder_placement?: unknown; }).folder_placement;
  const newTargetFolders: unknown = (after as { readonly new_target_folders?: unknown; }).new_target_folders;
  const goneRows: unknown = (after as { readonly rows_whose_file_is_gone?: unknown; }).rows_whose_file_is_gone;
  /**
   The single items the data places, each keyed `<module>::<item>`, which sit beside the `after_the_reformat` section.
   */
  const items: unknown = (parsed as { readonly items?: unknown; }).items;
  if (typeof placements !== 'object' || placements === null) {
    throw new PlacementDataError(`The planning data '${path}' holds no 'placements' map.`,);
  }
  /**
   The rows, each read as the three strings the data writes.
   */
  const rows: Map<string, PlacementRow> = new Map();
  for (const [module, value] of Object.entries(placements,)) {
    if (!isPlacementRow(value,)) {
      throw new PlacementDataError(
        `The planning data's row for '${module}' is not [crate, folder, file].`,
      );
    }
    rows.set(
      module,
      {
        crate: value[0],
        folder: value[1],
        file: value[2],
      },
    );
  }
  /**
   The targets of each source folder, read as the data writes them.
   */
  const folders: Map<string, readonly FolderTarget[]> = new Map();
  if (typeof folderPlacement !== 'object' || folderPlacement === null) {
    throw new PlacementDataError(`The planning data '${path}' holds no 'folder_placement' map.`,);
  }
  for (const [folder, value] of Object.entries(folderPlacement,)) {
    if (!isFolderTargets(value,)) {
      throw new PlacementDataError(
        `The planning data's folder row for '${folder}' is not a list of targets.`,
      );
    }
    folders.set(
      folder,
      value.map(function one(target): FolderTarget {
        return {
          target: target.target,
          files: target.files,
        };
      },),
    );
  }
  /**
   The job sentence of each target folder, which the rows of the target tree also carry.
   */
  const sentences: Map<string, string> = new Map();
  if (typeof newTargetFolders === 'object' && newTargetFolders !== null) {
    for (const [name, value] of Object.entries(newTargetFolders,)) {
      if (typeof value === 'string') sentences.set(name, value,);
    }
  }
  /**
   The target folder of each single item, keyed as the data writes the row.
   */
  const itemTargets: Map<string, string> = new Map();
  if (typeof items === 'object' && items !== null) {
    for (const [key, value] of Object.entries(items,)) {
      if (typeof value !== 'string') {
        throw new PlacementDataError(`The planning data's row for the item '${key}' is not a target folder's name.`,);
      }
      itemTargets.set(key, value,);
    }
  }
  return {
    placements: rows,
    folderPlacement: folders,
    newTargetFolders: sentences,
    rowsWhoseFileIsGone: Array.isArray(goneRows,)
      ? goneRows.filter(function isText(name: unknown): name is string {
        return typeof name === 'string';
      },)
      : [],
    itemPlacements: itemTargets,
  };
}

/**
 Reads the decided rows of one source folder, which is the file of rows the rounds that change no Rust write.

 @param path - the folder of rows, which is `layout-placement/decided`

 @param folder - the source folder's path under `src/`, as in `lock`

 @returns the row of each source file the data decides, keyed by the file's path under `src/`

 @throws PlacementDataError when a row does not hold the four strings a decided row owes

 @example
 ```ts
 const rows = await readDecidedRows({ path: 'layout-placement/decided', folder: 'lock' });
 ```
 */
export async function readDecidedRows({ path, folder, }: {
  readonly path: string;
  readonly folder: string;
},): Promise<ReadonlyMap<string, PlacementRow>> {
  const name: string = `${folder.split('/').join('__',)}.json`;
  /**
   The rows of this folder, or none when no round has written them yet.
   */
  let text: string;
  try {
    text = await readFile(
      join(
        path,
        name,
      ),
      'utf8',
    );
  }
  catch (error) {
    if ((error as { readonly code?: unknown; }).code === 'ENOENT') return new Map();
    throw error;
  }
  const parsed: unknown = JSON.parse(text,);
  if (typeof parsed !== 'object' || parsed === null || Array.isArray(parsed,)) {
    throw new PlacementDataError(`The decided rows '${join(path, name,)}' are not one JSON object.`,);
  }
  /**
   The decided row of each source file.
   */
  const rows: Map<string, PlacementRow> = new Map();
  for (const [source, value] of Object.entries(parsed,)) {
    const row: unknown = value;
    if (typeof row !== 'object' || row === null
      || typeof (row as { readonly crate?: unknown; }).crate !== 'string'
      || typeof (row as { readonly folder?: unknown; }).folder !== 'string'
      || typeof (row as { readonly file?: unknown; }).file !== 'string'
      || typeof (row as { readonly why?: unknown; }).why !== 'string') {
      throw new PlacementDataError(
        `The decided row for '${source}' in '${join(path, name,)}' is not { crate, folder, file, why }.`,
      );
    }
    rows.set(
      source,
      {
        crate: (row as { readonly crate: string; }).crate,
        folder: (row as { readonly folder: string; }).folder,
        file: (row as { readonly file: string; }).file,
      },
    );
  }
  return rows;
}

/**
 Every decided row of the tree, read from every file of the decided folder.

 A move of a folder that already stands where its rows sent it reads a row whose key is the path the file came from, which
 is a file of the folder the row was written for, not of the folder the file stands in now. So the mover reads them all,
 and `decidedRowOf` matches a file against a row's key and against the target the row gives.

 @param path - the folder of rows, which is `layout-placement/decided`

 @returns the row of each source file every one of those files decides, keyed by the file's path under `src/`

 @throws PlacementDataError when a row does not hold the four strings a decided row owes

 @example
 ```ts
 const rows = await readEveryDecidedRow({ path: 'layout-placement/decided' });
 ```
 */
export async function readEveryDecidedRow({ path, }: {
  readonly path: string;
},): Promise<ReadonlyMap<string, PlacementRow>> {
  /**
   The names the decided folder holds, or nothing when no round has written a row at all.
   */
  let names: readonly string[];
  try {
    names = await readdir(path,);
  }
  catch (error) {
    if ((error as { readonly code?: unknown; }).code === 'ENOENT') return new Map();
    throw error;
  }
  /**
   Every row, by the source file it decides.
   */
  const rows: Map<string, PlacementRow> = new Map();
  for (const name of names.filter(function isRows(file): boolean {
    return file.endsWith('.json',);
  },).toSorted()) {
    const folder: string = name.slice(
      0,
      -'.json'.length,
    ).split('__',).join('/',);
    for (const [source, row] of await readDecidedRows({
      path,
      folder,
    },)) rows.set(source, row,);
  }
  return rows;
}

/**
 The module name one line of an index file declares, when the line is a `mod` declaration.

 A declaration ends with `;`, so a `mod` block (`mod a { ... }`) declares a module of the file itself and no file of the
 folder beside it. A line that is a comment is skipped, because the plan and this package's docs quote the declaration in
 prose.

 @param line - one line of the index file's text, without its indentation

 @returns the name its `mod` word declares, and an object with no `name` when the line declares no module

 @example
 ```ts
 moduleNameOf({ line: 'pub(crate) mod a_control_tests;' }); // { name: 'a_control_tests' }
 ```
 */
function moduleNameOf({ line, }: {
  readonly line: string;
},): { readonly name?: string } {
  if (!line.endsWith(';',)) return {};
  /**
   The names the line spells, of which `mod` stands second to last in a declaration.
   */
  const words: readonly string[] = wordsOf({ line, },);
  if (words.at(-2,) !== 'mod') return {};
  /**
   The module's own name, which the last name the line spells is.
   */
  const name: unknown = words.at(-1,);
  if ((typeof name) !== 'string') return {};
  return { name, };
}

/**
 The module names one index file's text names beside it, and the ones it names only inside a body.

 Only an index file's `mod` line names a file of its own folder: a `mod` line of any other file names a file of the folder
 below it, which is no sidecar of that file. The text is read with `codeIn`, which the package already has for it, so a
 `mod` line a comment or a text literal holds names nothing: the plan and this package's docs quote the declaration in
 prose. A `mod` line inside a body the index's own text opens, as `mod tests { ... }` does, names a file of that body and
 never a file beside the index, so it is counted apart and refused with that reason. Only the lines at the index's own
 level, where no brace is open, declare a file beside it.

 @param text - the index file's whole text

 @returns the names its `mod` lines declare beside it, and the names only a body of its own text declares

 @example
 ```ts
 const { declared } = modLinesOfAnIndex({ text: '#[cfg(test)]\nmod a_control_tests;\n' }); // new Set(['a_control_tests'])
 ```
 */
function modLinesOfAnIndex({ text, }: {
  readonly text: string;
},): {
  readonly declared: ReadonlySet<string>;
  readonly insideABody: ReadonlySet<string>;
} {
  /**
   The names declared beside the index.
   */
  const declared = new Set<string>();
  /**
   The names only a body of the index's own text declares.
   */
  const insideABody = new Set<string>();
  /**
   The index's code, one line at a time, which leaves every comment and every text literal out.
   */
  const lines: readonly string[] = linesOf({ text: codeIn({ text, },), },);
  lines.reduce(
    function readAtItsLevel(
      bracesOpen: number,
      line: string,
    ): number {
      /**
       The line without its indentation, which is how a declaration is read here.
       */
      const trimmed: string = line.trim();
      /**
       The module's own name, when the line declares one.
       */
      const { name, } = moduleNameOf({ line: trimmed, },);
      if (name !== undefined) {
        if (bracesOpen === 0) declared.add(name,);
        else insideABody.add(name,);
      }
      return bracesOpen + bracesOpenedLessClosedBy({ line: trimmed, },);
    },
    0,
  );
  return {
    declared,
    insideABody,
  };
}

/**
 How many more `{` than `}` one line of an index file holds, which the reading of its bodies counts.

 @param line - one line of the index file's code, without its indentation

 @returns the braces the line opens less the braces it closes

 @example
 ```ts
 bracesOpenedLessClosedBy({ line: 'mod tests {' }); // 1
 ```
 */
function bracesOpenedLessClosedBy({ line, }: {
  readonly line: string;
},): number {
  /**
   The runs the line's opening braces cut it into, one more than its opening braces.
   */
  const atOpeningBraces: readonly string[] = line.split('{',);
  /**
   The runs the line's closing braces cut it into, one more than its closing braces.
   */
  const atClosingBraces: readonly string[] = line.split('}',);
  return atOpeningBraces.length - atClosingBraces.length;
}

/**
 A text one line of a manifest assigns to a key, read the way `Cargo.toml` writes it.

 @param line - one line of the manifest, without its indentation

 @param key - the key the line assigns

 @returns the text between the line's quotes, and an object with no `text` when the line assigns no such key

 @example
 ```ts
 pathValueIn({ line: 'path = "src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_tests.rs"', key: 'path' }); // { text: 'src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_tests.rs' }
 ```
 */
function pathValueIn({
  line,
  key,
}: {
  readonly line: string;
  readonly key: string;
},): { readonly text?: string } {
  if (!(line.startsWith(`${key} `,) || line.startsWith(`${key}=`,))) return {};
  /**
   What follows the key, with the spaces before its `=` taken off.
   */
  const after: string = line.slice(key.length,)
    .trimStart();
  if (!after.startsWith('=',)) return {};
  /**
   The value's text, which begins at the quote the `=` is followed by.
   */
  const written: string = after.slice(1,)
    .trimStart();
  if (!written.startsWith('"',)) return {};
  /**
   Where the value's closing quote stands.
   */
  const close: number = written.indexOf(
    '"',
    1,
  );
  if (close === (-1)) return {};
  return { text: written.slice(
    1,
    close,
  ), };
}

/**
 The crate's manifest, which names the root of each test target the crate builds.

 @param crateRoot - the crate's root, whose `Cargo.toml` is read

 @returns the manifest's whole text, and the empty text when the crate holds no manifest, which is a fixture with no target of its own

 @throws Error when the crate's manifest cannot be read and the file is there

 @example
 ```ts
 const text = await theCratesManifest({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
async function theCratesManifest({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<string> {
  try {
    return await readFile(
      join(
        crateRoot,
        'Cargo.toml',
      ),
      'utf8',
    );
  }
  catch (error) {
    if (!Error.isError(error,)) throw error;
    if (!('code' in error)) throw error;
    if (error.code !== 'ENOENT') throw error;
    return '';
  }
}

/**
 The test target roots the crate's manifest names, as their paths under the crate's `src` folder.

 A `[[test]]` section names the file its target's tests stand in with a `path`, written from the crate's root, so the
 `src/` that path begins with comes off and the rest is the path the file has here. The manifest is the one place a test
 target's root is named, and no `#[path]` line and no `mod` line declares one, so this reading is what keeps such a file
 from being refused for want of a subject.

 @param crateRoot - the crate's root, whose `Cargo.toml` is read

 @returns the path under `src/` of each test target's root

 @example
 ```ts
 const targets = await testTargetRootsOf({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
async function testTargetRootsOf({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<ReadonlySet<string>> {
  /**
   The manifest's whole text, which holds no test target when the crate holds no manifest.
   */
  const text: string = await theCratesManifest({ crateRoot, },);
  /**
   The test target paths found so far, each a path under `src/`.
   */
  const targets = new Set<string>();
  /**
   Whether the lines being read stand in a `[[test]]` section, which is where a target's root is named.
   */
  let inATestSection = false;
  for (const line of linesOf({ text, },)) {
    /**
     The line without its indentation, which is how a section header and a key are read here.
     */
    const trimmed: string = line.trim();
    if (trimmed.startsWith('[',)) {
      inATestSection = trimmed === '[[test]]';
      continue;
    }
    if (!inATestSection) continue;
    /**
     The path this line assigns, and none when the line assigns no path.
     */
    const { text: named, } = pathValueIn({
      line: trimmed,
      key: 'path',
    },);
    if (named === undefined) continue;
    if (!named.startsWith('src/',)) continue;
    targets.add(named.slice('src/'.length,),);
  }
  return targets;
}

/**
 Reads the files of one source folder, each with its text, the `#[path]` declarations of the whole source tree, and the
 test target roots the crate's manifest names.

 The walk is `sourceTreeFiles`, which enters each folder once and never descends a link, so a folder whose `uses/` links
 point back into the tree is read once per file rather than once per chain of links above it. The manifest is read once
 here beside the `#[path]` declarations, because both name a subject a file of the folder follows and neither changes
 between two files of one folder.

 @param crateRoot - the crate's root

 @param folder - the source folder's path under `src/`

 @returns the folder's Rust files, the source file each sidecar name is declared by, and each file's own test target fact

 @throws Error when a folder of the tree cannot be read

 @example
 ```ts
 const read = await readSourceFiles({ crateRoot: '/repo/package/git-policy/cli', folder: 'lock' });
 ```
 */
export async function readSourceFiles({ crateRoot, folder, }: {
  readonly crateRoot: string;
  readonly folder: string;
},): Promise<{
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
}> {
  const folderPath: string = join(
    crateRoot,
    'src',
    folder,
  );
  /**
   The folder's files, or a refusal naming the folder when the crate holds none of that name.
   */
  let paths: readonly string[];
  try {
    paths = await sourceTreeFiles({ root: folderPath, },);
  }
  catch (error) {
    if ((error as { readonly code?: unknown; }).code !== 'ENOENT') throw error;
    throw new PlacementDataError(`the source folder '${folder}' is not in this crate: '${folderPath}' holds nothing`,);
  }
  /**
   The test target roots the crate's manifest names, which stand at a path under `src/` like every other source file.
   */
  const testTargets: ReadonlySet<string> = await testTargetRootsOf({ crateRoot, },);
  /**
   Every file whose `#[path]` line names each name, read once beside the manifest: a sidecar follows one declarer, and two
   declarers are refused rather than picked between.
   */
  const declarers: ReadonlyMap<string, readonly string[]> = await readPathDeclarations({ crateRoot, },);
  /**
   The folder's own Rust files, in the walk's order, each by its path under the folder it stands in, so a folder that
   holds folders of its own places each file by the name it stands under and not by a flattened one.
   */
  const files: SourceFile[] = [];
  for (const path of paths) {
    if (!path.endsWith('.rs',)) continue;
    /**
     The file's path below the source folder, which the path under `src/` is built from.
     */
    const belowTheFolder: string = relative(
      folderPath,
      path,
    );
    /**
     The file's path under `src/`, which is the path a decided row and the manifest's own path are keyed by.
     */
    const underSource: string = `${folder}/${belowTheFolder}`;
    files.push({
      path: underSource,
      module: moduleOfFile({ file: path, },),
      text: await readFile(
        path,
        'utf8',
      ),
      sidecar: isSidecar({ file: path, },),
      testTarget: testTargets.has(underSource,),
      declaredBy: declarers.get(`${moduleOfFile({ file: path, },)}.rs`,)
        ?? [],
    },);
  }
  return {
    files,
    declarations: theLastDeclarerOfEachName({ declarers, },),
  };
}

/**
 Every `#[path]` line of the crate's sources, as the name it declares to every file that declares it.

 A sidecar's subject is the file whose `#[path]` line names it, and a name-only rule would miss the sidecars whose names do
 not begin with their subject's. One name may be declared by more than one file, and the reading keeps every declarer in the
 order the walk gives them, so a caller can refuse two of them by name instead of picking one.

 @param crateRoot - the crate's root, whose `src/` is walked once

 @returns the declaring files' paths for each declared name, in the walk's order

 @example
 ```ts
 const declarers = await readPathDeclarations({ crateRoot: '/repo/package/git-policy/cli' });
 ```
 */
export async function readPathDeclarations({ crateRoot, }: {
  readonly crateRoot: string;
},): Promise<ReadonlyMap<string, readonly string[]>> {
  const allPaths: readonly string[] = await sourceTreeFiles({
    root: join(
      crateRoot,
      'src',
    ),
  },);
  /**
   The sources, which are the files this reading asks for a `#[path]` line.
   */
  const sources: readonly string[] = allPaths.filter(function isRust(path): boolean {
    return path.endsWith('.rs',);
  },);
  /**
   Each source's text, read together so one instruction waits on the kernel once rather than once per file.
   */
  const texts: readonly string[] = await Promise.all(sources.map(async function textOf(path): Promise<string> {
    return await readFile(
      path,
      'utf8',
    );
  },),);
  return pathDeclarationsIn({
    files: sources.map(function oneSource(path, at): { readonly path: string; readonly text: string; } {
      return {
        path: relative(
          join(
            crateRoot,
            'src',
          ),
          path,
        ),
        text: texts[at] ?? '',
      };
    },),
  },);
}

/**
 Every `#[path]` line of the texts a walk has already read, as the name it declares to every file that declares it.

 The reading of a declaration is text alone, so a caller that holds the crate's sources reads the declarations from them
 rather than reading every file a second time, and one parser serves both.

 @param files - each source's path, which a declarer is named by, and its whole text

 @returns the declaring files' paths for each declared name, in the order the walk gives them

 @example
 ```ts
 const declarers = pathDeclarationsIn({ files: [{ path: 'lock/a.rs', text: '#[path = "a_tests.rs"]' }] });
 ```
 */
export function pathDeclarationsIn({ files, }: {
  readonly files: readonly { readonly path: string; readonly text: string; }[];
},): ReadonlyMap<string, readonly string[]> {
  /**
   The declaring files' paths for each declared name, which every `#[path]` line of the texts gives.
   */
  const declarers = new Map<string, string[]>();
  for (const file of files) {
    for (const name of pathNamesIn({ text: file.text, },)) {
      /**
       The declaring files already read of that name.
       */
      const held: string[] = declarers.get(name,)
        ?? [];
      held.push(file.path,);
      declarers.set(
        name,
        held,
      );
    }
  }
  return declarers;
}

/**
 Every name a text's `#[path = "..."]` lines give, in the order the text writes them.

 The attribute is read as the pieces it is written with - its own name, a quote, the name, a quote and the bracket that
 closes it - so no regular expression stands here and the reading finds exactly the strings the attribute writes.

 @param text - one source's whole text

 @returns the name of each `#[path]` line, in the order the text writes them

 @example
 ```ts
 const names = pathNamesIn({ text: '#[path = "a_tests.rs"]' }); // ['a_tests.rs']
 ```
 */
function pathNamesIn({ text, }: {
  readonly text: string;
},): readonly string[] {
  /**
   The words the attribute opens with, which no other line of a Rust source writes.
   */
  const opens = '#[path = "';
  /**
   The names found so far.
   */
  const names: string[] = [];
  /**
   Where the last name was found, and where the search for the next one begins.
   */
  const found = { at: text.indexOf(opens,), };
  while (found.at !== (-1)) {
    /**
     Where the name begins, and where its quote closes it.
     */
    const from = found.at + opens.length;
    const closes = text.indexOf(
      '"',
      from,
    );
    if ((closes !== (-1)) && (text.charAt(closes + 1,) === ']') && (closes > from)) {
      names.push(text.slice(
        from,
        closes,
      ),);
    }
    found.at = text.indexOf(
      opens,
      from,
    );
  }
  return names;
}

/**
 The one declaring file of each name a `#[path]` line gives, as the map a sidecar's subject is read from.

 A name two files declare keeps the later one, as the tree's walk gives them, which is what this reading answered before it
 counted the declarers of every name: a caller that reads a sidecar's subject alone keeps that answer, and the reading that
 refuses two declarers reads them from the file's own `declaredBy`.

 @param declarers - every file whose `#[path]` line names each name, in the tree's walk order

 @returns the declaring file of each name, and the empty text for a name no file holds

 @example
 ```ts
 const declarations = theLastDeclarerOfEachName({ declarers: new Map([['a_tests.rs', ['lock/a.rs']]]) });
 ```
 */
export function theLastDeclarerOfEachName({ declarers, }: {
  readonly declarers: ReadonlyMap<string, readonly string[]>;
},): ReadonlyMap<string, string> {
  /**
   The declaring file of each name.
   */
  const declarations = new Map<string, string>();
  for (const [name, declaring] of declarers) {
    declarations.set(
      name,
      declaring.at(-1,) ?? '',
    );
  }
  return declarations;
}

/**
 The module a sidecar follows, and how the reading found it.

 The tree names a subject in three places, and they are read in the order the command that counts the split reads them
 (`bin/the-crate-split-rounds-left-subjects-of-sidecars.ts`, whose `subjectsOfSidecars` reads the same three): a `#[path]`
 line of a file of the sidecar's own folder, then a `mod` line of that folder's index, and then the sidecar's own name.
 The name is the last reading because a `#[path]` line or a `mod` line names the subject whatever the sidecar is called.

 @param options - the sidecar, the files of its folder and the `#[path]` declarations of the tree

 @returns the subject module's name and how it was found, the sentence that refuses the sidecar, or nothing when nothing
 declares it

 @example
 ```ts
 subjectOf({ sidecar: { module: 'underlay_entry_immutable_guest_tests', path: 'a/underlay_entry_immutable_guest_tests.rs' }, files, declarations });
 ```
 */
function subjectOf({ sidecar, files, declarations, }: {
  readonly sidecar: SourceFile;
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
},): {
  readonly module: string;
  readonly how: string;
} | { readonly refusal: string; } | undefined {
  /**
   The files whose `#[path]` lines declare this sidecar, which two siblings each naming it make two.
   */
  const declaring: readonly string[] = sidecar.declaredBy;
  if (declaring.length > 1) {
    return {
      refusal: `'${sidecar.path}' is declared by more than one file's \`#[path]\` line (${declaring.join(', ')}), so the reading cannot say which of them it follows`,
    };
  }
  /**
   The one file whose `#[path]` line declares this sidecar, which is its subject whatever it is named: a value that names
   a file of another folder writes the walk to it (`../landing/<name>_tests.rs`), so the value's last segment is read too.
   */
  const declared = declarations.get(`${sidecar.module}.rs`,)
    ?? [...declarations,].find(function namesIt([name]): boolean {
      return name.endsWith(`/${sidecar.module}.rs`,);
    },)?.[1];
  if (declared !== undefined) {
    return {
      module: moduleOfFile({ file: declared, },),
      how: `its \`#[path]\` line in ${declared}`,
    };
  }
  /**
   The sentence a `mod` line of the sidecar's folder index gives, when that index declares the sidecar beside it.
   */
  const byTheIndex = theIndexThatDeclaresIt({
    files,
    sidecar,
  },);
  if (byTheIndex !== undefined) return byTheIndex;
  /**
   The sidecar's own module name, which the name rule compares with the name of each module of its folder.
   */
  const own: string = sidecar.module;
  /**
   The modules of the folder whose names this sidecar begins, which the name rule reads.
   */
  const beginnings: readonly SourceFile[] = files
    .filter(function isPrefix(candidate): boolean {
      if (candidate.sidecar) return false;
      return own.startsWith(`${candidate.module}_`,);
    },);
  /**
   The longest of them, which is the module the name rule follows.
   */
  const longest: readonly SourceFile[] = beginnings
    .toSorted(function longestFirst(left, right): number {
      return right.module.length - left.module.length;
    },);
  /**
   The module itself, and none when the folder holds no module whose name this sidecar begins.
   */
  const [named,] = longest;
  if (named !== undefined) {
    return {
      module: named.module,
      how: `its name, which begins with ${named.module}`,
    };
  }
  /**
   The refusal for a sidecar whose only `mod` line stands inside a body of its folder's index, and nothing otherwise.
   */
  const fromABody = theBodyOfTheIndexThatNamesIt({
    files,
    sidecar,
  },);
  if (fromABody !== undefined) return fromABody;
  return undefined;
}

/**
 The sentence that follows one sidecar's folder index, when a `mod` line at the index's own level declares the sidecar.

 Only an index file's `mod` line names a file of its own folder, and only one that stands at the index's own level declares
 a file beside it: one inside a body the index's own text opens names a file of that body, which
 `theBodyOfTheIndexThatNamesIt` answers with its own refusal.

 @param files - the files of the sidecar's folder

 @param sidecar - the sidecar, whose folder's index is read

 @returns the subject module and how the reading found it, and nothing when no index's own line declares the sidecar

 @example
 ```ts
 const byTheIndex = theIndexThatDeclaresIt({ files, sidecar });
 ```
 */
function theIndexThatDeclaresIt({
  files,
  sidecar,
}: {
  readonly files: readonly SourceFile[];
  readonly sidecar: SourceFile;
},): { readonly module: string; readonly how: string; } | undefined {
  /**
   The index of the sidecar's own folder, and none when the folder holds no index.
   */
  const index = theIndexOfTheFolder({
    files,
    sidecar,
  },);
  if (index === undefined) return undefined;
  /**
   The names that index declares beside it.
   */
  const { declared, } = modLinesOfAnIndex({ text: index.text, },);
  if (!declared.has(sidecar.module,)) return undefined;
  return {
    module: index.module,
    how: `its \`mod\` line in ${index.path}`,
  };
}

/**
 The refusal for one sidecar, when the only line of its folder's index that names it stands inside a body of that index.

 @param files - the files of the sidecar's folder

 @param sidecar - the sidecar, whose folder's index is read

 @returns the refusal naming the sidecar, the index and the body, and nothing when no body of the index names it

 @example
 ```ts
 const fromABody = theBodyOfTheIndexThatNamesIt({ files, sidecar });
 ```
 */
function theBodyOfTheIndexThatNamesIt({
  files,
  sidecar,
}: {
  readonly files: readonly SourceFile[];
  readonly sidecar: SourceFile;
},): { readonly refusal: string; } | undefined {
  /**
   The index of the sidecar's own folder, and none when the folder holds no index.
   */
  const index = theIndexOfTheFolder({
    files,
    sidecar,
  },);
  if (index === undefined) return undefined;
  /**
   The names only a body of that index's text declares.
   */
  const { insideABody, } = modLinesOfAnIndex({ text: index.text, },);
  if (!insideABody.has(sidecar.module,)) return undefined;
  return {
    refusal: `'${sidecar.path}' is named by a \`mod\` line that stands inside a body of ${index.path}, which declares a file of that body and no file of the folder beside the index, so no line declares its subject`,
  };
}

/**
 The index of one sidecar's own folder, and nothing when the folder holds none.

 @param files - the files of the sidecar's folder

 @param sidecar - the sidecar, whose folder's index is looked for

 @returns the folder's index file, whose own name is `mod`

 @example
 ```ts
 const index = theIndexOfTheFolder({ files, sidecar });
 ```
 */
function theIndexOfTheFolder({
  files,
  sidecar,
}: {
  readonly files: readonly SourceFile[];
  readonly sidecar: SourceFile;
},): SourceFile | undefined {
  return files.find(function isTheIndexOfThatFolder(candidate): boolean {
    if (!isIndex({ module: candidate.module, },)) return false;
    return dirname(candidate.path,) === dirname(sidecar.path,);
  },);
}

/**
 The call's refusal sentence for a file nothing places.

 @param source - the file's path under `src/`

 @returns the sentence the mover prints and refuses on

 @example
 ```ts
 refusalSentence({ source: 'lock/unknown.rs' });
 ```
 */
function refusalSentence({ source, }: {
  readonly source: string;
},): string {
  return `'${source}' has no placement: no row of the planning data, no module of its folder whose name it begins, no one target for its folder, and no row in layout-placement/decided/`;
}

/**
 Places every file of one source folder by the data and the rules, in the order the README gives them.

 The order is the one `layout-placement/README.md` writes: a row of the data, then the rule for a module split from a
 placed one (the longest module name the file begins, on an underscore boundary), then the one target of the folder the
 file stands in, then a row of `layout-placement/decided/`. A sidecar follows its subject, found from its `#[path]` line or
 from its name, and a folder's own index goes to the folder's one target, or is split into one index for each target folder
 its declared modules go to.

 The folder's files are placed in two passes, because an index may stand before the files it declares and reads the
 placement of each: the first places every file but the index, and the second answers each file in the walk's order.

 @param options - the data, the decided rows, the folder's files, the declarations, the folder's path under `src/`,
 the program crate's name and the crate's source root

 @returns each placed file with its target path and its rule, each file nothing places with its refusal, and each index
 the folder's own index was split into

 @example
 ```ts
 const answer = placeSourceFiles({ data, decided, folder: 'lock', files, declarations, programCrate: 'cli', sourceFolder: 'native' });
 ```
 */
export function placeSourceFiles({ data, decided, folder, files, declarations, group, programCrate, sourceFolder, }: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
},): PlacementAnswer {
  /**
   The placement of each file but the folder's own index, keyed by the file's path under `src/`, or the sentence that
   refuses it.
   */
  const placed: ReadonlyMap<string, FilePlacement | string> = new Map(files
    .filter(function isNoIndex(file): boolean {
      return !isIndex({ module: file.module, },);
    },)
    .map(function placedOne(file): [string, FilePlacement | string] {
      return [
        file.path,
        placeOne({
          data,
          decided,
          folder,
          files,
          declarations,
          file,
          group,
          programCrate,
          sourceFolder,
        },),
      ];
    },),);
  /**
   Every file of the folder but its index that a row or a rule places, which the index reads the placement of each
   declared module from.
   */
  const placedFiles: readonly FilePlacement[] = [...placed.values(),].filter(function isPlaced(one): one is FilePlacement {
    return typeof one !== 'string';
  },);
  /**
   Each placed file, and each file nothing places.
   */
  const placements: FilePlacement[] = [];
  const refused: RefusedFile[] = [];
  /**
   Each index the folder's own index was split into, each target folder a split reported, and each old index a split
   replaced.
   */
  const splitIndexes: SplitIndexPlacement[] = [];
  /**
   Every target folder a split reported without refusing the folder, in the module's own words.
   */
  const reportedTargetFolders: string[] = [];
  /**
   Every old index a split replaced, which the move removes.
   */
  const removedIndexes: string[] = [];
  /**
   Each old index this move retires without carrying a line of it into any target folder, with its own path.
   */
  const retiredIndexTopDocs: RetiredIndexTopDoc[] = [];
  for (const file of files) {
    if (!isIndex({ module: file.module, },)) {
      /**
       The one placement this file was given before the walk, or the sentence that refused it.
       */
      const one = placed.get(file.path,);
      if (one === undefined) continue;
      if (typeof one === 'string') {
        refused.push({
          source: file.path,
          message: one,
        },);
        continue;
      }
      placements.push(one,);
      continue;
    }
    /**
     Where the folder's index goes: one file for the folder's one target, one index for each of several target folders,
     or the sentences that refuse it.
     */
    const answer = placeIndexFile({
      data,
      decided,
      folder,
      files,
      placements: placedFiles,
      group,
      programCrate,
      sourceFolder,
      file,
    },);
    if ('refusals' in answer) {
      for (const message of answer.refusals) {
        refused.push({
          source: file.path,
          message,
        },);
      }
      continue;
    }
    if ('retired' in answer) {
      removedIndexes.push(file.path,);
      retiredIndexTopDocs.push({
        source: file.path,
        folder: dirname(file.path,),
        children: answer.children,
        topDoc: theTopDocWithoutTheList({ text: file.text, },),
      },);
      continue;
    }
    if ('placement' in answer) {
      placements.push(answer.placement,);
      continue;
    }
    splitIndexes.push(...answer.indexes,);
    reportedTargetFolders.push(...answer.reported,);
    removedIndexes.push(file.path,);
  }
  return {
    placements,
    refused,
    splitIndexes,
    removedIndexes,
    retiredIndexTopDocs,
    reportedTargetFolders,
    targetFolders: targetFoldersOf({ placements, },),
  };
}

/**
 The target folders one folder's placed files go to, each once, in code unit order.

 A folder whose index is split holds no placement for it, so the folders a split writes are the folders its placed files go
 to and no list of its own.

 @param options - the placements of the folder's files

 @returns each target folder's name

 @example
 ```ts
 targetFoldersOf({ placements }); // ['target_one', 'target_two']
 ```
 */
function targetFoldersOf({ placements, }: {
  readonly placements: readonly FilePlacement[];
},): readonly string[] {
  return [...new Set(placements.map(function folderOf(placement): string {
    return placement.targetFolder;
  },),),].toSorted();
}

/**
 One file's placement as the row of the plan it goes by, and the sentence naming the rule that placed it.

 A row is the whole of what the plan says about a file: its crate, its target folder and its new file name. Where that row
 stands under `src/` is the group file's answer, which `targetOf` gives, so a caller that names a folder and writes no file
 reads the row alone.
 */
export type PlacementRowAnswer = {
  readonly row: PlacementRow;
  readonly rule: string;
};

/**
 Where the mover places one file, as one row, as several, or as the sentence that refuses it.

 `splitsInto` is an old folder index of a folder the data places into several target folders: the move replaces it with one
 index for each of them, so no reading of one file's place can name it as one file of one folder.

 `byItsOwnRules` is a sidecar no subject places, and a file that is no index, no test target's root and no sidecar: those
 take the placement their own module's rules name, which every caller reads with the order
 `layout-placement/README.md` gives.
 */
export type OneFilesPlacement =
  | PlacementRowAnswer
  | { readonly refusal: string; }
  | { readonly splitsInto: readonly string[]; }
  | { readonly byItsOwnRules: true; };

/**
 Where the mover places one file, as the row of the plan it goes by, or the sentence that refuses it.

 The rules are the mover's own, in the order `layout-placement/README.md` gives them, and the row is what the move would
 write: this is the one reading of a file's place, so the split command's reading calls it rather than carrying a copy of
 it. A folder's old index goes to the one target folder the data gives the folder, or is split; a sidecar follows its
 subject, then its own row, then the file that mounts it by a `#[path]` line; and a file whose own module's rules place it
 is placed by the row, the split rule, the one target of its folder and then a decided row.

 @param options - the data, the decided rows, the folder, its files, its declarations, the file, the group file when a
 caller has one, the program crate's name, the source root, and the sidecars a chain of subjects has followed so far

 @returns the row and its rule, the targets an old index is split into, the refusal sentence, or nothing when the file's
 own module's rules decide

 @example
 ```ts
 const placed = placementRowOfOneFile({ data, decided, folder: 'lock', files, declarations, file, group, programCrate: 'cli', sourceFolder: 'native' });
 ```
 */
export function placementRowOfOneFile({
  data,
  decided,
  folder,
  files,
  declarations,
  file,
  group,
  programCrate,
  sourceFolder,
  chain,
  own,
  placeTheSubject,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly declarations?: ReadonlyMap<string, string>;
  readonly file: SourceFile;
  readonly group?: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly chain?: ReadonlySet<string>;
  readonly own?: TheFolderAFileStandsIn;
  readonly placeTheSubject?: TheCallersOrderForASubject;
},): OneFilesPlacement {
  /**
   The folder the file immediately stands in, and the targets the data gives that folder: a file of a nested folder takes
   its own folder's one target, whatever folder the walk was handed.
   */
  const standingHere = own ?? theFolderTheFileStandsIn({
    data,
    file,
    folder,
  },);
  /**
   The folder's own index, whose one target the data names, or the several it is split into.
   */
  if (isIndex({ module: file.module, },)) {
    const index = indexTargetOf({
      data,
      decided,
      files,
      folder: standingHere.folder,
      folderTargets: standingHere.targets,
      text: file.text,
    },);
    if (index.found) {
      return {
        row: {
          crate: index.crate,
          folder: index.folder,
          file: file.module,
        },
        rule: index.fromTheRow
          ? `its source folder's one target ${standingHere.folder}`
          : 'the one target folder its own rows name',
      };
    }
    if (index.rows.length > 1) return { splitsInto: index.rows, };
    return {
      refusal: `'${file.path}' is the index of a folder the data gives ${folderTargetsSentence({ folderTargets: index.everyTarget, },)}, so the tool cannot tell which target folder's index it becomes`,
    };
  }
  /**
   A test target's root, which the crate's manifest names at the path it stands at: it is no sidecar, so no subject places
   it, and the row a round of the placement data writes in `layout-placement/decided/` plans it. The `#[path]` lines of
   its own text declare the modules of its folder, which follow it as they follow any other subject.
   */
  if (file.testTarget) {
    const decidedRow = decidedRowOf({
      file,
      decided,
      data,
      ...(group === undefined ? {} : { group, }),
      programCrate,
      sourceFolder,
    },);
    if (decidedRow === undefined) {
      return {
        refusal: `'${file.path}' is the root of a test target the crate's manifest names, and it is no sidecar: no subject places it, and no row in layout-placement/decided/ plans it`,
      };
    }
    return {
      row: decidedRow.row,
      rule: 'its own decided row in layout-placement/decided/, which plans a test target\'s root',
    };
  }
  /**
   The sidecar's subject, and where the subject goes, which the sidecar takes, or the placement its own module's rules
   name when the subject has none.
   */
  if (file.sidecar) {
    return theRowOfASidecar({
      data,
      decided,
      folder,
      files,
      declarations: declarations ?? new Map(),
      file,
      ...(group === undefined ? {} : { group, }),
      programCrate,
      sourceFolder,
      own: standingHere,
      ...(chain === undefined ? {} : { chain, }),
      ...(placeTheSubject === undefined ? {} : { placeTheSubject, }),
    },);
  }
  return rowByItsOwnModule({
    data,
    decided,
    folder,
    files,
    file,
    ...(group === undefined ? {} : { group, }),
    programCrate,
    sourceFolder,
    own: standingHere,
  },);
}

/**
 One file's placement, or the sentence that refuses it.

 @param options - the data, the decided rows, the folder, its files, its declarations, the file, the group file, the
 program crate's name and the source root

 @returns the file's placement, or the refusal sentence

 @example
 ```ts
 placeOne({ data, decided, folder, files, declarations, file, group, programCrate: 'cli', sourceFolder: 'native' });
 ```
 */
function placeOne({ data, decided, folder, files, declarations, file, group, programCrate, sourceFolder, }: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
  readonly file: SourceFile;
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
},): FilePlacement | string {
  /**
   The row the mover places this file by, or the several an old index is split into.
   */
  const answer: OneFilesPlacement = placementRowOfOneFile({
    data,
    decided,
    folder,
    files,
    declarations,
    file,
    group,
    programCrate,
    sourceFolder,
  },);
  /**
   The sentence a folder's index gives when the data places the folder into several target folders and the file that
   follows that index has no one of them to go with.
   */
  if ('splitsInto' in answer) {
    const into: readonly string[] = answer.splitsInto;
    return `'${file.path}' is the index of a folder the data places into ${String(into.length,)} target folders (${into.join(', ')}), so the file that follows it goes with no one of them: each target folder owes an index of its own, and the index's lines are split among them`;
  }
  if ('byItsOwnRules' in answer) {
    return placeByItsOwnModule({
      data,
      decided,
      folder,
      files,
      file,
      group,
      programCrate,
      sourceFolder,
      own: theFolderTheFileStandsIn({
        data,
        file,
        folder,
      },),
    },);
  }
  if ('refusal' in answer) return answer.refusal;
  return targetOf({
    file,
    row: answer.row,
    rule: answer.rule,
    group,
    programCrate,
    sourceFolder,
  },);
}

/**
 The placement a file's own module's rules name, which a sidecar takes when its subject has none.

 The rules are the placement guide's own for a file of a folder: the planning data's row for the module, then the split
 rule, then the one target of the folder the file stands in, then a row of `layout-placement/decided/`, and the refusal
 naming the file when none of them places it.

 @param options - the data, the decided rows, the folder, its files, the file, the group file, the program crate's name,
 the source root, and the folder the file stands in with the targets the data gives it

 @returns the file's placement, or the sentence that refuses it

 @example
 ```ts
 placeByItsOwnModule({ data, decided, folder, files, file, group, programCrate: 'cli', sourceFolder: 'native', own });
 ```
 */
function placeByItsOwnModule({
  data,
  decided,
  folder,
  files,
  file,
  group,
  programCrate,
  sourceFolder,
  own,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly file: SourceFile;
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly own: TheFolderAFileStandsIn;
},): FilePlacement | string {
  /**
   The row the rules of the file's own module name, or the sentence that refuses it.
   */
  const answer: PlacementRowAnswer | { readonly refusal: string; } = rowByItsOwnModule({
    data,
    decided,
    folder,
    files,
    file,
    group,
    programCrate,
    sourceFolder,
    own,
  },);
  if ('refusal' in answer) return answer.refusal;
  return targetOf({
    file,
    row: answer.row,
    rule: answer.rule,
    group,
    programCrate,
    sourceFolder,
  },);
}

/**
 The row the rules of one file's own module name, which is the last half of the placement guide's order.

 The planning data's row for the module places it first, then the split rule, then the one target of the folder the file
 stands in, and last a row of `layout-placement/decided/`. A file no rule places is refused by the sentence naming it.

 @param options - the data, the decided rows, the walk's folder, its files, the file, the group file, the program crate's
 name, the source root, and the folder the file stands in with the targets the data gives it

 @returns the row and its rule, or the sentence that refuses the file

 @example
 ```ts
 rowByItsOwnModule({ data, decided, folder, files, file, group, programCrate: 'cli', sourceFolder: 'native', own });
 ```
 */
function rowByItsOwnModule({
  data,
  decided,
  folder,
  files,
  file,
  group,
  programCrate,
  sourceFolder,
  own,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly file: SourceFile;
  readonly group?: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly own: TheFolderAFileStandsIn;
},): PlacementRowAnswer | { readonly refusal: string; } {
  /**
   The one target the data gives the folder the file stands in, and nothing when it gives that folder none or several.
   */
  const oneTarget: FolderTarget | undefined = own.targets.length === 1 ? own.targets[0] : undefined;
  /**
   The row of the data for this module, which places it before any rule does.
   */
  const row: PlacementRow | undefined = data.placements.get(file.module,);
  if (row !== undefined) return {
    row,
    rule: 'the planning data\'s row for this module',
  };
  /**
   The longest placed module of this folder whose name this module begins, which the split rule follows.
   */
  const split: string | undefined = files
    .filter(function isPlacedPrefix(candidate): boolean {
      return candidate.module !== file.module
        && !candidate.sidecar
        && file.module.startsWith(`${candidate.module}_`,)
        && data.placements.has(candidate.module,);
    },)
    .map(function moduleName(candidate): string {
      return candidate.module;
    },)
    .toSorted(function longestFirst(left, right): number {
      return right.length - left.length;
    },)[0];
  if (split !== undefined) {
    const placed: PlacementRow | undefined = data.placements.get(split,);
    if (placed !== undefined) {
      return {
        row: {
          crate: placed.crate,
          folder: placed.folder,
          file: file.module,
        },
        rule: `the split rule, which joins ${split}'s row`,
      };
    }
  }
  if (oneTarget !== undefined) {
    const one: { readonly crate: string; readonly folder: string; } = folderNamed({ target: oneTarget.target, },);
    return {
      row: {
        crate: one.crate,
        folder: one.folder,
        file: file.module,
      },
      rule: `the one target of its source folder ${own.folder}`,
    };
  }
  /**
   The row a round of the decided rows wrote for this file, which places it last: read from its key, the path the file
   came from, and from its own `file`, so a file that already stands where its row sends it is placed there.
   */
  const decidedRow: { readonly row: PlacementRow; readonly byKey: boolean; } | undefined = decidedRowOf({
    file,
    decided,
    data,
    ...(group === undefined ? {} : { group, }),
    programCrate,
    sourceFolder,
  },);
  if (decidedRow !== undefined) {
    return {
      row: decidedRow.row,
      rule: decidedRow.byKey
        ? `the decided row in layout-placement/decided/${folder.split('/').join('__',)}.json`
        : 'the decided row of another folder, which sends this file here already',
    };
  }
  /**
   The row of a source folder the data places whole, when this file stands in the folder that row's one target names: a
   file of a folder the move already wrote stands where its source folder's one target sent it, and the data says that
   folder is the whole of where the source folder's files go.
   */
  const whole: { readonly crate: string; readonly folder: string; } | undefined = theWholeFolderTheFileStandsIn({
    data,
    group,
    folder: own.folder,
    sourceFolder,
  },);
  if (whole !== undefined) {
    return {
      row: {
        crate: whole.crate,
        folder: whole.folder,
        file: file.module,
      },
      rule: `the one target of the folder the move already wrote, ${own.folder}`,
    };
  }
  return { refusal: refusalSentence({ source: file.path, },), };
}

/**
 The source folder the data places whole into the folder a file stands in, and nothing when no row does.

 A source folder the data gives one target sends every file of it to that one folder, so the folder's own path is the
 whole of what the data says about those files. A source folder the data sends to several target folders stands for no
 one folder, and a target the group file holds no row for has no path a reading can compare, so neither names a folder
 here.

 @param options - the data, the group file, the folder the file stands in and the source root

 @returns the crate and folder of the row that places the whole source folder, and nothing when no row does

 @example
 ```ts
 const whole = theWholeFolderTheFileStandsIn({ data, group, folder: 'native/target_folder', sourceFolder: 'native' });
 ```
 */
function theWholeFolderTheFileStandsIn({ data, group, folder, sourceFolder, }: {
  readonly data: PlacementData;
  readonly group: TheGroupOfEachTargetFolder | undefined;
  readonly folder: string;
  readonly sourceFolder: string;
},): { readonly crate: string; readonly folder: string; } | undefined {
  if (group === undefined) return undefined;
  for (const targets of data.folderPlacement.values()) {
    if (targets.length !== 1) continue;
    /**
     The one target this source folder's files stand in, written `crate/folder`.
     */
    const target = targets[0]?.target;
    if (target === undefined) continue;
    /**
     Where the crate and the folder meet, which a target written `crate/folder` puts at its first slash.
     */
    const slash = target.indexOf('/',);
    if (slash <= 0) continue;
    /**
     The target row's own crate and folder.
     */
    const row: { readonly crate: string; readonly folder: string; } = {
      crate: target.slice(
        0,
        slash,
      ),
      folder: target.slice(slash + 1,),
    };
    if (row.folder === '') continue;
    if (targetFolderPath({
      group,
      ...row,
      sourceFolder,
    },).path === folder) return row;
  }
  return undefined;
}

/**
 Where one folder's own index goes, and what it becomes.

 A folder the data gives one target keeps its index as a file of its own, renamed to `mod` in that target folder. A folder
 whose declared modules go to several target folders owes one index to each of them, and the splitting module answers each
 one's whole text (`bin/native-one-index-per-target-folder.ts`). A folder whose index the module cannot split is refused by
 the module's own sentence, naming the line and the reason, and no index of it reaches the answer.

 @param data - the planning data

 @param folder - the folder's path under `src/`

 @param decided - every row under `layout-placement/decided/`, keyed by the path its round wrote

 @param files - the folder's files

 @param placements - each file of the folder that a row or a rule places

 @param group - the group file, which names the shelf of each target folder

 @param programCrate - the program crate's name, which the placement data spells `cli`

 @param sourceFolder - the source root's path under `src/`

 @param file - the folder's own index file

 @returns the index's one placement, the indexes it was split into with the folders a split reported, or the sentences
 that refuse the folder

 @example
 ```ts
 const answer = placeIndexFile({ data, decided, folder: 'command', files, placements, group, programCrate: 'cli', sourceFolder: 'native', file });
 ```
 */
function placeIndexFile({
  data,
  decided,
  folder,
  files,
  placements,
  group,
  programCrate,
  sourceFolder,
  file,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly file: SourceFile;
},):
  | { readonly placement: FilePlacement; }
  | {
    readonly indexes: readonly SplitIndexPlacement[];
    readonly reported: readonly string[];
  }
  | { readonly retired: true; readonly children: readonly string[]; }
  | { readonly refusals: readonly string[]; } {
  /**
   The index as a folder of its own, and nothing when it carries a line any target folder's index holds: a folder whose
   every `mod` line declares a child folder that already stands at its own target leaves no line to carry, so its file is
   retired and its top doc kept on the page of replaced top docs.
   */
  const children: readonly string[] | undefined = indexCarriesNothingButChildFolders({
    data,
    file,
    placements,
  },);
  if (children !== undefined) return { retired: true, children, };
  /**
   Where the mover places this index: one row of the folder's one target, the several targets a split writes, or the
   sentence that refuses it.
   */
  const answer: OneFilesPlacement = placementRowOfOneFile({
    data,
    decided,
    folder,
    files,
    file,
    group,
    programCrate,
    sourceFolder,
  },);
  if ('byItsOwnRules' in answer) {
    return {
      refusals: [
        `'${file.path}' is an index, and the rules of its own module place an index nowhere it could be split from, so this reading cannot say where it goes`,
      ],
    };
  }
  if ('refusal' in answer) return { refusals: [answer.refusal,], };
  if ('splitsInto' in answer) {
    return splitIndex({
      file,
      placements,
      group,
      data,
    },);
  }
  /**
   The index as one file of the folder's one target, placed by the row the data or the folder's own rows give it.
   */
  const placement: FilePlacement | string = targetOf({
    file,
    row: answer.row,
    rule: answer.rule,
    group,
    programCrate,
    sourceFolder,
  },);
  if ((typeof placement) === 'string') return { refusals: [placement,], };
  return { placement, };
}

/**
 Every `crate/folder` one folder's own index goes into: the target the folder's own entry names, and each target a file the
 index holds has a row of its own for.

 An index holds a file standing beside it and a file below a folder one of its `mod` lines declares, so the file list a
 caller hands is the walk of the folder, which reads the folder and every folder below it. A folder whose own entry names
 one target can still send one of its files elsewhere, by that file's own row, and its index then owes one index to each of
 those targets rather than one whole index in the folder its own entry names. The command's reader and the move both ask
 this one function, so the two answers cannot drift apart (`layout-placement/README.md`, the index paragraph).

 @param options - the data, the decided rows, the files of the walk that reached the folder, the folder, the index's whole
 text and the targets the data gives the folder

 @returns each target folder once, in code unit order

 @example
 ```ts
 const folders = indexTargetFoldersOf({ data, decided, files, folder: 'safe_file_saving', text, folderTargets });
 ```
 */
export function indexTargetFoldersOf({
  data,
  decided,
  files,
  folder,
  text,
  folderTargets,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly files: readonly SourceFile[];
  readonly folder: string;
  readonly text: string;
  readonly folderTargets: readonly FolderTarget[];
},): readonly string[] {
  /**
   The names the index declares with its `mod` lines, which say which of the files the walk read its own folder holds.
   */
  const declaredFolders: ReadonlySet<string> = declaredNamesOf({ text, },);
  /**
   Each `crate/folder` the folder's own rows name: a row of the planning data, and a row under
   `layout-placement/decided/`, which is the only row the files of a folder the data's table leaves out have.
   */
  const rows: readonly string[] = [...new Set([
    ...rowTargetsOf({
      data,
      files,
      folder,
      declaredFolders,
    },),
    ...decidedTargetsOf({
      data,
      decided,
      files,
      folder,
      declaredFolders,
    },),
  ],),].toSorted();
  /**
   The one target the data gives the folder in its own `folder_placement` row, and nothing when it gives it none or
   several.
   */
  const fromTheRow: FolderTarget | undefined = folderTargets.length === 1 ? folderTargets[0] : undefined;
  /**
   Every target the index's declarations and the folder's own entry name, once each.
   */
  const named: ReadonlySet<string> = new Set([
    ...fromTheRow === undefined ? [] : [fromTheRow.target],
    ...rows,
  ],);
  return [...named,].toSorted();
}

/**
 Where one folder's own index goes, and what names the folders when it goes nowhere.

 An index stands whole in one target folder only when every file its folder holds lands there: the files beside it and the
 files below a folder one of its `mod` lines declares. The folder's own entry in `folder_placement` names that folder, and
 no file the index holds has a row of its own naming another. A folder whose files land in several target folders owes one
 index to each of them, because each index carries the `mod` lines, the `use` items and the list entries of the files that
 stand beside it and of no other (`AGENTS.md` rule `LYF`). A folder the data gives several targets and whose files' rows
 name none of them has no one folder its index could become.

 @param data - the planning data

 @param decided - every row under `layout-placement/decided/`, keyed by the path its round wrote

 @param files - the files of the folder the walk was handed, of which only the ones this index holds are read

 @param folder - the folder the index stands in, whose own rows alone are read

 @param folderTargets - the targets the data gives the folder, as its `folder_placement` row holds them

 @param text - the index's whole text, whose `mod` lines name the files and the folders its folder holds

 @returns the one target folder when the folder's files land in one, with the `crate/folder` rows and the data's own
 targets beside it

 @example
 ```ts
 indexTargetOf({ data, decided, files, folder, folderTargets, text });
 ```
 */
function indexTargetOf({
  data,
  decided,
  files,
  folder,
  folderTargets,
  text,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly files: readonly SourceFile[];
  readonly folder: string;
  readonly folderTargets: readonly FolderTarget[];
  readonly text: string;
},): IndexTargetChoice {
  /**
   The one target the data gives the folder in its own `folder_placement` row, and nothing when it gives it none or
   several.
   */
  const fromTheRow = folderTargets.length === 1 ? folderTargets[0] : undefined;
  /**
   Every `crate/folder` the files of the folder the index stands in land in, which is the one rule both readers ask.
   */
  const named: readonly string[] = indexTargetFoldersOf({
    data,
    decided,
    files,
    folder,
    text,
    folderTargets,
  },);
  /**
   The one `crate/folder` the index's own target is read from, and nothing when the folder's files land in more than one
   folder: a move splits that folder's index, and each target folder's index carries the lines its own files' modules are
   declared by.
   */
  const only = named.length === 1 ? named[0] : undefined;
  /**
   The one target folder, and the folder's own name where there is none.
   */
  const chosen = only === undefined
    ? undefined
    : folderNamed({ target: only, },);
  return {
    found: chosen !== undefined,
    crate: chosen?.crate ?? '',
    folder: chosen?.folder ?? '',
    fromTheRow: fromTheRow !== undefined,
    rows: named,
    everyTarget: folderTargets,
  };
}

/**
 Where one folder's own index goes, and what names the folders when it goes nowhere.

 `found` says whether the folder has one target folder at all, and `fromTheRow` whether the data's `folder_placement` row
gave it rather than the folder's own rows, so a refusal can say which of the two named the target.
 */
type IndexTargetChoice = {
  readonly found: boolean;
  readonly crate: string;
  readonly folder: string;
  readonly fromTheRow: boolean;
  readonly rows: readonly string[];
  readonly everyTarget: readonly FolderTarget[];
};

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

 @param options - the old index's file, each placed file of its folder and the planning data

 @returns the name of each child folder the index declares, or nothing when it is no index to retire

 @example
 ```ts
 indexCarriesNothingButChildFolders({ data, file, placements }); // ['saving_files_so_a_crash_leaves_no_half_file']
 ```
 */
function indexCarriesNothingButChildFolders({ data, file, placements, }: {
  readonly data: PlacementData;
  readonly file: SourceFile;
  readonly placements: readonly FilePlacement[];
},): readonly string[] | undefined {
  /**
   The index read into the items it declares and the list it writes.
   */
  const parsed = parseOldIndex({ text: file.text, },);
  /**
   The `mod` lines it declares, which is what it can carry to a target folder besides its `use` items and entries.
   */
  const mods: readonly OldItem[] = parsed.items.filter(function isAMod(item): boolean {
    return item.kind === 'mod';
  },);
  if (mods.length === 0) return undefined;
  /**
   The placement of every name the index looks up, which says which of its lines declare a folder of its own that already
   left.
   */
  const declared: ReadonlyMap<string, DeclaredModulePlacement> = declaredModulesOf({
    file,
    placements,
    data,
  },);
  const everyLineIsAChildFolder: boolean = mods.every(function isAChildFolder(item): boolean {
    if (item.kind !== 'mod') return false;
    return declared.get(item.name,)?.aFolderOfItsOwn === true;
  },);
  if (!everyLineIsAChildFolder) return undefined;
  /**
   The `mod` lines and `use` items the index would carry, and the entries it would list.
   */
  const items = carriedItemsOf({
    parsed,
    placements: declared,
  },);
  const entries = carriedEntriesOf({
    parsed,
    placements: declared,
    moduleOfFile: moduleOfFileOf({ parsed, },),
  },);
  /**
   A line this reading cannot place is no line to retire: the split would have refused the folder with the sentence that
   names it, and a retired index that swallowed it would lose what the old index held.
   */
  if (parsed.findings.length > 0) return undefined;
  if (items.findings.length > 0) return undefined;
  if (entries.findings.length > 0) return undefined;
  if (items.mods.length > 0 || items.uses.length > 0 || entries.carried.length > 0) return undefined;
  return mods.filter(function isAModName(item): item is OldModItem {
    return item.kind === 'mod';
  },).map(function nameOf(item): string {
    return item.name;
  },);
}

/**
 One old index read into one index for each target folder that receives a module of it.

 The module reads the old index's whole text, the placement of each module that text declares and each target folder's own
 sentence, and answers one index's text for each folder plus every line it cannot split. A line it cannot split, or a
 target folder whose sentence no record holds, refuses the folder by the module's own sentence before any file moves.

 @param options - the index file, each placed file of its folder, the group file and the planning data, whose folder table
 names a child folder that already stands at its own target

 @returns one index for each target folder that receives material, each target folder the module reported without
 refusing, the old index's paragraph, or the sentences that refuse the folder

 @example
 ```ts
 const answer = splitIndex({ file, placements, group, data });
 ```
 */
export function splitIndex({ file, placements, group, data, }: {
  readonly file: SourceFile;
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
  readonly data: PlacementData;
},):
  | { readonly indexes: readonly SplitIndexPlacement[]; readonly reported: readonly string[]; readonly oldParagraph: string; }
  | { readonly refusals: readonly string[]; } {
  /**
   One index for each target folder that receives a module of the old index, and each target folder the module reports.
   */
  const answer = oneIndexPerTargetFolder({
    text: file.text,
    folder: dirname(file.path,),
    placements: declaredModulesOf({
      file,
      placements,
      data,
    },),
    preambles: preamblesOf({
      placements,
      group,
    },),
  },);
  /**
   The sentences that refuse the folder: every line the module cannot split, and every target folder no record gives a
   sentence for its first line.
   */
  const refusals: readonly string[] = [
    ...answer.unsplit.map(function sentence(finding): string {
      return finding.message;
    },),
    ...answer.reportedTargetFolders.filter(function isNoPreamble(report): boolean {
      return report.because === 'no preamble';
    },).map(function sentence(report): string {
      return report.message;
    },),
  ];
  if (refusals.length > 0) return { refusals, };
  /**
   The placement of one file of each target folder that receives material, which the new index's path is read from.
   */
  const thenThere: Map<string, FilePlacement> = new Map();
  for (const placement of placements) {
    if (thenThere.has(placement.targetFolder,)) continue;
    thenThere.set(placement.targetFolder, placement,);
  }
  const indexes: SplitIndexPlacement[] = [];
  for (const index of answer.indexes) {
    /**
     A file of the folder that lands in this target folder, which names the folder's own path under `src/` and the
     segments a `crate::` path names it by.
     */
    const there: FilePlacement | undefined = thenThere.get(index.targetFolder,);
    if (there === undefined) return {
      refusals: [`The index of '${dirname(file.path,)}' would write the target folder '${index.targetFolder}', and no placed file of the folder lands there`],
    };
    indexes.push({
      source: file.path,
      targetFolder: index.targetFolder,
      target: `${dirname(there.target,)}/mod.rs`,
      modulePath: there.modulePath,
      text: index.text,
      carried: carriedLinesOf({ text: index.text, },),
      reexportedNames: index.reexportedNames,
      oldParagraph: answer.oldParagraph,
      oldNoteAfterTheList: answer.oldNoteAfterTheList,
    },);
  }
  return {
    indexes,
    reported: answer.reportedTargetFolders.map(function sentence(report): string {
      return report.message;
    },),
    oldParagraph: answer.oldParagraph,
  };
}

/**
 The placement of every module one old index looks up, keyed by the name the index gives it.

 The module reads three kinds of line and looks each up by its own name: a `mod` line by the module it declares, a `use`
 item by the module it names first, and a list entry by the module its file is declared by and then by the file's own name.
 A `mod` line that names a file by a `#[path]` attribute is keyed by the name it declares, because that is the name the
 line is read by, and its placement is the placed file the attribute names.

 @param options - the old index's file, each placed file of its folder and the planning data, whose folder table names a
 child folder of the index's own folder that already stands at its own target

 @returns each name the index looks up, and where the file it names goes

 @example
 ```ts
 const placements = declaredModulesOf({ file, placements, data });
 ```
 */
function declaredModulesOf({ file, placements, data, }: {
  readonly file: SourceFile;
  readonly placements: readonly FilePlacement[];
  readonly data: PlacementData;
},): ReadonlyMap<string, DeclaredModulePlacement> {
  /**
   The placement of each module of the folder, keyed by the module's own name.
   */
  const byModule: ReadonlyMap<string, FilePlacement> = new Map(placements.map(function pair(placement): [string, FilePlacement] {
    return [placement.module, placement,];
  },),);
  const declared: Map<string, DeclaredModulePlacement> = new Map();
  for (const [module, placement] of byModule) {
    if (isIndex({ module, },)) continue;
    declared.set(module, {
      targetFolder: placement.targetFolder,
      targetModule: placement.targetModule,
      modulePath: placement.modulePath,
    },);
  }
  /**
   The folder the old index stands in, which a `mod` line's name is compared with to tell a folder of its own from a
   file beside the index.
   */
  const indexFolder: string = dirname(file.path,);
  for (const item of parseOldIndex({ text: file.text, },).items) {
    if (item.kind !== 'mod') continue;
    /**
     The files of a folder of the old index's own folder whose last segment is this line's name, which say that the line
     declares a folder rather than a file beside the index.
     */
    const inAFolderOfItsOwn: readonly FilePlacement[] = placements.filter(function standsInThatFolder(placement): boolean {
      return placement.source.startsWith(`${indexFolder === '.' ? '' : `${indexFolder}/`}${item.name}/`,);
    },);
    /**
     The first of those files' placement, which names the target folder the folder itself goes to.
     */
    const [folderFile,] = inAFolderOfItsOwn;
    if (folderFile !== undefined) {
      declared.set(item.name, {
        targetFolder: folderFile.targetFolder,
        targetModule: item.name,
        modulePath: folderFile.modulePath,
        aFolderOfItsOwn: true,
      },);
      continue;
    }
    /**
     The file the declaration's `#[path]` attribute names, and empty when the block above it names none.
     */
    const named: string = item.block.map(function valueOf(line): string {
      return declaredPathValueIn({ line, },);
    },).find(function isFile(value): boolean {
      return value !== '';
    },) ?? '';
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
        return placement.source === `${besideTheIndex}${item.name}.rs`
          || placement.source.startsWith(`${besideTheIndex}${item.name}/`,);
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
      },).length > 0;
      if (!standsHere && oneOfItsOwn) {
        declared.set(item.name, {
          targetFolder: item.name,
          targetModule: item.name,
          aFolderOfItsOwn: true,
        },);
      }
      continue;
    }
    /**
     The module name the file's own name gives, which its placement is keyed by.
     */
    const module: string = named.endsWith('.rs',) ? named.slice(0, -'.rs'.length) : named;
    /**
     The placement of the file the attribute names, and nothing when no file of the folder is named that.
     */
    const placement: FilePlacement | undefined = byModule.get(module,);
    if (placement === undefined) continue;
    declared.set(item.name, {
      targetFolder: placement.targetFolder,
      targetModule: placement.targetModule,
      modulePath: placement.modulePath,
    },);
  }
  return declared;
}

/**
 Each target folder's own sentence, as the first line of its new index, keyed by the folder's name.

 The sentence is the `what_it_holds` of the folder's row in `layout-placement/the-group-of-each-target-folder.json`, which
 every row holds, and it is data before anything moves. A folder no row gives a sentence for is handed an empty list, so
 the module reports it and no index is written with an invented first line.

 @param options - each placed file of the folder and the group file

 @returns each target folder's top-doc lines, and an empty list for a folder no row holds a sentence for

 @example
 ```ts
 const preambles = preamblesOf({ placements, group });
 ```
 */
export function preamblesOf({ placements, group, }: {
  readonly placements: readonly FilePlacement[];
  readonly group: TheGroupOfEachTargetFolder;
},): ReadonlyMap<string, readonly string[]> {
  const preambles: Map<string, readonly string[]> = new Map();
  for (const placement of placements) {
    if (preambles.has(placement.targetFolder,)) continue;
    /**
     The sentence the target folder's own row gives, and nothing when no row holds the folder.
     */
    const sentence: string | undefined = group.rows.get(`${placement.crate}/${placement.targetFolder}`,)?.what_it_holds;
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

 @param options - the new index's whole text

 @returns the body's lines, in the order the text writes them

 @example
 ```ts
 carriedLinesOf({ text }); // ['pub mod alpha;']
 ```
 */
export function carriedLinesOf({ text, }: {
  readonly text: string;
},): readonly string[] {
  const carried: string[] = [];
  /**
   Whether the walk has left the top doc, which ends at the first line that is no `//!` line.
   */
  let inTheBody = false;
  for (const line of text.split('\n',)) {
    if (!inTheBody && line.startsWith('//!',)) continue;
    inTheBody = true;
    carried.push(line,);
  }
  while (carried.at(-1,) === '') carried.pop();
  return carried;
}

/**
 Every `crate/folder` the own rows of a folder's files name, which an index's target is read from.

 Only a file the folder's index holds is read: a `mod` line declares a file beside the index or a folder below it, and
 never a file of another folder the walk also read. A nested folder no `mod` line of the index declares is no part of the
 folder: its rows place that folder's own index, and the index of the folder above it declares none of its files. A folder
 a `mod` line declares is part of it, because that line must stand where the folder's own files land.

 @param options - the data, the folder the index stands in, the names its own `mod` lines declare and the files of the
 walk that reached it

 @returns each target folder once, in code unit order

 @example
 ```ts
 rowTargetsOf({ data, files, folder: 'lock', declaredFolders }); // ['cli/the_notes']
 ```
 */
function rowTargetsOf({
  data,
  files,
  folder,
  declaredFolders,
}: {
  readonly data: PlacementData;
  readonly files: readonly SourceFile[];
  readonly folder: string;
  readonly declaredFolders: ReadonlySet<string>;
},): readonly string[] {
  /**
   Each row's target, written the way the data writes it.
   */
  const targets: Set<string> = new Set();
  for (const file of files) {
    if (!theFolderHoldsTheFile({
      path: file.path,
      folder,
      declaredFolders,
    },)) continue;
    const row: PlacementRow | undefined = data.placements.get(file.module,);
    if (row === undefined) continue;
    targets.add(row.folder === '' ? row.crate : `${row.crate}/${row.folder}`,);
  }
  return [...targets,].toSorted();
}

/**
 Whether an index of a folder holds one file: a file standing beside the index, or a file below a folder the index's own
 `mod` lines declare.

 A folder no `mod` line of the index declares is no part of the folder the index holds, so its files place neither this
 index nor the target folder this index is read from (`layout-placement/README.md`: an index carries the lines of the
 modules its own folder holds, and a nested folder's index carries the lines of its own).

 @param path - the file's path under `src/`

 @param folder - the folder the index stands in

 @param declaredFolders - the names the index's own `mod` lines declare

 @returns whether the folder's index holds the file

 @example
 ```ts
 theFolderHoldsTheFile({ path: 'lock/read.rs', folder: 'lock', declaredFolders }); // true
 ```
 */
function theFolderHoldsTheFile({
  path,
  folder,
  declaredFolders,
}: {
  readonly path: string;
  readonly folder: string;
  readonly declaredFolders: ReadonlySet<string>;
},): boolean {
  /**
   The folder the file's path names, which is `.` for a file at the source root's own level.
   */
  const named: string = dirname(path,);
  /**
   The folder the file stands in, which is the folder the walk named for a file at the source root's own level.
   */
  const standing: string = named === '.' ? folder : named;
  if (standing === folder) return true;
  /**
   The start every path below the folder the index stands in carries.
   */
  const prefix: string = folder === '' ? '' : `${folder}/`;
  if (!standing.startsWith(prefix,)) return false;
  /**
   The file's folder below the folder the index stands in, whose first segment is the name a `mod` line declares.
   */
  const below: string = standing.slice(prefix.length,);
  if (below === '') return false;
  /**
   The first segment of the file's folder below the index's folder, which is the name a `mod` line declares.
   */
  const declared: string = below.slice(
    0,
    below.includes('/',) ? below.indexOf('/',) : below.length,
  );
  return declaredFolders.has(declared,);
}

/**
 The names one index declares with its `mod` lines, which are the files and the folders its own folder holds.

 @param text - the index's whole text

 @returns each declared name once

 @example
 ```ts
 declaredNamesOf({ text }); // ['lock_holder', 'the_lock']
 ```
 */
function declaredNamesOf({
  text,
}: {
  readonly text: string;
},): ReadonlySet<string> {
  /**
   Each name a `mod` line of the index declares, once.
   */
  const names: Set<string> = new Set<string>();
  /**
   The index read into its carried items, of which only the `mod` lines name a file or a folder.
   */
  const parsed = parseOldIndex({ text, },);
  for (const item of parsed.items) {
    if (item.kind !== 'mod') continue;
    names.add(item.name,);
  }
  return names;
}

/**
 Every `crate/folder` the rows under `layout-placement/decided/` name for a folder's files, which an index's target is read
 from when the planning data's rows name none.

 A decided row is keyed by the path the file came from, which spells the level the data's paths carry (`native/`): a file
 standing one level up is the row the key with the level in front of its path names. A row naming the crate's own root
 rather than a folder is written as the crate alone, as `rowTargetsOf` writes it.

 @param data - the data, whose path keys give the level a decided row is looked up by

 @param decided - every decided row, keyed by the path its round wrote

 @param files - the files of the walk that reached the folder

 @param folder - the folder the index stands in, whose own files alone are read

 @param declaredFolders - the names the folder's own index declares with its `mod` lines

 @returns each target folder once, in code unit order

 @example
 ```ts
 decidedTargetsOf({ data, decided, files, folder: 'lock', declaredFolders }); // ['cli/the_notes']
 ```
 */
function decidedTargetsOf({
  data,
  decided,
  files,
  folder,
  declaredFolders,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly files: readonly SourceFile[];
  readonly folder: string;
  readonly declaredFolders: ReadonlySet<string>;
},): readonly string[] {
  /**
   The level the data's path keys carry, which a decided row is looked up by.
   */
  const level: string = levelOfDataPaths({
    data: levelDataOf({
      data,
      decided,
    },),
  },);
  /**
   Each target a decided row names, written the way the row writes it.
   */
  const targets: Set<string> = new Set();
  for (const file of files) {
    /**
     A nested folder's rows place that folder's own index, and the index of the folder above it reads them only when a
     `mod` line of it declares that folder.
     */
    if (!theFolderHoldsTheFile({
      path: file.path,
      folder,
      declaredFolders,
    },)) continue;
    /**
     The row that places this file, read at the path it stands with and at that path with the level in front of it.
     */
    const row: PlacementRow | undefined = decided.get(file.path,)
      ?? decided.get(keyOfStandingPath({
        pathUnderSource: file.path,
        level,
      },),);
    if (row === undefined) continue;
    targets.add(row.folder === '' ? row.crate : `${row.crate}/${row.folder}`,);
  }
  return [...targets,].toSorted();
}

/**
 The decided row that places one file, read from both of its ends.

 A decided row is keyed by the path the file came from, so a file a move already placed stands nowhere its own row's key
 names: reading the target the row gives too is what tells a second run that the file is where its row sends it. A key
 match is read first, and the target is read only when no key matches.

 @param options - the file, every decided row, the group file, the program crate's name and the source root

 @returns the row that places the file, or nothing when no row does

 @example
 ```ts
 const row = decidedRowOf({ file, decided, group, programCrate: 'cli', sourceFolder: 'native' });
 ```
 */
function decidedRowOf({ file, decided, data, group, programCrate, sourceFolder, }: {
  readonly file: SourceFile;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly data: PlacementData;
  readonly group?: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
},): { readonly row: PlacementRow; readonly byKey: boolean; } | undefined {
  const byKey: PlacementRow | undefined = decided.get(file.path,);
  if (byKey !== undefined) return { row: byKey, byKey: true, };
  /**
   The row a move that took the source root's own level left behind: its key still names the folder the file came from,
   and the file now stands one level up with that level gone. The key is spelled again with the level the data itself
   carries, and read only where the tree holds one file of the two names.
   */
  const level: string = levelOfDataPaths({
    data: levelDataOf({
      data,
      decided,
    },),
  },);
  const underTheLevel: { readonly underTheLevel?: string; } = standingTwiceUnder({
    pathUnderSource: file.path,
    level,
    paths: new Set(decided.keys(),),
  },);
  if (underTheLevel.underTheLevel !== undefined) {
    const row: PlacementRow | undefined = decided.get(underTheLevel.underTheLevel,);
    if (row !== undefined) return { row, byKey: false, };
  }
  if (group === undefined) return undefined;
  for (const row of decided.values()) {
    const whole: WholePath = wholePathOfRow({
      row,
      group,
      programCrate,
      sourceFolder,
      source: file.path,
    },);
    if ('refusal' in whole) continue;
    if (whole.path === file.path) return { row, byKey: false, };
  }
  return undefined;
}

/**
 The targets the data gives one source folder, read at the path the folder stands at and at the path its round wrote.

 The command's reader asks the one index rule with this answer, so the two readings of a folder's targets are one.

 A `folder_placement` key names a path under `src/` as the data was written, which is one level above where the folder
 stands once the source root's own level has gone. So the folder's own key is read first, and a key whose path minus its
 first segment is the folder's path is read second, and only when the first answers nothing.

 @param options - the data and the folder's path under `src/`

 @returns the folder's targets, or nothing when the data gives it none

 @example
 ```ts
 sourceFolderTargetsOf({ data, folder: 'one_target_folder' }); // [{ target: 'cli/other_target', files: 1 }]
 ```
 */
export function sourceFolderTargetsOf({
  data,
  folder,
}: {
  readonly data: PlacementData;
  readonly folder: string;
},): readonly FolderTarget[] {
  const atItsPath: readonly FolderTarget[] | undefined = data.folderPlacement.get(folder,);
  if (atItsPath !== undefined) return atItsPath;
  /**
   The path the data's own keys spell this folder with, which carries the level exactly when they do.
   */
  const key: string = keyOfStandingPath({
    pathUnderSource: folder,
    level: levelOfDataPaths({ data: levelDataOf({ data, decided: new Map(), },), },),
  },);
  return data.folderPlacement.get(key,) ?? [];
}

/**
 The folder one file of a walk immediately stands in, and the targets the data gives that folder.

 A walk is handed a folder and reads every file under it, so a file of a nested folder stands in a folder the walk was not
 handed, and its one target is that folder's: `health` places its own files into two target folders and
 `health/doctor_zfs_route` places its own into one. A file that stands directly in the folder of the walk is its own
 folder's file, and a file at the source root's own level stands in the folder the walk was given, which `dirname` answers
 `.` for.

 @param data - the placement data, whose `folder_placement` table gives each folder its targets

 @param file - the file, whose own path names the folder it stands in

 @param folder - the folder the walk was handed, which a file at the source root's own level stands in

 @returns the folder the file stands in and the targets the data gives that folder, empty when it gives it none

 @example
 ```ts
 theFolderTheFileStandsIn({ data, file: { path: 'health/doctor_zfs_route/a_check.rs' }, folder: 'health' });
 // { folder: 'health/doctor_zfs_route', targets: [{ target: 'cli/the_doctor_report_of_the_zfs_route', files: 23 }] }
 ```
 */
function theFolderTheFileStandsIn({ data, file, folder, }: {
  readonly data: PlacementData;
  readonly file: SourceFile;
  readonly folder: string;
},): TheFolderAFileStandsIn {
  /**
   The folder the file's path names, which is `.` for a file that stands at the source root's own level.
   */
  const named: string = dirname(file.path,);
  const ownFolder: string = named === '.' ? folder : named;
  return {
    folder: ownFolder,
    targets: sourceFolderTargetsOf({
      data,
      folder: ownFolder,
    },),
  };
}

/**
 The shape `levelOfDataPaths` reads: the decided rows' keys and the source folders' targets.
 */
interface LevelData {
  /** Each module's row. */
  readonly placements: ReadonlyMap<string, PlacementRow>;
  /** Each source folder's targets, keyed by the path the data spells. */
  readonly folderTargets: ReadonlyMap<string, readonly string[]>;
  /** The group of each target folder. */
  readonly groups: ReadonlyMap<string, string>;
  /** Each decided row, keyed by the path the data spells. */
  readonly decided: ReadonlyMap<string, PlacementRow>;
  /** The lifted libraries, in lift order. */
  readonly lifted: readonly string[];
  /** The crate names that fold into the program. */
  readonly folded: readonly string[];
}

/**
 The data a level reading takes, built from the maps this module reads.

 @param options - this module's placement data and the decided rows it was handed

 @returns the two key sets `levelOfDataPaths` reads, in the shape it asks for

 @example
 ```ts
 levelDataOf({ data, decided });
 ```
 */
function levelDataOf({ data, decided, }: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
},): LevelData {
  return {
    placements: data.placements,
    folderTargets: new Map([...data.folderPlacement,].map(function targets([key, targets]): [string, readonly string[]] {
      return [key, targets.map(function targetOf(target): string {
        return target.target;
      },),];
    },),),
    groups: data.newTargetFolders,
    decided,
    lifted: [],
    folded: [],
  };
}

/**
 The words that say how many targets a folder has, for a refusal that names the count.

 @param folderTargets - the folder's targets, as the data gives them

 @returns the words naming the count

 @example
 ```ts
 folderTargetsSentence({ folderTargets: [] }); // 'no target'
 ```
 */
function folderTargetsSentence({ folderTargets, }: {
  readonly folderTargets: readonly FolderTarget[];
},): string {
  if (folderTargets.length === 0) return 'no target';
  return `several targets (${folderTargets.map(function named(target): string {
    return target.target;
  },).join(', ')})`;
}

/**
 One sidecar's placement, as `placeSidecar` reads it.

 A chain of subjects passes this whole answer on, with the sidecar of the next step in `file` and the sidecars it has
 followed in `chain`.
 */
/**
 The placement a sidecar takes, which is its subject's row with the sidecar's own file name.

 A sidecar's subject is a `#[path]` line of a file of the crate, a `mod` line of its folder's own index, or the module
 whose name the sidecar's own name begins (`bin/native-source-folder-placement.ts`'s `subjectOf`). A subject that is a file
 of the sidecar's own folder is followed to its own placement; a subject of another folder is followed to the row the data
 holds for its module; and a sidecar no subject places takes the placement its own module's rules name.

 @param options - the data, the decided rows, the folder and its files, the sidecar, the group file, the program crate's
 name, the source root, and the sidecars this chain of subjects has followed so far

 @returns the sidecar's row and rule, the sentence that refuses it, or nothing when its own module's rules decide

 @example
 ```ts
 theRowOfASidecar({ data, decided, folder, files, declarations, file, group, programCrate: 'cli', sourceFolder: 'native', own, chain });
 ```
 */
function theRowOfASidecar({
  data,
  decided,
  folder,
  files,
  declarations,
  file,
  group,
  programCrate,
  sourceFolder,
  own,
  chain,
  placeTheSubject,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
  readonly file: SourceFile;
  readonly group?: TheGroupOfEachTargetFolder | undefined;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly own: TheFolderAFileStandsIn;
  readonly chain?: ReadonlySet<string>;
  readonly placeTheSubject?: TheCallersOrderForASubject;
}): OneFilesPlacement {
  /**
   The sidecar's subject and how the reading found it.
   */
  const subject = subjectOf({
    sidecar: file,
    files,
    declarations,
  },);
  if ((subject !== undefined) && ('refusal' in subject)) return { refusal: subject.refusal, };
  /**
   The subject's file, which the sidecar takes the folder and the file name of, and nothing when no file of the folder is
   the module the reading named.
   */
  const subjectFile = subject === undefined
    ? undefined
    : files.find(function isSubject(candidate): boolean {
      return candidate.module === subject.module;
    },);
  /**
   The targets the data gives the folder the subject stands in, which say whether the subject has a place at all.
   */
  const subjectOwn = subjectFile === undefined
    ? undefined
    : theFolderTheFileStandsIn({
      data,
      file: subjectFile,
      folder,
    },);
  /**
   Whether the subject is the index of a folder that has no one target folder, which no target folder holds as a single
   file: such a subject places no file that follows it.
   */
  const subjectIsAnIndexOfSeveralTargets: boolean = subjectFile !== undefined
    && subjectOwn !== undefined
    && isIndex({ module: subjectFile.module, },)
    && !indexTargetOf({
      data,
      decided,
      files,
      folder: subjectOwn.folder,
      folderTargets: subjectOwn.targets,
      text: subjectFile.text,
    },).found;
  /**
   The placement the subject's own module has in the data, when the subject is no file of this folder: a `#[path]`
   attribute of a file of another folder mounts the sidecar, and that file is its subject.
   */
  const subjectRow: PlacementRow | undefined = subject === undefined || subjectFile !== undefined
    ? undefined
    : data.placements.get(subject.module,);
  if (subjectRow !== undefined && subject !== undefined) {
    /**
     The name the sidecar takes: its subject's new name with `_tests` on it where its own name is its subject's with
     `_tests` on it, and its own name otherwise.
     */
    const followsTheName: boolean = file.module === `${subject.module}_tests`;
    return {
      row: {
        crate: subjectRow.crate,
        folder: subjectRow.folder,
        file: followsTheName ? `${subjectRow.file}_tests` : file.module,
      },
      rule: `the sidecar rule, which follows ${subject.module} (${subject.how})`,
    };
  }
  if ((subject === undefined) || (subjectFile === undefined) || (subjectOwn === undefined)
    || (subjectIsAnIndexOfSeveralTargets && subjectOwn.targets.length > 0)) {
    return { byItsOwnRules: true, };
  }
  /**
   The sidecars this chain has followed so far, which is none at its first step.
   */
  const followed: ReadonlySet<string> = chain ?? new Set();
  /**
   The subject's placement: a subject that follows a subject of its own is followed along its own chain, and every other
   is placed by the rules of its own module.
   */
  const placed: OneFilesPlacement = isASidecarThatFollowsASubject({ file: subjectFile, },)
    ? theRowOfASubjectSidecar({
      data,
      decided,
      folder,
      files,
      declarations,
      file,
      subjectFile,
      ...(group === undefined ? {} : { group, }),
      programCrate,
      sourceFolder,
      own,
      followed,
      ...(placeTheSubject === undefined ? {} : { placeTheSubject, }),
    },)
    : (theSubjectByTheCallersOrder({
      ...(placeTheSubject === undefined ? {} : { ask: placeTheSubject, }),
      subject: subjectFile,
    },).row
      ?? placementRowOfOneFile({
        data,
        decided,
        folder,
        files,
        declarations,
        file: {
          ...subjectFile,
          sidecar: false,
        },
        ...(group === undefined ? {} : { group, }),
        programCrate,
        sourceFolder,
      },));
  /**
   A subject whose own place is several files, or none, gives the sidecar no one folder to follow.
   */
  if ('refusal' in placed) return placed;
  if (('byItsOwnRules' in placed) || ('splitsInto' in placed)) return { byItsOwnRules: true, };
  /**
   The sidecar's new name. A sidecar whose name is its subject's with `_tests` on it follows the subject's new name, and
   its `#[path]` line follows with it. Every other sidecar keeps the name its own `#[path]` line gives, because 370 of
   this crate's `#[path]`-declared sidecars are declared by a file whose name is not their own prefix.
   */
  const followsTheName: boolean = (file.module === `${subject.module}_tests`)
    && (!isIndex({ module: subjectFile.module, },));
  return {
    row: {
      crate: placed.row.crate,
      folder: placed.row.folder,
      file: followsTheName ? `${placed.row.file}_tests` : file.module,
    },
    rule: `the sidecar rule, which follows ${subject.module} (${subject.how})`,
  };
}

/**
 The row a caller's own order names for a sidecar's subject, and nothing when the caller handed no order.

 @param options - the caller's order and the subject it is asked about

 @returns the row that order names, and nothing when it names none

 @example
 ```ts
 const named = theSubjectByTheCallersOrder({ ask: placeTheSubject, subject });
 ```
 */
function theSubjectByTheCallersOrder({
  ask,
  subject,
}: {
  readonly ask?: TheCallersOrderForASubject;
  readonly subject: SourceFile;
},): { readonly row?: PlacementRowAnswer; } {
  if (ask === undefined) return {};
  return ask(subject,);
}

/**
 Whether a file follows a subject of its own, which is what a sidecar does and what a test target's root does not.

 A test target's root ends in `_tests.rs`, so its name reads as a sidecar's, and the crate's manifest names it where it
 stands: it follows no subject and the row of its own places it.

 @param file - the file

 @returns whether the file ends in `_tests.rs` and is no test target's root

 @example
 ```ts
 isASidecarThatFollowsASubject({ file: { module: 'lock_tests', testTarget: false, } }); // true
 ```
 */
function isASidecarThatFollowsASubject({ file, }: {
  readonly file: SourceFile;
},): boolean {
  if (!file.sidecar) return false;
  return !file.testTarget;
}

/**
 The row of a sidecar's subject when that subject is itself a sidecar, which follows its own subject in turn.

 A folder holds sidecars a sidecar declares, as `binary_conflict_side_hardening_tests.rs` is declared by
 `binary_conflict_side_tests.rs`, which the crate's test target declares in turn. The chain ends at the file a row places,
 and a chain that runs in a circle or outlasts `MOST_SUBJECTS_IN_A_CHAIN` is refused rather than followed.

 @param options - what the chain's step was given, and the sidecar, its subject and the chain so far

 @returns the end of the chain's row, the sentence that refuses the chain, or nothing when the chain's subject has no place

 @example
 ```ts
 theRowOfASubjectSidecar({ data, decided, folder, files, declarations, file, subjectFile, group, programCrate: 'cli', sourceFolder: 'native', own, followed });
 ```
 */
function theRowOfASubjectSidecar({
  data,
  decided,
  folder,
  files,
  declarations,
  file,
  subjectFile,
  group,
  programCrate,
  sourceFolder,
  own,
  followed,
  placeTheSubject,
}: {
  readonly data: PlacementData;
  readonly decided: ReadonlyMap<string, PlacementRow>;
  readonly folder: string;
  readonly files: readonly SourceFile[];
  readonly declarations: ReadonlyMap<string, string>;
  readonly file: SourceFile;
  readonly subjectFile: SourceFile;
  readonly group?: TheGroupOfEachTargetFolder | undefined;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly own: TheFolderAFileStandsIn;
  readonly followed: ReadonlySet<string>;
  readonly placeTheSubject?: TheCallersOrderForASubject;
}): OneFilesPlacement {
  if (followed.has(subjectFile.module,)) {
    return {
      refusal: `'${file.path}' follows ${subjectFile.module}, whose chain of subjects runs in a circle: its subject cannot be followed to a place`,
    };
  }
  if (followed.size >= MOST_SUBJECTS_IN_A_CHAIN) {
    return {
      refusal: `'${file.path}' follows a chain of subjects longer than ${String(MOST_SUBJECTS_IN_A_CHAIN,)} sidecars, so its subject cannot be followed to a place`,
    };
  }
  /**
   The step's own row, or nothing when the rules of its own module decide that step.
   */
  const placed: OneFilesPlacement = placementRowOfOneFile({
    data,
    decided,
    folder,
    files,
    declarations,
    file: subjectFile,
    ...(group === undefined ? {} : { group, }),
    programCrate,
    sourceFolder,
    own,
    chain: new Set([
      ...followed,
      subjectFile.module,
    ],),
    ...(placeTheSubject === undefined ? {} : { placeTheSubject, }),
  },);
  if (('byItsOwnRules' in placed) || ('splitsInto' in placed)) {
    /**
     The caller's own order for the end of the chain, when it reads a file's place differently: a reading that knows a
     file already standing where a row sends it places the subject where it stands.
     */
    const byTheCallersOrder: { readonly row?: PlacementRowAnswer; } = theSubjectByTheCallersOrder({
      ...(placeTheSubject === undefined ? {} : { ask: placeTheSubject, }),
      subject: subjectFile,
    },);
    if (byTheCallersOrder.row !== undefined) return byTheCallersOrder.row;
    return rowByItsOwnModule({
      data,
      decided,
      folder,
      files,
      file: subjectFile,
      ...(group === undefined ? {} : { group, }),
      programCrate,
      sourceFolder,
      own: own ?? theFolderTheFileStandsIn({
        data,
        file: subjectFile,
        folder,
      },),
    },);
  }
  return placed;
}

/**
 The path a placed file takes, under `src/`.

 A file of a group's folder takes the shelf's folder too, and a file of an entry or a crate root takes neither: the entry's
 name is the shelf's own.

 @param options - the source root's path under `src/`, the shelf's name or nothing, the target folder's name and the new
 file name

 @returns the path under `src/`

 @example
 ```ts
 targetPath({ sourceFolder: 'native', shelf: undefined, folder: 'the_lock', file: 'index_lock' }); // 'native/the_lock/index_lock.rs'
 targetPath({ sourceFolder: 'native', shelf: 'a_group', folder: 'the_lock', file: 'index_lock' }); // 'native/a_group/the_lock/index_lock.rs'
 ```
 */
export function targetPath({ sourceFolder, shelf, folder, file, }: {
  readonly sourceFolder: string;
  readonly shelf: string | undefined;
  readonly folder: string;
  readonly file: string;
},): string {
  return underSourceRoot({
    sourceFolder,
    path: shelf === undefined ? `${folder}/${file}.rs` : `${shelf}/${folder}/${file}.rs`,
  },);
}

/**
 The whole path of one row's file, and the shelf that path takes, or the sentence that refuses it.
 */
type WholePath = { readonly path: string; readonly shelf: string | undefined; } | { readonly refusal: string; };

/**
 The whole path one row gives a file: the source root, the shelf and the target folder for a folder of a group, the
 target folder alone for an entry, and the crate's own root for a row whose folder is empty.

 A crate name the lifts file and the group file both leave out is refused, and so is a target folder the group file has
 no row for: a move that wrote a path for either would put a file where no data says it stands.

 @param options - the row, the group file, the program crate's name, the source root and the file's path for the sentence

 @returns the file's path under `src/` and its shelf, or the refusal naming the file and what is missing

 @example
 ```ts
 wholePathOfRow({ row: { crate: 'cli', folder: 'the_lock', file: 'index_lock' }, group, programCrate: 'cli', sourceFolder: 'native', source: 'lock/index_lock.rs' });
 ```
 */
function wholePathOfRow({ row, group, programCrate, sourceFolder, source, }: {
  readonly row: PlacementRow;
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly source: string;
},): WholePath {
  /**
   The row's own key in the group file, which every target folder but a library's has.
   */
  const key: string = `${row.crate}/${row.folder}`;
  /**
   The crate's own row in the group file, or nothing when the file holds none for it.
   */
  const library = group.libraries.get(row.crate,);
  if (row.crate !== programCrate && library === undefined) {
    return {
      refusal: `'${source}' places into crate '${row.crate}', which neither layout-placement/the-libraries-the-split-lifts.json nor layout-placement/the-group-of-each-target-folder.json names: the data places no file under a crate name nothing holds`,
    };
  }
  if (row.folder === '') {
    if (row.crate !== programCrate) {
      return {
        refusal: `'${source}' places into the root of crate '${row.crate}', and this tool places only the program crate's root files: a library's root file follows its lift`,
      };
    }
    return {
      path: `${row.file}.rs`,
      shelf: undefined,
    };
  }
  /**
   The target folder's own path under `src/`, which is the file's path without the file's name.
   */
  const folderPath: { readonly path: string; readonly shelf: string | undefined; readonly missing: 'folder' | 'shelf' | undefined; } = targetFolderPath({
    group,
    crate: row.crate,
    folder: row.folder,
    sourceFolder,
  },);
  if (folderPath.missing !== undefined) {
    return {
      refusal: folderPath.missing === 'folder'
        ? `'${source}' places into '${key}', which layout-placement/the-group-of-each-target-folder.json does not hold as a target folder: the move writes no path for a folder the data gives no shelf`
        : `'${source}' places into '${key}', whose shelf '${folderPath.path}' neither the group file's shelves nor its libraries hold: the move writes no path for a level nothing names`,
    };
  }
  return {
    path: `${folderPath.path}/${row.file}.rs`,
    shelf: folderPath.shelf,
  };
}

/**
 The path one target folder has after the move, under `src/`, and the shelf its files' module paths take.

 A folder of a group takes the shelf's folder and its own; an entry takes its own alone, because its name is the shelf's.
 A lifted library's folder takes the library's spelled folder, and a folded library's folder takes the shelf the group
 file's own row gives.

 @param options - the group file, the crate and folder the row names, and the source root

 @returns the folder's path, its shelf, and which of the two the group file leaves out when it holds no row for it

 @example
 ```ts
 targetFolderPath({ group, crate: 'cli', folder: 'the_lock', sourceFolder: 'native' });
 ```
 */
export function targetFolderPath({ group, crate, folder, sourceFolder, }: {
  readonly group: TheGroupOfEachTargetFolder;
  readonly crate: string;
  readonly folder: string;
  readonly sourceFolder: string;
},): { readonly path: string; readonly shelf: string | undefined; readonly missing: 'folder' | 'shelf' | undefined; } {
  /**
   The crate's own row in the group file, which says what its folders are.
   */
  const library = group.libraries.get(crate,);
  /**
   The shelf the path takes: a lifted library's own spelled folder, and otherwise the shelf the group file's row gives.
   */
  const lifted: string | undefined = library !== undefined && library.stands === 'lifted' ? library.spelled_as : undefined;
  const shelf: string | undefined = lifted ?? group.rows.get(`${crate}/${folder}`,)?.stands_under;
  if (shelf === undefined) {
    return {
      path: '',
      shelf: undefined,
      missing: 'folder',
    };
  }
  if (lifted !== undefined) {
    return {
      path: underSourceRoot({
        sourceFolder,
        path: `${lifted}/${folder}`,
      },),
      shelf: lifted,
      missing: undefined,
    };
  }
  /**
   The kind the shelf's own row gives, which decides whether the shelf is a folder of its own or the target folder alone.
   */
  const kind: string | undefined = group.shelves.get(shelf,)?.kind;
  if (kind === undefined) {
    return {
      path: shelf,
      shelf,
      missing: 'shelf',
    };
  }
  return {
    path: underSourceRoot({
      sourceFolder,
      path: kind === 'entry' ? folder : `${shelf}/${folder}`,
    },),
    shelf: kind === 'entry' ? undefined : shelf,
    missing: undefined,
  };
}

/**
 One file's placement, built from the row that places it and the group file.

 @param options - the file, the row, the rule sentence, the group file, the program crate's name and the source root

 @returns the file's placement, or the sentence that refuses the row's target

 @example
 ```ts
 targetOf({ file, row, rule, group, programCrate: 'cli', sourceFolder: 'native' });
 ```
 */
function targetOf({ file, row, rule, group, programCrate, sourceFolder, }: {
  readonly file: SourceFile;
  readonly row: PlacementRow;
  readonly rule: string;
  readonly group: TheGroupOfEachTargetFolder;
  readonly programCrate: string;
  readonly sourceFolder: string;
  readonly root?: string | undefined;
},): FilePlacement | string {
  const whole: WholePath = wholePathOfRow({
    row,
    group,
    programCrate,
    sourceFolder,
    source: file.path,
  },);
  if ('refusal' in whole) return whole.refusal;
  return {
    source: file.path,
    module: file.module,
    target: whole.path,
    targetModule: row.file,
    targetFolder: row.folder,
    modulePath: row.folder === '' ? '' : whole.shelf === undefined ? row.folder : `${whole.shelf}::${row.folder}`,
    shelf: whole.shelf,
    crate: row.crate,
    rule,
  };
}
