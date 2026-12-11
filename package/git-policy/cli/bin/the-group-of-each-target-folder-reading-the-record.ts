/**
 The group file read on its own into the shelves, the libraries and the rows a reading uses, from the path a caller
 names.

 The mover reads the record this way, because it is handed the file's path (a fixture names its own) and needs the
 shelves, the rows and the libraries without the placement data and the decided rows the whole check also reads.

 Unapproved and non-final: the owner declares completion.
 */
import {
  THE_LIFTED_LIBRARIES,
  TheGroupOfEachTargetFolderError,
  type Library,
  type Shelf,
  type TargetRow,
  type TheGroupOfEachTargetFolder,
  isARecord,
} from './the-group-of-each-target-folder-what-the-record-holds.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';

//region Reading the record

/**
 The texts of one string list, read from an object member, with anything that is not a string left out.

 @param value - the member's value

 @returns the strings the member holds, and an empty list when it is no array

 @example
 ```ts
 const names = textsOf(['a', 'b']);
 ```
 */
function textsOf(value: unknown,): readonly string[] {
  if (!Array.isArray(value,))
    return [];
  return value.filter(function isText(one): one is string {
    return (typeof one) === 'string';
  },);
}

/**
 Read the two lists the lifts file holds.

 @param parsed - the lifts file as it parsed

 @returns the crate names folded into the program and the ones lifted later, in lift order

 @throws TheGroupOfEachTargetFolderError when the file holds neither list

 @example
 ```ts
 const { folded, lifted } = librariesOf(lifts);
 ```
 */
export function librariesOf(parsed: Readonly<Record<string, unknown>>,): {
  readonly folded: ReadonlySet<string>;
  readonly lifted: readonly string[];
} {
  /**
   The crate names the file folds into the program.
   */
  const folded = textsOf(parsed['folded into the program'],);
  /**
   The crate names the file lifts later, in lift order.
   */
  const lifted = textsOf(parsed['lifted, in the order of the lifts'],);
  if ((folded.length === 0) || (lifted.length === 0)) {
    throw new TheGroupOfEachTargetFolderError([
      `${THE_LIFTED_LIBRARIES} holds no list of folded or of lifted crate names`,
    ],);
  }
  return {
    folded: new Set(folded,),
    lifted,
  };
}

/**
 Read one member of an object as a shelf, keeping its kind, its sentence and its children.

 @param name - the shelf's own name, which a refusal prints

 @param value - the member's value

 @returns the shelf as a reading uses it

 @throws TheGroupOfEachTargetFolderError when the member is no shelf
 */
function shelfOf({
  name,
  value,
}: {
  readonly name: string;
  readonly value: unknown;
},): Shelf {
  if (!isARecord(value,))
    throw new TheGroupOfEachTargetFolderError([`the shelf ${name} is no object`],);
  /**
   The kind the shelf writes, which a reading refuses unless it is a group or an entry.
   */
  const kind: unknown = value.kind;
  /**
   The sentence saying what the shelf is for.
   */
  const purpose: unknown = value.purpose;
  if ((kind !== 'group') && (kind !== 'entry'))
    throw new TheGroupOfEachTargetFolderError([`the shelf ${name} is neither a group nor an entry`],);
  if (((typeof purpose) !== 'string') || (purpose === ''))
    throw new TheGroupOfEachTargetFolderError([`the shelf ${name} has no purpose sentence`],);
  return {
    kind,
    purpose,
    children: textsOf(value.children,),
  };
}

/**
 Read one row of the record.

 @param key - the row's key, which is `crate/folder`

 @param value - the row's value

 @returns the row as a reading uses it, whose `what_it_holds` is absent when the row holds none

 @throws TheGroupOfEachTargetFolderError when the row lacks one of its four strings
 */
