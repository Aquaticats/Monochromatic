/**
 One old index split into one index per target folder, and every line the reading cannot split, each control on a fixture
 of its own.

 Each control writes its old index to a folder under `${HOME}/temp/agent` and reads it back, so the bytes the module is
 given are the bytes a caller reads from disk. No control shares a fixture with another, and none writes anything a later
 control reads.

 The module writes no file, moves no path and rewrites no path: every control reads the text it answers and the findings
 it names, and the sentence each new top doc opens with is the one the control handed in, so a target folder the control
 hands none for is reported and never invented.
 */
import {
  type DisposableTempDir,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { oneIndexPerTargetFolder, } from './native-one-index-per-target-folder.ts';
import { theTopDocWithoutTheList, } from './native-one-index-per-target-folder-reading-an-old-index.ts';
import {
  MARKER_LINES,
  MARKER_WORDS,
} from './native-one-index-per-target-folder-parts.ts';

/**
 The linter's own constant file, whose `LIST_MARKER` this module's marker must equal.

 The path is read from the test's own folder: `bin/` to the package, three folders up to `package/`, then the linter.
 */
const LINTER_TOP_DOC_PATH = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'linter',
  'monochromatic-lint',
  'src',
  'layout_top_doc.rs',
);

/**
 The one line of the linter's source this reading asks for, which the constant it compares stands in.
 */
const LIST_MARKER_DECLARATION = 'pub const LIST_MARKER: &str = "';

/**
 The command a `mod` line writes a module with, which each fixture's own lines name.
 */
const MOD_PREFIX = 'pub mod ';

/**
 One control's own folder, made under the run's scratch parent and removed when the control ends.

 A control binds it with `using`, so the folder is gone whether the control passes or throws.

 @param name - the fixture's own name, which its folder and the module's `folder` are made from

 @returns the folder, which the control keeps until its body ends

 @example
 ```ts
 await using scratch = await makeScratch({ name: 'two-targets' });
 ```
 */
async function makeScratch({ name, }: {
  readonly name: string;
},): Promise<DisposableTempDir> {
  return await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    `native-one-index-per-target-folder-${name}-`,
  ),);
}

/**
 One fixture's old index, written to the folder its control made and read back.

 @param scratch - the folder the control made for this fixture

 @param name - the fixture's own name, which its folder and the module's `folder` are made from

 @param index - the old index's whole text

 @returns the text read back from its `mod.rs`, which is what the module is given

 @example
 ```ts
 const text = await writeIndex({ scratch, name: 'two-targets', index: TWO_TARGET_INDEX });
 ```
 */
