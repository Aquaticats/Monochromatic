/**
 What a change of a list with one entry for each package or task reaches: the packages its changed entries name.

 Both versions of the list are loaded as the module they are, which Node does without a build, because a list is data and
 imports nothing when it runs. An entry is compared as a whole but for its `reason`, which only a person reads, and the
 order of entries does not count. Whatever this cannot follow leaves the file among the shared inputs, which choose every
 package: a list that does not load, one that holds more than data, and a changed entry that names no package.

 A linter configuration is compared by its blocks, and a changed layout block names the package folders its `files`
 patterns cover.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { stripTypeScriptTypes, } from 'node:module';

import { stripJsonComments, } from './rust-closure-preparation-repository.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Comparing two versions of one list

/**
 The key of an entry's words for a person.
 */
const REASON_KEY = 'reason';

/**
 How many leading parts of a path name a package folder, as in `package/a/core`.
 */
const PACKAGE_FOLDER_PARTS = 3;

/**
 The characters that make a path a pattern over several packages.
 */
const PATTERN_CHARACTERS: readonly string[] = [
  '*',
  '?',
  '{',
];

/**
 Whether a value is an object as a literal writes it, and not one with a class of its own.

 @param value - the value

 @returns whether it is one

 @example
 ```ts
 isPlainObject({}); // true
 ```
 */
function isPlainObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (Object.getPrototypeOf(value,) === Object.prototype);
}

/**
 What of one value is compared: nothing of an entry's reason, and everything else as it is.

 @param key - the key the value stands at

 @param value - the value

 @returns the value to compare

 @throws TypeError for what JSON would drop without a word: a function, a symbol, or an object with a class of its own,
   such as a map

 @example
 ```ts
 comparedValueOf({ key: 'reason', value: 'why' }); // undefined
 ```
 */
function comparedValueOf({
  key,
  value,
}: {
  readonly key: string;
  readonly value: unknown;
},): unknown {
  if (key === REASON_KEY) return undefined;
  if (((typeof value) === 'function') || ((typeof value) === 'symbol')) throw new TypeError(`${key} holds no data`,);
  if (((typeof value) !== 'object') || (value === null)) return value;
  if (Array.isArray(value,) || isPlainObject(value,)) return value;
  throw new TypeError(`${key} holds more than data`,);
}

/**
 The entries of one exported list: an array's items, a record's keys with their values, or the one value it is.

 @param list - the exported value

 @returns its entries

 @example
 ```ts
 itemsOf({ 'package/a/core': ['zig'] }); // [['package/a/core', ['zig']]]
 ```
 */
function itemsOf(list: unknown,): readonly unknown[] {
  if (Array.isArray(list,)) return list;
  if (isPlainObject(list,)) return Object.entries(list,);
  return [list,];
}

/**
 One list text as a module its entries can be read from: JSON wrapped in one export, or a TypeScript module.

 @param text - the list's text

 @returns the module's exports
 */
async function listModuleOf(text: string,): Promise<unknown> {
  try {
    /**
     The text parsed as JSON.
     */
    const parsed: unknown = JSON.parse(text,);
    return { LIST: parsed, };
  }
  catch (error) {
    void String(error,);
    return await import(`data:text/javascript,${encodeURIComponent(stripTypeScriptTypes(text,),)}`);
  }
}

/**
 Every entry one version of a list holds, each as JSON with the name of the export it stands in.

 @param text - the module's text

 @returns the entries

 @throws Error when the text does not load or holds more than data

 @example
 ```ts
 await entriesOf("export const A = [{ folder: 'package/a/core' }];"); // a set of '["A",{"folder":"package/a/core"}]'
 ```
 */
