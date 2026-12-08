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
 The plan's placement data, as the three maps a reading of one file's placement needs, and the two lists that say which
 crate names become libraries of their own and which fold into the program.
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
   The group each target folder of the program stands under, with the empty text for a folder the data puts directly
   under the program's `src`: a folder with no entry here has no group the data gives it.
   */
  readonly groups: ReadonlyMap<string, string>;
  /**
   Each decided row, keyed by the file's path under `src`.
   */
  readonly decided: ReadonlyMap<string, PlacementRow>;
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
