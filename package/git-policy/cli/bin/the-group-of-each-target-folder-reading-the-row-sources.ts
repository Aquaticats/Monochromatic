/**
 The target folders the placement data, the decided rows and the lifts file name, and the whole group of each target
 folder read from one repository root.

 The three row sources of the plan's placement data write their targets two ways: a placement row writes a crate and a
 folder, and the folder placement and the new folder list write `crate/folder` whole. A row whose folder is empty places
 a file at a crate's root, which is no target folder.

 Unapproved and non-final: the owner declares completion.
 */
import { join, } from 'node:path';

import {
  isAnObject,
  memberOf,
} from './the-crate-split-rounds-left-data-shapes.ts';
import { decidedRowsOf, } from './the-crate-split-rounds-left-decided-rows.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';
import {
  THE_GROUP_FILE,
  THE_LIFTED_LIBRARIES,
  THE_PLACEMENT_DATA,
  TheGroupOfEachTargetFolderError,
  type PlacementLists,
  type TheGroupOfEachTargetFolder,
  isARecord,
} from './the-group-of-each-target-folder-what-the-record-holds.ts';
import {
  librariesOf,
  theGroupOfRecord,
} from './the-group-of-each-target-folder-reading-the-record.ts';

//region Reading the record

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
    /**
     The crate and the folder a placement row names.
     */
    const [crate, folder,] = row as readonly unknown[];
    if (((typeof crate) !== 'string') || ((typeof folder) !== 'string')
      || (folder === ''))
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
      if ((!isAnObject(row,)) || (!('target' in row)))
        continue;
      /**
       The target folder one folder-placement row names.
       */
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
  readonly decided: ReadonlyMap<string, {
    readonly crate: string;
    readonly folder: string
  }>;
},): ReadonlySet<string> {
  /**
   The folders those rows send a file to.
   */
  const targets = new Set<string>();
  for (const row of decided.values()) {
    if ((row.folder === '') || (row.crate === ''))
      continue;
    targets.add(`${row.crate}/${row.folder}`,);
  }
  return targets;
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
  if (!isARecord(record,))
    throw new TheGroupOfEachTargetFolderError([`${THE_GROUP_FILE} holds no object`],);
  if (!isARecord(lifts,))
    throw new TheGroupOfEachTargetFolderError([`${THE_LIFTED_LIBRARIES} holds no object`],);
  if (!isARecord(plan,))
    throw new TheGroupOfEachTargetFolderError([`${THE_PLACEMENT_DATA} holds no object`],);
  /**
   The plan's rows for every target folder of the reformat.
   */
  const after: unknown = plan.after_the_reformat;
  if (!isARecord(after,))
    throw new TheGroupOfEachTargetFolderError([`${THE_PLACEMENT_DATA} holds no after_the_reformat object`],);

  /**
   The record read into the shelves, the libraries and the rows.
   */
  const {
    shelves,
    libraries,
    rows,
  } = theGroupOfRecord({ record, },);
  /**
   The crate names the lifts file folds and lifts.
   */
  const {
    folded,
    lifted,
  } = librariesOf(lifts,);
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
      targets: new Set([
        ...planned,
        ...decided,
      ]),
      folded,
      lifted,
    },
  };
}

//endregion Reading the record