async function entriesOf(text: string,): Promise<ReadonlySet<string>> {
  /**
   The list as a module of its own, or as JSON text wrapped in one export.
   */
  const loaded: unknown = await listModuleOf(text,);
  if (((typeof loaded) !== 'object') || (loaded === null)) throw new TypeError('the list did not load as a module',);
  return new Set(Object.entries(loaded,)
    .flatMap(function entriesOfExport([
      name,
      list,
    ]: readonly [
      string,
      unknown,
    ],): readonly string[] {
      return itemsOf(list,)
        .map(function textOfItem(item: unknown,): string {
          return JSON.stringify(
            [
              name,
              item,
            ],
            function leaveReasonsOut(
              key: string,
              value: unknown,
            ): unknown {
              return comparedValueOf({
                key,
                value,
              },);
            },
          );
        },);
    },),);
}

/**
 The package folders one entry names, in a folder, a path or a task's address.

 @param entry - the entry as JSON

 @returns each folder, and for a longer path that path too, since a package can lie inside another

 @example
 ```ts
 foldersNamedIn('["A",{"tasks":["//package/a/core:test.unit"]}]'); // ['package/a/core', 'package/a/core']
 ```
 */
function foldersNamedIn(entry: string,): readonly string[] {
  return entry.split('"',)
    .flatMap(function foldersOfPiece(piece: string,): readonly string[] {
      /**
       The piece without an address's slashes and task.
       */
      const [path = '',] = (piece.startsWith('//',) ? piece.slice('//'.length,) : piece).split(':',);
      if (!path.startsWith('package/',)) return [];
      /**
       The path's parts.
       */
      const parts = path.split('/',);
      /**
       The parts that name a package folder.
       */
      const folderParts = parts.slice(
        0,
        PACKAGE_FOLDER_PARTS,
      );
      return [
        path,
        folderParts.join('/',),
      ];
    },);
}

/**
 The package folders named by the entries that only one of two versions of a list holds.

 @param before - the list at the start of the range

 @param after - the list at the commit under test

 @returns each folder once, or nothing when a version does not load or a changed entry names no package

 @example
 ```ts
 await changedFoldersOfListTexts({ before: 'export const A = [];', after: "export const A = ['package/a/core'];" });
 ```
 */
