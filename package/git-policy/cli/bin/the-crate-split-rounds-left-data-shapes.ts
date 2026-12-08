/**
 The shapes one row of the plan's placement data has, and the guards a reading of that data asks before it uses one.

 A planning row is an array of three strings; a decided row is an object of four, of which the fourth says why. One
 reading of either shape serves every file, so no round carries a copy.
 */

/**
 Where one file of the crate goes: the crate, the target folder and the file name the plan gives it.
 */
export type PlacementRow = {
  readonly crate: string;
  readonly folder: string;
  readonly file: string;
};

/**
 Where one target folder stands inside its crate: its path under that crate's `src` folder, and the folder's key when the
 file holds no row for it.
 */
export type TargetFolderStanding = {
  /**
   The folder's path inside its crate, and the empty text for a file the row puts at the crate's root.
   */
  readonly folder: string;
  /**
   The `crate/folder` key the file holds no row for, absent when it holds one: the folder is then no place a reading can
   compare.
   */
  readonly missing?: string;
};

/**
 Where every target folder of the plan's data stands, read from the file that names each one's shelf.
 */
export type WhereEachTargetFolderStands = {
  /**
   Where one row's target folder stands inside its crate, and the key the file holds no row for.
   */
  readonly standingOf: (row: PlacementRow,) => TargetFolderStanding;
  /**
   The crate each spelled folder names, for the libraries the split lifts: a crate name with hyphens is no folder name of
   a Rust module tree, so a library's files stand under the folder its own row spells.
   */
  readonly crateOfSpelledFolder: ReadonlyMap<string, string>;
  /**
   How many target folders the file holds, which the line prints so a reader sees what the reading covers.
   */
  readonly rows: number;
};

/**
 The plan's placement data, as the maps a reading of one file's placement needs, and the two lists that say which crate
 names become libraries of their own and which fold into the program.
 */
export type PlacementData = {
  /**
   Each module's row, keyed by the module name the planning data knows.
   */
  readonly placements: ReadonlyMap<string, PlacementRow>;
  /**
   Each source folder's targets, keyed by its path under `src`, each written `crate/folder`.
   */
  readonly folderTargets: ReadonlyMap<string, readonly string[]>;
  /**
   Where each target folder stands after the move, read from the file the project decides it in: absent when that file
   could not be read, and then `standsProblem` says what it lacked.
   */
  readonly stands?: WhereEachTargetFolderStands;
  /**
   Why the file that names each target folder's shelf could not be read, absent when it was. A round that compares a file
   with the whole path its placement names refuses on this rather than comparing the tree with a place no decision gives
   it.
   */
  readonly standsProblem?: string;
  /**
   Each decided row, keyed by the file's path under `src`.
   */
  readonly decided: ReadonlyMap<string, PlacementRow>;
  /**
   The roots of the crate's test targets, as their paths under the crate's `src` folder, absent when the reading was handed
   no tree to read the manifest from.

   The crate's `Cargo.toml` names each with a `[[test]]` path, and such a file is no sidecar: no `#[path]` line and no
   `mod` line declares one, and a decided row of its own plans it (`layout-placement/README.md`, the sidecar paragraph).
   */
  readonly testTargets?: ReadonlySet<string>;
  /**
   The libraries that become packages of their own, in the order the plan lifts them.
   */
  readonly lifted: readonly string[];
  /**
   The crate names of the placement data whose files fold into the program, the plan keeping them as folders of the
   program rather than as packages of their own.
   */
  readonly folded: readonly string[];
  /**
   Why the list of lifted libraries could not be read, absent when it was: a round that needs the lift order refuses on
   it, and a round that reads only a file's place takes its own reading anyway.
   */
  readonly liftedLibrariesProblem?: string;
};

/**
 Whether a value the plan's file parsed to is an object a reading may look into.

 @param value - the value to ask about

 @returns true when the value is an object and not nothing

 @example
 ```ts
 const held = isAnObject(JSON.parse('{}'));
 ```
 */
export function isAnObject(value: unknown,): value is object {
  if ((typeof value) !== 'object')
    return false;
  return value !== null;
}

/**
 One member of an object, when the object holds it and it is an object itself.

 @param holder - the object to read

 @param name - the member's name

 @returns the member, and nothing when the object holds no such member or it is no object

 @example
 ```ts
 const placements = memberOf({ holder: after, name: 'placements' });
 ```
 */
export function memberOf({
  holder,
  name,
}: {
  readonly holder: object;
  readonly name: string;
},): { readonly member?: object } {
  /**
   The entry of that name, when the object holds one.
   */
  const held = Object.entries(holder,)
    .find(function named(entry) {
      return entry[0] === name;
    },);
  if (held === undefined)
    return {};
  /**
   This member's value, which a reading uses only when it is an object itself.
   */
  const value: unknown = held.at(1,);
  return isAnObject(value,) ? { member: value, } : {};
}

/**
 The crate, folder and file one row of the data names.

 A planning row is an array of three strings; a decided row is an object of four, of which the fourth says why.

 @param row - the row as the data holds it

 @returns the row as a reading uses it, and nothing when the row is not three strings

 @example
 ```ts
 const placed = rowOf(['cli', 'reading_a_command', 'reading_a_command']);
 ```
 */
export function rowOf(row: unknown,): { readonly row?: PlacementRow } {
  if (Array.isArray(row,)) {
    /**
     The three strings a planning row is written as.
     */
    const [crate, folder, file,] = row as readonly unknown[];
    if (((typeof crate) === 'string') && ((typeof folder) === 'string')
      && ((typeof file) === 'string')) {
      return {
        row: {
          crate,
          folder,
          file,
        },
      };
    }
    return {};
  }
  if (!isAnObject(row,))
    return {};
  /**
   The three strings a decided row writes, beside the sentence that says why.
   */
  const decided = Object.entries(row,);
  /**
   One named member of that row, and an empty text when the row holds none.

   @param name - the member's name

   @returns that member's text, and an empty text when the row holds none of that name

   @example
   ```ts
   const crate = textOf('crate');
   ```
   */
  function textOf(name: string,): string {
    /**
     The entry of that name.
     */
    const entry = decided.find(function named(candidate) {
      return candidate[0] === name;
    },);
    if (entry === undefined)
      return '';
    /**
     That member's value.
     */
    const value: unknown = entry.at(1,);
    return (typeof value) === 'string' ? value : '';
  }
  /**
   The crate the row names, which is what tells a decided row from any other object.
   */
  const crate = textOf('crate',);
  if (crate === '')
    return {};
  return {
    row: {
      crate,
      folder: textOf('folder',),
      file: textOf('file',),
    },
  };
}
