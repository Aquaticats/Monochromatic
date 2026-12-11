/**
 Where the files of one source folder go, read from a planning-shaped data file of the test's own.

 The fixture is a folder the test makes, holding a `doc/planning`-shaped data file, a `layout-placement/decided/` folder
 of rows, and a `src/` tree with one folder per case. No test reads `package/git-policy/cli/src/`, and every fixture goes
 with the test that made it (`mkdtempDisposable`).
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

import {
  type PlacementData,
  PlacementDataError,
  placeSourceFiles,
  readDecidedRows,
  readEveryDecidedRow,
  readPlacementData,
  readSourceFiles,
} from './native-source-folder-placement.ts';
import {
  type TheGroupOfEachTargetFolder,
  readGroupRecord,
} from './the-group-of-each-target-folder.ts';

/**
 The planning data one fixture writes, with a row, a split child, a one-target folder and a decided row.
 */
const FIXTURE_DATA = {
  after_the_reformat: {
    placements: {
      placed_module: ['cli', 'target_folder', 'placed_module',],
      split_alpha: ['cli', 'target_folder', 'split_alpha',],
      split_beta: ['cli', 'other_target', 'split_beta',],
      renamed_module: ['cli', 'target_folder', 'the_new_name',],
      a_module_of_a_folded_crate: ['a_folded_crate', 'a_folded_folder', 'a_module_of_a_folded_crate',],
      grouped_module: ['cli', 'a_group_folder', 'grouped_module',],
      lifted_module: ['a_lifted_crate', 'a_lifted_folder', 'lifted_module',],
      a_module_of_the_folder_that_has_no_row: ['cli', 'a_folder_the_group_file_leaves_out', 'a_module_of_the_folder_that_has_no_row',],
      a_module_of_a_crate_no_file_names: ['a_crate_no_file_names', 'some_folder', 'a_module_of_a_crate_no_file_names',],
      sent_module: ['cli', 'other_target', 'the_sent_module',],
    },
    folder_placement: {
      'native/one_target_folder': [{ target: 'cli/other_target', files: 1, },],
      'native/index_folder': [{ target: 'cli/other_target', files: 2, },],
      'native/one_entry_split_folder': [{ target: 'cli/target_folder', files: 1, },],
    },
    new_target_folders: {
      'cli/target_folder': 'The fixture folder\'s job sentence.',
    },
    rows_whose_file_is_gone: ['a_row_whose_file_a_split_took',],
  },
};

/**
 The decided row of the module no rule places, which a round of the decided rows writes.
 */
const FIXTURE_DECIDED = {
  'native/decided_folder/decided_module.rs': {
    crate: 'cli',
    folder: 'decided_target',
    file: 'decided_module',
    why: 'The fixture places this module by a decided row alone.',
  },
};

/**
 The libraries file one fixture writes: a crate that becomes a package of its own, and one that folds into the program.
 */
const FIXTURE_LIFTS = {
  'lifted, in the order of the lifts': ['a_lifted_crate',],
  'folded into the program': ['a_folded_crate',],
};

/**
 The group file one fixture writes: two shelves named for the entries the existing cases place, a group of two folders, the
 shelf of a folded library's folder, the folder of the lifted library, and the row of every target folder the data names
 but the two the refusal cases name none.

 A shelf named for the one folder it holds is an entry, and the folder sits directly in `src/`; a group adds its own
 folder. The lifted library's folder is not a shelf of this file: its own name is the folder its folders stand under.
 */
const FIXTURE_GROUP = {
  shelves: {
    target_folder: { kind: 'entry', purpose: "The fixture's entry of one folder, which a target folder needs.", children: ['target_folder',], },
    other_target: { kind: 'entry', purpose: "The fixture's second entry of one folder.", children: ['other_target',], },
    decided_target: { kind: 'entry', purpose: "The fixture's entry of the folder a decided row places.", children: ['decided_target',], },
    a_group_of_two_folders: { kind: 'group', purpose: "The fixture's group of two folders.", children: ['a_group_folder', 'another_group_folder',], },
    a_folded_shelf: { kind: 'group', purpose: "The fixture's shelf that holds a folded library's folder.", children: ['a_folded_folder',], },
  },
  target_folders: {
    'cli/target_folder': { crate: 'cli', folder: 'target_folder', stands_under: 'target_folder', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The first target folder of the fixture\'s split index.', },
    'cli/other_target': { crate: 'cli', folder: 'other_target', stands_under: 'other_target', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The second target folder of the fixture\'s split index.', },
    'cli/decided_target': { crate: 'cli', folder: 'decided_target', stands_under: 'decided_target', why: "The fixture keeps the decided row's folder as an entry of one folder.", },
    'cli/a_group_folder': { crate: 'cli', folder: 'a_group_folder', stands_under: 'a_group_of_two_folders', why: 'The fixture puts this folder in its group of two folders.', },
    'a_lifted_crate/a_lifted_folder': { crate: 'a_lifted_crate', folder: 'a_lifted_folder', stands_under: 'a_lifted_crate', why: "The lifted library's folders stand under its own spelled folder.", },
    'a_folded_crate/a_folded_folder': { crate: 'a_folded_crate', folder: 'a_folded_folder', stands_under: 'a_folded_shelf', why: "A folded library's folder stands under the group the owner's map gives it.", },
  },
  libraries: {
    a_lifted_crate: { spelled_as: 'a_lifted_crate', stands: 'lifted', holds_target_folders: true, why: 'The fixture lifts this crate later.', },
    a_folded_crate: { spelled_as: 'a_folded_crate', stands: 'folded into the program', holds_target_folders: true, why: 'The fixture folds this crate into the program.', },
  },
};

/**
 The crate's own manifest, which gives the source root and the edition.

 A manifest the reading can place sources by: `[lib]` and `[[bin]]` share `src/native`, the root the fixture's folders
 stand under, and one `[[test]]` section names the root of a test target, which is a file no `#[path]` line and no `mod`
 line declares.
 */
const FIXTURE_MANIFEST = `[package]
name = "fixture"
version = "0.0.0"
edition = "2024"

[lib]
path = "src/native/lib.rs"

[[bin]]
name = "fixture"
path = "src/native/main.rs"

[[test]]
name = "fixture_of_a_test_target"
path = "src/native/test_target_folder/test_target_folder_tests.rs"
`;

/**
 One fixture crate, made under the run's scratch parent.

 @returns the fixture's root, its data file, its decided folder and its libraries file

 @example
 ```ts
 const fixture = await makeFixture();
 ```
 */