export async function changedFoldersOfListTexts({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): Promise<Absence<readonly string[]>> {
  try {
    /**
     The entries of both versions.
     */
    const [
      earlier,
      later,
    ] = await Promise.all([
      entriesOf(before,),
      entriesOf(after,),
    ],);
    /**
     What each entry that only one version holds names.
     */
    const named = [...earlier.symmetricDifference(later,),].map(foldersNamedIn,);
    if (named.some(function isUnclear(folders: readonly string[],): boolean {
      return (folders.length === 0) || folders.some(function isPattern(folder: string,): boolean {
        return PATTERN_CHARACTERS.some(function isInIt(character: string,): boolean {
          return folder.includes(character,);
        },);
      },);
    },)) return NOTHING_FOUND;
    return present([...new Set(named.flat(),),],);
  }
  catch (error) {
    // A list that does not load counts as changed for every package.
    void String(error,);
    return NOTHING_FOUND;
  }
}

/**
 One configuration's blocks as canonical JSON text, or only what each block says about one rule.

 @param text - the configuration's text

 @param rule - the rule whose blocks and settings count, left out to read every block whole

 @returns each relevant block as JSON text

 @throws TypeError when the text is not an array of objects
 */
function blocksOfText({
  text,
  rule,
}: {
  readonly text: string;
  readonly rule?: string;
},): readonly string[] {
  /**
   The parsed blocks.
   */
  const parsed: unknown = JSON.parse(stripJsonComments(text,),);
  if (!Array.isArray(parsed,)) throw new TypeError('the configuration is not an array of blocks',);
  return parsed.map(function textOfBlock(block: unknown,): string {
    if (!isPlainObject(block,)) throw new TypeError('a block is not an object',);
    if (rule === undefined) return JSON.stringify(block,);
    /**
     The block's files, ignores and rules.
     */
    const {
      files,
      ignores,
      rules,
    } = block;
    if (rules === undefined) return JSON.stringify(block,);
    if (!isPlainObject(rules,)) throw new TypeError('a block rules is not an object',);
    /**
     The settings of the rule in this block.
     */
    const ruleSettings = rules[rule];
    if (ruleSettings === undefined) return '';
    return JSON.stringify({
      files,
      ignores,
      rules: { [rule]: ruleSettings, },
    },);
  },)
    .filter(function isRelevant(block: string,): boolean {
      return block !== '';
    },);
}

/**
 The files patterns of one linter configuration block.

 @param block - the block as JSON text

 @returns its files entries, or an empty list when it has none
 */
function filesOfBlock(block: string,): readonly unknown[] {
  /**
   The block as a value.
   */
  const value: unknown = JSON.parse(block,);
  if (!isPlainObject(value,)) return [];
  /**
   Its files entries.
   */
  const { files, } = value;
  if (!Array.isArray(files,)) return [];
  return files.map(function asUnknown(item: unknown,): unknown {
    return item;
  },);
}

/**
 The package folders a changed linter configuration block names in its `files` patterns, or nothing when any changed block
 names no single package.

 @param before - the configuration at the start of the range

 @param after - the configuration at the commit under test

 @param rule - the one rule whose settings count, left out to read every block whole

 @returns each folder once, or nothing when a version cannot be read or a changed block names no package

 @example
 ```ts
 changedFoldersOfLinterConfigTexts({ before: '[]', after: '[{"files":["package/a/core/**\/*.rs"]}]' });
 ```
 */
export function changedFoldersOfLinterConfigTexts({
  before,
  after,
  rule,
}: {
  readonly before: string;
  readonly after: string;
  readonly rule?: string;
},): Absence<readonly string[]> {
  try {
    /**
     The blocks at the start of the range.
     */
    const previous = blocksOfText({
      text: before,
      ...(rule === undefined ? {} : { rule, }),
    },);
    /**
     The blocks at the commit under test.
     */
    const next = blocksOfText({
      text: after,
      ...(rule === undefined ? {} : { rule, }),
    },);
    /**
     The blocks at the start of the range, as a set.
     */
    const earlier = new Set(previous,);
    /**
     The blocks at the commit under test, as a set.
     */
    const later = new Set(next,);
    /**
     The blocks both versions hold, in the order the later one gives them.
     */
    const keptAfter = next.filter(function isKept(block: string,): boolean {
      return earlier.has(block,);
    },);
    /**
     The same blocks in the order the earlier version gives them.
     */
    const keptBefore = previous.filter(function isKept(block: string,): boolean {
      return later.has(block,);
    },);
    // A later block overrides an earlier one, so a new order can change the rules of any file.
    if (keptBefore.join('\n',) !== keptAfter.join('\n',)) throw new TypeError(
      'the blocks both versions hold stand in another order',
    );
    /**
     The blocks only one version holds.
     */
    const changed = earlier.symmetricDifference(later,);
    /**
     The package folders each changed block names in its files patterns.
     */
    const folders = [...changed,].flatMap(function foldersOfBlock(block: string,): readonly string[] {
      /**
       The files entries of the block.
       */
      const files = filesOfBlock(block,);
      if (files.length === 0) throw new TypeError('a changed block names no package',);
      return files.map(function folderOfFile(file: unknown,): string {
        if (((typeof file) !== 'string') || (!file.startsWith('package/',))) throw new TypeError('a changed block names no package',);
        /**
         The first three parts of the pattern, which name the package folder.
         */
        const parts = file.split('/',);
        /**
         Whether the first three parts name a package folder clearly.
         */
        const unclear = (parts.length < PACKAGE_FOLDER_PARTS)
          || parts.slice(
            0,
            PACKAGE_FOLDER_PARTS,
          )
            .some(function isUnclear(part: string,): boolean {
              return (part === '') || PATTERN_CHARACTERS.some(function isPattern(character: string,): boolean {
                return part.includes(character,);
              },);
            },);
        if (unclear) throw new TypeError('a changed block names no single package',);
        return parts.slice(
          0,
          PACKAGE_FOLDER_PARTS,
        )
          .join('/',);
      },);
    },);
    return present([...new Set(folders,),],);
  }
  catch (error) {
    // A configuration that cannot be read or compared counts as changed for every package.
    void String(error,);
    return NOTHING_FOUND;
  }
}

//endregion Comparing two versions of one list
