/**
 The shelf each target folder of the placement data stands under, read from the two record files beside it and checked
 whole.

 What the record holds, and why a shelf is a group or an entry of one folder, is
 `layout-placement/the-group-of-each-target-folder.json` and `layout-placement/README.md`. This module reads those two
 files, the placement data and the rows under `layout-placement/decided/`, and answers with every way they disagree:

 - a target folder one of those four sources names and the record has no row for,
 - a row or a child that names a folder none of them holds,
 - a group that holds one folder only,
 - a name that is not a Rust module name,
 - a row whose shelf is not the shelf that names it,
 - a library crate whose spelled folder or whose own rows disagree with the lifts file.

 Nothing here moves a file or reads the tree's sources: the placement data is a goal, and this is the goal's own shape.
 */
import { join, } from 'node:path';

import {
  isAnObject,
  memberOf,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { decidedRowsOf, } from './the-crate-split-rounds-left-decided-rows.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';

//region Where the records stand

/**
 The record this module checks: one row for each target folder of the placement data, and the shelf it stands under.
 */
export const THE_GROUP_FILE: string
  = 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json';

/**
 The decision naming the five libraries lifted later and the four folded into the program.
 */
export const THE_LIFTED_LIBRARIES: string
  = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The plan's placement data, whose `after_the_reformat` rows name every target folder the record must hold.
 */
export const THE_PLACEMENT_DATA: string = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The rows the coordinating session decided, whose target folders the record must hold like any other.
 */
export const THE_DECIDED_ROWS: string = 'package/git-policy/cli/layout-placement/decided';

//endregion Where the records stand

//region What the record holds

/**
 Whether a shelf is a group of two or more folders, or an entry of one folder that sits directly in `src/`.
 */
export type ShelfKind = 'group' | 'entry';

/**
 One shelf: its kind, the sentence saying what it is for, and the folders it holds.
 */
export type Shelf = {
  readonly kind: ShelfKind;
  readonly purpose: string;
  readonly children: readonly string[];
};

/**
 One library crate: how its name is spelled as a folder, whether it is lifted or folded, and whether the data places a
 target folder under it.
 */
export type Library = {
  readonly spelled_as: string;
  readonly stands: string;
  readonly holds_target_folders: boolean;
};

/**
 One row of the record: the crate and folder the placement data gives, the shelf, and the sentence saying why.
 */
export type TargetRow = {
  readonly crate: string;
  readonly folder: string;
  readonly stands_under: string;
  readonly why: string;
};

/**
 The record as a reading uses it.
 */
export type TheGroupOfEachTargetFolder = {
  readonly shelves: ReadonlyMap<string, Shelf>;
  readonly libraries: ReadonlyMap<string, Library>;
  readonly rows: ReadonlyMap<string, TargetRow>;
};

/**
 The lists the placement data, the decided rows and the lifts file give the check.
 */
export type PlacementLists = {
  /** every target folder the four row sources name, written `crate/folder` */
  readonly targets: ReadonlySet<string>;
  /** the crate names that fold into the program */
  readonly folded: ReadonlySet<string>;
  /** the crate names lifted later, in lift order */
  readonly lifted: readonly string[];
};

/**
 A name that is no Rust module name, which a folder of this crate cannot be.

 A module name begins with a lowercase letter and holds lowercase letters, digits and underscores only, and it is no Rust
 keyword, because a folder named for one cannot be declared as a module.
 */
const MODULE_NAME = /^[a-z][a-z0-9_]*$/;

/**
 The words Rust keeps for itself, which are no module name even when they read like one.
 */
const RUST_KEYWORDS: ReadonlySet<string> = new Set([
  'abstract',
  'as',
  'async',
  'await',
  'become',
  'box',
  'break',
  'const',
  'continue',
  'crate',
  'do',
  'dyn',
  'else',
  'enum',
  'extern',
  'false',
  'final',
  'fn',
  'for',
  'if',
  'impl',
  'in',
  'let',
  'loop',
  'macro',
  'match',
  'mod',
  'move',
  'mut',
  'override',
  'priv',
  'pub',
  'ref',
  'return',
  'self',
  'Self',
  'static',
  'struct',
  'super',
  'trait',
  'true',
  'try',
  'type',
  'typeof',
  'unsafe',
  'unsized',
  'use',
  'virtual',
  'where',
  'while',
  'yield',
],);

/**
 A record that does not hold every target folder, or holds one it should not.

 The message names each finding, one to a line, so a person reads what stands wrong rather than that something does.
 */
export class TheGroupOfEachTargetFolderError extends Error {
  /**
   The findings this check made, in the order it made them.
   */
  readonly findings: readonly string[];

  /**
   @param findings - the findings to report, each naming the folder or the name it is about
   */
  constructor(findings: readonly string[],) {
    super([
      `${THE_GROUP_FILE} does not hold what the placement data, the decided rows and the lifts file ask of it:`,
      ...findings.map(function oneLine(finding) {
        return `  ${finding}`;
      },),
    ].join('\n',),);
    this.name = 'TheGroupOfEachTargetFolderError';
    this.findings = findings;
  }
}

//endregion What the record holds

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
 Every target folder the three row sources of the placement data name.

 A placement row writes its target as a crate and a folder; the folder placement and the new folder list write theirs as
 `crate/folder` already. A row whose folder is empty places a file at a crate's root, which is no target folder.

 @param afterTheReformat - the plan's `after_the_reformat` object

 @returns every target folder, written `crate/folder`

 @example
 ```ts
 const targets = targetFoldersOf({ afterTheReformat: after });
 ```
 */
export function targetFoldersOf({
  afterTheReformat,
}: {
  readonly afterTheReformat: object;
},): ReadonlySet<string> {
  /**
   The targets every source of the data names.
   */
  const targets = new Set<string>();
  /**
   The rows of one module each, whose first two entries are the crate and the folder.
   */
  const { member: placements, } = memberOf({
    holder: afterTheReformat,
    name: 'placements',
  },);
  for (const row of Object.values(placements ?? {},)) {
    if (!Array.isArray(row,))
      continue;
    const [crate, folder,] = row as readonly unknown[];
    if ((typeof crate) !== 'string' || (typeof folder) !== 'string' || folder === '')
      continue;
    targets.add(`${crate}/${folder}`,);
  }
  /**
   The targets of each source folder, which each row writes whole.
   */
  const { member: folders, } = memberOf({
    holder: afterTheReformat,
    name: 'folder_placement',
  },);
  for (const written of Object.values(folders ?? {},)) {
    if (!Array.isArray(written,))
      continue;
    for (const row of written) {
      if (!isAnObject(row,) || !('target' in row))
        continue;
      const target: unknown = row.target;
      if ((typeof target) === 'string')
        targets.add(target,);
    }
  }
  /**
   The target folders the rescan added since the last table.
   */
  const { member: added, } = memberOf({
    holder: afterTheReformat,
    name: 'new_target_folders',
  },);
  for (const one of Object.keys(added ?? {},)) targets.add(one,);
  return targets;
}

/**
 The target folders the decided rows give, each written `crate/folder`.

 A decided row places a file the placement data's rules do not reach, and the folder it names is a target folder like any
 other. A row whose folder is empty places a file at its crate's root, which is no target folder.

 @param decided - every decided row, as `decidedRowsOf` reads them

 @returns the target folders those rows name

 @example
 ```ts
 const targets = decidedTargetFoldersOf({ decided: await decidedRowsOf({ root: '/repo' }) });
 ```
 */
export function decidedTargetFoldersOf({
  decided,
}: {
  readonly decided: ReadonlyMap<string, { readonly crate: string; readonly folder: string }>;
},): ReadonlySet<string> {
  /**
   The folders those rows send a file to.
   */
  const targets = new Set<string>();
  for (const row of decided.values()) {
    if (row.folder === '' || row.crate === '')
      continue;
    targets.add(`${row.crate}/${row.folder}`,);
  }
  return targets;
}

/**
 Read the two lists the lifts file holds.

 @param parsed - the lifts file as it parsed

 @returns the crate names folded into the program and the ones lifted later, in lift order

 @throws TheGroupOfEachTargetFolderError when the file holds neither list
 */
function librariesOf(parsed: object,): {
  readonly folded: ReadonlySet<string>;
  readonly lifted: readonly string[];
} {
  const folded = textsOf((parsed as Record<string, unknown>)['folded into the program'],);
  const lifted = textsOf((parsed as Record<string, unknown>)['lifted, in the order of the lifts'],);
  if (folded.length === 0 || lifted.length === 0) {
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
  if (!isAnObject(value,))
    throw new TheGroupOfEachTargetFolderError([`the shelf ${name} is no object`],);
  const held = value as Record<string, unknown>;
  const kind: unknown = held.kind;
  const purpose: unknown = held.purpose;
  if (kind !== 'group' && kind !== 'entry')
    throw new TheGroupOfEachTargetFolderError([`the shelf ${name} is neither a group nor an entry`],);
  if ((typeof purpose) !== 'string' || purpose === '')
    throw new TheGroupOfEachTargetFolderError([`the shelf ${name} has no purpose sentence`],);
  return {
    kind,
    purpose,
    children: textsOf(held.children,),
  };
}

/**
 Read one row of the record.

 @param key - the row's key, which is `crate/folder`

 @param value - the row's value

 @returns the row as a reading uses it

 @throws TheGroupOfEachTargetFolderError when the row lacks one of its four strings
 */
function rowOfRecord({
  key,
  value,
}: {
  readonly key: string;
  readonly value: unknown;
},): TargetRow {
  if (!isAnObject(value,))
    throw new TheGroupOfEachTargetFolderError([`the row ${key} is no object`],);
  const held = value as Record<string, unknown>;
  const crate: unknown = held.crate;
  const folder: unknown = held.folder;
  const standsUnder: unknown = held.stands_under;
  const why: unknown = held.why;
  if ((typeof crate) !== 'string' || (typeof folder) !== 'string' || (typeof standsUnder) !== 'string'
    || (typeof why) !== 'string')
  {
    throw new TheGroupOfEachTargetFolderError([`the row ${key} does not hold four strings`],);
  }
  return {
    crate,
    folder,
    stands_under: standsUnder,
    why,
  };
}

/**
 Read the record of the group file on its own, from the path a caller names.

 The mover reads the record this way, because it is handed the file's path (a fixture names its own) and needs the
 shelves, the rows and the libraries without the placement data and the decided rows this check also reads.

 @param options - the record file's path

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
  if (!isAnObject(record,))
    throw new TheGroupOfEachTargetFolderError([`${path} holds no object`],);
  return theGroupOfRecord({ record, },);
}

/**
 Read one parsed group file into the shelves, the rows and the libraries a reading uses.

 @param options - the parsed record

 @returns the record as a reading uses it

 @throws TheGroupOfEachTargetFolderError when a shelf or a row breaks the shape a reading needs

 @example
 ```ts
 const theGroup = theGroupOfRecord({ record: JSON.parse(text) });
 ```
 */
function theGroupOfRecord({
  record,
}: {
  readonly record: object;
},): TheGroupOfEachTargetFolder {
  const recordAsRead = record as Record<string, unknown>;
  /**
   Each shelf of the record, by its own name.
   */
  const shelves = new Map<string, Shelf>();
  for (const [name, value] of Object.entries(isAnObject(recordAsRead.shelves,) ? recordAsRead.shelves : {},))
    shelves.set(name, shelfOf({
      name,
      value,
    },),);
  /**
   Each library the record writes, by its crate name.
   */
  const libraries = new Map<string, Library>();
  for (const [crate, value] of Object.entries(
    isAnObject(recordAsRead.libraries,) ? recordAsRead.libraries : {},
  )) {
    if (!isAnObject(value,))
      continue;
    const held = value as Record<string, unknown>;
    const spelled: unknown = held.spelled_as;
    const stands: unknown = held.stands;
    const holds: unknown = held.holds_target_folders;
    if ((typeof spelled) !== 'string' || (typeof stands) !== 'string' || (typeof holds) !== 'boolean')
      continue;
    libraries.set(crate, {
      spelled_as: spelled,
      stands,
      holds_target_folders: holds,
    },);
  }
  /**
   Each row of the record, by the target folder it names.
   */
  const rows = new Map<string, TargetRow>();
  for (const [key, value] of Object.entries(isAnObject(recordAsRead.target_folders,) ? recordAsRead.target_folders : {},))
    rows.set(key, rowOfRecord({
      key,
      value,
    },),);
  return {
    shelves,
    libraries,
    rows,
  };
}

/**
 Read the record, the placement data, the decided rows and the lifts file from one repository root.

 @param root - repository root every one of them is read from

 @returns the record as a reading uses it, and the lists the placement data, the decided rows and the lifts file give

 @throws TheGroupOfEachTargetFolderError when a file cannot be read or holds no object

 @example
 ```ts
 const read = await readTheGroupOfEachTargetFolder({ root: '/repo' });
 ```
 */
export async function readTheGroupOfEachTargetFolder({
  root,
}: {
  readonly root: string;
},): Promise<{
  readonly theGroup: TheGroupOfEachTargetFolder;
  readonly placement: PlacementLists;
}> {
  /**
   The record as it parsed.
   */
  const record: unknown = JSON.parse(await readText({ path: join(
    root,
    THE_GROUP_FILE,
  ), },),);
  /**
   The lifts file as it parsed.
   */
  const lifts: unknown = JSON.parse(await readText({ path: join(
    root,
    THE_LIFTED_LIBRARIES,
  ), },),);
  /**
   The placement data as it parsed, of which the rows under `after_the_reformat` are read.
   */
  const plan: unknown = JSON.parse(await readText({ path: join(
    root,
    THE_PLACEMENT_DATA,
  ), },),);
  if (!isAnObject(record,))
    throw new TheGroupOfEachTargetFolderError([`${THE_GROUP_FILE} holds no object`],);
  if (!isAnObject(lifts,))
    throw new TheGroupOfEachTargetFolderError([`${THE_LIFTED_LIBRARIES} holds no object`],);
  if (!isAnObject(plan,))
    throw new TheGroupOfEachTargetFolderError([`${THE_PLACEMENT_DATA} holds no object`],);
  const after: unknown = (plan as Record<string, unknown>).after_the_reformat;
  if (!isAnObject(after,))
    throw new TheGroupOfEachTargetFolderError([`${THE_PLACEMENT_DATA} holds no after_the_reformat object`],);

  const { shelves, libraries, rows, } = theGroupOfRecord({ record, },);
  const { folded, lifted, } = librariesOf(lifts,);
  /**
   The target folders of the planning data's three row sources.
   */
  const planned = targetFoldersOf({ afterTheReformat: after, },);
  /**
   The target folders the decided rows add, which no rule of the placement data places.
   */
  const decided = decidedTargetFoldersOf({ decided: await decidedRowsOf({ root, },), },);
  return {
    theGroup: {
      shelves,
      libraries,
      rows,
    },
    placement: {
      targets: new Set([...planned, ...decided,]),
      folded,
      lifted,
    },
  };
}

//endregion Reading the record

//region Checking the record

/**
 Every way the record, the placement data and the lifts file disagree.

 @param theGroup - the record as it was read

 @param placement - the target folders and the library lists

 @returns each finding, naming the folder or the name it is about

 @example
 ```ts
 const findings = findingsOfTheGroup({ theGroup: read.theGroup, placement: read.placement });
 ```
 */
export function findingsOfTheGroup({
  theGroup,
  placement,
}: {
  readonly theGroup: TheGroupOfEachTargetFolder;
  readonly placement: PlacementLists;
},): readonly string[] {
  const findings: string[] = [];
  /**
   The shelf that names each folder, and the one that names it again when two do.
   */
  const shelfOfFolder = new Map<string, string>();
  for (const [name, shelf] of theGroup.shelves) {
    for (const child of shelf.children) {
      const named = shelfOfFolder.get(child,);
      if (named !== undefined)
        findings.push(`the folder ${child} stands under two shelves: ${named} and ${name}`);
      shelfOfFolder.set(child, name,);
    }
  }
  /**
   The folder each lifted library's own folders stand under until its lift.
   */
  const liftedFolderOf = new Map<string, string>();
  for (const [crate, library] of theGroup.libraries) {
    if (library.stands === 'lifted')
      liftedFolderOf.set(crate, library.spelled_as,);
  }

  for (const [key, row] of theGroup.rows) {
    if (!placement.targets.has(key,))
      findings.push(`the row ${key} names a target folder no row source holds`);
    const lifted = liftedFolderOf.get(row.crate,);
    if (lifted !== undefined) {
      if (row.stands_under !== lifted)
        findings.push(`the row ${key} stands under ${row.stands_under} and the lifted library ${row.crate} stands under ${lifted}`);
      continue;
    }
    if (!theGroup.shelves.has(row.stands_under,)) {
      findings.push(`the row ${key} stands under ${row.stands_under}, which is no shelf of this file`);
      continue;
    }
    const named = shelfOfFolder.get(row.folder,);
    if (named !== row.stands_under)
      findings.push(`the row ${key} says ${row.stands_under} and the shelf that names it says ${String(named,)}`);
  }

  for (const one of placement.targets) {
    if (!theGroup.rows.has(one,))
      findings.push(`the target folder ${one} has no row`);
    const crate = one.split('/',)[0] ?? '';
    const folder = one.split('/',)[1] ?? '';
    if (liftedFolderOf.has(crate,))
      continue;
    if (!shelfOfFolder.has(folder,))
      findings.push(`the target folder ${one} stands under no shelf`);
  }

  for (const [name, shelf] of theGroup.shelves) {
    if (shelf.kind === 'group' && shelf.children.length < 2)
      findings.push(`the group ${name} holds one folder only, and a group holds two or more`);
    if (shelf.kind === 'entry' && (shelf.children.length !== 1 || shelf.children[0] !== name))
      findings.push(`the entry ${name} is no entry of one folder named for itself`);
    for (const spelled of [name, ...shelf.children,]) {
      if (!MODULE_NAME.test(spelled,) || RUST_KEYWORDS.has(spelled,))
        findings.push(`${spelled} is no Rust module name`);
    }
  }

  for (const [crate, library] of theGroup.libraries) {
    if (library.spelled_as !== crate.replaceAll('-', '_',))
      findings.push(`the crate ${crate} is spelled ${library.spelled_as}`);
    const under = [...placement.targets,].filter(function ofCrate(one) {
      return one.startsWith(`${crate}/`,);
    },);
    if (library.holds_target_folders !== (under.length > 0))
      findings.push(`the library ${crate} says it holds ${library.holds_target_folders ? '' : 'no '}target folders and the data holds ${String(under.length)}`);
    if (!library.holds_target_folders || library.stands !== 'lifted')
      continue;
    for (const one of under) {
      const row = theGroup.rows.get(one,);
      if (row !== undefined && row.stands_under !== library.spelled_as)
        findings.push(`the library folder ${one} does not stand under ${library.spelled_as}`);
    }
  }
  for (const crate of [...placement.folded, ...placement.lifted,]) {
    if (!theGroup.libraries.has(crate,))
      findings.push(`the crate ${crate} has no library row in the record`);
  }
  return findings;
}

/**
 Check the record whole, and refuse it with every finding when it does not hold.

 @param theGroup - the record as it was read

 @param placement - the target folders and the library lists

 @returns nothing, because this call only refuses

 @throws TheGroupOfEachTargetFolderError naming each finding, when the record disagrees with the data

 @example
 ```ts
 checkTheGroupOfThePlacementData({ theGroup: read.theGroup, placement: read.placement });
 ```
 */
export function checkTheGroupOfThePlacementData({
  theGroup,
  placement,
}: {
  readonly theGroup: TheGroupOfEachTargetFolder;
  readonly placement: PlacementLists;
},): void {
  const findings = findingsOfTheGroup({
    theGroup,
    placement,
  },);
  if (findings.length > 0)
    throw new TheGroupOfEachTargetFolderError(findings,);
}

//endregion Checking the record