async function makeFixture(): Promise<{
  readonly root: string;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly liftsPath: string;
  readonly groupPath: string;
  readonly theGroup: TheGroupOfEachTargetFolder;
}> {
  const root = await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    'native-source-folder-placement-',
  ),);
  /**
   The planning-shaped data file the fixture's cases are placed from.
   */
  const dataPath = join(
    root.path,
    'data.json',
  );
  await writeFile(
    dataPath,
    `${JSON.stringify(FIXTURE_DATA, null, 2,)}\n`,
  );
  /**
   The crate's manifest and the libraries file, which the program crate's name and the source root are read from.
   */
  await writeFile(
    join(
      root.path,
      'Cargo.toml',
    ),
    FIXTURE_MANIFEST,
  );
  const liftsPath: string = join(
    root.path,
    'lifts.json',
  );
  await writeFile(
    liftsPath,
    `${JSON.stringify(FIXTURE_LIFTS, null, 2,)}\n`,
  );
  /**
   The decided rows, one file for the folder they decide.
   */
  const decidedPath = join(
    root.path,
    'decided',
  );
  await mkdir(decidedPath,);
  await writeFile(
    join(
      decidedPath,
      'native__decided_folder.json',
    ),
    `${JSON.stringify(FIXTURE_DECIDED, null, 2,)}\n`,
  );
  /**
   The source folders the cases read.
   */
  for (const folder of [
    'native/one_target_folder',
    'native/decided_folder',
    'native/split_folder',
    'native/index_folder',
    'native/index_block_comment_folder',
    'native/index_literal_folder',
    'native/index_body_folder',
    'native/two_declarers_folder',
    'native/both_declared_folder',
    'native/test_target_folder',
    'native/split_index_folder',
    'native/one_entry_split_folder',
  ]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture makes each folder before the next one is read
    await mkdir(
      join(
        root.path,
        'src',
        folder,
      ),
      { recursive: true, },
    );
  }
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'one_target_folder',
      'placed_module.rs',
    ),
    'pub fn placed() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'one_target_folder',
      'plain_module.rs',
    ),
    'pub fn plain() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'one_target_folder',
      'plain_module_tests.rs',
    ),
    '// The sidecar of `plain_module`, which no row places.\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'one_target_folder',
      'renamed_module.rs',
    ),
    'pub fn renamed() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'one_target_folder',
      'renamed_module_tests.rs',
    ),
    '// The sidecar of `renamed_module`, whose subject a row renames.\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'one_target_folder',
      'odd_guest_tests.rs',
    ),
    '// A sidecar whose name is not its subject\'s prefix.\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'one_target_folder',
      'declaring_module.rs',
    ),
    '#[cfg(test)]\n#[path = "odd_guest_tests.rs"]\nmod guest_tests;\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'decided_folder',
      'decided_module.rs',
    ),
    'pub fn decided() {}\n',
  );
  /**
   The folder whose index declares a sidecar with a plain `mod` line, which no `#[path]` line declares.
   */
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'index_folder',
      'mod.rs',
    ),
    '//! The fixture\'s folder whose index declares a sidecar.\n#[cfg(test)]\nmod an_index_declared_tests;\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'index_folder',
      'an_index_declared_tests.rs',
    ),
    '// The sidecar the folder\'s index declares, and no `#[path]` line does.\n',
  );
  /**
   The folder whose own index declares two modules that go to two target folders, which no one index can hold.
   */
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'split_index_folder',
      'split_alpha.rs',
    ),
    '//! The alpha module of the folder whose index goes to two targets.\npub fn alpha() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'split_index_folder',
      'split_beta.rs',
    ),
    '//! The beta module of the folder whose index goes to two targets.\npub fn beta() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'split_index_folder',
      'mod.rs',
    ),
    [
      '//! The folder whose index goes to two target folders.',
      '',
      'pub mod split_alpha;',
      'pub mod split_beta;',
      '',
      'pub use split_beta::beta;',
      '',
    ].join('\n',),
  );
  /**
   The folder whose own entry names one target folder while a row sends one of its two files to another: its index declares
   both, and neither target folder's index may declare the other's file.
   */
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'one_entry_split_folder',
      'kept_module.rs',
    ),
    '//! The module the folder\'s own entry places, beside the index.\npub fn kept() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'one_entry_split_folder',
      'sent_module.rs',
    ),
    '//! The module a row of its own sends to the second target folder.\npub fn sent() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'one_entry_split_folder',
      'mod.rs',
    ),
    [
      '//! The folder whose one entry names one target while a row sends one of its files elsewhere.',
      '',
      'pub mod kept_module;',
      'pub mod sent_module;',
      '',
    ].join('\n',),
  );
  /**
   The folder whose index names a sidecar in a block comment, in a text literal and inside a body of its own text, and the
   folder whose two modules each declare one sidecar: a line in a comment, a literal or a body declares no file beside the
   index, and two declarers are no subject a reading can pick between.
   */
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'index_block_comment_folder',
      'mod.rs',
    ),
    '/*\nmod a_block_comment_tests;\n*/\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'index_block_comment_folder',
      'a_block_comment_tests.rs',
    ),
    '// The sidecar a block comment of the index names.\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'index_literal_folder',
      'mod.rs',
    ),
    'const A: &str = "\nmod a_multiline_literal_tests;\n";\n'
      + 'const B: &str = r#"\nmod a_raw_literal_tests;\n"#;\n'
      + 'const C: &str = "mod a_one_line_literal_tests;";\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'index_literal_folder',
      'a_multiline_literal_tests.rs',
    ),
    '// The sidecar a text literal of the index names.\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'index_literal_folder',
      'a_raw_literal_tests.rs',
    ),
    '// The sidecar a text literal of the index names.\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'index_literal_folder',
      'a_one_line_literal_tests.rs',
    ),
    '// The sidecar a text literal of the index names.\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'index_body_folder',
      'mod.rs',
    ),
    '#[cfg(test)]\nmod tests {\n    mod an_inline_body_tests;\n}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'index_body_folder',
      'an_inline_body_tests.rs',
    ),
    '// The sidecar a body of the index names.\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'two_declarers_folder',
      'mod.rs',
    ),
    '//! The fixture\'s folder whose two modules each declare one sidecar.\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'two_declarers_folder',
      'first_declaring_module.rs',
    ),
    '#[path = "declared_twice_tests.rs"]\nmod declared_twice_tests;\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'two_declarers_folder',
      'second_declaring_module.rs',
    ),
    '#[path = "declared_twice_tests.rs"]\nmod declared_twice_tests;\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'two_declarers_folder',
      'declared_twice_tests.rs',
    ),
    '// The sidecar two siblings each declare.\n',
  );
  /**
   The folder whose index and whose own module both declare one sidecar, which a `#[path]` line names.
   */
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'both_declared_folder',
      'mod.rs',
    ),
    '//! The fixture\'s folder whose index and whose module both declare one sidecar.\n#[cfg(test)]\nmod both_declared_tests;\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'both_declared_folder',
      'a_declaring_module.rs',
    ),
    '#[path = "both_declared_tests.rs"]\nmod both_declared_tests;\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'both_declared_folder',
      'both_declared_tests.rs',
    ),
    '// The sidecar the folder\'s index and its module both declare.\n',
  );
  /**
   The root of the fixture's test target, which the manifest names, and the module its own `#[path]` line declares.
   */
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'test_target_folder',
      'test_target_folder_tests.rs',
    ),
    '//! The root of the fixture\'s test target.\n#[path = "a_module_of_the_target_tests.rs"]\nmod a_module_of_the_target_tests;\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'test_target_folder',
      'a_module_of_the_target_tests.rs',
    ),
    '// The module the test target\'s root declares.\n',
  );
  /**
   The group file, which names the shelf each target folder stands under.
   */
  const groupPath: string = join(
    root.path,
    'the-group-of-each-target-folder.json',
  );
  await writeFile(
    groupPath,
    `${JSON.stringify(FIXTURE_GROUP, null, 2,)}\n`,
  );
  /**
   The folder a row sends into a group, one into a lifted library and one into a folded one, and the folder whose rows
   name a target the group file leaves out and a crate neither file names.
   */
  for (const folder of ['native/grouped_folder', 'native/refused_folder',]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture makes each folder before the next one is read
    await mkdir(
      join(
        root.path,
        'src',
        folder,
      ),
      { recursive: true, },
    );
  }
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'grouped_folder',
      'grouped_module.rs',
    ),
    'pub fn grouped() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'grouped_folder',
      'a_module_of_a_folded_crate.rs',
    ),
    'pub fn folded() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'grouped_folder',
      'lifted_module.rs',
    ),
    'pub fn lifted() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'refused_folder',
      'a_module_of_the_folder_that_has_no_row.rs',
    ),
    'pub fn unheld() {}\n',
  );
  await writeFile(
    join(
      root.path,
      'src',
      'native',
      'refused_folder',
      'a_module_of_a_crate_no_file_names.rs',
    ),
    'pub fn unnamed() {}\n',
  );
  return {
    root: root.path,
    dataPath,
    decidedPath,
    liftsPath,
    groupPath,
    theGroup: await readGroupRecord({ path: groupPath, },),
  };
}