async function writeIndex({
  scratch,
  name,
  index,
}: {
  readonly scratch: DisposableTempDir;
  readonly name: string;
  readonly index: string;
},): Promise<string> {
  /**
   The old index's own folder, which the module is told it stands in.
   */
  const folder = join(
    scratch.path,
    'src',
    'native',
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   The old index's file.
   */
  const path = join(
    folder,
    'mod.rs',
  );
  await writeFile(
    path,
    index,
  );
  return await readFile(
    path,
    'utf8',
  );
}

/**
 The one sentence a control hands in for a target folder, already prefixed as a `//!` doc line.

 @param targetFolder - the target folder's name

 @returns the doc line the control hands in for it

 @example
 ```ts
 sentenceFor({ targetFolder: 'a_folder' }); // '//! Holds what a_folder holds.'
 ```
 */
function sentenceFor({ targetFolder, }: {
  readonly targetFolder: string;
},): string {
  return `//! Holds what ${targetFolder} holds.`;
}

/**
 The top doc's opening paragraph and file list, which the controls that need a list write at the top of their index.

 @param entries - each entry's line, in the list's order

 @returns the top doc's lines, without the fence

 @example
 ```ts
 topDocOf({ entries: ['//! - `first.rs`:'] });
 ```
 */
function topDocOf({ entries, }: {
  readonly entries: readonly string[];
},): string {
  return [
    '//! What:',
    '//!  The fixture\'s own words about the folder.',
    '//! Why:',
    '//!  The fixture has more than one target folder to reach.',
    '//!',
    '//! Files in this folder,',
    '//! each using only files listed before it:',
    '//!',
    ...entries,
  ].join('\n',);
}

/**
 The pseudocode fence every index's top doc ends with.

 @param folderName - the folder's own name, which the fence's contract names

 @returns the fence's lines

 @example
 ```ts
 fenceOf({ folderName: 'two-targets' });
 ```
 */
function fenceOf({ folderName, }: {
  readonly folderName: string;
},): string {
  return [
    '//!',
    '//! In TS you\'d write (pseudocode):',
    '//! ```ts',
    `//! // ${folderName}/index.ts: one \`export * from './file'\` per module below.`,
    '//! ```',
  ].join('\n',);
}

/**
 The tail of the fence's one line, after the folder's name, which each answered index rewrites to its own target folder.
 */
const WHOLE_FENCE_TAIL = '/index.ts: one `export * from \'./file\'` per module below.';

/**
 The old index the whole-answer control reads: every kind of item, carried and refused, in one file.

 A carried `mod` line with a doc line above it,
 a carried line whose module the placement renames,
 a carried `use` item with a doc line above it,
 a private `use` item with a comment above it,
 a public `use` item whose module nothing places,
 a code item of three lines,
 a carried list entry,
 a refused list entry with two continuation lines,
 a note after the list,
 a fence whose line names the old folder,
 the paragraph,
 and an unclosed `use` item that takes the file's end.
 */
const WHOLE_INDEX = [
  '//! What:',
  '//!  The whole fixture\'s own words about its folder.',
  '//! Why:',
  '//!  Every kind of item stands in exactly one answered place.',
  '//!',
  '//! Files in this folder,',
  '//! each using only files listed before it:',
  '//!',
  '//! - `listed_module.rs`:',
  '//!   the module the list carries.',
  '//! - `unplaced_entry.rs`:',
  '//!   the entry whose file nothing places,',
  '//!   and its continuation line.',
  '//!',
  '//! A note after the list, which no new index carries.',
  '//!',
  '//! In TS you\'d write (pseudocode):',
  '//! ```ts',
  `//! // whole${WHOLE_FENCE_TAIL}`,
  '//! ```',
  '',
  '/// The carried module\'s own doc line.',
  'pub mod carried_module;',
  'pub mod renamed_module;',
  'pub mod reexported_module;',
  'pub mod listed_module;',
  '',
  '/// The carried re-export\'s own doc line.',
  'pub use reexported_module::carried_name;',
  '// The private item\'s own comment line.',
  'use private_module::{',
  '    PrivateName,',
  '    OtherName,',
  '};',
  'pub use unplaced_module::{',
  '    UnplacedName,',
  '    AnotherName,',
  '};',
  'pub fn a_code_function() {',
  '    let a_code_local = 1;',
  '}',
  'pub use unclosed_module::{',
  '    UnclosedName,',
  '',
].join('\n',);

/**
 One text's content lines, which are the lines a control counts.

 Neither an empty line nor a `//!` separator is one: the module writes the separators of the fresh top docs it answers,
 and a separator carries no word of the old index.
 */
function countedLines({ text, }: {
  readonly text: string;
},): readonly string[] {
  return text.split('\n',).filter(function isContent(line): boolean {
    return (line !== '') && (line !== '//!');
  },);
}

/**
 One count of lines, with one line added to it once.
 */
function counted({
  counts,
  line,
}: {
  readonly counts: Map<string, number>;
  readonly line: string;
},): void {
  counts.set(line, ((counts.get(line,) ?? 0) + 1),);
}

/**
 One count of lines, as the sorted pairs a control compares: a line that stands no time is left out.
 */
function sortedCounts({ counts, }: {
  readonly counts: Map<string, number>;
},): readonly (readonly [string, number])[] {
  const pairs = [...counts,];
  const standing = pairs.filter(function stands(pair): boolean {
    return pair[1] > 0;
  },);
  return standing.toSorted(function byLine(
    left,
    right,
  ): number {
    if (left[0] < right[0]) return -1;
    if (left[0] > right[0]) return 1;
    return 0;
  },);
}

await describe({
  name: theTopDocWithoutTheList.name,
  children: [
    it({
      name: 'gives back a retired index\'s paragraph and fence whole, and leaves its file list out',
      fn: async () => {
        /**
         An old index whose top doc holds a paragraph, an entry, a note after the list and a pseudocode fence, which is
         every part a folder writes around its file list.
         */
        await using scratch = await makeScratch({ name: 'retired-top-doc', },);
        const text = await writeIndex({
          scratch,
          name: 'retired-top-doc',
          index: [
            '//! What:',
            '//!  The folder a move retires.',
            '//! Why:',
            '//!  No line of its index reaches a target folder.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `a_file.rs`:',
            '//!   the file the index lists.',
            '//!',
            '//! A note the folder writes after its list.',
            '//!',
            '//! In TS you\'d write (pseudocode):',
            '//! ```ts',
            '//! // a_folder/index.ts: one export per child folder below.',
            '//! ```',
            '',
            'pub mod a_file;',
            '',
          ].join('\n',),
        },);
        const topDoc: string = theTopDocWithoutTheList({ text, },);
        expect(topDoc,).toContain('//!  The folder a move retires.',);
        expect(topDoc,).toContain('//! A note the folder writes after its list.',);
        expect(topDoc,).toContain('//! // a_folder/index.ts: one export per child folder below.',);
        expect(topDoc,).not.toContain('a_file.rs',);
        expect(topDoc,).not.toContain('pub mod a_file;',);
        /**
         The three parts stand one blank line apart, and every line of the three is a top-doc line whole.
         */
        expect(topDoc.split('\n\n',).length,).toBe(3,);
        for (const line of topDoc.split('\n',)) {
          expect((line === '') || line.startsWith('//!',),).toBe(true,);
        }
      },
    },),
  ],
},);

await describe({
  name: oneIndexPerTargetFolder.name,
  children: [
    it({
      name: 'answers one index per target folder and keeps the old order in each',
      fn: async () => {
        /**
         The old index: four modules, two of them going to each target folder.
         */
        await using scratch = await makeScratch({ name: 'two-targets', },);
        const text = await writeIndex({
          scratch,
          name: 'two-targets',
          index: [
            topDocOf({
              entries: [
                '//! - `first.rs`:',
                '//!   the first module\'s own facts.',
                '//! - `second.rs`:',
                '//!   the second module\'s own facts.',
                '//! - `third.rs`:',
                '//!   the third module\'s own facts.',
                '//! - `fourth.rs`:',
                '//!   the fourth module\'s own facts.',
              ],
            },),
            fenceOf({ folderName: 'two-targets', },),
            '',
            'pub mod first;',
            'pub mod second;',
            'pub mod third;',
            'pub mod fourth;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'two-targets',
          placements: new Map([
            ['first', { targetFolder: 'a_folder', targetModule: 'first', },],
            ['second', { targetFolder: 'b_folder', targetModule: 'second', },],
            ['third', { targetFolder: 'a_folder', targetModule: 'third', },],
            ['fourth', { targetFolder: 'b_folder', targetModule: 'fourth', },],
          ],),
          preambles: new Map([
            ['a_folder', [sentenceFor({ targetFolder: 'a_folder', },),],],
            ['b_folder', [sentenceFor({ targetFolder: 'b_folder', },),],],
          ],),
        },);
        expect(answer.indexes.map(function folderOf(index): string {
          return index.targetFolder;
        },),).toEqual(['a_folder', 'b_folder',],);
        /**
         The index of the first target folder.
         */
        const a = answer.indexes.find(function isA(index): boolean {
          return index.targetFolder === 'a_folder';
        },);
        if (a === undefined) throw new Error('the fixture owes an index for a_folder',);
        expect(a.text,).toContain('pub mod first;',);
        expect(a.text,).toContain('pub mod third;',);
        expect(a.text,).not.toContain('pub mod second;',);
        expect(a.text.indexOf('pub mod first;',),).toBeLessThan(a.text.indexOf('pub mod third;',),);
        expect(a.entries,).toBe(2,);
        /**
         The index of the second target folder.
         */
        const b = answer.indexes.find(function isB(index): boolean {
          return index.targetFolder === 'b_folder';
        },);
        if (b === undefined) throw new Error('the fixture owes an index for b_folder',);
        expect(b.text.indexOf('pub mod second;',),).toBeLessThan(b.text.indexOf('pub mod fourth;',),);
        expect(answer.unsplit,).toEqual([],);
      },
    },),

    it({
      name: 'keeps a mod line\'s visibility, attribute lines and docs, renaming the module and its path with it',
      fn: async () => {
        /**
         The old index, whose one `mod` line carries a doc, a `#[cfg(test)]` and a `#[path]`.
         */
        await using scratch = await makeScratch({ name: 'renamed-module', },);
        const text = await writeIndex({
          scratch,
          name: 'renamed-module',
          index: [
            '/// The fixture\'s own words about the module.',
            '#[cfg(test)]',
            '#[path = "the_old_file.rs"]',
            'pub(crate) mod the_old_name;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'renamed-module',
          placements: new Map([
            ['the_old_name', { targetFolder: 'the_new_folder', targetModule: 'the_new_name', },],
          ],),
          preambles: new Map([
            ['the_new_folder', [sentenceFor({ targetFolder: 'the_new_folder', },),],],
          ],),
        },);
        expect(answer.indexes,).toHaveLength(1,);
        /**
         The one index the module answered.
         */
        const [index] = answer.indexes;
        if (index === undefined) throw new Error('the fixture owes one index',);
        /**
         The declaration keeps the name the old index gave it and its `#[path]` follows the file: the module a `#[path]`
         declares is named by that line alone, so a user path naming it keeps naming it.
         */
        expect(index.text,).toContain([
          '/// The fixture\'s own words about the module.',
          '#[cfg(test)]',
          '#[path = "the_new_name.rs"]',
          'pub(crate) mod the_old_name;',
        ].join('\n',),);
      },
    },),

    it({
      name: 'rewrites a whole path that names the index\'s own folder to the folder its first placed module lands in',
      fn: async () => {
        /**
         One nested folder's index whose `pub use` writes its path whole: the folder stands nowhere after the move, and
         the item is re-exported from the folder its first module lands in.
         */
        await using scratch = await makeScratch({ name: 'absolute-use', },);
        const text = await writeIndex({
          scratch,
          name: 'absolute-use',
          index: [
            '//! What:',
            '//!  The fixture folder whose nested folder re-exports an item by its whole path.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `the_module.rs`:',
            '//!   the module the item stands in.',
            '',
            'pub mod the_module;',
            '',
            'pub use crate::the_outer::the_nested::the_module::TheItem;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'the_outer/the_nested',
          placements: new Map([
            ['the_module', {
              targetFolder: 'the_target',
              targetModule: 'the_module',
              modulePath: 'a_shelf::the_target',
            },],
          ],),
          preambles: new Map([
            ['the_target', [sentenceFor({ targetFolder: 'the_target', },),],],
          ],),
        },);
        const [index] = answer.indexes;
        if (index === undefined) throw new Error('the fixture owes one index',);
        expect(index.text,).toContain('pub use crate::a_shelf::the_target::the_module::TheItem;',);
        expect(index.text,).not.toContain('crate::the_outer::the_nested::',);
      },
    },),

    it({
      name: 'leaves out a list entry that names a folder of the index\'s own folder, and refuses nothing',
      fn: async () => {
        await using scratch = await makeScratch({ name: 'folder-entry', },);
        const text = await writeIndex({
          scratch,
          name: 'folder-entry',
          index: [
            '//! What:',
            '//!  The fixture folder whose only list is its child folder list.',
            '//!',
            '//! Child folders,',
            '//! each using only child folders listed before it:',
            '//!',
            '//! - `a_child_folder/`',
            '',
            'pub mod a_file;',
            '',
            'pub mod a_child_folder;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the index gives, whose list names one file and one folder.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'folder-entry',
          placements: new Map([
            ['a_file', { targetFolder: 'the_folder', targetModule: 'a_file', },],
            ['a_child_folder', { targetFolder: 'the_folder', targetModule: 'a_child_folder', aFolderOfItsOwn: true, },],
          ],),
          preambles: new Map([
            ['the_folder', [sentenceFor({ targetFolder: 'the_folder', },),],],
          ],),
        },);
        expect(answer.unsplit,).toEqual([],);
        const [index] = answer.indexes;
        if (index === undefined) throw new Error('the fixture owes one index',);
        expect(index.text,).toContain('pub mod a_file;');
        expect(index.text,).not.toContain('a_child_folder/');
      },
    },),

    it({
      name: 'carries a use item whose whole path names another folder unchanged, in each index, and refuses nothing',
      fn: async () => {
        await using scratch = await makeScratch({ name: 'foreign-use', },);
        const text = await writeIndex({
          scratch,
          name: 'foreign-use',
          index: [
            'pub mod first;',
            '',
            'pub mod second;',
            '',
            'pub use crate::another_folder::some_module::Item;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the index gives, whose one `use` item names a folder this move does not carry.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'foreign-use',
          placements: new Map([
            ['first', { targetFolder: 'a_folder', targetModule: 'first', },],
            ['second', { targetFolder: 'b_folder', targetModule: 'second', },],
          ],),
          preambles: new Map([
            ['a_folder', [sentenceFor({ targetFolder: 'a_folder', },),],],
            ['b_folder', [sentenceFor({ targetFolder: 'b_folder', },),],],
          ],),
        },);
        expect(answer.unsplit,).toEqual([],);
        for (const index of answer.indexes) expect(index.text,).toContain('pub use crate::another_folder::some_module::Item;',);
        expect(answer.indexes,).toHaveLength(2,);
      },
    },),

    it({
      name: 'carries a use item whose path names the crate and the folder before its module, and refuses nothing',
      fn: async () => {
        await using scratch = await makeScratch({ name: 'crate-path-use', },);
        const text = await writeIndex({
          scratch,
          name: 'crate-path-use',
          index: [
            'pub use crate::crate_path_use::module_placed::Item;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives, whose one `use` item names the crate and the folder before the module it re-exports.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'crate_path_use',
          placements: new Map([
            ['module_placed', { targetFolder: 'the_folder', targetModule: 'module_placed', },],
          ],),
          preambles: new Map([
            ['the_folder', [sentenceFor({ targetFolder: 'the_folder', },),],],
          ],),
        },);
        expect(answer.unsplit,).toEqual([],);
        const [index] = answer.indexes;
        if (index === undefined) throw new Error('the fixture owes one index',);
        expect(index.text,).toContain('module_placed::Item',);
      },
    },),

    it({
      name: 'carries a use item across lines to its module\'s folder, renamed, with its alias and its names',
      fn: async () => {
        /**
         The old index, whose one `use` item takes four lines and renames one name.
         */
        await using scratch = await makeScratch({ name: 'reexports', },);
        const text = await writeIndex({
          scratch,
          name: 'reexports',
          index: [
            'pub use module_placed::{',
            '    A,',
            '    B,',
            '    C as See,',
            '};',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'reexports',
          placements: new Map([
            ['module_placed', { targetFolder: 'the_reexports', targetModule: 'module_renamed', },],
          ],),
          preambles: new Map([
            ['the_reexports', [sentenceFor({ targetFolder: 'the_reexports', },),],],
          ],),
        },);
        /**
         The one index the module answered.
         */
        const [index] = answer.indexes;
        if (index === undefined) throw new Error('the fixture owes one index',);
        expect(index.targetFolder,).toBe('the_reexports',);
        expect(index.text,).toContain('pub use module_renamed::{',);
        expect(index.text,).toContain('    C as See,',);
        expect(index.reexportedNames,).toEqual(['A', 'B', 'See',],);
      },
    },),

    it({
      name: 'carries a list entry and its continuation lines, renamed, under the marker',
      fn: async () => {
        /**
         The old index, whose one entry names the file its one `mod` line declares.
         */
        await using scratch = await makeScratch({ name: 'list-entry', },);
        const text = await writeIndex({
          scratch,
          name: 'list-entry',
          index: [
            topDocOf({
              entries: [
                '//! - `first.rs`:',
                '//!   the first module\'s own facts,',
                '//!   and the words it carries.',
              ],
            },),
            fenceOf({ folderName: 'list-entry', },),
            '',
            'pub mod first;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'list-entry',
          placements: new Map([
            ['first', { targetFolder: 'the_target', targetModule: 'the_new_file', },],
          ],),
          preambles: new Map([
            ['the_target', [sentenceFor({ targetFolder: 'the_target', },),],],
          ],),
        },);
        /**
         The one index the module answered.
         */
        const [index] = answer.indexes;
        if (index === undefined) throw new Error('the fixture owes one index',);
        expect(index.text,).toContain([
          '//! Files in this folder,',
          '//! each using only files listed before it:',
          '//!',
          '//! - `the_new_file.rs`:',
          '//!   the first module\'s own facts,',
          '//!   and the words it carries.',
        ].join('\n',),);
        expect(index.entries,).toBe(1,);
      },
    },),

    it({
      name: 'refuses a function by its line and still answers the lines around it',
      fn: async () => {
        /**
         The old index, which holds one `mod` line and one function.
         */
        await using scratch = await makeScratch({ name: 'holds-a-function', },);
        const text = await writeIndex({
          scratch,
          name: 'holds-a-function',
          index: [
            'pub mod placed;',
            '',
            'pub fn helper() {}',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'holds-a-function',
          placements: new Map([
            ['placed', { targetFolder: 'the_target', targetModule: 'placed', },],
          ],),
          preambles: new Map([
            ['the_target', [sentenceFor({ targetFolder: 'the_target', },),],],
          ],),
        },);
        /**
         The finding the function gave.
         */
        const finding = answer.unsplit.find(function isTheFunction(entry): boolean {
          return entry.text === 'pub fn helper() {}';
        },);
        if (finding === undefined) throw new Error('the fixture owes a finding for its function',);
        expect(finding.line,).toBe(3,);
        expect(finding.reason,).toBe('code in the index',);
        expect(finding.message,).toContain('\'holds-a-function\'',);
        expect(finding.message,).toContain('line 3',);
        /**
         The one index the module answered, whose text is the answer for the lines around the function.
         */
        const [index] = answer.indexes;
        if (index === undefined) throw new Error('the fixture owes one index',);
        expect(index.text,).toContain('pub mod placed;',);
      },
    },),

    it({
      name: 'refuses a mod line the placement does not hold by its line, and carries it nowhere',
      fn: async () => {
        /**
         The old index, whose second `mod` line nothing places.
         */
        await using scratch = await makeScratch({ name: 'unplaced-module', },);
        const text = await writeIndex({
          scratch,
          name: 'unplaced-module',
          index: [
            'pub mod placed;',
            'pub mod unplaced;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'unplaced-module',
          placements: new Map([
            ['placed', { targetFolder: 'the_target', targetModule: 'placed', },],
          ],),
          preambles: new Map([
            ['the_target', [sentenceFor({ targetFolder: 'the_target', },),],],
          ],),
        },);
        expect(answer.unsplit,).toHaveLength(1,);
        /**
         The finding the unplaced line gave.
         */
        const [finding] = answer.unsplit;
        if (finding === undefined) throw new Error('the fixture owes a finding for its unplaced line',);
        expect(finding.line,).toBe(2,);
        expect(finding.text,).toBe('pub mod unplaced;',);
        expect(finding.reason,).toBe('names no placed module',);
        /**
         Every index text the answer holds, joined so one containment test reads them all.
         */
        const texts = answer.indexes.map(function textOf(index): string {
          return index.text;
        },);
        expect(texts.join('\n',),).not.toContain('unplaced',);
      },
    },),

    it({
      name: 'refuses a mod line whose file is a sidecar nothing places, with its attribute and doc lines kept',
      fn: async () => {
        /**
         The old index, whose one `mod` line declares a sidecar file through a `#[path]`.
         */
        await using scratch = await makeScratch({ name: 'unplaced-sidecar', },);
        const text = await writeIndex({
          scratch,
          name: 'unplaced-sidecar',
          index: [
            '/// The fixture\'s sidecar.',
            '#[cfg(test)]',
            '#[path = "fixture_sidecar_tests.rs"]',
            'mod fixture_sidecar_tests;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'unplaced-sidecar',
          placements: new Map(),
          preambles: new Map(),
        },);
        expect(answer.indexes,).toEqual([],);
        expect(answer.unsplit,).toHaveLength(1,);
        /**
         The finding the sidecar's declaration gave.
         */
        const [finding] = answer.unsplit;
        if (finding === undefined) throw new Error('the fixture owes a finding for its sidecar',);
        expect(finding.line,).toBe(4,);
        expect(finding.text,).toBe('mod fixture_sidecar_tests;',);
        expect(finding.reason,).toBe('names no placed module',);
        expect(finding.block,).toEqual([
          '/// The fixture\'s sidecar.',
          '#[cfg(test)]',
          '#[path = "fixture_sidecar_tests.rs"]',
        ],);
      },
    },),

    it({
      name: 'refuses a use item whose braces never close as a line it cannot read',
      fn: async () => {
        /**
         The old index, whose one `use` item opens a brace group and never closes it.
         */
        await using scratch = await makeScratch({ name: 'unclosed-use', },);
        const text = await writeIndex({
          scratch,
          name: 'unclosed-use',
          index: [
            'pub use unclosed::{',
            '    A,',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'unclosed-use',
          placements: new Map(),
          preambles: new Map(),
        },);
        /**
         The finding the unclosed item gave, which carries every line the reading took for it.
         */
        const finding = answer.unsplit.find(function isTheItem(entry): boolean {
          return (entry.line === 1) && (entry.reason === 'cannot be read');
        },);
        if (finding === undefined) throw new Error('the fixture owes a finding for its unclosed item',);
        expect(finding.text,).toBe([
          'pub use unclosed::{',
          '    A,',
        ].join('\n',),);
      },
    },),

    it({
      name: 'reports a target folder it was handed no sentence for, and opens its index with the marker',
      fn: async () => {
        /**
         The old index, whose one `mod` line goes to a folder with no sentence.
         */
        await using scratch = await makeScratch({ name: 'no-sentence', },);
        const text = await writeIndex({
          scratch,
          name: 'no-sentence',
          index: [
            topDocOf({ entries: ['//! - `first.rs`:',], },),
            fenceOf({ folderName: 'no-sentence', },),
            '',
            'pub mod first;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives, with no sentence handed for the target folder.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'no-sentence',
          placements: new Map([
            ['first', { targetFolder: 'the_target', targetModule: 'first', },],
          ],),
          preambles: new Map(),
        },);
        expect(answer.reportedTargetFolders,).toHaveLength(1,);
        /**
         The one report the answer holds.
         */
        const [report] = answer.reportedTargetFolders;
        if (report === undefined) throw new Error('the fixture owes one report for its target folder',);
        expect(report.targetFolder,).toBe('the_target',);
        expect(report.because,).toBe('no preamble',);
        /**
         The one index the module answered.
         */
        const [index] = answer.indexes;
        if (index === undefined) throw new Error('the fixture owes one index',);
        expect(index.text.startsWith('//! Files in this folder,',),).toBe(true,);
        expect(index.text,).not.toContain('What:',);
        expect(index.text,).toContain('//! - `first.rs`:',);
      },
    },),

    it({
      name: 'answers no index for a target folder that receives no declared module, and reports it',
      fn: async () => {
        /**
         The old index, whose one `mod` line goes to a folder other than the one with a sentence.
         */
        await using scratch = await makeScratch({ name: 'receives-nothing', },);
        const text = await writeIndex({
          scratch,
          name: 'receives-nothing',
          index: [
            'pub mod first;',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives, with a sentence handed for a folder nothing goes to.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'receives-nothing',
          placements: new Map([
            ['first', { targetFolder: 'the_receiving_folder', targetModule: 'first', },],
          ],),
          preambles: new Map([
            ['the_receiving_folder', [sentenceFor({ targetFolder: 'the_receiving_folder', },),],],
            ['the_empty_folder', [sentenceFor({ targetFolder: 'the_empty_folder', },),],],
          ],),
        },);
        expect(answer.indexes.map(function folderOf(index): string {
          return index.targetFolder;
        },),).toEqual(['the_receiving_folder',],);
        expect(answer.reportedTargetFolders,).toHaveLength(1,);
        /**
         The one report the answer holds.
         */
        const [report] = answer.reportedTargetFolders;
        if (report === undefined) throw new Error('the fixture owes one report for its empty folder',);
        expect(report.targetFolder,).toBe('the_empty_folder',);
        expect(report.because,).toBe('receives no declared module',);
      },
    },),

    it({
      name: 'writes the marker the linter\'s own constant holds',
      fn: async () => {
        /**
         The linter's own source, which its `LIST_MARKER` constant stands in.
         */
        const source = await readFile(
          LINTER_TOP_DOC_PATH,
          'utf8',
        );
        /**
         The constant's value, as the linter's source writes it.
         */
        const declared = source.slice((source.indexOf(LIST_MARKER_DECLARATION,) + LIST_MARKER_DECLARATION.length),);
        /**
         The words the linter's constant holds.
         */
        const expected = declared.slice(0, declared.indexOf('"',),);
        expect(expected,).not.toBe('',);
        expect(MARKER_WORDS,).toBe(expected,);
        /**
         The words this module's own marker lines join into.
         */
        const written = MARKER_LINES.map(function wordsOf(line): string {
          return line
            .slice(3,)
            .trim();
        },).join(' ',);
        expect(written,).toBe(expected,);
      },
    },),

    it({
      name: 'keeps every line of a use item it refuses, not only the line the item starts on',
      fn: async () => {
        /**
         The old index, whose one `use` item is private, takes four lines, and is refused as code in the index.
         */
        await using scratch = await makeScratch({ name: 'refused-use-item', },);
        const text = await writeIndex({
          scratch,
          name: 'refused-use-item',
          index: [
            'use private_module::{',
            '    FirstName,',
            '    SecondName,',
            '};',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives, with nothing placed at all.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'refused-use-item',
          placements: new Map(),
          preambles: new Map(),
        },);
        expect(answer.unsplit,).toHaveLength(1,);
        /**
         The finding the private item gave.
         */
        const [finding,] = answer.unsplit;
        if (finding === undefined) throw new Error('the fixture owes a finding for its private item',);
        expect(finding.line,).toBe(1,);
        expect(finding.reason,).toBe('code in the index',);
        expect(finding.text,).toBe([
          'use private_module::{',
          '    FirstName,',
          '    SecondName,',
          '};',
        ].join('\n',),);
      },
    },),

    it({
      name: 'keeps every line of a list entry it refuses, continuation lines included',
      fn: async () => {
        /**
         The old index, whose one entry names a file nothing places and takes three lines.
         */
        await using scratch = await makeScratch({ name: 'refused-list-entry', },);
        const text = await writeIndex({
          scratch,
          name: 'refused-list-entry',
          index: [
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `unplaced_entry.rs`:',
            '//!   the entry\'s first continuation line,',
            '//!   and its second continuation line.',
            '',
          ].join('\n',),
        },);
        /**
         The answer the module gives, with nothing placed at all.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'refused-list-entry',
          placements: new Map(),
          preambles: new Map(),
        },);
        expect(answer.unsplit,).toHaveLength(1,);
        /**
         The finding the entry gave.
         */
        const [finding,] = answer.unsplit;
        if (finding === undefined) throw new Error('the fixture owes a finding for its entry',);
        expect(finding.line,).toBe(4,);
        expect(finding.reason,).toBe('names no placed module',);
        expect(finding.text,).toBe([
          '//! - `unplaced_entry.rs`:',
          '//!   the entry\'s first continuation line,',
          '//!   and its second continuation line.',
        ].join('\n',),);
      },
    },),

    it({
      name: 'answers every line of the old index exactly once, in an index, a finding or what it gives back',
      fn: async () => {
        /**
         The old index, which mixes carried and refused items of every kind.
         */
        await using scratch = await makeScratch({ name: 'whole', },);
        const text = await writeIndex({
          scratch,
          name: 'whole',
          index: WHOLE_INDEX,
        },);
        /**
         The answer the module gives, with two target folders and a sentence handed for each.
         */
        const answer = oneIndexPerTargetFolder({
          text,
          folder: 'whole',
          placements: new Map([
            ['carried_module', { targetFolder: 'first_target', targetModule: 'carried_module', },],
            ['renamed_module', { targetFolder: 'second_target', targetModule: 'renamed_module_new', },],
            ['reexported_module', { targetFolder: 'first_target', targetModule: 'reexported_module', },],
            ['listed_module', { targetFolder: 'second_target', targetModule: 'listed_module', },],
          ],),
          preambles: new Map([
            ['first_target', [sentenceFor({ targetFolder: 'first_target', },),],],
            ['second_target', [sentenceFor({ targetFolder: 'second_target', },),],],
          ],),
        },);
        expect(answer.indexes,).toHaveLength(2,);
        expect(answer.reportedTargetFolders,).toEqual([],);
        /**
         Each line the old index holds, counted once, with the two renames and the two handed sentences it answers.
         */
        const expected = new Map<string, number>();
        for (const line of countedLines({ text, },)) counted({ counts: expected, line, },);
        expected.set('pub mod renamed_module;', 0,);
        counted({ counts: expected, line: 'pub mod renamed_module_new;', },);
        expected.set(`//! // whole${WHOLE_FENCE_TAIL}`, 0,);
        for (const targetFolder of ['first_target', 'second_target',]) {
          counted({ counts: expected, line: `//! // ${targetFolder}${WHOLE_FENCE_TAIL}`, },);
          counted({ counts: expected, line: sentenceFor({ targetFolder, },), },);
        }
        /**
         The lines every answered index writes for itself: its marker, and the fence's lines that name no folder.
         */
        for (const shared of [
          '//! Files in this folder,',
          '//! each using only files listed before it:',
          '//! In TS you\'d write (pseudocode):',
          '//! ```ts',
          '//! ```',
        ]) expected.set(shared, answer.indexes.length,);
        /**
         Each line the answer holds, counted once, with the `//!` separators counted apart.
         */
        const answered = new Map<string, number>();
        for (const index of answer.indexes) {
          for (const line of countedLines({ text: index.text, },)) counted({ counts: answered, line, },);
        }
        for (const finding of answer.unsplit) {
          for (const line of countedLines({ text: finding.text, },)) counted({ counts: answered, line, },);
          for (const line of finding.block) counted({ counts: answered, line, },);
        }
        for (const line of countedLines({ text: answer.oldParagraph, },)) counted({ counts: answered, line, },);
        for (const line of countedLines({ text: answer.oldNoteAfterTheList, },)) counted({ counts: answered, line, },);
        expect(sortedCounts({ counts: answered, },),).toEqual(sortedCounts({ counts: expected, },),);
      },
    },),
  ],
},);
