/**
 The two folder readings the loops command asks of a use: the folder a file stands in after the move, and the group of
 each target folder the round beside this one writes as data.

 A folder is written `crate/folder`, which is how the placement data writes a target, and the crate's own root folder is
 the crate's name alone.

 The group data names each target folder under `target_folders`, and the shelf that folder stands under is its `stands_under`
 member. A folder of a lifted library stands under the library's own name, which is the library standing alone rather than a
 shelf, and it is read as a group all the same: what the reading needs is which group each folder stands under, and a
 library is one. A file written in another shape is read too, which the unit file's fixture is: a member naming a folder
 takes a group as its text, or as the text of a member named `group`, `the group` or `in the group`, and a member holding
 only such members is read one level deeper.

 @module
 */

import type { Use, } from './the-crate-split-loops-uses.ts';

/**
 The name a group member may carry its group under, besides a folder that takes the group's text directly.
 */
const GROUP_MEMBER_NAMES: ReadonlySet<string> = new Set([
  'group',
  'the group',
  'in the group',
]);

/**
 The member of the group data that holds each target folder.
 */
const TARGET_FOLDERS_MEMBER = 'target_folders';

/**
 The member of one target folder that names the shelf it stands under.
 */
const THE_SHELF_MEMBER = 'stands_under';

/**
 The folder of one file after the move, written `crate/folder`, and just the crate's name for its root folder.

 @param crate - the crate the placement row names

 @param folder - the target folder the placement row names

 @returns the folder the file stands in after the move

 @example
 ```ts
 const folder = folderIdOf({ crate: 'cli', folder: 'reading_a_command' });
 ```
 */
export function folderIdOf({
  crate,
  folder,
}: {
  readonly crate: string;
  readonly folder: string;
},): string {
  return folder === '' ? crate : `${crate}/${folder}`;
}

/**
 The crate a folder id names, which is its first segment.

 @param folder - the folder id the reading built

 @returns the crate's name

 @example
 ```ts
 const crate = crateOfFolder({ folder: 'cli/reading_a_command' });
 ```
 */
export function crateOfFolder({ folder, }: {
  readonly folder: string;
},): string {
  /**
   Where the crate's name ends.
   */
  const cut = folder.indexOf('/',);
  return cut === (-1) ? folder : folder.slice(
    0,
    cut,
  );
}

/**
 Read the group of each target folder from the data the other round writes.

 The shape is read tolerantly, because the file did not stand when this reading was written: a member naming a folder
 takes a group as its text, or as the text of its own `group` member, and a member that holds only such members is read
 one level deeper.

 @param written - what the file parsed to

 @returns each folder's group, keyed by the folder id a member names

 @example
 ```ts
 const groupOfFolder = groupsIn({ written: JSON.parse('{"cli/a": "reading"}' )});
 ```
 */
export function groupsIn({ written, }: {
  readonly written: unknown;
},): ReadonlyMap<string, string> {
  /* The IIFE keeps the queue out of this function's own scope: a `let` at a function's root is what
     `no-function-root-let` refuses. */
  return (function readMembers(): ReadonlyMap<string, string> {
    /**
     The groups found so far.
     */
    const groups = new Map<string, string>();
    /**
     The target folders the data names, when it names them under the member this reading knows.
     */
    const targetFolders = membersOf({ value: written, },)
      .find(function isTheMap(entry) {
        return entry[0] === TARGET_FOLDERS_MEMBER;
      },);
    if (targetFolders !== undefined) {
      for (const [folder, row] of membersOf({ value: targetFolders[1], },)) {
        /**
         The shelf this folder stands under, when its row names one.
         */
        const shelf = membersOf({ value: row, },)
          .find(function isTheShelf(entry) {
            return entry[0] === THE_SHELF_MEMBER;
          },);
        if ((shelf !== undefined) && ((typeof shelf[1]) === 'string'))
          groups.set(
            folder,
            shelf[1],
          );
      }
      return groups;
    }
    /**
     The values still to read, which grows as a nested member is met.
     */
    const pending: unknown[] = [written,];
    for (const one of pending) {
      /**
       The members of this value, which a value that is no object holds none of.
       */
      const members = membersOf({ value: one, },);
      for (const [name, value] of members) {
        if ((typeof value) === 'string') {
          groups.set(
            name,
            value,
          );
          continue;
        }
        /**
         The group this member names, when it names one.
         */
        const named = membersOf({ value, },)
          .find(function isTheGroup(entry) {
            return GROUP_MEMBER_NAMES.has(entry[0],);
          },);
        if ((named !== undefined) && ((typeof named[1]) === 'string')) {
          groups.set(
            name,
            named[1],
          );
          continue;
        }
        pending.push(value,);
      }
    }
    return groups;
  })();
}

/**
 The members of one value, which a value that is no object holds none of.

 @param value - the value to read

 @returns each member's name and value, in the order the value writes them

 @example
 ```ts
 const members = membersOf({ value: { 'cli/a': 'reading' } });
 ```
 */
function membersOf({ value, }: {
  readonly value: unknown;
},): readonly (readonly [
  string,
  unknown
])[] {
  if ((typeof value) !== 'object')
    return [];
  if (value === null)
    return [];
  return Object.entries(value,);
}

/**
 The group one folder id stands in, when the data names it under any of the spellings a writer may choose.

 @param groups - each folder's group, as the data writes it

 @param folder - the folder id the reading built

 @returns the folder's group, and nothing when the data names none for it

 @example
 ```ts
 const group = groupOf({ groups, folder: 'cli/reading_a_command' });
 ```
 */
export function groupOf({
  groups,
  folder,
}: {
  readonly groups: ReadonlyMap<string, string>;
  readonly folder: string;
},): { readonly group?: string } {
  /**
   The folder's own name without its crate, which a writer may key the data by.
   */
  const bare = folder.slice(folder.indexOf('/',) + 1,);
  /**
   The group this folder stands in, under any of the spellings a writer may key the data by.
   */
  const group = groups.get(folder,)
    ?? groups.get(bare,)
    ?? groups.get(`cli/${bare}`,);
  return group === undefined ? {} : { group, };
}

/**
 The uses between the files of one pair of folders, in each direction.

 @param uses - every use of the reading

 @param folderOfFile - the folder each file stands in

 @param pair - the pair of folders

 @returns the two directions' uses

 @example
 ```ts
 const both = usesBetween({ uses, folderOfFile, pair: ['cli/a', 'cli/b'] });
 ```
 */
export function usesBetween({
  uses,
  folderOfFile,
  pair,
}: {
  readonly uses: readonly Use[];
  readonly folderOfFile: ReadonlyMap<string, string>;
  readonly pair: readonly [
    string,
    string
  ];
},): {
  readonly firstToSecond: readonly Use[];
  readonly secondToFirst: readonly Use[]
} {
  /**
   The uses of each direction.
   */
  const firstToSecond: Use[] = [];
  /**
   The uses running from the pair's second folder into its first.
   */
  const secondToFirst: Use[] = [];
  for (const use of uses) {
    /**
     The folder each end of the use stands in.
     */
    const from = folderOfFile.get(use.from,);
    /**
     The folder the use names.
     */
    const to = folderOfFile.get(use.to,);
    if ((from === pair[0]) && (to === pair[1])) {
      firstToSecond.push(use,);
      continue;
    }
    if ((from === pair[1]) && (to === pair[0]))
      secondToFirst.push(use,);
  }
  return {
    firstToSecond,
    secondToFirst,
  };
}
