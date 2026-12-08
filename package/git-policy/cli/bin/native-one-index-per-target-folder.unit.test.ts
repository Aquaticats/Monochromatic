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
 One fixture's old index, read back from its own folder.

 @param name - the fixture's own name, which its folder and the module's `folder` are made from

 @param index - the old index's whole text

 @returns the fixture's root and the text read back from its `mod.rs`

 @example
 ```ts
 const fixture = await makeFixture({ name: 'two-targets', index: TWO_TARGET_INDEX });
 ```
 */
async function makeFixture({
  name,
  index,
}: {
  readonly name: string;
  readonly index: string;
},): Promise<{
  readonly root: string;
  readonly text: string;
}> {
  /**
   The fixture's own folder, made under the run's scratch parent.
   */
  const root = await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    `native-one-index-per-target-folder-${name}-`,
  ),);
  /**
   The old index's own folder, which the module is told it stands in.
   */
  const folder = join(
    root.path,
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
  return {
    root: root.path,
    text: await readFile(
      path,
      'utf8',
    ),
  };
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

await describe({
  name: oneIndexPerTargetFolder.name,
  children: [
    it({
      name: 'answers one index per target folder and keeps the old order in each',
      fn: async () => {
        /**
         The old index: four modules, two of them going to each target folder.
         */
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/two-targets',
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
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/renamed-module',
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
        expect(index.text,).toContain([
          '/// The fixture\'s own words about the module.',
          '#[cfg(test)]',
          '#[path = "the_new_name.rs"]',
          'pub(crate) mod the_new_name;',
        ].join('\n',),);
      },
    },),

    it({
      name: 'carries a use item across lines to its module\'s folder, renamed, with its alias and its names',
      fn: async () => {
        /**
         The old index, whose one `use` item takes four lines and renames one name.
         */
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/reexports',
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
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/list-entry',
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
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/holds-a-function',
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
        expect(finding.message,).toContain('\'native/holds-a-function\'',);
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
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/unplaced-module',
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
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/unplaced-sidecar',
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
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/unclosed-use',
          placements: new Map(),
          preambles: new Map(),
        },);
        /**
         The finding the unclosed item gave.
         */
        const finding = answer.unsplit.find(function isTheItem(entry): boolean {
          return entry.text === 'pub use unclosed::{';
        },);
        if (finding === undefined) throw new Error('the fixture owes a finding for its unclosed item',);
        expect(finding.line,).toBe(1,);
        expect(finding.reason,).toBe('cannot be read',);
      },
    },),

    it({
      name: 'reports a target folder it was handed no sentence for, and opens its index with the marker',
      fn: async () => {
        /**
         The old index, whose one `mod` line goes to a folder with no sentence.
         */
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/no-sentence',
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
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/receives-nothing',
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
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/refused-use-item',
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
        const fixture = await makeFixture({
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
          text: fixture.text,
          folder: 'native/refused-list-entry',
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
  ],
},);