function rowOfRecord({
  key,
  value,
}: {
  readonly key: string;
  readonly value: unknown;
},): TargetRow {
  if (!isARecord(value,))
    throw new TheGroupOfEachTargetFolderError([`the row ${key} is no object`],);
  /**
   The crate the row's folder belongs to.
   */
  const crate: unknown = value.crate;
  /**
   The target folder's own name.
   */
  const folder: unknown = value.folder;
  /**
   The shelf the folder stands under.
   */
  const standsUnder: unknown = value.stands_under;
  /**
   The sentence saying why the folder stands where it does.
   */
  const why: unknown = value.why;
  if (((typeof crate) !== 'string') || ((typeof folder) !== 'string')
    || ((typeof standsUnder) !== 'string')
    || ((typeof why) !== 'string'))
    {
    throw new TheGroupOfEachTargetFolderError([`the row ${key} does not hold four strings`],);
  }
  /**
   The sentence saying what the folder holds, left absent when the row holds none so that the finding names the folder.
   */
  const whatItHolds: unknown = value.what_it_holds;
  if ((typeof whatItHolds) !== 'string') {
    return {
      crate,
      folder,
      stands_under: standsUnder,
      why,
    };
  }
  return {
    crate,
    folder,
    stands_under: standsUnder,
    why,
    what_it_holds: whatItHolds,
  };
}

/**
 Read one parsed group file into the shelves, the rows and the libraries a reading uses.

 @param record - the parsed record

 @returns the record as a reading uses it

 @throws TheGroupOfEachTargetFolderError when a shelf or a row breaks the shape a reading needs

 @example
 ```ts
 const theGroup = theGroupOfRecord({ record: JSON.parse(text) });
 ```
 */
export function theGroupOfRecord({
  record,
}: {
  readonly record: Readonly<Record<string, unknown>>;
},): TheGroupOfEachTargetFolder {
  /**
   Each shelf of the record, by its own name.
   */
  const shelves = new Map<string, Shelf>();
  for (const [name, value] of Object.entries(isARecord(record.shelves,) ? record.shelves : {},))
    shelves.set(
      name,
      shelfOf({
        name,
        value,
      },),
    );
  /**
   Each library the record writes, by its crate name.
   */
  const libraries = new Map<string, Library>();
  for (const [crate, value] of Object.entries(
    isARecord(record.libraries,) ? record.libraries : {},
  )) {
    if (!isARecord(value,))
      continue;
    /**
     The folder the library's name is spelled as.
     */
    const spelled: unknown = value.spelled_as;
    /**
     Whether the library is lifted later or folded into the program.
     */
    const stands: unknown = value.stands;
    /**
     Whether the placement data places a target folder under the library.
     */
    const holds: unknown = value.holds_target_folders;
    if (((typeof spelled) !== 'string') || ((typeof stands) !== 'string')
      || ((typeof holds) !== 'boolean'))
      continue;
    libraries.set(
      crate,
      {
        spelled_as: spelled,
        stands,
        holds_target_folders: holds,
      },
    );
  }
  /**
   Each row of the record, by the target folder it names.
   */
  const rows = new Map<string, TargetRow>();
  for (const [key, value] of Object.entries(isARecord(record.target_folders,) ? record.target_folders : {},))
    rows.set(
      key,
      rowOfRecord({
        key,
        value,
      },),
    );
  return {
    shelves,
    libraries,
    rows,
  };
}

/**
 Read the record of the group file on its own, from the path a caller names.

 The mover reads the record this way, because it is handed the file's path (a fixture names its own) and needs the
 shelves, the rows and the libraries without the placement data and the decided rows this check also reads.

 @param path - the record file's path

 @returns the shelves, the rows and the libraries the record holds

 @throws TheGroupOfEachTargetFolderError when the file cannot be read, is no object, or holds a shelf or a row that
 breaks the shape a reading needs

 @example
 ```ts
 const theGroup = await readGroupRecord({ path: 'layout-placement/the-group-of-each-target-folder.json' });
 ```
 */
export async function readGroupRecord({
  path,
}: {
  readonly path: string;
},): Promise<TheGroupOfEachTargetFolder> {
  /**
   The record as it parsed.
   */
  const record: unknown = JSON.parse(await readText({ path, },),);
  if (!isARecord(record,))
    throw new TheGroupOfEachTargetFolderError([`${path} holds no object`],);
  return theGroupOfRecord({ record, },);
}

//endregion Reading the record