/**
 One fixture crate whose walk folder places its own files into several target folders, and whose nested folder places its
 files into the targets a case names.

 The reading is handed the folder that holds the nested one, which is the shape a sweep of this crate's `health` or
 `invocation` folder makes: the folder of the walk has several targets, so it gives none of its files one target, and the
 nested folder has an entry of its own.

 @param options - the targets the nested folder's entry names

 @returns the fixture's root, its data file, its group file and the group record the cases hand the reading

 @example
 ```ts
 const fixture = await makeNestedFolderFixture({ nestedTargets: ['cli/nested_target'] });
 ```
 */
async function makeNestedFolderFixture({ nestedTargets, }: {
  readonly nestedTargets: readonly string[];
},): Promise<{
  readonly root: string;
  readonly dataPath: string;
  readonly groupPath: string;
  readonly theGroup: TheGroupOfEachTargetFolder;
}> {
  const folder = await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    'native-source-folder-placement-nested-',
  ),);
  await writeFile(
    join(
      folder.path,
      'Cargo.toml',
    ),
    '[package]\nname = "fixture"\nversion = "0.0.0"\nedition = "2024"\n\n[lib]\npath = "src/lib.rs"\n\n[[bin]]\nname = "fixture"\npath = "src/main.rs"\n',
  );
  const dataPath: string = join(
    folder.path,
    'data.json',
  );
  await writeFile(
    dataPath,
    `${JSON.stringify({
      after_the_reformat: {
        placements: {
          module_alpha: ['cli', 'alpha_target', 'module_alpha',],
          module_beta: ['cli', 'beta_target', 'module_beta',],
        },
        folder_placement: {
          'native/parent_folder': [
            { target: 'cli/alpha_target', files: 1, },
            { target: 'cli/beta_target', files: 1, },
          ],
          'native/parent_folder/nested_folder': nestedTargets.map(function one(target): { readonly target: string; readonly files: number; } {
            return { target, files: 1, };
          },),
        },
        new_target_folders: {},
        rows_whose_file_is_gone: [],
      },
    }, null, 2,)}\n`,
  );
  /**
   The group file, which gives each target folder of the case a shelf of its own and the sentence a split index opens
   with.
   */
  const groupPath: string = join(
    folder.path,
    'group.json',
  );
  await writeFile(
    groupPath,
    `${JSON.stringify({
      shelves: {
        alpha_target: { kind: 'entry', purpose: 'The first entry of the folder the walk was handed.', children: ['alpha_target',], },
        beta_target: { kind: 'entry', purpose: 'The second entry of the folder the walk was handed.', children: ['beta_target',], },
        nested_target: { kind: 'entry', purpose: 'The entry of the nested folder, as the case that reads one target names it.', children: ['nested_target',], },
        nested_other_target: { kind: 'entry', purpose: 'The other entry of a nested folder the case names several targets for.', children: ['nested_other_target',], },
      },
      target_folders: {
        'cli/alpha_target': { crate: 'cli', folder: 'alpha_target', stands_under: 'alpha_target', why: 'The first entry of the folder the walk was handed.', what_it_holds: 'The first target folder of the fixture\'s walk folder.', },
        'cli/beta_target': { crate: 'cli', folder: 'beta_target', stands_under: 'beta_target', why: 'The second entry of the folder the walk was handed.', what_it_holds: 'The second target folder of the fixture\'s walk folder.', },
        'cli/nested_target': { crate: 'cli', folder: 'nested_target', stands_under: 'nested_target', why: 'The entry of the fixture\'s nested folder.', what_it_holds: 'The target folder of the fixture\'s nested folder.', },
        'cli/nested_other_target': { crate: 'cli', folder: 'nested_other_target', stands_under: 'nested_other_target', why: 'The second entry a case gives the fixture\'s nested folder.', what_it_holds: 'The other target folder a case gives the fixture\'s nested folder.', },
      },
      libraries: {},
    }, null, 2,)}\n`,
  );
  for (const folderName of ['parent_folder', 'parent_folder/nested_folder',]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture makes each folder before the next one is read
    await mkdir(
      join(
        folder.path,
        'src',
        folderName,
      ),
      { recursive: true, },
    );
  }
  await writeFile(
    join(
      folder.path,
      'src',
      'parent_folder',
      'mod.rs',
    ),
    '//! The folder the walk was handed, whose own files go to several target folders.\npub mod module_alpha;\npub mod module_beta;\n',
  );
  await writeFile(
    join(
      folder.path,
      'src',
      'parent_folder',
      'module_alpha.rs',
    ),
    '//! The first module of the folder the walk was handed.\npub fn alpha() {}\n',
  );
  await writeFile(
    join(
      folder.path,
      'src',
      'parent_folder',
      'module_beta.rs',
    ),
    '//! The second module of the folder the walk was handed.\npub fn beta() {}\n',
  );
  await writeFile(
    join(
      folder.path,
      'src',
      'parent_folder',
      'nested_folder',
      'mod.rs',
    ),
    '//! The nested folder\'s index, which names the one module beside it.\npub mod child_module;\n',
  );
  await writeFile(
    join(
      folder.path,
      'src',
      'parent_folder',
      'nested_folder',
      'child_module.rs',
    ),
    '//! The one module of the nested folder.\npub fn child() {}\n',
  );
  return {
    root: folder.path,
    dataPath,
    groupPath,
    theGroup: await readGroupRecord({ path: groupPath, },),
  };
}

/**
 The planning data's own reading, which a control edits before the plan reads it again.

 @param text - the data file's own text

 @returns the data as the mover's own reader holds it

 @example
 ```ts
 thePlanningDataOf('{"after_the_reformat":{"placements":{}}}\n');
 ```
 */
