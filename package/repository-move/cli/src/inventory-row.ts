/**
 Parses one row of `btrfs subvolume list -u` into its columns.

 @module
 */

import { MoveStopError } from './errors.ts';

/**
 One row of `btrfs subvolume list -u` as printed: its ID, the ID of its parent subvolume (the `top level` column), its
 UUID, and the path column.

 The path column is relative to the subvolume named by `top level` on the real filesystem (the checkout's row reads
 `top level 257 ... path user/Monochromatic` where 257 is `home`, measured by the coordinator with root on
 2026-11-07), and a row nested in a nested subvolume may print a path that already includes its parent's path;
 `resolveFullPaths` accepts both.
 */
export type ListedRow = {
  readonly id: string;
  readonly topLevel: string;
  readonly uuid: string;
  readonly parentUuid: string;
  readonly path: string;
};

/**
 What a subvolume's parent UUID is when the inventory was taken without the parent column.
 */
export const PARENT_UNKNOWN = '?';

/**
 Separator before the UUID in an inventory row.
 */
const UUID_LABEL = ' uuid ';

/**
 Separator before the path in an inventory row.
 */
const PATH_LABEL = ' path ';

/**
 Label before the ID in an inventory row.
 */
const ID_LABEL = 'ID ';

/**
 Label before the UUID of the subvolume a row was snapshotted from; `btrfs subvolume list -q` prints it.
 */
const PARENT_UUID_LABEL = ' parent_uuid ';

/**
 Label before the parent ID in an inventory row.
 */
const TOP_LEVEL_LABEL = ' top level ';

/**
 Reads the parent UUID column of an inventory row.

 @param row - a row of `btrfs subvolume list -u -q`

 @returns the UUID, the dash when the subvolume was not snapshotted from another, or the question mark when the row has no such column
 */
function parentUuidOf(row: string,): string {
  /**
   Where the label starts, or minus one when the row has none.
   */
  const at = row.indexOf(PARENT_UUID_LABEL,);
  if (at === (-1)) {
    return PARENT_UNKNOWN;
  }
  /**
   The text after the label.
   */
  const rest = row.slice(at + PARENT_UUID_LABEL.length,);
  return rest.slice(
    0,
    rest.indexOf(' ',),
  );
}

/**
 Parses one inventory row.

 @param row - a row of `btrfs subvolume list -u`
 
 @returns the row's columns
 
 @throws MoveStopError when the row lacks an ID, a parent ID, a UUID or a path

 @example
 ```ts
 parseRow('ID 256 gen 1 top level 5 path @');
 ```
 */
export function parseRow(row: string,): ListedRow {
  /**
   The uuid at of this step.
   */
  const uuidAt = row.indexOf(UUID_LABEL,);
  /**
   The path at of this step.
   */
  const pathAt = row.indexOf(
    PATH_LABEL,
    uuidAt,
  );
  /**
   The top at of this step.
   */
  const topAt = row.indexOf(TOP_LEVEL_LABEL,);
  if ((!row.startsWith(ID_LABEL,)) || (uuidAt === (-1))
    || (pathAt === (-1))
    || (topAt === (-1))) {
    throw new MoveStopError(
      `inventory line not understood or without a UUID (list the filesystem with 'btrfs subvolume list -u -q'): ${row}`,
    );
  }
  return {
    id: row.slice(
      ID_LABEL.length,
      row.indexOf(
        ' ',
        ID_LABEL.length,
      ),
    ),
    topLevel: row.slice(
      topAt + TOP_LEVEL_LABEL.length,
      row.indexOf(
        ' ',
        topAt + TOP_LEVEL_LABEL.length,
      ),
    ),
    uuid: row.slice(
      uuidAt + UUID_LABEL.length,
      pathAt,
    ),
    parentUuid: parentUuidOf(row,),
    path: row.slice(pathAt + PATH_LABEL.length,),
  };
}
