/**
 The group each target folder of the program stands under, read from the plan's own group map.

 The plan's sentence is "One level of groups": the program's folders sit in group folders one level deep, and a folder
 that needs no group folder sits directly under the program's `src` by its own name
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "One level of groups in the program"). The map is written
 under `after_adopted_crates.program_groups`, keyed by the entry's working name, and an entry's own name may differ from
 the folder it becomes, so the entry's value is what a folder stands under.

 The map is a goal and never a status: it says where a finished move puts a folder, and no row of it says whether a file
 has moved. A folder the map does not name has no group this data gives it, and no reading invents one.
 */
import { memberOf, } from './the-crate-split-rounds-left-data-shapes.ts';

/**
 The member of the plan's data its section about the crates adopted before the reformat is written under.
 */
const ADOPTED_CRATES = 'after_adopted_crates';

/**
 The member of that section its group map is written under.
 */
const PROGRAM_GROUPS = 'program_groups';

/**
 The member of the group map its entries are written under.
 */
const ENTRIES = 'entries';

/**
 The member of the group map its groups are written under.
 */
const GROUPS = 'groups';

/**
 The texts one member of an object holds, keyed the way the member keys them.

 @param holder - the object to read the member from

 @param name - the member's own name, which a refusal would print

 @returns each entry whose value is a text, and no entry for a value of any other kind

 @example
 ```ts
 const entries = textsOf({ holder: programGroups, name: 'entries' });
 ```
 */
function textsOf({
  holder,
  name,
}: {
  readonly holder: object;
  readonly name: string;
},): ReadonlyMap<string, string> {
  /**
   The member's value, when the object holds one.
   */
  const { member, } = memberOf({
    holder,
    name,
  },);
  /**
   The texts found so far.
   */
  const texts = new Map<string, string>();
  if (member === undefined)
    return texts;
  for (const [key, value] of Object.entries(member,)) {
    if ((typeof value) !== 'string')
      continue;
    texts.set(
      key,
      value,
    );
  }
  return texts;
}

/**
 The lists of folder names one member of an object holds.

 @param holder - the object to read the member from

 @param name - the member's own name

 @returns each entry whose value is an array, holding only the texts of that array

 @example
 ```ts
 const groups = listsOf({ holder: programGroups, name: 'groups' });
 ```
 */
function listsOf({
  holder,
  name,
}: {
  readonly holder: object;
  readonly name: string;
},): ReadonlyMap<string, readonly string[]> {
  /**
   The member's value, when the object holds one.
   */
  const { member, } = memberOf({
    holder,
    name,
  },);
  /**
   The lists found so far.
   */
  const lists = new Map<string, readonly string[]>();
  if (member === undefined)
    return lists;
  for (const [key, value] of Object.entries(member,)) {
    if (!Array.isArray(value,))
      continue;
    lists.set(
      key,
      value.filter(function isAText(entry): entry is string {
        return (typeof entry) === 'string';
      },),
    );
  }
  return lists;
}

/**
 The group each target folder of the program stands under, and the empty text for a folder the data puts directly under
 the program's `src`.

 An entry the map lists with one child is the one-folder entry the plan gives no group folder: its child stands directly
 under `src`. An entry the map lists with two or more children becomes the group folder those children stand under, and
 the entry's own working name is read through the map's entry list for the folder it becomes.

 @param data - the plan's whole data, as its file parsed to

 @returns the group folder or the empty text for each folder the data names, and no entry for a folder it never names

 @example
 ```ts
 const groups = groupsOfProgramFolders({ data: parsed });
 ```
 */
export function groupsOfProgramFolders({ data, }: {
  readonly data: object;
},): ReadonlyMap<string, string> {
  /**
   The group each folder stands under, as the data names it.
   */
  const groups = new Map<string, string>();
  /**
   The plan's section about the adopted crates, when the data holds one.
   */
  const { member: adopted, } = memberOf({
    holder: data,
    name: ADOPTED_CRATES,
  },);
  if (adopted === undefined)
    return groups;
  /**
   The group map itself, when the plan holds one.
   */
  const { member: programGroups, } = memberOf({
    holder: adopted,
    name: PROGRAM_GROUPS,
  },);
  if (programGroups === undefined)
    return groups;
  /**
   The folder each entry's working name becomes, which the group's own folder is read from.
   */
  const entries = textsOf({
    holder: programGroups,
    name: ENTRIES,
  },);
  for (const [group, children] of listsOf({
    holder: programGroups,
    name: GROUPS,
  },)) {
    /**
     The one child of a one-folder entry, and nothing when the entry lists no child.
     */
    const [only,] = children;
    if (only === undefined)
      continue;
    if (children.length === 1) {
      groups.set(
        only,
        '',
      );
      continue;
    }
    /**
     The folder the group's own entry becomes.
     */
    const folder = entries.get(group,)
      ?? group;
    for (const child of children) {
      groups.set(
        child,
        folder,
      );
    }
  }
  for (const folder of entries.values()) {
    if (!groups.has(folder,)) {
      groups.set(
        folder,
        '',
      );
    }
  }
  return groups;
}