function thePlanningDataOf(text: string,): {
  after_the_reformat: { placements: Record<string, readonly string[]>; };
} {
  /**
   The data the file's text holds, which `JSON.parse` answers as a value no reading has narrowed yet.
   */
  const read: unknown = JSON.parse(text,);
  if (!isThePlanningData(read,)) throw new PlacementDataError(`the planning data '${text}' is not a planning data file`,);
  return read;
}

/**
 Whether one value is the planning data a control edits.

 @param value - the value the data file's text was read as

 @returns whether the value holds the placements each row names

 @example
 ```ts
 isThePlanningData({ after_the_reformat: { placements: {} } }); // true
 ```
 */
function isThePlanningData(value: unknown,): value is {
  after_the_reformat: { placements: Record<string, readonly string[]>; };
} {
  return ((typeof value) === 'object') && (value !== null) && ('after_the_reformat' in value);
}

await describe({
  name: placeSourceFiles.name,
  children: [
    //region The order the README gives

    it({
      name: 'places a module by its row before any rule reaches it',
      fn: async () => {
        const fixture = await makeFixture();
        const data: PlacementData = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/one_target_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/one_target_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The placement of the module the data has a row for.
         */
        const placed = answer.placements.find(function isPlaced(placement): boolean {
          return placement.module === 'placed_module';
        },);
        expect(placed?.target,).toBe('native/target_folder/placed_module.rs',);
        expect(placed?.rule,).toBe('the planning data\'s row for this module',);
      },
    },),

    it({
      name: 'follows the split rule for a module that begins a placed module name',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The folder whose module begins a placed module's name, which the split rule places.
         */
        const folder = join(
          fixture.root,
          'src',
          'native',
          'split_folder',
        );
        await writeFile(
          join(
            folder,
            'placed_module.rs',
          ),
          'pub fn parent() {}\n',
        );
        await writeFile(
          join(
            folder,
            'placed_module_child.rs',
          ),
          'pub fn child() {}\n',
        );
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/split_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/split_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The child's placement, which joins its parent's target and keeps its own name.
         */
        const child = answer.placements.find(function isChild(placement): boolean {
          return placement.module === 'placed_module_child';
        },);
        expect(child?.target,).toBe('native/target_folder/placed_module_child.rs',);
        expect(child?.rule,).toBe('the split rule, which joins placed_module\'s row',);
      },
    },),

    it({
      name: 'takes the one target of a folder for a module no row reaches',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/one_target_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/one_target_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The module the folder's one target places.
         */
        const plain = answer.placements.find(function isPlain(placement): boolean {
          return placement.module === 'plain_module';
        },);
        expect(plain?.target,).toBe('native/other_target/plain_module.rs',);
        expect(plain?.rule,).toBe('the one target of its source folder native/one_target_folder',);
      },
    },),

    it({
      name: 'takes a decided row for a module in a folder the data gives no target',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const decided = await readDecidedRows({
          path: fixture.decidedPath,
          folder: 'native/decided_folder',
        },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/decided_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided,
          folder: 'native/decided_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        expect(answer.placements[0]?.target,).toBe('native/decided_target/decided_module.rs',);
        expect(answer.placements[0]?.rule,).toBe('the decided row in layout-placement/decided/native__decided_folder.json',);
      },
    },),

    //endregion The order the README gives

    //region Sidecars

    it({
      name: 'follows a sidecar\'s subject by its name, and keeps the subject\'s new name',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/one_target_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/one_target_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The sidecar of the module a row renames, which takes the new name with `_tests` on it.
         */
        const sidecar = answer.placements.find(function isSidecar(placement): boolean {
          return placement.module === 'renamed_module_tests';
        },);
        expect(sidecar?.target,).toBe('native/target_folder/the_new_name_tests.rs',);
        expect(sidecar?.rule,).toBe('the sidecar rule, which follows renamed_module (its name, which begins with renamed_module)',);
      },
    },),

    it({
      name: 'follows a sidecar whose name is not its subject\'s, by the subject\'s #[path] line',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/one_target_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/one_target_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The sidecar no name rule reaches, which the declaring module's `#[path]` line places.
         */
        const odd = answer.placements.find(function isOdd(placement): boolean {
          return placement.module === 'odd_guest_tests';
        },);
        expect(odd?.target,).toBe('native/other_target/odd_guest_tests.rs',);
        expect(odd?.rule,).toContain('its `#[path]` line in',);
      },
    },),

    //endregion Sidecars

    //region The declaration that names a `_tests.rs` file

    // The three places the tree names a subject, each with the rule sentence that says which one placed the file: a
    // test target's root by its own row, a `mod` line of the folder's index, and a `#[path]` line that wins over that
    // `mod` line. A file the placement gave no subject before these cases were written is what each one fails on.

    it({
      name: 'places a test target\'s root by its own row, and the module its `#[path]` line declares after it',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/test_target_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map([[
            'native/test_target_folder/test_target_folder_tests.rs',
            { crate: 'cli', folder: 'target_folder', file: 'test_target_folder_tests', },
          ],],),
          folder: 'native/test_target_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The root of the test target, which no subject places and the round's own row does.
         */
        const root = answer.placements.find(function isTheRoot(placement): boolean {
          return placement.module === 'test_target_folder_tests';
        },);
        expect(root?.target,).toBe('native/target_folder/test_target_folder_tests.rs',);
        expect(root?.rule,).toBe('its own decided row in layout-placement/decided/, which plans a test target\'s root',);
        /**
         The module the root's `#[path]` line declares, which follows the root and keeps its own name.
         */
        const declared = answer.placements.find(function isDeclared(placement): boolean {
          return placement.module === 'a_module_of_the_target_tests';
        },);
        expect(declared?.target,).toBe('native/target_folder/a_module_of_the_target_tests.rs',);
        expect(declared?.rule,).toContain('follows test_target_folder_tests (its `#[path]` line in native/test_target_folder/test_target_folder_tests.rs)',);
        expect(answer.refused,).toEqual([],);
      },
    },),

    it({
      name: 'answers one index for each target folder a folder\'s declared modules go to, and names the old index as removed',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/split_index_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/split_index_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The two indexes the one old index became, each with the text the splitting module answered and the folder that
         carries it.
         */
        expect(answer.splitIndexes.map(function line(split): string {
          return `${split.source} -> ${split.target}`;
        },),).toEqual([
          'native/split_index_folder/mod.rs -> native/other_target/mod.rs',
          'native/split_index_folder/mod.rs -> native/target_folder/mod.rs',
        ],);
        expect(answer.splitIndexes.map(function folder(split): string {
          return split.targetFolder;
        },),).toEqual(['other_target', 'target_folder',],);
        /**
         The old index, which no placement names and the move removes.
         */
        expect(answer.removedIndexes,).toEqual(['native/split_index_folder/mod.rs',],);
        expect(answer.placements.some(function isTheIndex(placement): boolean {
          return placement.source.endsWith('/mod.rs',);
        },),).toBe(false,);
        /**
         Each new index's text, which opens with its folder's own sentence and carries the line and the re-export that
         folder receives.
         */
        const [first,] = answer.splitIndexes;
        expect(first?.text,).toContain('//! The second target folder of the fixture\'s split index.',);
        expect(first?.text,).toContain('pub mod split_beta;');
        expect(first?.text,).toContain('pub use split_beta::beta;');
        expect(first?.text,).not.toContain('pub mod split_alpha;');
        expect(first?.reexportedNames,).toEqual(['beta',],);
        const [, second,] = answer.splitIndexes;
        expect(second?.text,).toContain('//! The first target folder of the fixture\'s split index.',);
        expect(second?.text,).toContain('pub mod split_alpha;');
        expect(second?.reexportedNames,).toEqual([],);
        expect(answer.refused,).toEqual([],);
      },
    },),

    it({
      name: 'splits the index of a folder whose one entry names one target when a row sends one of its files to another',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/one_entry_split_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/one_entry_split_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The two indexes the one old index became: one for the folder the row sends a file to, and one for the folder the
         entry names for the files no row reaches.
         */
        expect(answer.splitIndexes.map(function line(split): string {
          return `${split.source} -> ${split.target}`;
        },),).toEqual([
          'native/one_entry_split_folder/mod.rs -> native/other_target/mod.rs',
          'native/one_entry_split_folder/mod.rs -> native/target_folder/mod.rs',
        ],);
        /**
         Each declaration, which stands in the target folder of the file it declares and in no other: the row's file takes
         the name its row gives it, and the module no row reaches keeps its own name.
         */
        expect(answer.splitIndexes[0]?.text,).toContain('pub mod the_sent_module;');
        expect(answer.splitIndexes[0]?.text,).not.toContain('pub mod kept_module;');
        expect(answer.splitIndexes[1]?.text,).toContain('pub mod kept_module;');
        expect(answer.splitIndexes[1]?.text,).not.toContain('pub mod sent_module;');
        expect(answer.splitIndexes[1]?.text,).not.toContain('pub mod the_sent_module;');
        /**
         The two files, each in the folder its own placement names, and the old index, which no placement names.
         */
        expect(answer.placements.map(function line(placement): string {
          return `${placement.target} <- ${placement.source}`;
        },).toSorted(),).toEqual([
          'native/other_target/the_sent_module.rs <- native/one_entry_split_folder/sent_module.rs',
          'native/target_folder/kept_module.rs <- native/one_entry_split_folder/kept_module.rs',
        ],);
        expect(answer.removedIndexes,).toEqual(['native/one_entry_split_folder/mod.rs',],);
        expect(answer.refused,).toEqual([],);
      },
    },),

    it({
      name: 'follows the folder\'s index for a `_tests.rs` file its `mod` line declares',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/index_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/index_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The sidecar only the index's `mod` line declares, which follows the index's one target.
         */
        const sidecar = answer.placements.find(function isTheSidecar(placement): boolean {
          return placement.module === 'an_index_declared_tests';
        },);
        expect(sidecar?.target,).toBe('native/other_target/an_index_declared_tests.rs',);
        expect(sidecar?.rule,).toBe('the sidecar rule, which follows mod (its `mod` line in native/index_folder/mod.rs)',);
      },
    },),

    it({
      name: 'keeps the `#[path]` line\'s subject where the folder\'s index declares the same file',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/both_declared_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map([[
            'native/both_declared_folder/a_declaring_module.rs',
            { crate: 'cli', folder: 'decided_target', file: 'a_declaring_module', },
          ],],),
          folder: 'native/both_declared_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The sidecar both declarations name, which follows the file its `#[path]` line stands in.
         */
        const sidecar = answer.placements.find(function isTheSidecar(placement): boolean {
          return placement.module === 'both_declared_tests';
        },);
        expect(sidecar?.target,).toBe('native/decided_target/both_declared_tests.rs',);
        expect(sidecar?.rule,).toContain('follows a_declaring_module (its `#[path]` line in native/both_declared_folder/a_declaring_module.rs)',);
        /**
         The index, which takes the one target the folder's one decided row names, so a reading that followed it would
         place the sidecar there rather than refuse it.
         */
        const index = answer.placements.find(function isTheIndex(placement): boolean {
          return placement.module === 'mod';
        },);
        expect(index?.target,).toBe('native/decided_target/mod.rs',);
        expect(answer.refused,).toEqual([],);
      },
    },),

    it({
      name: 'refuses a `_tests.rs` file a block comment of the folder\'s index names',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/index_block_comment_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/index_block_comment_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The sidecar's own refusal, which names the file and the four rules that place nothing for it: no line of the
         folder's text declares it, and the folder's own index cannot be its subject because the data gives that folder
         no target at all.
         */
        const sidecar = answer.refused.find(function isTheSidecar(refused): boolean {
          return refused.source.endsWith('a_block_comment_tests.rs',);
        },);
        expect(sidecar?.message,).toBe('\'native/index_block_comment_folder/a_block_comment_tests.rs\' has no placement: no row of the planning data, no module of its folder whose name it begins, no one target for its folder, and no row in layout-placement/decided/',);
      },
    },),

    it({
      name: 'refuses the `_tests.rs` files a text literal of the folder\'s index names',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/index_literal_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/index_literal_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The three sidecars a text literal names, none of which the reading may place.
         */
        const sidecars = answer.refused.filter(function isASidecar(refused): boolean {
          return refused.source.endsWith('_tests.rs',);
        },);
        expect(sidecars.map(function source(refused): string {
          return refused.source;
        },),).toEqual([
          'native/index_literal_folder/a_multiline_literal_tests.rs',
          'native/index_literal_folder/a_one_line_literal_tests.rs',
          'native/index_literal_folder/a_raw_literal_tests.rs',
        ],);
        expect(sidecars.every(function unplaced(refused): boolean {
          return refused.message.includes('has no placement: no row of the planning data, no module of its folder whose name it begins, no one target for its folder, and no row in layout-placement/decided/',);
        },),).toBe(true,);
      },
    },),

    it({
      name: 'refuses a `_tests.rs` file a body of the folder\'s index names, saying where it stands',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/index_body_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/index_body_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The sidecar's own refusal, which says where the line that names it stands.
         */
        const sidecar = answer.refused.find(function isTheSidecar(refused): boolean {
          return refused.source.endsWith('an_inline_body_tests.rs',);
        },);
        expect(sidecar?.message,).toContain('is named by a `mod` line that stands inside a body of native/index_body_folder/mod.rs',);
      },
    },),

    it({
      name: 'carries a module\'s sidecar to that module\'s target folder, and drops a `mod` line that names a nested folder',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         A child folder of the split folder whose one module a data row sends to the second target folder, and a sidecar
         of the split folder's first module, which the module declares by a `#[path]` line of its own.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'a_child',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'a_child',
            'a_child_module.rs',
          ),
          '//! The nested folder\'s one module.\npub fn a_child_module() {}\n',
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'split_alpha_tests.rs',
          ),
          '// The sidecar of the split folder\'s first module.\n',
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'split_alpha.rs',
          ),
          [
            '//! The alpha module of the folder whose index goes to two targets.',
            '#[cfg(test)]',
            '#[path = "split_alpha_tests.rs"]',
            'mod split_alpha_tests;',
            '/// The alpha value.',
            'pub fn alpha() {}',
            '',
          ].join('\n',),
        );
        const index: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'mod.rs',
          ),
          'utf8',
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'mod.rs',
          ),
          `${index}pub mod a_child;\n`,
        );
        /**
         The planning data's own reading, which this control edits before the plan reads it again.
         */
        const data = thePlanningDataOf(await readFile(
          fixture.dataPath,
          'utf8',
        ),);
        data.after_the_reformat.placements.a_child_module = ['cli', 'other_target', 'a_child_module',];
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify(data, null, 2,)  }\n`,
        );
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/split_index_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data: await readPlacementData({ path: fixture.dataPath, },),
          decided: new Map(),
          folder: 'native/split_index_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The module's sidecar, which lands in the folder its own module lands in, and the nested folder's module, which
         its row places.
         */
        const sidecar = answer.placements.find(function isTheSidecar(placement): boolean {
          return placement.module === 'split_alpha_tests';
        },);
        expect(sidecar?.target,).toBe('native/target_folder/split_alpha_tests.rs',);
        expect(sidecar?.rule,).toContain('follows split_alpha',);
        const child = answer.placements.find(function isTheChild(placement): boolean {
          return placement.module === 'a_child_module';
        },);
        expect(child?.target,).toBe('native/other_target/a_child_module.rs',);
        /**
         The two indexes the old index became, neither of which declares the nested folder: the shelf's index or the
         crate root declares the target folder it lands in.
         */
        expect(answer.refused,).toEqual([],);
        expect(answer.splitIndexes.map(function text(one): string {
          return one.text;
        },).some(function namesTheFolder(text): boolean {
          return text.includes('a_child');
        },),).toBe(false,);
      },
    },),

    it({
      name: 'places a `_tests.rs` file whose subject is the index of a folder of several target folders by its own module\'s row',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The sidecar the folder's index declares, whose subject is the index itself, and the row a round of the decided
         rows writes for it, which is the placement its own module has.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'split_index_sidecar_tests.rs',
          ),
          '// The sidecar the split folder\'s index declares, whose own module has a row.\n',
        );
        const index: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'mod.rs',
          ),
          'utf8',
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'mod.rs',
          ),
          `${index}pub(crate) mod split_index_sidecar_tests;\n`,
        );
        await writeFile(
          join(
            fixture.decidedPath,
            'native__split_index_folder.json',
          ),
          `${JSON.stringify({
            'native/split_index_folder/split_index_sidecar_tests.rs': {
              crate: 'cli',
              folder: 'target_folder',
              file: 'split_index_sidecar_tests',
              why: 'The fixture places this sidecar by a decided row alone, in a target folder the data gives the folder.',
            },
          }, null, 2,)  }\n`,
        );
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const decided = await readEveryDecidedRow({ path: fixture.decidedPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/split_index_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided,
          folder: 'native/split_index_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The sidecar's own placement, which is its row's target folder and its own module's name.
         */
        const sidecar = answer.placements.find(function isTheSidecar(placement): boolean {
          return placement.module === 'split_index_sidecar_tests';
        },);
        expect(sidecar?.target,).toBe('native/target_folder/split_index_sidecar_tests.rs',);
        expect(sidecar?.rule,).toContain('the decided row in layout-placement/decided/native__split_index_folder.json',);
        expect(answer.refused,).toEqual([],);
      },
    },),

    it({
      name: 'refuses a `_tests.rs` file whose subject is the index of a folder of several target folders, by name',
      fn: async () => {
        const fixture = await makeFixture();
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'split_index_sidecar_tests.rs',
          ),
          '// The sidecar the split folder\'s index declares, whose own module nothing places.\n',
        );
        const index: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'mod.rs',
          ),
          'utf8',
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_index_folder',
            'mod.rs',
          ),
          `${index}pub(crate) mod split_index_sidecar_tests;\n`,
        );
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/split_index_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/split_index_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The sidecar's own refusal, which names the file and no longer the index's own refusal.
         */
        const sidecar = answer.refused.find(function isTheSidecar(refused): boolean {
          return refused.source.endsWith('split_index_sidecar_tests.rs',);
        },);
        expect(sidecar?.message,).toBe('\'native/split_index_folder/split_index_sidecar_tests.rs\' has no placement: no row of the planning data, no module of its folder whose name it begins, no one target for its folder, and no row in layout-placement/decided/',);
        /**
         The sentence it no longer carries: the index's own refusal for a file that follows it, which named no file.
         */
        expect(sidecar?.message,).not.toContain('so the file that follows it goes with no one of them',);
      },
    },),

    it({
      name: 'refuses a `_tests.rs` file two siblings each declare with a `#[path]` line, naming both',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/two_declarers_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/two_declarers_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        const sidecar = answer.refused.find(function isTheSidecar(refused): boolean {
          return refused.source.endsWith('declared_twice_tests.rs',);
        },);
        expect(sidecar?.message,).toContain('is declared by more than one file\'s `#[path]` line (native/two_declarers_folder/first_declaring_module.rs, native/two_declarers_folder/second_declaring_module.rs)',);
      },
    },),

    //endregion The declaration that names a `_tests.rs` file

    //region Refusals

    it({
      name: 'refuses a module no row, no split and no folder target place',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The module no rule of the fixture's data places.
         */
        const folder = join(
          fixture.root,
          'src',
          'native',
          'decided_folder',
        );
        await writeFile(
          join(
            folder,
            'mystery_module.rs',
          ),
          'pub fn mystery() {}\n',
        );
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/decided_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: await readDecidedRows({
            path: fixture.decidedPath,
            folder: 'native/decided_folder',
          },),
          folder: 'native/decided_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        expect(answer.refused.map(function source(refused): string {
          return refused.source;
        },),).toEqual(['native/decided_folder/mystery_module.rs',],);
        expect(answer.refused[0]?.message,).toContain('has no placement',);
      },
    },),

    it({
      name: 'refuses a `_tests.rs` file that no `#[path]` line, no `mod` line and no name of its folder places',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The sidecar nothing declares and whose name begins no module of its folder.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'decided_folder',
            'lonely_tests.rs',
          ),
          '// Nothing declares this sidecar.\n',
        );
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/decided_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/decided_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The refusal, which names the sidecar and the four rules that place nothing for it.
         */
        const refused = answer.refused.find(function isLonely(entry): boolean {
          return entry.source.endsWith('lonely_tests.rs',);
        },);
        expect(refused?.message,).toContain('\'native/decided_folder/lonely_tests.rs\' has no placement: no row of the planning data, no module of its folder whose name it begins, no one target for its folder, and no row in layout-placement/decided/',);
      },
    },),

    //endregion Refusals

    //region The whole path the group file gives

    it({
      name: 'places a folder of a group under its shelf, an entry under its own name, a lifted library under its spelled folder and a folded one under its row\'s shelf',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/grouped_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/grouped_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         Each placement, by the module the data's row names.
         */
        const targets: ReadonlyMap<string, string> = new Map(answer.placements.map(function pair(placement): [string, string] {
          return [placement.module, placement.target,];
        },),);
        expect(targets.get('grouped_module',),).toBe('native/a_group_of_two_folders/a_group_folder/grouped_module.rs',);
        expect(targets.get('lifted_module',),).toBe('native/a_lifted_crate/a_lifted_folder/lifted_module.rs',);
        expect(targets.get('a_module_of_a_folded_crate',),).toBe('native/a_folded_shelf/a_folded_folder/a_module_of_a_folded_crate.rs',);
        /**
         The shelf each of them takes, which the module path adds a segment for.
         */
        const shelves = new Map(answer.placements.map(function pair(placement) {
          return [placement.module, placement.shelf,] as const;
        },),);
        expect(shelves.get('grouped_module',),).toBe('a_group_of_two_folders',);
        expect(shelves.get('lifted_module',),).toBe('a_lifted_crate',);
        expect(shelves.get('a_module_of_a_folded_crate',),).toBe('a_folded_shelf',);
      },
    },),

    it({
      name: 'places a folder of an entry of one folder directly in the source root, without a shelf of its own',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/one_target_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/one_target_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The placed module of the entry, which keeps the entry's own name and takes no shelf segment.
         */
        const placed = answer.placements.find(function isPlaced(placement): boolean {
          return placement.module === 'placed_module';
        },);
        expect(placed?.target,).toBe('native/target_folder/placed_module.rs',);
        expect(placed?.shelf,).toBeUndefined();
      },
    },),

    it({
      name: 'refuses a file whose target folder the group file does not hold, naming the folder and the file that sends it there',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/refused_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/refused_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The refusal of the row whose target folder the group file leaves out.
         */
        const refused = answer.refused.find(function isUnheld(entry): boolean {
          return entry.source.endsWith('a_module_of_the_folder_that_has_no_row.rs',);
        },);
        expect(refused?.message,).toContain('cli/a_folder_the_group_file_leaves_out',);
        expect(refused?.message,).toContain('does not hold as a target folder',);
        expect(refused?.message,).toContain('native/refused_folder/a_module_of_the_folder_that_has_no_row.rs',);
      },
    },),

    it({
      name: 'refuses a file whose crate name neither file holds, naming the crate and the file',
      fn: async () => {
        const fixture = await makeFixture();
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/refused_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: new Map(),
          folder: 'native/refused_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The refusal of the row whose crate name neither the lifts file nor the group file names.
         */
        const refused = answer.refused.find(function isUnnamed(entry): boolean {
          return entry.source.endsWith('a_module_of_a_crate_no_file_names.rs',);
        },);
        expect(refused?.message,).toContain('a_crate_no_file_names',);
        expect(refused?.message,).toContain('neither layout-placement/the-libraries-the-split-lifts.json nor',);
      },
    },),

    it({
      name: 'gives an index the one target folder its own rows name, when the data gives the folder no entry of its own',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The folder of files that all go to one target folder, which no `folder_placement` entry names.
         */
        const folder = join(
          fixture.root,
          'src',
          'native',
          'no_folder_placement',
        );
        await mkdir(folder, { recursive: true, },);
        await writeFile(
          join(folder, 'mod.rs',),
          '//! The folder whose index takes the one target its own rows name.\npub mod only_module;\n',
        );
        await writeFile(
          join(folder, 'only_module.rs',),
          'pub fn only() {}\n',
        );
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/no_folder_placement',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data: {
            ...data,
            placements: new Map([
              ...data.placements,
              ['only_module', { crate: 'cli', folder: 'target_folder', file: 'only_module', },],
            ],),
          },
          decided: new Map(),
          folder: 'native/no_folder_placement',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The index, which goes to the one target folder the row of its own file names.
         */
        const index = answer.placements.find(function isIndex(placement): boolean {
          return placement.module === 'mod';
        },);
        expect(index?.target,).toBe('native/target_folder/mod.rs',);
        expect(index?.rule,).toBe('the one target folder its own rows name',);
      },
    },),

    //endregion The whole path the group file gives

    //region The index of a folder the decided rows place

    it({
      name: 'gives the index of a folder whose files only decided rows place the one target those rows name',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The index of the folder whose one module the rows under `decided/` place, which no row of the planning data and no
         `folder_placement` entry names.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'decided_folder',
            'mod.rs',
          ),
          '//! The index of the folder the decided rows place.\npub mod decided_module;\n',
        );
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/decided_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: 'native',
          data,
          decided: await readEveryDecidedRow({ path: fixture.decidedPath, },),
          folder: 'native/decided_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The index, which takes the one target folder its own decided rows name.
         */
        const index = answer.placements.find(function isIndex(placement): boolean {
          return placement.module === 'mod';
        },);
        expect(index?.target,).toBe('native/decided_target/mod.rs',);
        expect(index?.rule,).toBe('the one target folder its own rows name',);
        expect(answer.refused,).toEqual([],);
      },
    },),

    //endregion The index of a folder the decided rows place

    //region The one target of the folder the file stands in

    it({
      name: 'takes the one target of the folder a file immediately stands in, and the index of that folder with it',
      fn: async () => {
        const fixture = await makeNestedFolderFixture({ nestedTargets: ['cli/nested_target',], },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'parent_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: '',
          data: await readPlacementData({ path: fixture.dataPath, },),
          decided: new Map(),
          folder: 'parent_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The module of the nested folder, which takes the one target its own folder's entry names rather than the several
         the folder the walk was handed places its own files into.
         */
        const child = answer.placements.find(function isChild(placement): boolean {
          return placement.source === 'parent_folder/nested_folder/child_module.rs';
        },);
        expect(child?.target,).toBe('nested_target/child_module.rs',);
        expect(child?.rule,).toBe('the one target of its source folder parent_folder/nested_folder',);
        /**
         The nested folder's index, which takes the same one target.
         */
        const index = answer.placements.find(function isTheIndex(placement): boolean {
          return placement.source === 'parent_folder/nested_folder/mod.rs';
        },);
        expect(index?.target,).toBe('nested_target/mod.rs',);
        expect(answer.refused,).toEqual([],);
      },
    },),

    it({
      name: 'keeps the refusal of a nested folder whose own entry names several targets',
      fn: async () => {
        const fixture = await makeNestedFolderFixture({ nestedTargets: ['cli/nested_target', 'cli/nested_other_target',], },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'parent_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: '',
          data: await readPlacementData({ path: fixture.dataPath, },),
          decided: new Map(),
          folder: 'parent_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The module of a nested folder with several targets, which falls through to its row, the split rule and a decided
         row as it did before the mend: no target of its own is one target.
         */
        const child = answer.placements.find(function isChild(placement): boolean {
          return placement.source === 'parent_folder/nested_folder/child_module.rs';
        },);
        expect(child,).toBeUndefined();
        const refusedChild = answer.refused.find(function isTheChild(refused): boolean {
          return refused.source === 'parent_folder/nested_folder/child_module.rs';
        },);
        expect(refusedChild?.message,).toContain('has no placement: no row of the planning data, no module of its folder whose name it begins, no one target for its folder',);
        /**
         The nested folder's index, which its own entry gives several targets and no file of the folder picks one of: the
         refusal names the several targets, and no `mod` line of it is split, because the one module the index declares is
         placed nowhere (`layout-placement/README.md`: an index is split into one index for each target folder the files of
         its folder land in, and this folder's file lands in none of them).
         */
        const index = answer.placements.find(function isTheIndex(placement): boolean {
          return placement.source === 'parent_folder/nested_folder/mod.rs';
        },);
        expect(index,).toBeUndefined();
        const refusedIndex = answer.refused.find(function isTheIndex(refused): boolean {
          return refused.source === 'parent_folder/nested_folder/mod.rs';
        },);
        expect(refusedIndex?.message,).toContain('is the index of a folder the data gives several targets (cli/nested_target, cli/nested_other_target), so the tool cannot tell which target folder\'s index it becomes',);
      },
    },),

    it({
      name: 'reads no nested folder\'s decided row for the index of the folder above it',
      fn: async () => {
        const fixture = await makeNestedFolderFixture({ nestedTargets: ['cli/nested_target',], },);
        /**
         The fixture's data without a row of its own, so the only row the walk reads is the decided one below: a parent
         index that read a nested folder's row would take that one target.
         */
        const data: PlacementData = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'parent_folder',
        },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: '',
          data: {
            ...data,
            placements: new Map(),
          },
          decided: new Map([[
            'parent_folder/nested_folder/child_module.rs',
            { crate: 'cli', folder: 'nested_target', file: 'child_module', },
          ],],),
          folder: 'parent_folder',
          files: read.files,
          declarations: read.declarations,
          group: fixture.theGroup,
        },);
        /**
         The parent's index, which reads its own folder's rows alone and is refused for a folder the data gives several
         targets, whatever a nested folder's own row names.
         */
        const index = answer.placements.find(function isTheIndex(placement): boolean {
          return placement.source === 'parent_folder/mod.rs';
        },);
        expect(index,).toBeUndefined();
        const refusedIndex = answer.refused.find(function isTheIndex(refused): boolean {
          return refused.source === 'parent_folder/mod.rs';
        },);
        expect(refusedIndex?.message,).toContain('several targets (cli/alpha_target, cli/beta_target)',);
      },
    },),

    //endregion The one target of the folder the file stands in

    //region A row keyed where the file came from, once the level has gone

    it({
      name: 'places a file a decided row keys at the level the rows keep, one level up, and one a folder target keys so',
      fn: async () => {
        const folder = await mkdtempDisposable(join(
          homedir(),
          'temp',
          'agent',
          'native-source-folder-placement-level-',
        ),);
        /**
         The crate of this case: its sources stand at `src/` itself, and its rows keep the level they were written with.
         */
        await writeFile(
          join(
            folder.path,
            'Cargo.toml',
          ),
          '[package]\nname = "fixture"\nversion = "0.0.0"\nedition = "2024"\n\n[lib]\npath = "src/lib.rs"\n\n[[bin]]\nname = "fixture"\npath = "src/main.rs"\n',
        );
        const data = {
          after_the_reformat: {
            placements: {},
            folder_placement: {
              'native/one_target_folder': [{ target: 'cli/other_target', files: 1, },],
            },
            new_target_folders: {},
            rows_whose_file_is_gone: [],
          },
        };
        const dataPath: string = join(
          folder.path,
          'data.json',
        );
        await writeFile(
          dataPath,
          `${JSON.stringify(data, null, 2,)}\n`,
        );
        const decidedPath: string = join(
          folder.path,
          'decided',
        );
        await mkdir(decidedPath,);
        await writeFile(
          join(
            decidedPath,
            'native__decided_folder.json',
          ),
          `${JSON.stringify({
            'native/decided_folder/decided_module.rs': {
              crate: 'cli',
              folder: 'decided_target',
              file: 'decided_module',
              why: 'The row keeps the level its round wrote it with.',
            },
          }, null, 2,)}\n`,
        );
        for (const name of ['decided_folder', 'one_target_folder',]) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture makes each folder before the next one is read
          await mkdir(
            join(
              folder.path,
              'src',
              name,
            ),
            { recursive: true, },
          );
        }
        await writeFile(
          join(
            folder.path,
            'src',
            'decided_folder',
            'decided_module.rs',
          ),
          'pub fn decided() {}\n',
        );
        await writeFile(
          join(
            folder.path,
            'src',
            'one_target_folder',
            'plain_module.rs',
          ),
          'pub fn plain() {}\n',
        );
        /**
         The group file, which gives each target the data names its whole path.
         */
        const groupPath: string = join(
          folder.path,
          'group.json',
        );
        await writeFile(
          groupPath,
          `${JSON.stringify({
            shelves: {
              decided_target: { kind: 'entry', purpose: 'The entry of the row this case reads.', children: ['decided_target',], },
              other_target: { kind: 'entry', purpose: 'The entry of the folder this case reads.', children: ['other_target',], },
            },
            target_folders: {
              'cli/decided_target': { crate: 'cli', folder: 'decided_target', stands_under: 'decided_target', why: 'The entry of the row this case reads.', },
              'cli/other_target': { crate: 'cli', folder: 'other_target', stands_under: 'other_target', why: 'The entry of the folder this case reads.', },
            },
            libraries: {},
          }, null, 2,)}\n`,
        );
        const rows = await readEveryDecidedRow({ path: decidedPath, },);
        const read = await readSourceFiles({
          crateRoot: folder.path,
          folder: 'decided_folder',
        },);
        const group = await readGroupRecord({ path: groupPath, },);
        const answer = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: '',
          data: await readPlacementData({ path: dataPath, },),
          decided: rows,
          folder: 'decided_folder',
          files: read.files,
          declarations: read.declarations,
          group,
        },);
        expect(answer.placements.map(function line(placement): string {
          return `${placement.source} -> ${placement.target}`;
        },),).toEqual(['decided_folder/decided_module.rs -> decided_target/decided_module.rs',],);
        /**
         The folder's one target, which its own key spells at the level too.
         */
        const other = await readSourceFiles({
          crateRoot: folder.path,
          folder: 'one_target_folder',
        },);
        const second = placeSourceFiles({
          programCrate: 'cli',
          sourceFolder: '',
          data: await readPlacementData({ path: dataPath, },),
          decided: new Map(),
          folder: 'one_target_folder',
          files: other.files,
          declarations: other.declarations,
          group,
        },);
        expect(second.placements.map(function line(placement): string {
          return `${placement.source} -> ${placement.target}`;
        },),).toEqual(['one_target_folder/plain_module.rs -> other_target/plain_module.rs',],);
      },
    },),

    //endregion A row keyed where the file came from, once the level has gone

    it({
      name: 'refuses a source folder the crate does not hold, naming it',
      fn: async () => {
        const fixture = await makeFixture();
        let refused: unknown;
        try {
          await readSourceFiles({
            crateRoot: fixture.root,
            folder: 'native/a_folder_no_round_made',
          },);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(PlacementDataError,);
        expect((refused as Error).message,).toContain('the source folder \'native/a_folder_no_round_made\' is not in this crate',);
      },
    },),
  ],
},);
