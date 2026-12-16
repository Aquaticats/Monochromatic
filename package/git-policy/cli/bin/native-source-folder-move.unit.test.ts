/**
 The mover, run against a crate of the test's own.

 The fixture is a crate under a folder the test makes (`mkdtempDisposable`): its own `src/`, its own
 `layout-allow-list/folder-rule.txt`, its own `doc/planning`-shaped data file and its own target tree's page. No test
 touches `package/git-policy/cli/src/`.

 `git` is a stand-in the fixture writes: it records the words it was given and answers `rev-parse` with a made-up hash.
 The stand-in says nothing about a real repository (a stand-in written for this file holds no claim about Git), and what
 proves the commit's shape is the recorded words, whose pathspecs a control reads.

 Every test makes its own fixture, which goes with it, so two tests never share one folder (`AGENTS.md`, rule `THR`).
 */
import { spawnSync, } from 'node:child_process';
import { existsSync, } from 'node:fs';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  readdir,
  readlink,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { FilePlacement, } from './native-source-folder-placement.ts';
import {
  type AddedAllowLine,
  type MoveReport,
  SourceFolderMoveRefusalError,
  dependencyOrder,
  includeRewritesOf,
  moveSourceFolder,
  pathAttributeRewritesOf,
  readPlacement,
  rewriteText,
  spellingsThatDisagree,
} from './native-source-folder-move.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

/**
 The hash the fixture's stand-in `git` answers to `rev-parse HEAD`, which no repository holds.
 */
const STAND_IN_HASH = '0123456789abcdef0123456789abcdef01234567';

/**
 The folder holding the Node this test runs under, which the fixture's stand-in `git` starts through its `env node` line.

 A search path of `/usr/bin:/bin` alone found this image's own Node and none at all on a rented machine, where the pinned
 release stands under `/home/ubuntu/git-policy-cli-rented/node` and every other program the toolchain carries stands under
 `/home/ubuntu/.cargo/bin`: measured on 2026-12-10, a move there read `git rev-parse HEAD exited 127: env: 'node': No such
 file or directory`, and the mover's own formatter was not found either. The fixture's search path is therefore the
 stand-in's folder, this folder, and the path this test runs with, so the toolchain a move formats through is the one the
 test itself runs under.
 */
const NODE_DIRECTORY: string = dirname(process.execPath,);

/**
 The planning-shaped data one fixture writes: a one-target folder, a folder whose files go to two targets, and no
 decided rows.
 */
const FIXTURE_DATA = {
  after_the_reformat: {
    placements: {
      first_module: ['cli', 'target_folder', 'first_module',],
      second_module: ['cli', 'target_folder', 'second_module',],
      alpha: ['cli', 'target_one', 'alpha',],
      beta: ['cli', 'target_two', 'beta',],
      gamma: ['cli', 'target_two', 'the_gamma',],
      alpha_arm: ['cli', 'target_one', 'alpha_arm',],
      standing_module: ['cli', 'target_two', 'standing_module',],
      a_module_of_a_folded_crate: ['a_folded_crate', 'a_folded_folder', 'a_module_of_a_folded_crate',],
      other: ['cli', 'the_notes', 'other',],
      sorts_after: ['cli', 'the_notes', 'sorts_after',],
      grouped_module: ['cli', 'a_group_folder', 'grouped_module',],
      alpha_summary: ['cli', 'target_one', 'alpha_summary',],
      alpha_entry: ['cli', 'target_one', 'alpha_entry',],
      gamma_entry: ['cli', 'target_two', 'gamma_entry',],
      beta_summary: ['cli', 'a_group_folder', 'beta_summary',],
      gamma_summary: ['cli', 'target_two', 'gamma_summary',],
      grouped_file: ['cli', 'target_one', 'grouped_file',],
      lifted_module: ['a_lifted_crate', 'a_lifted_folder', 'lifted_module',],
      folded_module: ['a_folded_crate', 'a_folded_folder', 'folded_module',],
    },
    folder_placement: {
      'native/source_folder': [{ target: 'cli/target_folder', files: 2, },],
      'native/group_source': [{ target: 'cli/target_one', files: 2, },],
    },
    new_target_folders: {
      'cli/target_folder': 'The fixture folder\'s job sentence.',
    },
    rows_whose_file_is_gone: [],
  },
};

/**
 The target tree's page one fixture writes, whose one-target block lists its files in an order the code contradicts.
 */
const FIXTURE_TARGET_TREE = `# Target tree of the fixture

\`\`\`text
package/fixture/src/
  target_folder/
    mod.rs  (index: top doc lists the files below in this order, then one \`mod\` line each)
    (new folder of this round: The fixture folder's job sentence.)
    first_module.rs  <- src/native/source_folder/first_module.rs
      The first module of the fixture.
    second_module.rs  <- src/native/source_folder/second_module.rs
      The second module of the fixture.
\`\`\`
`;

/**
 The group file one fixture writes: an entry of one folder for each target the cases already use, the group the whole-path
 cases place into, and the shelves a folded library's folder and a lifted library's folders stand under.

 A shelf named for the one folder it holds is an entry, so a target the data sends a file to before this round keeps its
 own name under `src/`; only the group, the folded shelf and the lifted library's folder add a level.
 */
const FIXTURE_GROUP = {
  shelves: {
    target_folder: { kind: 'entry', purpose: "The fixture's entry of one folder, which a target folder needs.", children: ['target_folder',], },
    target_one: { kind: 'entry', purpose: "The fixture's first entry of one folder.", children: ['target_one',], },
    target_two: { kind: 'entry', purpose: "The fixture's second entry of one folder.", children: ['target_two',], },
    the_notes: { kind: 'entry', purpose: "The fixture's entry of the folder whose two files a move rewrites.", children: ['the_notes',], },
    a_group_of_two_folders: { kind: 'group', purpose: "The fixture's group of two folders.", children: ['a_group_folder', 'another_group_folder',], },
    a_folded_shelf: { kind: 'group', purpose: "The fixture's shelf that holds a folded library's folder.", children: ['a_folded_folder',], },
  },
  target_folders: {
    'cli/target_folder': { crate: 'cli', folder: 'target_folder', stands_under: 'target_folder', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The fixture folder the one-target cases move into.', },
    'cli/target_one': { crate: 'cli', folder: 'target_one', stands_under: 'target_one', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The first target folder of the fixture\'s split folder.', },
    'cli/target_two': { crate: 'cli', folder: 'target_two', stands_under: 'target_two', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The second target folder of the fixture\'s split folder.', },
    'cli/the_notes': { crate: 'cli', folder: 'the_notes', stands_under: 'the_notes', why: 'The fixture keeps this folder as an entry of one folder.', },
    'cli/a_group_folder': { crate: 'cli', folder: 'a_group_folder', stands_under: 'a_group_of_two_folders', why: 'The fixture puts this folder in its group of two folders.', },
    'cli/another_group_folder': { crate: 'cli', folder: 'another_group_folder', stands_under: 'a_group_of_two_folders', why: 'The fixture puts the second folder of its group beside the first.', },
    'a_lifted_crate/a_lifted_folder': { crate: 'a_lifted_crate', folder: 'a_lifted_folder', stands_under: 'a_lifted_crate', why: "The lifted library's folders stand under its own spelled folder.", },
    'a_folded_crate/a_folded_folder': { crate: 'a_folded_crate', folder: 'a_folded_folder', stands_under: 'a_folded_shelf', why: "A folded library's folder stands under the group the owner's map gives it.", },
  },
  libraries: {
    a_lifted_crate: { spelled_as: 'a_lifted_crate', stands: 'lifted', holds_target_folders: true, why: 'The fixture lifts this crate later.', },
    a_folded_crate: { spelled_as: 'a_folded_crate', stands: 'folded into the program', holds_target_folders: true, why: 'The fixture folds this crate into the program.', },
  },
};

/**
 The split folder's own index, which no one target folder can hold whole.

 It writes its `What:`/`Why:` paragraph, the marker and its list, a fence, two `mod` lines, one of them declared by a
 `#[path]` of its own with a doc and an attribute above it, and a `pub use` item with an alias that names an item the
 module carries under another name.
 */
const SPLIT_FOLDER_INDEX = [
  '//! What:',
  '//!  The fixture\'s folder whose files go to two target folders.',
  '//! Why:',
  '//!  A folder no one target folder holds, so its index is split in two.',
  '//!',
  '//! Files in this folder,',
  '//! each using only files listed before it:',
  '//!',
  '//! - `beta.rs`:',
  '//!   the beta module, which goes to the second target.',
  '//! - `gamma.rs`:',
  '//!   the gamma module, which takes another name in its target folder.',
  '//! - `alpha.rs`:',
  '//!   the alpha module, which goes to the first target.',
  '//! - `alpha_arm.rs`:',
  '//!   the arm the index declares by a path of its own.',
  '//!',
  '//! In TS you\'d write (pseudocode):',
  '//! ```ts',
  '//! // import { alpha } from \'./split_folder/index.ts\'',
  '//! ```',
  'pub mod beta;',
  'pub mod gamma;',
  '',
  '/// The arm the fixture\'s index declares by a path of its own, which keeps the name its declaration gives.',
  '#[cfg(test)]',
  '#[path = "alpha_arm.rs"]',
  'pub(crate) mod extra_alpha;',
  '',
  'pub mod alpha;',
  '',
  'pub use alpha::alpha;',
  '',
  'pub use gamma::the_window as the_split_window;',
  '',
].join('\n',);

/**
 One fixture crate and the paths a move of one of its folders reads.

 @returns the fixture's root, the paths and environment a move needs, and its libraries file

 @example
 ```ts
 const fixture = await makeFixture();
 ```
 */
async function makeFixture({ items, }: {
  /**
   The single-item rows the data carries, keyed `<module>::<item>`, which a case reads as the mover reads them.
   */
  readonly items?: Readonly<Record<string, string>>;
} = {},): Promise<{
  readonly root: string;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly liftsPath: string;
  readonly groupPath: string;
  readonly targetTreePath: string;
  readonly gitLog: string;
  readonly gitEnvironment: NodeJS.ProcessEnv;
}> {
  const folder = await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    'native-source-folder-move-',
  ),);
  const root: string = folder.path;
  const dataPath: string = join(
    root,
    'data.json',
  );
  await writeFile(
    dataPath,
    `${JSON.stringify(items === undefined ? FIXTURE_DATA : { ...FIXTURE_DATA, items, }, null, 2,)}
`,
  );
  const targetTreePath: string = join(
    root,
    'target-tree.md',
  );
  await writeFile(
    targetTreePath,
    FIXTURE_TARGET_TREE,
  );
  const decidedPath: string = join(
    root,
    'decided',
  );
  await mkdir(decidedPath,);
  /**
   The crate's manifest and the libraries file, which the program crate's name, the source root and the edition are read
   from: no control may pass because the tool typed either name.
   */
  await writeFile(
    join(
      root,
      'Cargo.toml',
    ),
    `[package]
name = "fixture"
version = "0.0.0"
edition = "2024"

[lib]
path = "src/native/lib.rs"

[[bin]]
name = "fixture"
path = "src/native/main.rs"
`,
  );
  const liftsPath: string = join(
    root,
    'lifts.json',
  );
  await writeFile(
    liftsPath,
    `${JSON.stringify({
      'lifted, in the order of the lifts': ['a_lifted_crate',],
      'folded into the program': ['a_folded_crate',],
    }, null, 2,)}\n`,
  );
  /**
   The group file, which names the shelf each target folder stands under.
   */
  const groupPath: string = join(
    root,
    'the-group-of-each-target-folder.json',
  );
  await writeFile(
    groupPath,
    `${JSON.stringify(FIXTURE_GROUP, null, 2,)}\n`,
  );
  /**
   The decided rows of the source root itself, which place its two crate-root files at the crate's own root.
   */
  await writeFile(
    join(
      decidedPath,
      'native.json',
    ),
    `${JSON.stringify({
      'native/lib.rs': { crate: 'cli', folder: '', file: 'lib', why: 'The plan keeps the crate root module at the top of src/.', },
      'native/main.rs': { crate: 'cli', folder: '', file: 'main', why: 'The plan keeps the entry file at the top of src/.', },
    }, null, 2,)}\n`,
  );
  /**
   The `src/` tree: the one-target folder with its sidecars and its link, the folder that reads it, the folder that uses
   testing, and the folder whose files go to two targets.
   */
  await mkdir(
    join(
      root,
      'src',
      'native',
      'source_folder',
      'uses',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'testing',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'reader_folder',
      'uses',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'split_folder',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'source_guard',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'lib.rs',
    ),
    [
      '//! The fixture\'s crate root, whose `source_folder` folder one row places.',
      '/// What one folder of the fixture does.',
      'pub mod source_folder;',
      '',
      '/// The fixture\'s folder whose files go into a group, into a lifted library and into a folded one.',
      'pub mod grouped_source;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'main.rs',
    ),
    '//! The fixture\'s entry file, which the level take moves beside its crate root.\nfn main() {}\n',
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'grouped_source',
    ),
    { recursive: true, },
  );
  for (const module of ['grouped_module', 'lifted_module', 'folded_module',]) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
    await writeFile(
      join(
        root,
        'src',
        'native',
        'grouped_source',
        `${module}.rs`,
      ),
      `//! The module ${module}, which one row sends out of the source root.\npub fn ${module}() {}\n`,
    );
  }
  await writeFile(
    join(
      root,
      'src',
      'native',
      'source_folder',
      'mod.rs',
    ),
    [
      '//! What:',
      '//!  The fixture\'s one-target folder.',
      '//! Why:',
      '//!  A folder whose files one row and one folder target place.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `first_module.rs`:',
      '//!   the first module of the fixture.',
      '//! - `second_module.rs`:',
      '//!   the second module of the fixture.',
      '',
      'pub mod first_module;',
      'pub mod second_module;',
      '',
      'pub use first_module::first;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'source_folder',
      'first_module.rs',
    ),
    [
      '//! The first module of the fixture.',
      'use crate::source_folder::second_module::Second;',
      '/// The first function, which hands back the second module\'s value.',
      'pub fn first() -> Option<Second> { None }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'source_folder',
      'first_module_tests.rs',
    ),
    [
      'use crate::source_folder::first_module::first;',
      'use crate::testing::test_support::fixture;',
      '#[test]',
      'fn a_control() { let _ = (first, fixture); }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'source_folder',
      'second_module.rs',
    ),
    [
      '//! The second module of the fixture.',
      '/// The second module\'s own value.',
      'pub struct Second;',
      '#[cfg(test)]',
      '#[path = "odd_guest_tests.rs"]',
      'mod guest_tests;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'source_folder',
      'odd_guest_tests.rs',
    ),
    '// The sidecar whose name is not its subject\'s prefix.\n',
  );
  await symlink(
    join(
      '..',
      '..',
      'testing',
    ),
    join(
      root,
      'src',
      'native',
      'source_folder',
      'uses',
      'testing',
    ),
    'dir',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'testing',
      'test_support.rs',
    ),
    '/// A test support helper the moved folder uses.\npub fn fixture() {}\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'reader_folder',
      'reader.rs',
    ),
    [
      '//! The folder that reads the moved one.',
      'use crate::source_folder::first_module::first;',
      '/// Reads the moved folder\'s first function.',
      'pub fn read() { first(); }',
      '',
    ].join('\n',),
  );
  await symlink(
    join(
      '..',
      '..',
      'source_folder',
    ),
    join(
      root,
      'src',
      'native',
      'reader_folder',
      'uses',
      'source_folder',
    ),
    'dir',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'reader_folder',
      'reader_three.rs',
    ),
    [
      '//! The folder that names the moved folder\'s own items in a brace group, and one item it re-exports.',
      'use crate::source_folder::{',
      '    first_module::first,',
      '    second_module::Second,',
      '};',
      'use crate::source_folder::first as the_first;',
      '/// Reads both items of the moved folder through its own name.',
      'pub fn read_three() { first(); let _ = Second; }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'reader_folder',
      'reader_two.rs',
    ),
    [
      '//! The folder that reads both modules of the folder that goes to two targets.',
      'use crate::split_folder::alpha::alpha;',
      'use crate::split_folder::beta::Beta;',
      '/// Reads both modules of the split folder.',
      'pub fn read_two() { alpha(); let _ = Beta; }',
      '',
    ].join('\n',),
  );
  /**
   The reader that names an item the split folder's own index re-exports, which only a folder's index can carry.
   */
  await writeFile(
    join(
      root,
      'src',
      'native',
      'reader_folder',
      'reader_four.rs',
    ),
    [
      '//! The folder that names an item through the split folder\'s re-exports.',
      'use crate::split_folder::the_split_window;',
      '/// Reads the window the split folder\'s index re-exports.',
      'pub fn read_four() { let _ = the_split_window; }',
      '',
    ].join('\n',),
  );
  await symlink(
    join(
      '..',
      '..',
      'split_folder',
    ),
    join(
      root,
      'src',
      'native',
      'reader_folder',
      'uses',
      'split_folder',
    ),
    'dir',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'split_folder',
      'alpha.rs',
    ),
    [
      '//! The alpha module, which goes to the first target.',
      'use crate::reader_folder::reader_two::read_two;',
      'use crate::split_folder::beta::Beta;',
      '/// Uses a sibling of its own folder, which the move sends to another target.',
      'pub fn alpha() { let _ = (read_two, super::beta::Beta); }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'split_folder',
      'beta.rs',
    ),
    [
      '//! The beta module, which goes to the second target.',
      '/// The beta value.',
      'pub struct Beta;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'split_folder',
      'gamma.rs',
    ),
    [
      '//! The gamma module, which takes another name in its target folder.',
      '/// The gamma value.',
      'pub struct Gamma;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'split_folder',
      'alpha_arm.rs',
    ),
    [
      '//! The arm the split folder\'s index declares by a path of its own.',
      '/// The arm\'s own value.',
      'pub fn the_arm() {}',
      '',
    ].join('\n',),
  );
  /**
   The split folder's own index: one old index whose body declares a module by a `#[path]` of its own, carries a
   `pub use` item with an alias, and lists its files in an order the move carries as it stands.
   */
  await writeFile(
    join(
      root,
      'src',
      'native',
      'split_folder',
      'mod.rs',
    ),
    SPLIT_FOLDER_INDEX,
  );
  /**
   The page a move appends the top doc of every index it replaces to, which stands beside the crate's documents.
   */
  await mkdir(
    join(
      root,
      'doc',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'doc',
      'the-top-docs-of-the-folder-indexes-the-move-replaced.md',
    ),
    '# The top docs of the folder indexes the move replaced\n\n## The paragraphs\n',
  );
  /**
   The folder whose rewrite puts two use items out of order: `the_notes` sorts after `testing`, and `notes_folder` sorts
   before it, so the file's two uses stand in the order the old name gave and in no order rustfmt keeps after the move.
   */
  await mkdir(
    join(
      root,
      'src',
      'native',
      'notes_folder',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'notes_folder',
      'other.rs',
    ),
    '/// The other value the notes folder\'s second file uses.\npub struct Other;\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'notes_folder',
      'sorts_after.rs',
    ),
    [
      '//! The file whose two use items the move\'s rewrite reorders.',
      'use crate::notes_folder::other::Other;',
      'use crate::testing::test_support::fixture;',
      '/// Uses both, so neither use is dropped as unused.',
      'pub fn sorts() { let _ = (Other, fixture); }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'source_guard',
      'items_nameable_from_outside_release.txt',
    ),
    '# The fixture\'s published names.\nsource_folder::first_module fn first\n',
  );
  /**
   The group folder a `names-group` line and a `summary-missing` line name, with a module file of its own and one child
   folder, which is what makes a folder a group.
   */
  await mkdir(
    join(
      root,
      'src',
      'native',
      'the_group',
      'a_child',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'the_group',
      'mod.rs',
    ),
    [
      '//! The fixture\'s group folder, which a folder names.',
      'pub mod a_module;',
      'pub mod a_child;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'the_group',
      'a_module.rs',
    ),
    '//! The module the group folder holds, which a folder names through the group.\npub struct Named;\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'the_group',
      'a_child',
      'mod.rs',
    ),
    '//! The child folder of the fixture\'s group folder.\npub mod reader;\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'the_group',
      'a_child',
      'reader.rs',
    ),
    '//! The child of the group folder, which a summary test makes use two target folders.\n',
  );
  /**
   The folder a `summary-missing` line names, whose files go to three target folders: one outside every group, one
   inside the fixture's group, and one no summary use reaches.
   */
  await mkdir(
    join(
      root,
      'src',
      'native',
      'summary_source',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'summary_source',
      'alpha_summary.rs',
    ),
    '//! The summary folder\'s first module, which goes to the first target folder.\npub fn alpha_summary() {}\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'summary_source',
      'beta_summary.rs',
    ),
    '//! The summary folder\'s second module, which goes to a folder inside the fixture\'s group.\npub fn beta_summary() {}\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'summary_source',
      'gamma_summary.rs',
    ),
    '//! The summary folder\'s third module, which goes to the second target folder and which no summary use reaches.\npub fn gamma_summary() {}\n',
  );
  /**
   The folder a summary links with entry targets only, whose two files go to two folders outside every group.
   */
  await mkdir(
    join(
      root,
      'src',
      'native',
      'summary_entries',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'summary_entries',
      'alpha_entry.rs',
    ),
    '//! The entry folder\'s first module, which goes to the first target folder.\npub fn alpha_entry() {}\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'summary_entries',
      'gamma_entry.rs',
    ),
    '//! The entry folder\'s second module, which goes to the second target folder and which no summary use reaches.\npub fn gamma_entry() {}\n',
  );
  /**
   The folder a `group-file` line names, which is the fixture's group of one file and an index.
   */
  await mkdir(
    join(
      root,
      'src',
      'native',
      'group_source',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'group_source',
      'mod.rs',
    ),
    [
      '//! The fixture\'s folder whose only file leaves it.\n',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `grouped_file.rs`:',
      '//!   the file the group holds and the move takes out.',
      '',
      'pub mod grouped_file;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'group_source',
      'grouped_file.rs',
    ),
    '//! The file the fixture\'s group folder holds and the move takes out.\npub fn grouped_file() {}\n',
  );
  await mkdir(
    join(
      root,
      'layout-allow-list',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'layout-allow-list',
      'folder-rule.txt',
    ),
    [
      '# The fixture\'s allow list.',
      'link src/native/source_folder/uses/testing not-a-source-folder',
      'uses src/native/reader_folder -> src/native/split_folder',
      'uses src/native/split_folder -> src/native/reader_folder',
      'missing-link src/native/reader_folder -> src/native/split_folder',
      'missing-link src/native/split_folder -> src/native/reader_folder',
      '',
    ].join('\n',),
  );
  await mkdir(
    join(
      root,
      'bin',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'bin',
      'fixture_paths.ts',
    ),
    [
      'export const filter: string = \'source_folder::first_module::a_control\';',
      'export const path: string = \'src/native/source_folder/first_module.rs\';',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'README.md',
    ),
    'The fixture lists the folder in `src/native/source_folder/` for a reader.\n',
  );
  await writeFile(
    join(
      root,
      'SPEC.md',
    ),
    '  in `src/native/source_folder/`,\n',
  );
  const gitLog: string = join(
    root,
    'git.jsonl',
  );
  const standInFolder: string = join(
    root,
    'stand-in',
  );
  await mkdir(standInFolder,);
  const standIn: string = join(
    standInFolder,
    'git',
  );
  await writeFile(
    standIn,
    [
      '#!/usr/bin/env node',
      'const fs = require(\'node:fs\');',
      'const log = process.env.FIXTURE_GIT_LOG;',
      String.raw`fs.appendFileSync(log, JSON.stringify({ args: process.argv.slice(2) }) + '\n');`,
      String.raw`if (process.argv[2] === 'rev-parse') process.stdout.write('0123456789abcdef0123456789abcdef01234567\n');`,
      'if (process.argv[2] === \'status\') { const words = process.argv.slice(2).join(\' \'); const variable = words.includes(\'layout-allow-list/file-rule.txt\') ? \'FIXTURE_GIT_TREE_STATUS\' : \'FIXTURE_GIT_STATUS\'; if (process.env[variable]) process.stdout.write(process.env[variable]); }',
      'if (process.argv[2] === \'ls-tree\') process.stdout.write(process.env.FIXTURE_GIT_LS_TREE ?? \'\');',
      'process.exit(0);',
      '',
    ].join('\n',),
  );
  await chmod(
    standIn,
    0o755,
  );
  return {
    root,
    dataPath,
    decidedPath,
    liftsPath,
    groupPath,
    targetTreePath,
    gitLog,
    gitEnvironment: {
      PATH: `${standInFolder}:${NODE_DIRECTORY}:${process.env.PATH ?? ''}`,
      FIXTURE_GIT_LOG: gitLog,
    },
  };
}

/**
 What the fixture's stand-in `git` was given, one record per call.

 @param log - the file the stand-in appended its records to

 @returns each call's words, in the order the calls were made

 @example
 ```ts
 const calls = await gitCalls({ log: fixture.gitLog });
 ```
 */
async function gitCalls({ log, }: {
  readonly log: string;
},): Promise<readonly (readonly string[])[]> {
  /**
   The stand-in's records, or the empty text when no call wrote them.
   */
  const text: string = await theLogsText({ path: log, },);
  return text.split('\n',).filter(function isRecord(line): boolean {
    return line !== '';
  },).map(function parse(line): readonly string[] {
    return (JSON.parse(line,) as { readonly args: readonly string[]; }).args;
  },);
}

/**
 One stand-in log's whole text, or the empty text when the stand-in wrote no log.

 @param path - the log the stand-in appended its records to

 @returns the log's text, which a move that called the stand-in never leaves empty

 @example
 ```ts
 await theLogsText({ path: fixture.gitLog });
 ```
 */
async function theLogsText({ path, }: {
  readonly path: string;
},): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    if (((typeof error) === 'object') && (error !== null) && ('code' in error) && (error.code === 'ENOENT'))
      return '';
    throw error;
  }
}

/**
 One text with the run of newlines it ends with taken off, and nothing else.

 @param text - the text whose end is read

 @returns the text without the newlines that end it

 @example
 ```ts
 withoutTrailingNewlines({ text: 'a\n\n' }); // 'a'
 ```
 */
function withoutTrailingNewlines({ text, }: {
  readonly text: string;
},): string {
  /**
   The text's lines, of which the empty ones after its last word are the newlines that end it.
   */
  const lines: readonly string[] = text.split('\n',);
  /**
   The last line that holds anything, which is the one the text ends with.
   */
  const lastLineWithText: number = lines.findLastIndex(function holdsText(line): boolean {
    return line !== '';
  },);
  return lines.slice(
    0,
    lastLineWithText + 1,
  ).join('\n',);
}

/**
 One text with every run of whitespace between its words read as one space, and no space at either end.

 @param text - the text whose words are read

 @returns its words, one space apart

 @example
 ```ts
 singleSpaced({ text: 'The  shelf\npurpose' }); // 'The shelf purpose'
 ```
 */
function singleSpaced({ text, }: {
  readonly text: string;
},): string {
  /**
   The text with every whitespace character that is not a space read as one.
   */
  const spaced: string = text
    .replaceAll('\n', ' ',)
    .replaceAll('\r', ' ',)
    .replaceAll('\t', ' ',);
  return spaced.split(' ',).filter(function isWord(word): boolean {
    return word !== '';
  },).join(' ',);
}

/**
 Every file of one fixture tree with its bytes, keyed by its path relative to the fixture's root.

 A folder the fixture made and a file the move created are both in it, so a control can require the tree a stopped move
 leaves to equal the tree it met, entry for entry.

 @param options - the fixture's root

 @returns each regular file's text, keyed by its own path under the root

 @example
 ```ts
 const before = await treeOf({ root: fixture.root });
 ```
 */
async function treeOf({ root, }: {
  readonly root: string;
},): Promise<ReadonlyMap<string, string>> {
  /**
   Each file's text, keyed by its path under the root, without the stand-in `git` and its log: the log grows with every
   call the move makes, and a tree a control compares must hold the files a move writes and nothing else.
   */
  const files = new Map<string, string>();
  for (const path of await sourceTreeFiles({ root, },)) {
    const name: string = relative(
      root,
      path,
    );
    if ((name === 'git.jsonl') || name.startsWith('stand-in/',)) continue;
    files.set(
      name,
      // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
      await readFile(
        path,
        'utf8',
      ),
    );
  }
  return files;
}

/**
 The options a move of one fixture folder reads.

 @param options - the fixture and the folder to move, with the words a move needs

 @returns the options of `moveSourceFolder`

 @example
 ```ts
 const options = moveOptions({ fixture, sourceFolder: 'native/source_folder' });
 ```
 */
function moveOptions({ fixture, sourceFolder, dryRun = false, message, checkCommand, }: {
  readonly fixture: Awaited<ReturnType<typeof makeFixture>>;
  readonly sourceFolder: string;
  readonly dryRun?: boolean;
  readonly message?: string;
  readonly checkCommand?: string;
},) {
  return {
    crateRoot: fixture.root,
    repositoryRoot: fixture.root,
    sourceFolder,
    dataPath: fixture.dataPath,
    decidedPath: fixture.decidedPath,
    liftsPath: fixture.liftsPath,
    groupPath: fixture.groupPath,
    targetTreeFilesPath: fixture.targetTreePath,
    dryRun,
    ...(message === undefined ? {} : { message, }),
    ...(checkCommand === undefined ? {} : { checkCommand, }),
    gitEnvironment: fixture.gitEnvironment,
  };
}

/**
 A small fixture crate, written from the parts a control's move needs: its source files, the rows that place them, the one
 target a folder's own row names, and the target folders with the sentence each holds.

 The crate's root declares every folder the control names, `git` is the fixture's own stand-in (it answers `rev-parse` with
 a made-up hash and records the words it was given), and the page of the replaced top docs stands so a move that replaces
 an index may keep its `What:`/`Why:` paragraph.
 */
async function makeSmallMoveFixture({
  declarations,
  files,
  placements,
  folderPlacement,
  targetFolders,
}: {
  readonly declarations: readonly string[];
  readonly files: ReadonlyMap<string, string>;
  readonly placements: Readonly<Record<string, readonly [string, string, string]>>;
  readonly folderPlacement: Readonly<Record<string, readonly { readonly target: string; readonly files: number; }[]>>;
  readonly targetFolders: Readonly<Record<string, string>>;
},): Promise<{
  readonly root: string;
  readonly dataPath: string;
  readonly decidedPath: string;
  readonly liftsPath: string;
  readonly groupPath: string;
  readonly targetTreePath: string;
  readonly gitLog: string;
  readonly gitEnvironment: NodeJS.ProcessEnv;
}> {
  const folder = await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    'native-source-folder-move-small-',
  ),);
  const root: string = folder.path;
  const dataPath: string = join(
    root,
    'data.json',
  );
  await writeFile(
    dataPath,
    `${JSON.stringify({
      after_the_reformat: {
        placements,
        folder_placement: folderPlacement,
        new_target_folders: {},
        rows_whose_file_is_gone: [],
      },
    }, null, 2,)}\n`,
  );
  const targetTreePath: string = join(
    root,
    'target-tree.md',
  );
  await writeFile(
    targetTreePath,
    '# The small fixture\'s target tree\n',
  );
  const decidedPath: string = join(
    root,
    'decided',
  );
  await mkdir(decidedPath,);
  await writeFile(
    join(
      decidedPath,
      'native.json',
    ),
    `${JSON.stringify({
      'native/lib.rs': { crate: 'cli', folder: '', file: 'lib', why: 'The fixture keeps the crate root module at the top of src/.', },
    }, null, 2,)}\n`,
  );
  await writeFile(
    join(
      root,
      'Cargo.toml',
    ),
    `[package]
name = "fixture"
version = "0.0.0"
edition = "2024"

[lib]
path = "src/native/lib.rs"
`,
  );
  const liftsPath: string = join(
    root,
    'lifts.json',
  );
  await writeFile(
    liftsPath,
    `${JSON.stringify({ 'lifted, in the order of the lifts': [], 'folded into the program': [], }, null, 2,)}\n`,
  );
  const groupPath: string = join(
    root,
    'the-group-of-each-target-folder.json',
  );
  await writeFile(
    groupPath,
    `${JSON.stringify({
      shelves: Object.fromEntries(Object.keys(targetFolders,).map(function shelf(name): [string, object] {
        return [name, {
          kind: 'entry',
          purpose: `The fixture's ${name} folder.`,
          children: [name,],
        },];
      },)),
      target_folders: Object.fromEntries(Object.entries(targetFolders,).map(function row([name, sentence,]): [string, object] {
        return [`cli/${name}`, {
          crate: 'cli',
          folder: name,
          stands_under: name,
          why: 'The fixture keeps this folder as an entry of one folder.',
          what_it_holds: sentence,
        },];
      },)),
      libraries: {},
    }, null, 2,)}\n`,
  );
  for (const [path, text,] of files) {
    const file: string = join(
      root,
      'src',
      'native',
      path,
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
    await mkdir(
      dirname(file,),
      { recursive: true, },
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
    await writeFile(
      file,
      text,
    );
  }
  await writeFile(
    join(
      root,
      'src',
      'native',
      'lib.rs',
    ),
    `${['//! The small fixture\'s crate root.', ...declarations.map(function declared(name): string {
      return `pub mod ${name};`;
    },),].join('\n',)}\n`,
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'source_guard',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'source_guard',
      'items_nameable_from_outside_release.txt',
    ),
    '# The small fixture\'s published names.\n',
  );
  await mkdir(
    join(
      root,
      'layout-allow-list',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'layout-allow-list',
      'folder-rule.txt',
    ),
    '# The small fixture\'s allow list.\n',
  );
  await mkdir(
    join(
      root,
      'doc',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'doc',
      'the-top-docs-of-the-folder-indexes-the-move-replaced.md',
    ),
    '# The top docs of the folder indexes the move replaced\n\n## The paragraphs\n',
  );
  const gitLog: string = join(
    root,
    'git.jsonl',
  );
  const standInFolder: string = join(
    root,
    'stand-in',
  );
  await mkdir(standInFolder,);
  const standIn: string = join(
    standInFolder,
    'git',
  );
  await writeFile(
    standIn,
    [
      '#!/usr/bin/env node',
      'const fs = require(\'node:fs\');',
      'const log = process.env.FIXTURE_GIT_LOG;',
      String.raw`fs.appendFileSync(log, JSON.stringify({ args: process.argv.slice(2) }) + '\n');`,
      String.raw`if (process.argv[2] === 'rev-parse') process.stdout.write('0123456789abcdef0123456789abcdef01234567\n');`,
      'if (process.argv[2] === \'status\') { if (process.env.FIXTURE_GIT_STATUS) process.stdout.write(process.env.FIXTURE_GIT_STATUS); }',
      'if (process.argv[2] === \'ls-tree\') process.stdout.write(process.env.FIXTURE_GIT_LS_TREE ?? \'\');',
      'process.exit(0);',
      '',
    ].join('\n',),
  );
  await chmod(
    standIn,
    0o755,
  );
  return {
    root,
    dataPath,
    decidedPath,
    liftsPath,
    groupPath,
    targetTreePath,
    gitLog,
    gitEnvironment: {
      PATH: `${standInFolder}:${NODE_DIRECTORY}:${process.env.PATH ?? ''}`,
      FIXTURE_GIT_LOG: gitLog,
    },
  };
}

/**
 The small fixture whose nested folder re-exports an item, and whose outer folder's own index re-exports two names.

 A user's path into the nested folder is `crate::health::doctor_zfs_route::Check`, and the name `Check` is re-exported by
 the nested folder's own index rather than by the folder the move was handed: a rewrite keyed by the outer folder's name
 alone reaches no such path. The outer folder's own index re-exports two names the doctor report's file names in one brace
 group, which writes the folder's path and no module of it.
 */
const NESTED_REEXPORT_FIXTURE = {
  declarations: ['health',],
  placements: {
    health_summary: ['cli', 'the_doctor_report', 'health_summary',],
    the_doctor_report_lines: ['cli', 'the_doctor_report', 'the_doctor_report_lines',],
    check: ['cli', 'the_zfs_route', 'check',],
  },
  folderPlacement: {
    'native/health': [{ target: 'cli/the_doctor_report', files: 3, },],
    'native/health/doctor_zfs_route': [{ target: 'cli/the_zfs_route', files: 2, },],
  },
  targetFolders: {
    the_doctor_report: 'The small fixture\'s folder the moved folder\'s own files land in.',
    the_zfs_route: 'The small fixture\'s folder the moved folder\'s nested folder lands in.',
  },
  files: new Map([
    ['health/mod.rs', [
      '//! The small fixture\'s folder whose nested folder re-exports an item.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `health_summary.rs`:',
      '//!   the summary the doctor report prints.',
      '//! - `the_doctor_report_lines.rs`:',
      '//!   the lines the report prints.',
      '',
      'pub mod health_summary;',
      'pub mod the_doctor_report_lines;',
      'pub mod doctor_zfs_route;',
      '',
      'pub use health_summary::Sentences;',
      '',
      'pub use the_doctor_report_lines::Lines;',
      '',
    ].join('\n',),],
    ['health/health_summary.rs', [
      '//! The summary, which names the item the nested folder re-exports.',
      'use crate::health::doctor_zfs_route::Check;',
      '/// The summary line one check prints.',
      'pub fn summary() -> Option<Check> { None }',
      '/// The type the outer folder\'s own index re-exports.',
      'pub struct Sentences;',
      '',
    ].join('\n',),],
    ['health/the_doctor_report_lines.rs', [
      '//! The report\'s lines, which name the names the nested folder\'s index re-exports in one brace group.',
      'use crate::health::doctor_zfs_route::{Check, Sentences};',
      '/// Counts the lines, naming both names the index re-exports.',
      'pub fn count() { let _ = (Check, Sentences); }',
      '/// The type the outer folder\'s own index re-exports, which its file declares.',
      'pub struct Sentences;',
      '',
    ].join('\n',),],
    ['health/doctor_zfs_route/mod.rs', [
      '//! The small fixture\'s nested folder, whose index re-exports the item a user names.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `check.rs`:',
      '//!   the check the route runs.',
      '',
      'pub mod check;',
      '',
      'pub use check::Check;',
      '',
    ].join('\n',),],
    ['health/doctor_zfs_route/check.rs', '//! The check the route runs.\npub struct Check;\n',],
  ],),
} as const;

/**
 The small fixture whose moved file declares a sibling by a spelled `#[path]`, and takes another name where it lands.

 The value spells the way from the folder the declaring file stood in before the move, and the sibling it names stands in
 another folder of the crate, which an earlier move placed.
 */
const SPELLED_PATH_FIXTURE = {
  declarations: ['directory_a', 'the_owner',],
  placements: {
    the_record: ['cli', 'the_owner', 'the_record',],
    the_owner_index: ['cli', 'the_owner', 'mod',],
  },
  folderPlacement: {
    'native/directory_a': [{ target: 'cli/the_owner', files: 1, },],
  },
  targetFolders: {
    the_owner: 'The small fixture\'s folder the spelled `#[path]` lands in.',
  },
  files: new Map([
    ['directory_a/mod.rs', [
      '//! The small fixture\'s folder whose file declares a sibling by a spelled `#[path]`.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `the_record.rs`:',
      '//!   the record, whose controls stand in the folder the earlier move wrote.',
      '',
      'pub mod the_record;',
      '',
    ].join('\n',),],
    ['directory_a/the_record.rs', [
      '//! The record, whose controls a spelled `#[path]` mounts.',
      '/// The held record\'s controls, which stand in the folder an earlier move wrote.',
      '#[cfg(test)]',
      '#[path = "../directory_b/held_record_tests.rs"]',
      'mod held_record_tests;',
      '/// The record\'s one value.',
      'pub struct Record;',
      '',
    ].join('\n',),],
    ['the_owner/mod.rs', [
      '//! The folder an earlier move wrote, which holds the sibling the spelled `#[path]` names.',
      'pub mod held_record_tests;',
      '',
    ].join('\n',),],
    ['the_owner/held_record_tests.rs', '//! The held record\'s controls.\n',],
  ],),
} as const;

/**
 The small fixture whose moved module takes another name where it lands beside a sibling whose name begins its own.

 `alpha` becomes `the_alpha`, and `alpha_extra` keeps its name in the same target folder: a rewrite of `super::alpha` that
 ignores the end of a name reaches `super::alpha_extra` and leaves a path no module answers.
 */
const ALPHA_AND_ALPHA_EXTRA_FIXTURE = {
  declarations: ['alpha_folder',],
  placements: {
    alpha: ['cli', 'the_alpha', 'the_alpha',],
    alpha_extra: ['cli', 'the_alpha', 'alpha_extra',],
    reader: ['cli', 'the_alpha', 'reader',],
  },
  folderPlacement: {
    'native/alpha_folder': [{ target: 'cli/the_alpha', files: 3, },],
  },
  targetFolders: {
    the_alpha: 'The small fixture\'s folder the renamed module lands in.',
  },
  files: new Map([
    ['alpha_folder/mod.rs', [
      '//! The small fixture\'s folder whose module takes another name where it lands.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `alpha.rs`:',
      '//!   the module that takes another name.',
      '//! - `alpha_extra.rs`:',
      '//!   the sibling whose name begins the first one\'s.',
      '//! - `reader.rs`:',
      '//!   the file that names both siblings.',
      '',
      'pub mod alpha;',
      'pub mod alpha_extra;',
      'pub mod reader;',
      '',
    ].join('\n',),],
    ['alpha_folder/alpha.rs', '//! The module that takes another name.\npub struct Alpha;\n',],
    ['alpha_folder/alpha_extra.rs', '//! The sibling whose name begins the first one\'s.\npub struct Extra;\n',],
    ['alpha_folder/reader.rs', [
      '//! The file that names both siblings.',
      'use super::alpha::Alpha;',
      'use super::alpha_extra::Extra;',
      '/// Names both siblings.',
      'pub fn read() { let _ = (Alpha, Extra); }',
      '',
    ].join('\n',),],
  ],),
} as const;

/**
 One source file of the fixture with one `use` statement inserted after its top doc.

 @param options - the fixture, the file's path under `src/native` and the path the statement names

 @returns nothing, after the file is written

 @example
 ```ts
 await addUseTo({ fixture, file: 'split_folder/alpha.rs', use: 'crate::the_group::a_module::Named' });
 ```
 */
async function addUseTo({ fixture, file, use, }: {
  readonly fixture: Awaited<ReturnType<typeof makeFixture>>;
  readonly file: string;
  readonly use: string;
},): Promise<void> {
  /**
   The file's path.
   */
  const path: string = join(
    fixture.root,
    'src',
    'native',
    file,
  );
  const lines: string[] = (await readFile(
    path,
    'utf8',
  )).split('\n',);
  lines.splice(
    1,
    0,
    `use ${use};`,
  );
  await writeFile(
    path,
    lines.join('\n',),
  );
}

/**
 Two source folders whose files one target folder holds, the second's module using the first's, so the index the second
 folder's move writes has to join the index the first folder's move left, in the dependency order the top-doc rule reads.

 The fixture's own placement data is replaced, so the two folders are the only files the moves place.

 @param fixture - the fixture whose data and source tree are written

 @param secondIndexNamesNothingPlaced - whether the second folder's index declares a module nothing places

 @returns nothing, after the data and the two folders stand

 @example
 ```ts
 await twoFoldersSharingOneTarget({ fixture, secondIndexNamesNothingPlaced: false });
 ```
 */
async function twoFoldersSharingOneTarget({ fixture, secondIndexNamesNothingPlaced = false, standingIndex = false, }: {
  readonly fixture: Awaited<ReturnType<typeof makeFixture>>;
  readonly secondIndexNamesNothingPlaced?: boolean;
  readonly standingIndex?: boolean;
},): Promise<void> {
  await writeFile(
    fixture.dataPath,
    `${JSON.stringify({
      after_the_reformat: {
        placements: {
          first_source_module: ['cli', 'target_folder', 'first_source_module',],
          second_source_module: ['cli', 'target_folder', 'second_source_module',],
        },
        folder_placement: {
          'native/first_source': [{ target: 'cli/target_folder', files: 1, },],
          'native/second_source': [{ target: 'cli/target_folder', files: 1, },],
        },
        new_target_folders: {},
        rows_whose_file_is_gone: [],
      },
    }, null, 2,)  }\n`,
  );
  for (const [folder, module,] of [['first_source', 'first_source_module',], ['second_source', 'second_source_module',],] as const) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
    await mkdir(
      join(
        fixture.root,
        'src',
        'native',
        folder,
      ),
      { recursive: true, },
    );
    // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
    await writeFile(
      join(
        fixture.root,
        'src',
        'native',
        folder,
        'mod.rs',
      ),
      [
        '//! What:',
        `//!  The ${folder} folder of the fixture.`,
        '//! Why:',
        '//!  A folder whose one file shares its target folder with another folder.',
        '//!',
        '//! Files in this folder,',
        '//! each using only files listed before it:',
        '//!',
        `//! - \`${module}.rs\`:`,
        `//!   the ${folder} folder's one module.`,
        '',
        `pub mod ${module};`,
        '',
        ...secondIndexNamesNothingPlaced && (folder === 'second_source')
          ? ['pub mod a_module_nothing_places;', '']
          : [],
      ].join('\n',),
    );
  }
  await writeFile(
    join(
      fixture.root,
      'src',
      'native',
      'first_source',
      'first_source_module.rs',
    ),
    '//! The first source folder\'s one module.\npub fn first() {}\n',
  );
  if (standingIndex) {
    /**
     The index the target folder already holds before any move, with its own top doc, list and `mod` line.
     */
    await mkdir(
      join(
        fixture.root,
        'src',
        'native',
        'target_folder',
      ),
      { recursive: true, },
    );
    await writeFile(
      join(
        fixture.root,
        'src',
        'native',
        'target_folder',
        'standing_module.rs',
      ),
      '//! The module the index standing before any move declares.\npub fn standing() {}\n',
    );
    await writeFile(
      join(
        fixture.root,
        'src',
        'native',
        'target_folder',
        'mod.rs',
      ),
      [
        '//! What:',
        '//!  The target folder an earlier round filled.',
        '//! Why:',
        '//!  A folder that holds an index before any of this fixture\'s moves.',
        '//!',
        '//! Files in this folder,',
        '//! each using only files listed before it:',
        '//!',
        '//! - `standing_module.rs`:',
        '//!   the module the earlier round left here.',
        '',
        'pub mod standing_module;',
        '',
      ].join('\n',),
    );
  }
  await writeFile(
    join(
      fixture.root,
      'src',
      'native',
      'second_source',
      'second_source_module.rs',
    ),
    [
      '//! The second source folder\'s one module, which uses the first folder\'s module.',
      'use crate::first_source::first_source_module::first;',
      '/// Uses the first folder\'s module, so the merged list names it before this one.',
      'pub fn second() { first(); }',
      '',
    ].join('\n',),
  );
}

/**
 Lines appended to the fixture's folder-rule allow list.

 @param options - the fixture and the lines to append

 @returns nothing, after the list is written

 @example
 ```ts
 await appendAllowLines({ fixture, lines: ['names-group src/native/split_folder src/native/the_group'] });
 ```
 */
async function appendAllowLines({ fixture, lines, }: {
  readonly fixture: Awaited<ReturnType<typeof makeFixture>>;
  readonly lines: readonly string[];
},): Promise<void> {
  /**
   The allow list's path.
   */
  const path: string = join(
    fixture.root,
    'layout-allow-list',
    'folder-rule.txt',
  );
  const text: string = await readFile(
    path,
    'utf8',
  );
  await writeFile(
    path,
    `${withoutTrailingNewlines({ text, },)}\n${lines.join('\n',)}\n`,
  );
}


/**
 One source folder whose one file a move sends into one folder of the fixture's group, with its own planning data.

 A move into a shelf takes the source root's own level, so the first call leaves `src/` holding `src/a_group_of_two_folders/`
 and `src/shelf_b/` for the second call.

 @param options - the fixture, the folder's name under the source root, its module's name, the target folder the row names
 and the data's own folder key

 @returns nothing, after the data and the folder stand

 @example
 ```ts
 await aShelfSourceFolder({ fixture, folder: 'shelf_a', module: 'shelf_a_module', target: 'a_group_folder', dataKey: 'native/shelf_a' });
 ```
 */
async function aShelfSourceFolder({ fixture, folder, module, target, dataKey, }: {
  readonly fixture: Awaited<ReturnType<typeof makeFixture>>;
  readonly folder: string;
  readonly module: string;
  readonly target: string;
  readonly dataKey: string;
},): Promise<void> {
  await writeFile(
    fixture.dataPath,
    `${JSON.stringify({
      after_the_reformat: {
        placements: {
          [module]: ['cli', target, module,],
        },
        folder_placement: {
          [dataKey]: [{ target: `cli/${target}`, files: 1, },],
        },
        new_target_folders: {},
        rows_whose_file_is_gone: [],
      },
    }, null, 2,)}\n`,
  );
  const root: string = join(
    fixture.root,
    'src',
    dataKey,
  );
  await mkdir(
    root,
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'mod.rs',
    ),
    [
      '//! What:',
      `//!  The ${folder} folder of the fixture.`,
      '//! Why:',
      '//!  A folder whose one file a move sends into a shelf.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      `//! - \`${module}.rs\`:`,
      '//!   the folder\'s one module.',
      '',
      `pub mod ${module};`,
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      `${module}.rs`,
    ),
    `//! The ${folder} folder's one module, which a move sends into a shelf.\npub fn ${module}() {}\n`,
  );
}



/**
 One source folder of its own module and a nested folder whose two files a move sends into two target folders.

 The data places the parent folder's module in the fixture's one-target folder and the nested folder's two files in the
 fixture's first and second target folders, so a move of the parent carries the nested folder away while a line that names
 the nested folder has to be rewritten.

 @param options - the fixture to write the data and the folder into

 @returns nothing, after the data and the folder stand

 @example
 ```ts
 await aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture });
 ```
 */
async function aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture, }: {
  readonly fixture: Awaited<ReturnType<typeof makeFixture>>;
},): Promise<void> {
  await writeFile(
    fixture.dataPath,
    `${JSON.stringify({
      after_the_reformat: {
        placements: {
          parent_module: ['cli', 'target_folder', 'parent_module',],
          nested_one: ['cli', 'target_one', 'nested_one',],
          nested_two: ['cli', 'target_two', 'nested_two',],
        },
        folder_placement: {
          'native/parent_folder': [{ target: 'cli/target_folder', files: 1, },],
          'native/parent_folder/child_folder': [
            { target: 'cli/target_one', files: 1, },
            { target: 'cli/target_two', files: 1, },
          ],
        },
        new_target_folders: {},
        rows_whose_file_is_gone: [],
      },
    }, null, 2,)}\n`,
  );
  const root: string = join(
    fixture.root,
    'src',
    'native',
    'parent_folder',
  );
  await mkdir(
    join(
      root,
      'child_folder',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'mod.rs',
    ),
    [
      '//! What:',
      '//!  The fixture\'s parent folder.',
      '//! Why:',
      '//!  A parent folder whose nested folder goes to two target folders.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `parent_module.rs`:',
      '//!   the parent folder\'s own module.',
      '//! - `child_folder/`:',
      '//!   the nested folder.',
      '',
      'pub mod parent_module;',
      'pub mod child_folder;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'parent_module.rs',
    ),
    [
      '//! The parent folder\'s own module.',
      'use crate::the_notes::other::Other;',
      '/// Uses the notes folder.',
      'pub fn parent() { let _ = Other; }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'child_folder',
      'mod.rs',
    ),
    [
      '//! What:',
      '//!  The fixture\'s nested folder.',
      '//! Why:',
      '//!  A nested folder whose two files go to two target folders.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `nested_one.rs`:',
      '//!   the first nested module.',
      '//! - `nested_two.rs`:',
      '//!   the second nested module.',
      '',
      'pub mod nested_one;',
      'pub mod nested_two;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'child_folder',
      'nested_one.rs',
    ),
    [
      '//! The first nested module.',
      'use crate::the_group::a_module::Named;',
      'use crate::parent_folder::child_folder::nested_two::Two;',
      '/// Uses the group and the sibling that lands in the second target folder.',
      'pub fn one() { let _ = (Named, Two); }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'child_folder',
      'nested_two.rs',
    ),
    [
      '//! The second nested module.',
      'use crate::the_group::a_module::Named;',
      '/// The second value, which the first nested module reads.',
      'pub struct Two;',
      'pub fn two() { let _ = Named; }',
      '',
    ].join('\n',),
  );
}


/**
 The fixture's group purpose, written long, which a crate root's `///` line must break at its commas.

 One sentence of the shape the group file holds for a real shelf: 125 to 335 characters of commas and one colon, which is
 one `///` line too long for the repository's line limit.
 */
const A_LONG_SHELF_PURPOSE = 'The folders of the fixture group, which read what a commit would save, which write what a '
  + 'commit holds, which check the bytes a commit carries, and which name the folders a round moves: a sentence no single '
  + 'doc line may carry whole.';

/**
 One source folder of two modules and a test-only sidecar, whose one row sends it into the fixture's group.

 The folder's own index lists its files in the order the old names gave, which is not the order they use each other in, so
 the move writes the list; and one module mounts a sidecar under `#[cfg(test)]`, which the rules read as no module.

 @param options - the fixture and, when the case needs one, the shelf's own purpose sentence

 @returns nothing, after the data and the folder stand

 @example
 ```ts
 await aShelfFolderOfTwoModules({ fixture });
 ```
 */
async function aShelfFolderOfTwoModules({ fixture, purpose, }: {
  readonly fixture: Awaited<ReturnType<typeof makeFixture>>;
  readonly purpose?: string;
},): Promise<void> {
  await writeFile(
    fixture.dataPath,
    `${JSON.stringify({
      after_the_reformat: {
        placements: {
          shelf_first: ['cli', 'a_group_folder', 'shelf_first',],
          shelf_second: ['cli', 'a_group_folder', 'shelf_second',],
          shelf_hidden: ['cli', 'a_group_folder', 'shelf_hidden',],
        },
        folder_placement: {
          'native/shelf_source': [{ target: 'cli/a_group_folder', files: 2, },],
        },
        new_target_folders: {},
        rows_whose_file_is_gone: [],
      },
    }, null, 2,)}\n`,
  );
  if (purpose !== undefined) {
    /**
     The group record, with the one shelf's purpose written long.
     */
    const group: typeof FIXTURE_GROUP = structuredClone(FIXTURE_GROUP,);
    group.shelves.a_group_of_two_folders.purpose = purpose;
    await writeFile(
      fixture.groupPath,
      `${JSON.stringify(group, null, 2,)}\n`,
    );
  }
  /**
   The crate root's own declaration of the folder, which the move gives to the shelf it stands under.
   */
  const crateRootFile: string = join(
    fixture.root,
    'src',
    'native',
    'lib.rs',
  );
  await writeFile(
    crateRootFile,
    `${withoutTrailingNewlines({ text: await readFile(
      crateRootFile,
      'utf8',
    ), },)}\n/// The fixture's folder of two modules.\npub mod shelf_source;\n`,
  );
  const root: string = join(
    fixture.root,
    'src',
    'native',
    'shelf_source',
  );
  await mkdir(
    root,
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'mod.rs',
    ),
    [
      '//! What:',
      '//!  The fixture\'s folder of two modules and a test-only sidecar.',
      '//! Why:',
      '//!  A folder whose files stand in an order the move must read again.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `shelf_first.rs`:',
      '//!   the module that uses the second.',
      '//! - `shelf_second.rs`:',
      '//!   the module the first uses.',
      '',
      'pub mod shelf_first;',
      'pub mod shelf_second;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'shelf_second.rs',
    ),
    '//! The second module, which uses nothing of its folder.\npub struct Second;\n',
  );
  await writeFile(
    join(
      root,
      'shelf_first.rs',
    ),
    [
      '//! The first module, which names its sibling by the crate path a shelf gives it.',
      'use crate::shelf_source::shelf_second::Second;',
      '#[cfg(test)]',
      '#[path = "shelf_hidden.rs"]',
      'mod shelf_hidden;',
      '/// Uses the second module, so the list must name it first.',
      'pub fn first() { let _ = Second; }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'shelf_hidden.rs',
    ),
    '// The sidecar a test-only declaration mounts, which no index lists.\n',
  );
}

/**
 A folder that already stands at one of its own target folders, which splits one of its files out.

 The fixture's manifest is rewritten so the crate's source root is `src/` itself, which is the shape of the crate this
 repository builds today: a folder already placed under its shelf stands at its own target, and a sweep meets it twice.
 The folder holds two modules in the one target folder `target_two`, so its own index stands where it is, and one of the
 two files' rows sends it to `target_one`, so the move writes a second index there.

 @param options - the fixture whose manifest, data and tree this control writes

 @example
 ```ts
 await aFolderThatStandsAtItsOwnTarget({ fixture });
 ```
 */
async function aFolderThatStandsAtItsOwnTarget({ fixture, }: {
  readonly fixture: Awaited<ReturnType<typeof makeFixture>>;
},): Promise<void> {
  /**
   The manifest, whose source root is `src/` itself: every folder under it stands at the path its row gives it.
   */
  await writeFile(
    join(
      fixture.root,
      'Cargo.toml',
    ),
    `[package]
name = "fixture"
version = "0.0.0"
edition = "2024"

[lib]
path = "src/lib.rs"

[[bin]]
name = "fixture"
path = "src/main.rs"
`,
  );
  /**
   The data: the folder's own row names the target folder it already stands in, and one module's row sends it elsewhere.
   */
  await writeFile(
    fixture.dataPath,
    `${JSON.stringify({
      after_the_reformat: {
        placements: {
          standing_module: ['cli', 'target_two', 'standing_module',],
          leaving_module: ['cli', 'target_one', 'leaving_module',],
        },
        folder_placement: {
          target_two: [{ target: 'cli/target_two', files: 2, },],
        },
        new_target_folders: {},
        rows_whose_file_is_gone: [],
      },
    }, null, 2,)}\n`,
  );
  /**
   The crate's root files, which the source root reads, and the published-name list the move rewrites in place.
   */
  await writeFile(
    join(
      fixture.root,
      'src',
      'lib.rs',
    ),
    '//! The fixture\'s crate root.\npub mod target_two;\n',
  );
  await writeFile(
    join(
      fixture.root,
      'src',
      'main.rs',
    ),
    '//! The fixture\'s entry file.\nfn main() {}\n',
  );
  await mkdir(
    join(
      fixture.root,
      'src',
      'source_guard',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      fixture.root,
      'src',
      'source_guard',
      'items_nameable_from_outside_release.txt',
    ),
    '# The fixture\'s published names.\n',
  );
  /**
   The folder's own index, which lists both modules, and the two modules themselves.
   */
  const root: string = join(
    fixture.root,
    'src',
    'target_two',
  );
  await mkdir(
    root,
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'mod.rs',
    ),
    [
      '//! What:',
      '//!  The fixture folder that stands at one of its own target folders.',
      '//! Why:',
      '//!  A folder a sweep meets after the rows of its files changed, with one file that stays and one that leaves.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `standing_module.rs`:',
      '//!   the module its own row leaves where it stands.',
      '//! - `leaving_module.rs`:',
      '//!   the module a row sends to the first target folder.',
      '',
      'pub mod standing_module;',
      'pub mod leaving_module;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'standing_module.rs',
    ),
    '//! The module the move leaves where it stands.\npub fn standing() {}\n',
  );
  await writeFile(
    join(
      root,
      'leaving_module.rs',
    ),
    '//! The module the move sends to the first target folder.\npub fn leaving() {}\n',
  );
}

await describe({
  name: moveSourceFolder.name,
  children: [
    //region A dry run

    it({
      name: 'prints every file with the rule that placed it and changes nothing on disk',
      fn: async () => {
        const fixture = await makeFixture();
        const before: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'lib.rs',
          ),
          'utf8',
        );
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          dryRun: true,
          message: 'refactor(cli): a dry run, which owes its commit no message and is given one anyway',
        },),);
        expect(report.placements.map(function line(placement): string {
          return `${placement.source} -> ${placement.target}`;
        },),).toEqual([
          'native/source_folder/first_module.rs -> native/target_folder/first_module.rs',
          'native/source_folder/first_module_tests.rs -> native/target_folder/first_module_tests.rs',
          'native/source_folder/mod.rs -> native/target_folder/mod.rs',
          'native/source_folder/odd_guest_tests.rs -> native/target_folder/odd_guest_tests.rs',
          'native/source_folder/second_module.rs -> native/target_folder/second_module.rs',
        ],);
        expect(report.placements.every(function hasRule(placement): boolean {
          return placement.rule !== '';
        },),).toBe(true,);
        expect(report.refused,).toEqual([],);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'lib.rs',
          ),
          'utf8',
        ),).toBe(before,);
        expect(await gitCalls({ log: fixture.gitLog, },),).toEqual([],);
      },
    },),

    //endregion A dry run

    //region A real run of one target folder

    it({
      name: 'moves the folder, rewrites its paths, its link, its keys and its index, and commits them',
      fn: async () => {
        const fixture = await makeFixture();
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the fixture folder moves',
        },),);
        /**
         The index's own report, which is the one target folder's.
         */
        const [index,] = report.index;
        expect(index?.path,).toBe('src/native/target_folder/mod.rs',);
        expect(index?.blockOrder,).toEqual(['first_module.rs', 'second_module.rs',],);
        expect(index?.writtenOrder,).toEqual(['second_module.rs', 'first_module.rs',],);
        expect(index?.wroteList,).toBe(true,);
        expect(index?.jobSentence,).toBe('The fixture folder\'s job sentence.',);
        expect(index?.usesRow,).toBeUndefined();
        /**
         The index's list, which names the second module before the first, because the first uses the second.
         */
        const indexText: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'mod.rs',
          ),
          'utf8',
        );
        expect(indexText,).toContain('//! - `second_module.rs`: The second module of the fixture.',);
        expect(indexText.indexOf('second_module.rs',),).toBeLessThan(indexText.indexOf('`first_module.rs`',),);
        /**
         The link the moved folder held, which now stands in its target folder.
         */
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'first_module.rs',
          ),
          'utf8',
        ),).toContain('crate::target_folder::second_module::Second',);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'reader.rs',
          ),
          'utf8',
        ),).toContain('crate::target_folder::first_module::first',);
        /**
         The brace group's path, which names the folder itself and no `folder::module` pair on its own line.
         */
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'reader_three.rs',
          ),
          'utf8',
        ),).toContain('crate::target_folder::{',);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'reader_three.rs',
          ),
          'utf8',
        ),).toContain('use crate::target_folder::first as the_first;',);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'reader_three.rs',
          ),
          'utf8',
        ),).not.toContain('crate::source_folder::',);
        expect(await readFile(
          join(
            fixture.root,
            'bin',
            'fixture_paths.ts',
          ),
          'utf8',
        ),).toContain('\'target_folder::first_module::a_control\'',);
        expect(await readFile(
          join(
            fixture.root,
            'bin',
            'fixture_paths.ts',
          ),
          'utf8',
        ),).toContain('\'src/native/target_folder/first_module.rs\'',);
        expect(await readFile(
          join(
            fixture.root,
            'README.md',
          ),
          'utf8',
        ),).toContain('`src/native/target_folder/`',);
        expect(await readFile(
          join(
            fixture.root,
            'SPEC.md',
          ),
          'utf8',
        ),).toContain('`src/native/target_folder/`',);
        /**
         The crate root, which declares the target folder where it declared the moved one, and keeps its other line.
         */
        const crateRoot: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'lib.rs',
          ),
          'utf8',
        );
        expect(crateRoot,).toContain('pub mod target_folder;');
        expect(crateRoot,).not.toContain('pub mod source_folder;');
        expect(crateRoot,).toContain('pub mod grouped_source;');
        /**
         The link the reader folder held to the moved folder, which now names the target folder, and a link in the
         target folder for the folder the moved files use.
         */
        expect(report.moved.map(function ends(moved): string {
          return `${moved.from} -> ${moved.to}`;
        },),).toContain('src/native/reader_folder/uses/source_folder -> src/native/reader_folder/uses/target_folder',);
        expect(report.moved.map(function ends(moved): string {
          return `${moved.from} -> ${moved.to}`;
        },),).toContain('src/native/source_folder/uses/testing -> src/native/target_folder/uses/testing',);
        /**
         The renamed link's own target, which names the folder it stands for now: a link moved under a new name but
         pointing at the old one dangles, and every source scan of the crate refuses a link it cannot resolve.
         */
        expect(
          await readlink(join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'uses',
            'target_folder',
          ),),
        ).toBe('../../target_folder',);
        expect(
          await readlink(join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'uses',
            'testing',
          ),),
        ).toBe('../../testing',);
        /**
         The two lists: the allow list's key renamed, and the published-name key renamed in place.
         */
        expect(report.allowList?.beforeLines,).toBe(5,);
        expect(report.allowList?.afterLines,).toBe(5,);
        expect(report.allowList?.renamed.map(function renamed(line): string {
          return line.to.join(' | ',);
        },),).toEqual(['link src/native/target_folder/uses/testing not-a-source-folder',],);
        expect(report.allowList?.added,).toEqual([],);
        expect(report.itemList?.renamed,).toBe(1,);
        expect(report.itemList?.lines,).toBe(2,);
        /**
         The commit: one call whose pathspecs name every path the move wrote.
         */
        const calls = await gitCalls({ log: fixture.gitLog, },);
        const commit = calls.find(function isCommit(words): boolean {
          return words[0] === 'commit';
        },);
        expect(commit?.[1],).toBe('--message',);
        expect(commit?.[2],).toBe('refactor(cli): the fixture folder moves',);
        expect(commit?.[3],).toBe('--',);
        expect(commit,).toContain('src/native/target_folder/mod.rs',);
        expect(commit,).toContain('src/native/source_folder/mod.rs',);
        expect(commit,).toContain('src/native/lib.rs',);
        expect(commit,).toContain('layout-allow-list/folder-rule.txt',);
        expect(report.commit?.hash,).toBe(STAND_IN_HASH,);
      },
    },),

    it({
      name: 'keeps a file list that already stands in the dependency order',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The index's list, naming the second module before the first, which is the order the first file's use asks
         for: the move keeps it as the hand-written doc has it.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'source_folder',
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture\'s one-target folder.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `second_module.rs`:',
            '//!   the second module, which the first one uses.',
            '//! - `first_module.rs`:',
            '//!   the first module of the fixture.',
            '',
            'pub mod first_module;',
            'pub mod second_module;',
            '',
          ].join('\n',),
        );
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the fixture folder moves',
        },),);
        expect(report.index[0]?.wroteList,).toBe(false,);
        expect(report.index[0]?.writtenOrder,).toEqual(['second_module.rs', 'first_module.rs',],);
        /**
         The list the doc already carried, which the move leaves as it stands.
         */
        const indexText: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'mod.rs',
          ),
          'utf8',
        );
        expect(indexText,).toContain('//! - `second_module.rs`:\n//!   the second module, which the first one uses.',);
        expect(indexText,).not.toContain('The second module of the fixture.',);
      },
    },),

    it({
      name: 'rewrites a super:: path whose sibling ends in another target folder',
      fn: async () => {
        const fixture = await makeFixture();
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves',
        },),);
        expect(report.targetFolders,).toEqual(['target_one', 'target_two',],);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_one',
            'alpha.rs',
          ),
          'utf8',
        ),).toContain('crate::target_two::beta',);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_one',
            'alpha.rs',
          ),
          'utf8',
        ),).not.toContain('super::beta',);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'reader_two.rs',
          ),
          'utf8',
        ),).toContain('crate::target_one::alpha::alpha',);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'reader_two.rs',
          ),
          'utf8',
        ),).toContain('crate::target_two::beta::Beta',);
        /**
         The two links the reader folder holds, one per target its files use.
         */
        const linkTargets: readonly string[] = report.moved.map(function ends(moved): string {
          return moved.to;
        },);
        expect(linkTargets,).toContain('src/native/reader_folder/uses/target_one',);
        expect(linkTargets,).toContain('src/native/reader_folder/uses/target_two',);
        /**
         The allow list: one line per target the use reaches, and every added line carries the file pair that made the
         use before.
         */
        expect(report.allowList?.afterLines,).toBe(5,);
        /**
         The one line the move adds is the pair the split makes visible, which no link answers: `alpha` lands in the first
         target folder and names the second's `beta` through the `super::` path the move rewrites. The pair is in no loop,
         so it takes the `missing-link` line the finding needs and no `uses` line.
         */
        expect(report.allowList?.added.map(function proof(line): string {
          return line.line;
        },),).toEqual(['missing-link src/native/target_one -> src/native/target_two',],);
        expect(report.allowList?.added[0]?.usedBy,).toEqual(['src/native/split_folder/alpha.rs',],);
        expect(report.allowList?.added[0]?.stoodBefore,).toEqual(['src/native/split_folder/beta.rs',],);
        const allowText: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(allowText,).toContain('uses src/native/reader_folder -> src/native/target_one',);
        expect(allowText,).toContain('uses src/native/target_one -> src/native/reader_folder',);
        /**
         No line for the reader folder's use of the second target folder: `beta` names nothing of the reader folder, so
         the two folders are in no loop and a `uses` line for the pair would tolerate nothing.
         */
        expect(allowText,).not.toContain('uses src/native/reader_folder -> src/native/target_two',);
        expect(allowText,).not.toContain('src/native/split_folder',);
      },
    },),

    //endregion A real run of one target folder

    //region The refusals

    it({
      name: 'refuses a file no row and no rule places, naming it',
      fn: async () => {
        const fixture = await makeFixture();
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'lonely_module.rs',
          ),
          'pub fn lonely() {}\n',
        );
        /**
         The refusal, which names the file nothing places and stops before any write.
         */
        let refused: unknown;
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/split_folder',
            message: 'refactor(cli): a move that is refused',
          },),);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refused as Error).message,).toContain('\'native/split_folder/lonely_module.rs\' has no placement',);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'alpha.rs',
          ),
          'utf8',
        ),).toContain('crate::split_folder::beta::Beta',);
        expect(await gitCalls({ log: fixture.gitLog, },),).toEqual([],);
      },
    },),

    it({
      name: 'refuses a single-item row whose item no file of its module declares, naming the row and the file',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The data as it stands, with one single-item row added for an item the module it names does not declare.
         */
        const data = JSON.parse(await readFile(
          fixture.dataPath,
          'utf8',
        ),) as Record<string, unknown>;
        data.items = { 'first_module::an_item_that_left': 'target_folder', };
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify(data, null, 2,)  }\n`,
        );
        let refused: unknown;
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/source_folder',
            dryRun: true,
            message: 'refactor(cli): a dry run over a data holding one dead item row',
          },),);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refused as Error).message,).toBe('\'first_module::an_item_that_left\' names \'an_item_that_left\' in the module \'first_module\', and \'src/native/source_folder/first_module.rs\' declares no such item: the row places nothing',);
      },
    },),

    it({
      name: 'reads a single-item row the data marks as removed as placing nothing, so the folder still moves',
      fn: async () => {
        const fixture = await makeFixture({
          items: {
            'first_module::first': 'target_folder',
            'first_module::an_item_that_left': '(removed)',
          },
        },);
        /**
         The dry run, which no row refuses: the removed item's row places nothing by its own record, and the row naming an
         item the module declares is no refusal either.
         */
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          dryRun: true,
          message: 'refactor(cli): a dry run over a data holding one removed item row',
        },),);
        expect(report.dryRun,).toBe(true,);
        expect(report.refused,).toEqual([],);
        expect(report.placements.map(function sourceOf(placement): string {
          return placement.source;
        },),).toContain('native/source_folder/first_module.rs',);
        expect(await gitCalls({ log: fixture.gitLog, },),).toEqual([],);
      },
    },),

    it({
      name: 'refuses a target that already holds a file, naming both paths',
      fn: async () => {
        const fixture = await makeFixture();
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'first_module.rs',
          ),
          '// A file that stands where the move would write.\n',
        );
        let refused: unknown;
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/source_folder',
            message: 'refactor(cli): a move that is refused',
          },),);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refused as Error).message,).toBe('\'native/target_folder/first_module.rs\' already holds a file: the target of \'native/source_folder/first_module.rs\' is not empty',);
        expect(await gitCalls({ log: fixture.gitLog, },),).toEqual([],);
      },
    },),

    it({
      name: 'refuses two source files that would end at one target name',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The two files the fixture's data sends to one target name.
         */
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify({
            after_the_reformat: {
              placements: {
                alpha: ['cli', 'target_one', 'alpha',],
                beta: ['cli', 'target_one', 'alpha',],
              },
              folder_placement: {},
              new_target_folders: {},
              rows_whose_file_is_gone: [],
            },
          }, null, 2,)}\n`,
        );
        let refused: unknown;
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/split_folder',
            message: 'refactor(cli): a move that is refused',
          },),);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refused as Error).message,).toContain('would both end at \'native/target_one/alpha.rs\'',);
        expect(await gitCalls({ log: fixture.gitLog, },),).toEqual([],);
      },
    },),

    //endregion A real run of one target folder

    //region One path the file writes two ways

    it({
      name: 'refuses a file that writes one moved path as a literal and as a run of folder segments, naming both',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The fixture file that writes one moved path twice: once as the path a line holds, and once as the folders a reader
         builds it from. Both name the same file, so a move that rewrites one and not the other leaves the file naming two
         places.
         */
        await writeFile(
          join(
            fixture.root,
            'bin',
            'two_spellings_of_one_path.ts',
          ),
          [
            '//! The fixture file that writes one moved path two ways.',
            'export const ONE_LITERAL = \'src/native/source_folder/first_module.rs\';',
            'export const ONE_RUN = join(root, \'src\', \'native\', \'source_folder\', \'first_module.rs\');',
            '',
          ].join('\n',),
        );
        /**
         The refusal, which names the file and both spellings of the path.
         */
        let refused: unknown;
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/source_folder',
            message: 'refactor(cli): a file that writes one path two ways refuses the move',
          },),);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refused as Error).message,).toContain('\'bin/two_spellings_of_one_path.ts\'',);
        expect((refused as Error).message,).toContain('a run\'s \'source_folder\'',);
        expect((refused as Error).message,).toContain('src/native/target_folder/',);
        /**
         The tree as it stood: the folder is where it was, and no commit was made.
         */
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'source_folder',
            'first_module.rs',
          ),),
        ).toBe(true,);
        expect(await gitCalls({ log: fixture.gitLog, },),).toEqual([],);
      },
    },),

    it({
      name: 'refuses a file that writes one moved path in a `source:` field and again in a longer text, naming both',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The fixture file that writes one moved path twice as a literal: once as a row's `source:`, which the move
         rewrites, and once inside a longer sentence, which writes the same file without the source root's level.
         */
        await writeFile(
          join(
            fixture.root,
            'bin',
            'one_path_in_a_row_and_a_sentence.ts',
          ),
          [
            '//! The fixture file that writes one moved path in a row and in a sentence.',
            'export const ROWS = [',
            '  {',
            '    source: \'src/native/source_folder/first_module.rs\',',
            '    why: \'the same file, written without the source root, stands at src/source_folder/first_module.rs\',',
            '  },',
            '];',
            '',
          ].join('\n',),
        );
        /**
         The refusal, which names the file and both spellings of the path.
         */
        let refused: unknown;
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/source_folder',
            message: 'refactor(cli): a row and a sentence that name one path two ways refuse the move',
          },),);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refused as Error).message,).toContain('\'bin/one_path_in_a_row_and_a_sentence.ts\'',);
        expect((refused as Error).message,).toContain('\'src/native/source_folder/first_module.rs\'',);
        expect((refused as Error).message,).toContain('\'src/source_folder/first_module.rs\'',);
        /**
         The tree as it stood: the folder is where it was, and no commit was made.
         */
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'source_folder',
            'first_module.rs',
          ),),
        ).toBe(true,);
        expect(await gitCalls({ log: fixture.gitLog, },),).toEqual([],);
      },
    },),

    //endregion One path the file writes two ways

    //region The spellings a move reads as no second place

    it({
      name: 'reads no second spelling in a target path that keeps the moved folder\'s own name under a shelf',
      fn: async () => {
        /**
         The file's text before the move and after it: one line names the folder's own file from the crate's root, and the
         move rewrites it into a target folder that keeps the folder's name and stands under a shelf of its group.
         */
        const before: string = '// The gate\'s own paths stand in src/the_zfs_kernel_gate/gate_paths.rs.\n';
        const after: string = '// The gate\'s own paths stand in src/the_parts_that_run_as_root_and_the_scans_they_make/the_zfs_kernel_gate/gate_paths.rs.\n';
        expect(spellingsThatDisagree({
          path: 'bin/a_page_of_the_gate.ts',
          before,
          after,
          carried: [
            {
              from: 'the_zfs_kernel_gate',
              pathUnderSrc: 'the_zfs_kernel_gate',
              to: ['src/the_parts_that_run_as_root_and_the_scans_they_make/the_zfs_kernel_gate/',],
              under: ['src/the_zfs_kernel_gate/gate_paths.rs',],
            },
          ],
          rewrites: [
            {
              from: 'src/the_zfs_kernel_gate/gate_paths.rs',
              to: 'src/the_parts_that_run_as_root_and_the_scans_they_make/the_zfs_kernel_gate/gate_paths.rs',
            },
          ],
          sourceRoot: '',
          childFolders: new Set(),
        },),).toEqual([],);
      },
    },),

    it({
      name: 'refuses one path written as a literal and as a run of quoted path segments joined by a helper',
      fn: async () => {
        /**
         The file's text before the move and after it: the literal is rewritten and the joined path is left as it stood,
         so the file names one file two ways.
         */
        const before: string = [
          'export const ONE_LITERAL = \'src/native/source_folder/first_module.rs\';',
          'export const ONE_RUN = join(root, \'src\', \'native\', \'source_folder\', \'first_module.rs\');',
          '',
        ].join('\n',);
        const after: string = [
          'export const ONE_LITERAL = \'src/native/target_folder/first_module.rs\';',
          'export const ONE_RUN = join(root, \'src\', \'native\', \'source_folder\', \'first_module.rs\');',
          '',
        ].join('\n',);
        /**
         The sentences the move refuses the file with.
         */
        const refused: readonly string[] = spellingsThatDisagree({
          path: 'bin/two_spellings_of_one_path.ts',
          before,
          after,
          carried: [
            {
              from: 'source_folder',
              pathUnderSrc: 'native/source_folder',
              to: ['src/native/target_folder/',],
              under: ['src/native/source_folder',],
            },
          ],
          rewrites: [
            {
              from: 'src/native/source_folder/first_module.rs',
              to: 'src/native/target_folder/first_module.rs',
            },
          ],
          sourceRoot: 'native',
          childFolders: new Set(),
        },);
        expect(refused.length,).toBe(1,);
        expect(refused[0],).toContain('a run\'s \'source_folder\'',);
      },
    },),

    it({
      name: 'reads no run of quoted words that is a command\'s argument array rather than a path\'s folders',
      fn: async () => {
        /**
         The file's text before the move and after it: every path the move rewrites is rewritten, and the argument array
         of a typed command keeps the words it was given, among them the moved folder's own name.
         */
        const before: string = [
          'export const ONE_LITERAL = \'src/push/push_start.rs\';',
          'export const ARGUMENTS = &["push", "--quiet", "--set-upstream", "origin", "main"];',
          '',
        ].join('\n',);
        const after: string = [
          'export const ONE_LITERAL = \'src/working_out_what_a_typed_push_would_send/push_start.rs\';',
          'export const ARGUMENTS = &["push", "--quiet", "--set-upstream", "origin", "main"];',
          '',
        ].join('\n',);
        expect(spellingsThatDisagree({
          path: 'bin/a_typed_push.ts',
          before,
          after,
          carried: [
            {
              from: 'push',
              pathUnderSrc: 'push',
              to: ['src/working_out_what_a_typed_push_would_send/',],
              under: ['src/push',],
            },
          ],
          rewrites: [
            {
              from: 'src/push/push_start.rs',
              to: 'src/working_out_what_a_typed_push_would_send/push_start.rs',
            },
          ],
          sourceRoot: '',
          childFolders: new Set(),
        },),).toEqual([],);
      },
    },),

    it({
      name: 'reads no command\'s argument array as a path\'s folders, though one word of it is an absolute path',
      fn: async () => {
        /**
         The file's text before the move and after it: the path the move rewrites is rewritten, and the argument array a
         control hands its stand-in Git holds an absolute path beside the moved folder's own name, which the array joins
         into no path of the crate.
         */
        const before: string = [
          'export const ONE_LITERAL = \'src/push/push_start.rs\';',
          'export const ARGUMENTS = &[',
          '  "-C",',
          '  "/nonexistent/repository",',
          '  "--no-pager",',
          '  "push",',
          '  "origin",',
          '  "main",',
          '];',
          '',
        ].join('\n',);
        const after: string = before.replace('src/push/push_start.rs', 'src/working_out_what_a_typed_push_would_send/push_start.rs',);
        expect(spellingsThatDisagree({
          path: 'bin/a_git_stand_in.ts',
          before,
          after,
          carried: [
            {
              from: 'push',
              pathUnderSrc: 'push',
              to: ['src/working_out_what_a_typed_push_would_send/',],
              under: ['src/push',],
            },
          ],
          rewrites: [
            {
              from: 'src/push/push_start.rs',
              to: 'src/working_out_what_a_typed_push_would_send/push_start.rs',
            },
          ],
          sourceRoot: '',
          childFolders: new Set(),
        },),).toEqual([],);
      },
    },),

    it({
      name: 'reads an argument array\'s absolute path that stands beside the folder\'s own name as no part of a path',
      fn: async () => {
        /**
         The file's text before the move and after it: one path the move rewrites is rewritten, and a control's stand-in
         Git is given an absolute path with no flag between it and the command word the array names.
         */
        const before: string = [
          'export const ONE_LITERAL = \'src/push/push_start.rs\';',
          'export const ARGUMENTS = &["-C", "/nonexistent/repository", "push", "origin", "main"];',
          '',
        ].join('\n',);
        const after: string = before
          .replace('src/push/push_start.rs', 'src/working_out_what_a_typed_push_would_send/push_start.rs',);
        expect(spellingsThatDisagree({
          path: 'bin/a_git_stand_in.ts',
          before,
          after,
          carried: [
            {
              from: 'push',
              pathUnderSrc: 'push',
              to: ['src/working_out_what_a_typed_push_would_send/',],
              under: ['src/push',],
            },
          ],
          rewrites: [
            {
              from: 'src/push/push_start.rs',
              to: 'src/working_out_what_a_typed_push_would_send/push_start.rs',
            },
          ],
          sourceRoot: '',
          childFolders: new Set(),
        },),).toEqual([],);
      },
    },),

    it({
      name: 'refuses a path written as a literal and as a run whose file stands two names after the folder',
      fn: async () => {
        /**
         The file's text before the move and after it: the literal is rewritten and the joined path, whose file stands two
         names after the moved folder, is left as it stood, so the file names one file two ways.
         */
        const before: string = [
          'export const ONE_LITERAL = \'src/native/source_folder/first_module.rs\';',
          'export const ONE_RUN = join(root, \'source_folder\', \'nested\', \'first_module.rs\');',
          '',
        ].join('\n',);
        const after: string = [
          'export const ONE_LITERAL = \'src/native/target_folder/first_module.rs\';',
          'export const ONE_RUN = join(root, \'source_folder\', \'nested\', \'first_module.rs\');',
          '',
        ].join('\n',);
        /**
         The sentences the move refuses the file with.
         */
        const refused: readonly string[] = spellingsThatDisagree({
          path: 'bin/two_spellings_of_a_deeper_path.ts',
          before,
          after,
          carried: [
            {
              from: 'source_folder',
              pathUnderSrc: 'native/source_folder',
              to: ['src/native/target_folder/',],
              under: ['src/native/source_folder',],
            },
          ],
          rewrites: [
            {
              from: 'src/native/source_folder/first_module.rs',
              to: 'src/native/target_folder/first_module.rs',
            },
          ],
          sourceRoot: 'native',
          childFolders: new Set(),
        },);
        expect(refused.length,).toBe(1,);
        expect(refused[0],).toContain('a run\'s \'source_folder\'',);
      },
    },),

    it({
      name: 'reads no folder name that stands under a slash inside another folder\'s path',
      fn: async () => {
        /**
         The file's text before the move and after it: one path of the moved folder is rewritten, and a page names a folder
         of the moved folder's own name that stands under another group, which no part of this move carries.
         */
        const before: string = [
          'export const ONE_LITERAL = \'src/lock/index_lock.rs\';',
          'export const ANOTHER_GROUP = \'src/another_group/lock/\';',
          '',
        ].join('\n',);
        const after: string = [
          'export const ONE_LITERAL = \'src/waiting_your_turn_to_change_git_files/index_lock.rs\';',
          'export const ANOTHER_GROUP = \'src/another_group/lock/\';',
          '',
        ].join('\n',);
        expect(spellingsThatDisagree({
          path: 'bin/a_page_of_the_locks.ts',
          before,
          after,
          carried: [
            {
              from: 'lock',
              pathUnderSrc: 'lock',
              to: ['src/waiting_your_turn_to_change_git_files/',],
              under: ['src/lock',],
            },
          ],
          rewrites: [
            {
              from: 'src/lock/index_lock.rs',
              to: 'src/waiting_your_turn_to_change_git_files/index_lock.rs',
            },
          ],
          sourceRoot: '',
          childFolders: new Set(),
        },),).toEqual([],);
      },
    },),

    it({
      name: 'reads no crate path of a source folder standing inside the folder this move carries',
      fn: async () => {
        /**
         The file's text before the move and after it: the parent folder's own module path is rewritten, and the child
         folder's path stays as it stood, because the child is a folder of its own in the plan's move order.
         */
        const before: string = [
          '/// The relay the entry starts stands in src/invocation/a_module.rs.',
          'use crate::invocation::a_module::run;',
          'use crate::invocation::typed_network_command_relay::Relay;',
          '',
        ].join('\n',);
        const after: string = [
          '/// The relay the entry starts stands in src/reading_a_typed_command_and_deciding_what_runs/a_module.rs.',
          'use crate::reading_a_typed_command_and_deciding_what_runs::a_module::run;',
          'use crate::invocation::typed_network_command_relay::Relay;',
          '',
        ].join('\n',);
        /**
         The one folder this file names after the folder the move carries, which the move carries nothing of.
         */
        const carried = [
          {
            from: 'invocation',
            pathUnderSrc: 'invocation',
            to: ['src/reading_a_typed_command_and_deciding_what_runs/',],
            under: ['src/invocation',],
          },
        ];
        /**
         The one path pair the move rewrites in this file.
         */
        const rewrites = [
          {
            from: 'src/invocation/a_module.rs',
            to: 'src/reading_a_typed_command_and_deciding_what_runs/a_module.rs',
          },
        ];
        expect(spellingsThatDisagree({
          path: 'bin/a_reader_of_the_relay.ts',
          before,
          after,
          carried,
          rewrites,
          sourceRoot: '',
          childFolders: new Set(['typed_network_command_relay',],),
        },),).toEqual([],);
        /**
         The same text with no folder inside it named: the segment after the folder names a module of the folder, so the
         same path is the moved folder's own, and the file is refused.
         */
        expect(spellingsThatDisagree({
          path: 'bin/a_reader_of_the_relay.ts',
          before,
          after,
          carried,
          rewrites,
          sourceRoot: '',
          childFolders: new Set(),
        },).length,).toBe(1,);
      },
    },),

    it({
      name: 'reads no crate path of a folder of the same name standing under another shelf',
      fn: async () => {
        /**
         The file's text before the move and after it: this move rewrites the path of the folder it carries, and another
         shelf holds a folder that carries the same name, whose own crate path this move reaches no part of. A sweep met
         the shape on 2026-12-10, when `safe_file_saving/saving_files_so_a_crash_leaves_no_half_file` moved while
         `src/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/` stood, and the
         file that named the second folder was refused for the first.
         */
        const before: string = [
          '/// The second pass stands in src/parent/shared_name/second_pass.rs.',
          'use crate::parent::shared_name::second_pass::write_again;',
          'use crate::other_shelf::shared_name::kept_module::kept;',
          '',
        ].join('\n',);
        const after: string = [
          '/// The second pass stands in src/other_shelf/a_renamed_purpose/second_pass.rs.',
          'use crate::other_shelf::a_renamed_purpose::second_pass::write_again;',
          'use crate::other_shelf::shared_name::kept_module::kept;',
          '',
        ].join('\n',);
        expect(spellingsThatDisagree({
          path: 'bin/a_second_pass_of_a_tree.ts',
          before,
          after,
          carried: [
            {
              from: 'shared_name',
              pathUnderSrc: 'parent/shared_name',
              to: ['src/other_shelf/a_renamed_purpose/',],
              under: ['src/parent/shared_name',],
            },
          ],
          rewrites: [
            {
              from: 'src/parent/shared_name/second_pass.rs',
              to: 'src/other_shelf/a_renamed_purpose/second_pass.rs',
            },
          ],
          sourceRoot: '',
          childFolders: new Set(),
        },),).toEqual([],);
      },
    },),

    it({
      name: 'refuses the crate path of the moved folder itself, which this move left where it stood',
      fn: async () => {
        /**
         The file's text before the move and after it: the folder's own path is rewritten and the crate path that names
         the folder this move carries is left as it stood, so the file names one folder as two paths.
         */
        const before: string = [
          '/// The second pass stands in src/parent/shared_name/second_pass.rs.',
          'use crate::parent::shared_name::second_pass::write_again;',
          '',
        ].join('\n',);
        const after: string = [
          '/// The second pass stands in src/other_shelf/a_renamed_purpose/second_pass.rs.',
          'use crate::parent::shared_name::second_pass::write_again;',
          '',
        ].join('\n',);
        /**
         The sentences the move refuses the file with.
         */
        const refused: readonly string[] = spellingsThatDisagree({
          path: 'bin/a_second_pass_of_a_tree.ts',
          before,
          after,
          carried: [
            {
              from: 'shared_name',
              pathUnderSrc: 'parent/shared_name',
              to: ['src/other_shelf/a_renamed_purpose/',],
              under: ['src/parent/shared_name',],
            },
          ],
          rewrites: [
            {
              from: 'src/parent/shared_name/second_pass.rs',
              to: 'src/other_shelf/a_renamed_purpose/second_pass.rs',
            },
          ],
          sourceRoot: '',
          childFolders: new Set(),
        },);
        expect(refused.length,).toBe(1,);
        expect(refused[0],).toContain('crate::parent::shared_name::',);
      },
    },),

    it({
      name: 'reads no folder name that a longer segment carries, which a reader\'s own home folder spells',
      fn: async () => {
        /**
         The file's text before the move and after it: the crate's own configuration module is rewritten, and a page names
         the home folder a reader's settings stand in, whose own segment is `.config` and which ends there.
         */
        const before: string = [
          'export const ONE_LITERAL = \'src/config/the_settings_file.rs\';',
          'export const THE_HOME_FOLDER = \'~/.config/\';',
          '',
        ].join('\n',);
        const after: string = [
          'export const ONE_LITERAL = \'src/your_settings_for_this_wrapper/the_settings_file.rs\';',
          'export const THE_HOME_FOLDER = \'~/.config/\';',
          '',
        ].join('\n',);
        expect(spellingsThatDisagree({
          path: 'bin/a_page_of_the_settings.ts',
          before,
          after,
          carried: [
            {
              from: 'config',
              pathUnderSrc: 'config',
              to: ['src/your_settings_for_this_wrapper/',],
              under: ['src/config',],
            },
          ],
          rewrites: [
            {
              from: 'src/config/the_settings_file.rs',
              to: 'src/your_settings_for_this_wrapper/the_settings_file.rs',
            },
          ],
          sourceRoot: '',
          childFolders: new Set(),
        },),).toEqual([],);
      },
    },),

    it({
      name: 'leaves the mover\'s own file as it stands, whose examples are its own sentences',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The mover's own file, which a sweep over this repository reads: its TSDoc examples name paths of the crate that
         are its own illustrations, and a move rewrites no part of them.
         */
        const example: string = [
          '/**',
          ' One example the mover\'s own file holds.',
          ' A move of the folder keeps the two lines below as they stand.',
          ' */',
          'export const EXAMPLE: string = \'src/native/source_folder/first_module.rs\';',
          'export const A_PATH_OF_THE_CRATE: string = \'crate::source_folder::first_module::first\';',
          '',
        ].join('\n',);
        await writeFile(
          join(
            fixture.root,
            'bin',
            'native-source-folder-move.ts',
          ),
          example,
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the mover\'s own examples are no path a move rewrites',
        },),);
        expect(await readFile(
          join(
            fixture.root,
            'bin',
            'native-source-folder-move.ts',
          ),
          'utf8',
        ),).toBe(example,);
      },
    },),

    it({
      name: 'leaves the mover\'s own unit test file as it stands, whose fixture strings spell folders a move carries',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The mover's own unit test file, which a sweep over this repository reads: its fixture strings spell the folders
         and crate paths of the made-up crates its controls build, and catch the folders of this crate only as the file
         names they stand at, which a move of the tree rewrites in no other file of its own.
         */
        const example: string = [
          '/**',
          ' One control of the mover\'s own file, whose fixture strings spell three folders.',
          ' */',
          'const aPath: string = \'src/native/source_folder/first_module.rs\';',
          'const aCratePath: string = \'crate::health::checking_that_your_setup_works\';',
          'const aRun: string = \'source_guard\';',
          '',
        ].join('\n',);
        const own: string = join(
          fixture.root,
          'bin',
          'native-source-folder-move.unit.test.ts',
        );
        await writeFile(
          own,
          example,
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the mover\'s own unit test file is no path a move rewrites',
        },),);
        expect(await readFile(
          own,
          'utf8',
        ),).toBe(example,);
      },
    },),

    it({
      name: 'leaves the file-keyed mover\'s unit test file as it stands, whose fixture strings spell folders a move carries',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The file-keyed mover's own unit test file, whose fixture strings spell one made-up crate and the path of the test
         support module its data places: a move of this crate's folders rewrites neither.
         */
        const example: string = [
          '/**',
          ' One control of the file-keyed mover\'s own file, whose fixture strings spell a folder of its made-up crate.',
          ' */',
          "const aPath: string = 'src/native/source_folder/first_module.rs';",
          "const aCratePath: string = 'crate::testing::test_support::fixture';",
          '',
        ].join('\n',);
        const own: string = join(
          fixture.root,
          'bin',
          'native-source-file-move.unit.test.ts',
        );
        await writeFile(
          own,
          example,
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the file-keyed mover\'s own unit test file is no path a move rewrites',
        },),);
        expect(await readFile(
          own,
          'utf8',
        ),).toBe(example,);
      },
    },),

    //endregion The spellings a move reads as no second place

    //region Whole or undone

    it({
      name: 'stops before the commit when the check command fails, names it, and puts every path back',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The whole tree before the move, which a stop must leave exactly as it stood, and the bytes of every path the
         move writes, which a fixture has no Git to put back from.
         */
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        const moved: readonly string[] = [
          'src/native/source_folder/mod.rs',
          'src/native/source_folder/first_module.rs',
          'src/native/source_folder/first_module_tests.rs',
          'src/native/source_folder/second_module.rs',
          'src/native/source_folder/odd_guest_tests.rs',
          'src/native/lib.rs',
          'src/native/source_guard/items_nameable_from_outside_release.txt',
          'layout-allow-list/folder-rule.txt',
        ];
        /**
         What each of those paths held, keyed by its own path under the fixture.
         */
        const bytes: ReadonlyMap<string, string> = new Map(
          await Promise.all(moved.map(async function read(path): Promise<[string, string]> {
            return [
              path,
              await readFile(
                join(
                  fixture.root,
                  path,
                ),
                'utf8',
              ),
            ];
          },),),
        );
        let refused: unknown;
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/source_folder',
            message: 'refactor(cli): a move whose check fails',
            checkCommand: String.raw`printf "the fixture check failed\n" >&2; exit 7`,
          },),);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refused as Error).message,).toContain('the check command',);
        expect((refused as Error).message,).toContain('exited 7 before the commit',);
        /**
         What the stop says it put back, which names the paths it wrote and the commit it put them back to.
         */
        expect((refused as Error).message,).toContain('put back',);
        expect((refused as Error).message,).toContain('src/native/lib.rs',);
        /**
         The tree, which holds the bytes it held before the move and no target path at all.
         */
        expect([...await treeOf({ root: fixture.root, },),],).toEqual([...before,],);
        for (const [path, text] of bytes) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          expect(await readFile(
            join(
              fixture.root,
              path,
            ),
            'utf8',
          ),).toBe(text,);
        }
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'target_folder',
          ),),
        ).toBe(false,);
        /**
         The stand-in's calls: no commit, and a walk of the index that put back nothing it never staged.
         */
        const calls = await gitCalls({ log: fixture.gitLog, },);
        expect(calls.some(function isCommit(words): boolean {
          return words[0] === 'commit';
        },),).toBe(false,);
      },
    },),

    it({
      name: 'refuses before its first write when a path it will write holds an uncommitted change, naming it',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The stand-in's answer to `git status`, which reports one path the move would write.
         */
        const status: string = ' M src/native/lib.rs\n';
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        let refused: unknown;
        try {
          await moveSourceFolder({
            ...moveOptions({
              fixture,
              sourceFolder: 'native/source_folder',
              message: 'refactor(cli): a move whose paths hold a change',
            },),
            gitEnvironment: {
              ...fixture.gitEnvironment,
              FIXTURE_GIT_STATUS: status,
            },
          },);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refused as Error).message,).toContain('hold an uncommitted change',);
        expect((refused as Error).message,).toContain('src/native/lib.rs',);
        /**
         The tree, which no move was started on.
         */
        expect([...await treeOf({ root: fixture.root, },),],).toEqual([...before,],);
        const calls = await gitCalls({ log: fixture.gitLog, },);
        expect(calls.some(function isCommit(words): boolean {
          return words[0] === 'commit';
        },),).toBe(false,);
      },
    },),

    it({
      name: 'keeps a foreign uncommitted change in a path the move does not write',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         A file of the fixture no move of this folder writes, which a person's own change stands in.
         */
        const foreign: string = join(
          fixture.root,
          'src',
          'native',
          'reader_folder',
          'a_persons_own_file.rs',
        );
        await writeFile(
          foreign,
          '// A person\'s own uncommitted change, in a path no move writes.\n',
        );
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the fixture folder moves',
        },),);
        expect(report.commit?.hash,).toBe(STAND_IN_HASH,);
        expect(await readFile(
          foreign,
          'utf8',
        ),).toBe('// A person\'s own uncommitted change, in a path no move writes.\n',);
        /**
         The two status calls: the tree's own, which names the source root and the two allow lists, and the move's, which
         names only the paths it writes. The person's own file is outside both.
         */
        const status: readonly (readonly string[])[] = (await gitCalls({ log: fixture.gitLog, },)).filter(function isStatus(
          words,
        ): boolean {
          return words[0] === 'status';
        },);
        expect(status.length,).toBe(1,);
        const words: readonly string[] = status[0] ?? [];
        expect(words,).toContain('src/native/lib.rs',);
        expect(words,).not.toContain('src/native/reader_folder/a_persons_own_file.rs',);
      },
    },),

    it({
      name: 'formats the Rust files it rewrote, so two use items the rewrite puts out of order end in order',
      fn: async () => {
        const fixture = await makeFixture();
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/notes_folder',
          message: 'refactor(cli): the fixture notes folder moves',
        },),);
        /**
         The rewritten file, whose two use items stood in the order the old name gave and stand in the order the new one
         gives after the formatter ran.
         */
        const text: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'the_notes',
            'sorts_after.rs',
          ),
          'utf8',
        );
        const uses: readonly string[] = text.split('\n',).filter(function isUse(line): boolean {
          return line.startsWith('use ',);
        },);
        expect(uses,).toEqual([
          'use crate::testing::test_support::fixture;',
          'use crate::the_notes::other::Other;',
        ],);
        expect(report.formatted,).toContain('src/native/the_notes/sorts_after.rs',);
      },
    },),

    //endregion Whole or undone

    it({
      name: 'moves a folder whose index goes to several target folders whole, writing each target folder its index and removing the old one',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The placement a caller reads before a move answers each index, and names the two targets.
         */
        const answer = await readPlacement({
          crateRoot: fixture.root,
          sourceFolder: 'native/split_folder',
          dataPath: fixture.dataPath,
          decidedPath: fixture.decidedPath,
          liftsPath: fixture.liftsPath,
          groupPath: fixture.groupPath,
        },);
        expect(answer.targetFolders,).toEqual(['target_one', 'target_two',],);
        expect(answer.splitIndexes.length,).toBe(2,);
        expect(answer.removedIndexes,).toEqual(['native/split_folder/mod.rs',],);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture\'s split folder moves whole',
        },),);
        /**
         The two indexes the one old index became, each at its own target folder.
         */
        expect(report.splitIndexes.map(function one(split): string {
          return `${split.source} -> ${split.target}`;
        },),).toEqual([
          'src/native/split_folder/mod.rs -> src/native/target_one/mod.rs',
          'src/native/split_folder/mod.rs -> src/native/target_two/mod.rs',
        ],);
        /**
         The first target folder's index, which opens with its own sentence, carries its own `mod` line, a `mod` line
         under a `#[path]`, the item the old index re-exported, and the fence with this folder's name in it.
         */
        const first: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_one',
            'mod.rs',
          ),
          'utf8',
        );
        expect(first,).toContain('//! The first target folder of the fixture\'s split folder.',);
        expect(first,).toContain('pub mod alpha;');
        expect(first,).not.toContain('pub mod beta;');
        expect(first,).toContain('pub use alpha::alpha;');
        expect(first,).toContain('//! // import { alpha } from \'./target_one/index.ts\'',);
        expect(first,).not.toContain('split_folder/index.ts',);
        expect(first,).toContain('//! - `alpha.rs`:');
        /**
         The second target folder's index, which carries the module that took another name and the `use` item whose
         alias the old index wrote.
         */
        const second: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
            'mod.rs',
          ),
          'utf8',
        );
        expect(second,).toContain('//! The second target folder of the fixture\'s split folder.',);
        expect(second,).toContain('pub mod beta;');
        expect(second,).toContain('pub mod the_gamma;');
        expect(second,).toContain('pub use the_gamma::the_window as the_split_window;');
        expect(second,).toContain('//! - `the_gamma.rs`:');
        expect(second,).not.toContain('pub mod alpha;');
        /**
         The old index, which the same commit removes.
         */
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'mod.rs',
          ),),
        ).toBe(false,);
        expect(report.removed,).toEqual(['src/native/split_folder/mod.rs',],);
        /**
         The page the old index's top doc is kept on, which holds its `What:`/`Why:` paragraph and names the commit.
         */
        const page: string = await readFile(
          join(
            fixture.root,
            'doc',
            'the-top-docs-of-the-folder-indexes-the-move-replaced.md',
          ),
          'utf8',
        );
        expect(page,).toContain('### `native/split_folder/mod.rs`',);
        expect(page,).toContain('The commit `refactor(cli): the fixture\'s split folder moves whole` moved this folder.',);
        expect(page,).toContain('//!  The fixture\'s folder whose files go to two target folders.',);
        expect(page,).toContain('//!  A folder no one target folder holds, so its index is split in two.',);
        /**
         The one commit, whose pathspecs name both new indexes, the old one it removes, and the page.
         */
        const calls = await gitCalls({ log: fixture.gitLog, },);
        const commits = calls.filter(function isCommit(words): boolean {
          return words[0] === 'commit';
        },);
        expect(commits.length,).toBe(1,);
        expect(commits[0],).toContain('src/native/target_one/mod.rs',);
        expect(commits[0],).toContain('src/native/target_two/mod.rs',);
        expect(commits[0],).toContain('src/native/split_folder/mod.rs',);
        expect(commits[0],).toContain('doc/the-top-docs-of-the-folder-indexes-the-move-replaced.md',);
      },
    },),

    it({
      name: 'splits the index of a folder whose one entry names one target when a row sends one of its files elsewhere',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The fixture's own data with one row changed: the module of the one-target folder that a row of its own sends to
         a second target folder. The folder's `folder_placement` row still names its one target, so the folder's index
         cannot stand whole in either folder.
         */
        const data: typeof FIXTURE_DATA = structuredClone(FIXTURE_DATA,);
        data.after_the_reformat.placements.second_module = ['cli', 'target_two', 'second_module',];
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify(data, null, 2,)}\n`,
        );
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the fixture\'s one-target folder loses a file to a second target',
        },),);
        /**
         The one old index, which became two indexes, one for each folder a file of it lands in.
         */
        expect(report.splitIndexes.map(function one(split): string {
          return `${split.source} -> ${split.target}`;
        },),).toEqual([
          'src/native/source_folder/mod.rs -> src/native/target_folder/mod.rs',
          'src/native/source_folder/mod.rs -> src/native/target_two/mod.rs',
        ],);
        /**
         The index of the folder its own entry names, which declares only the module that lands beside it.
         */
        const first: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'mod.rs',
          ),
          'utf8',
        );
        expect(first,).toContain('pub mod first_module;',);
        expect(first,).not.toContain('pub mod second_module;',);
        /**
         The index of the second target folder, which owes a `mod` line for the file its row sends there.
         */
        const second: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
            'mod.rs',
          ),
          'utf8',
        );
        expect(second,).toContain('pub mod second_module;',);
        expect(second,).not.toContain('pub mod first_module;',);
        /**
         The old index, which the same commit removes.
         */
        expect(report.removed,).toEqual(['src/native/source_folder/mod.rs',],);
      },
    },),

    it({
      name: 'formats no file a split removes, so a folder whose own index its move rewrites still moves',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The split folder's own index, which stands at its old path and which this move removes.
         */
        const index: string = join(
          fixture.root,
          'src',
          'native',
          'split_folder',
          'mod.rs',
        );
        /**
         One doc line naming a file the move sends to a target folder, which the rewrite changes, so the plan holds a write
         for a path the same plan removes. The line stands at the top, where a module's inner doc lines belong.
         */
        const indexText: string = await readFile(
          index,
          'utf8',
        );
        await writeFile(
          index,
          `//! The beta module stands at \`src/native/split_folder/beta.rs\` before this folder moves.\n${indexText}`,
        );
        /**
         The refusal a move of the folder gave, which is the empty text when it moved.
         */
        let refusal = '';
        /**
         Every file the formatter was given, which must hold no path the move removed.
         */
        let formatted: readonly string[] = [];
        try {
          const report: MoveReport = await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/split_folder',
            message: 'refactor(cli): the fixture\'s split folder moves whole',
          },),);
          ({ formatted, } = report);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        expect(refusal,).toBe('',);
        expect(formatted,).not.toContain('src/native/split_folder/mod.rs',);
      },
    },),

    it({
      name: 'keeps the index of a folder that stands at one of its own targets, and writes there only the files that stay',
      fn: async () => {
        const fixture = await makeFixture();
        await aFolderThatStandsAtItsOwnTarget({ fixture, },);
        /**
         The dry run of the same folder, which reports the index as kept and removes nothing, and the index as it stands
         before the move.
         */
        const dry: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'target_two',
          dryRun: true,
        },),);
        expect(dry.removed,).toEqual([],);
        expect(dry.splitIndexes,).toEqual([],);
        /**
         The refusal the move gave, which is the empty text when it moved, and every file the formatter was given.
         */
        let refusal = '';
        let formatted: readonly string[] = [];
        let removed: readonly string[] = [];
        try {
          const report: MoveReport = await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'target_two',
            message: 'refactor(cli): the fixture folder that stands at its own target splits a file out',
          },),);
          ({ formatted, removed, } = report);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        /**
         The folder's own index, which the move keeps where it stands: the module that stays is declared once, the one
         that leaves is declared nowhere in it, and its list names the file that stays alone.
         */
        const kept: string = await readFile(
          join(
            fixture.root,
            'src',
            'target_two',
            'mod.rs',
          ),
          'utf8',
        );
        expect(refusal,).toBe('',);
        expect(kept.split('pub mod standing_module;',).length - 1,).toBe(1,);
        expect(kept,).not.toContain('pub mod leaving_module;',);
        expect(kept,).toContain('`standing_module.rs`',);
        expect(kept,).not.toContain('`leaving_module.rs`',);
        expect(removed,).not.toContain('src/target_two/mod.rs',);
        /**
         Every path the formatter was given stands on disk: a path the same move removed is never handed to it.
         */
        for (const path of formatted) {
          expect(
            existsSync(join(
              fixture.root,
              path,
            ),),
          ).toBe(true,);
        }
        expect(formatted,).toContain('src/target_two/mod.rs',);
        expect(formatted,).not.toContain('src/target_two/leaving_module.rs',);
        /**
         The target folder the file that leaves lands in, whose index declares it.
         */
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'target_one',
            'mod.rs',
          ),
          'utf8',
        ),).toContain('pub mod leaving_module;',);
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'target_two',
            'leaving_module.rs',
          ),),
        ).toBe(false,);
      },
    },),

    it({
      name: 'rewrites a line whose end names a folder inside the moved one, so a parent folder with a nested folder still moves',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The data: the parent folder's module and the nested folder's module, which both land in one target folder, and the
         nested folder's own index row.
         */
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify({
            after_the_reformat: {
              placements: {
                parent_module: ['cli', 'target_folder', 'parent_module',],
                child_module: ['cli', 'target_folder', 'child_module',],
                other_module: ['cli', 'target_two', 'other_module',],
              },
              folder_placement: {
                'native/parent_folder': [{ target: 'cli/target_folder', files: 1, },],
                'native/parent_folder/child_folder': [{ target: 'cli/target_folder', files: 1, },],
                'native/parent_folder/other_folder': [{ target: 'cli/target_two', files: 1, },],
              },
              new_target_folders: {},
              rows_whose_file_is_gone: [],
            },
          }, null, 2,)}\n`,
        );
        /**
         The parent folder, its module and the nested folder the parent's index declares.
         */
        const root: string = join(
          fixture.root,
          'src',
          'native',
          'parent_folder',
        );
        await mkdir(
          join(
            root,
            'child_folder',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            root,
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder that holds a folder of its own.',
            '//! Why:',
            '//!  A parent folder whose index declares a nested folder, which the move carries with it.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `parent_module.rs`:',
            '//!   the parent folder\'s own module.',
            '//! - `child_folder/`:',
            '//!   the folder the parent index declares.',
            '',
            'pub mod parent_module;',
            'pub mod child_folder;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'parent_module.rs',
          ),
          '//! The parent folder\'s own module.\npub fn parent() {}\n',
        );
        await writeFile(
          join(
            root,
            'child_folder',
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder inside the parent folder.',
            '//! Why:',
            '//!  A nested folder whose one module uses the reader folder.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `child_module.rs`:',
            '//!   the nested folder\'s one module.',
            '',
            'pub mod child_module;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'child_folder',
            'child_module.rs',
          ),
          [
            '//! The nested folder\'s one module, which uses the reader folder and its sibling folder.',
            'use crate::parent_folder::other_folder::other_module::other;',
            'use crate::reader_folder::reader::read;',
            '/// Uses the reader folder and the sibling folder, so both lines that tolerate the pairs have their proof.',
            'pub fn child() { read(); other(); }',
            '',
          ].join('\n',),
        );
        /**
         The line the ledger holds for the use the nested folder makes of the reader folder, which has no link.
         */
        await appendAllowLines({
          fixture,
          lines: [
            'missing-link src/native/parent_folder/child_folder -> src/native/reader_folder',
            'missing-link src/native/parent_folder/child_folder -> src/native/parent_folder/other_folder',
          ],
        },);
        /**
         The second nested folder, whose one module lands in another target folder than the first nested folder's files.
         */
        await mkdir(
          join(
            root,
            'other_folder',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            root,
            'other_folder',
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The second folder inside the parent folder.',
            '//! Why:',
            '//!  A nested folder whose one module lands in another target folder than its sibling folder does.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `other_module.rs`:',
            '//!   the second nested folder\'s one module.',
            '',
            'pub mod other_module;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'other_folder',
            'other_module.rs',
          ),
          '//! The second nested folder\'s one module.\npub fn other() {}\n',
        );
        /**
         The refusal the move gave, which is the empty text when it moved.
         */
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/parent_folder',
            message: 'refactor(cli): the fixture parent folder moves with its nested folder',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        /**
         The ledger after the move, whose line names the target folder the nested folder's files landed in.
         */
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(refusal,).toBe('',);
        expect(allowList,).toContain('missing-link src/native/target_folder -> src/native/reader_folder',);
        expect(allowList,).toContain('missing-link src/native/target_folder -> src/native/target_two',);
        expect(allowList,).not.toContain('src/native/parent_folder/child_folder',);
      },
    },),

    it({
      name: 'rewrites a `missing-link` line at either end of a folder that goes to several target folders',
      fn: async () => {
        const fixture = await makeFixture();
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture\'s split folder moves whole',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        const missing: readonly string[] = allowList.split('\n',).filter(function isMissing(line): boolean {
          return line.startsWith('missing-link ',);
        },);
        /**
         The `missing-link` line from the reader folder, whose link the move wrote for both targets, so its finding is
         gone, and the line from the moved folder, whose target folders use the reader and hold no link to it yet, so its
         finding stands under the target folder's own name.
         */
        expect(missing,).toEqual([
          'missing-link src/native/target_one -> src/native/reader_folder',
          'missing-link src/native/target_one -> src/native/target_two',
        ],);
        expect(allowList,).not.toContain('src/native/split_folder',);
      },
    },),

    it({
      name: 'writes no fanned-out `link` line whose use stands only under a test-only item, so the folder still moves',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The moved folder's own link, which fans out into one line for each target folder whose files use its entry.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'uses',
          ),
          { recursive: true, },
        );
        await symlink(
          join(
            '..',
            '..',
            'testing',
          ),
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'uses',
            'testing',
          ),
          'dir',
        );
        /**
         A use of the link's entry that stands in production code, in the first target folder's file.
         */
        await addUseTo({
          fixture,
          file: 'split_folder/alpha.rs',
          use: 'crate::testing::test_support::fixture',
        });
        /**
         A use of the same entry that stands under `#[cfg(test)]`, in the second target folder's file, which the layout rules
         read as no use at all.
         */
        const beta: string = join(
          fixture.root,
          'src',
          'native',
          'split_folder',
          'beta.rs',
        );
        await writeFile(
          beta,
          `${await readFile(
            beta,
            'utf8',
          )}#[cfg(test)]
mod tests {
    use crate::testing::test_support::fixture;

    #[test]
    fn a_control() {
        let _ = fixture;
    }
}
`,
        );
        /**
         The ledger line the moved folder's link is written as, which fans out by target folder.
         */
        await appendAllowLines({
          fixture,
          lines: ['link src/native/split_folder/uses/testing not-a-source-folder',],
        },);
        /**
         The refusal the move gave, which is the empty text when it moved.
         */
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/split_folder',
            message: 'refactor(cli): the fixture split folder fans a link line over a test-only use',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        /**
         The ledger after the move, whose one line names the target folder whose production code uses the entry.
         */
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(refusal,).toBe('',);
        expect(allowList,).toContain('link src/native/target_one/uses/testing not-a-source-folder',);
        expect(allowList,).not.toContain('link src/native/target_two/uses/testing not-a-source-folder',);
      },
    },),

    it({
      name: 'records the file pair of every `missing-link` line beyond the first and of every `link` line beyond the first',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         A folder that names both target folders of the split folder and holds no link to it, so the move writes the
         link nowhere and the `missing-link` line fans out into one line per target folder.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'needs_both',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'needs_both',
            'needs_both.rs',
          ),
          [
            '//! The folder that names both target folders of the split folder and holds no link to it.',
            'use crate::split_folder::alpha::alpha;',
            'use crate::split_folder::beta::Beta;',
            '/// Uses both modules of the split folder.',
            'pub fn needs_both() { alpha(); let _ = Beta; }',
            '',
          ].join('\n',),
        );
        await appendAllowLines({
          fixture,
          lines: ['missing-link src/native/needs_both -> src/native/split_folder',],
        },);
        /**
         The split folder's own link to the group folder, which both of its target folders' files use, so the `link`
         line fans out into one line per target folder too.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'uses',
          ),
          { recursive: true, },
        );
        await symlink(
          join(
            '..',
            '..',
            'the_group',
          ),
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'uses',
            'the_group',
          ),
          'dir',
        );
        const beta: string = join(
          fixture.root,
          'src',
          'native',
          'split_folder',
          'beta.rs',
        );
        await writeFile(
          beta,
          [
            '//! The beta module, which goes to the second target.',
            'use crate::the_group::a_module::Named;',
            '/// The beta value, which names the group folder as well.',
            'pub struct Beta;',
            '/// Reads the group folder\'s own module.',
            'pub fn beta_reads_the_group() { let _ = Named; }',
            '',
          ].join('\n',),
        );
        /**
         The same use in the folder's first target folder, so both lines the `link` line fans out into stand.
         */
        const alpha: string = join(
          fixture.root,
          'src',
          'native',
          'split_folder',
          'alpha.rs',
        );
        await writeFile(
          alpha,
          [
            '//! The alpha module, which goes to the first target.',
            'use crate::reader_folder::reader_two::read_two;',
            'use crate::split_folder::beta::Beta;',
            'use crate::the_group::a_module::Named;',
            '/// Uses a sibling of its own folder, which the move sends to another target, and the group folder\'s module.',
            'pub fn alpha() { let _ = (read_two, super::beta::Beta, Named); }',
            '',
          ].join('\n',),
        );
        await appendAllowLines({
          fixture,
          lines: ['link src/native/split_folder/uses/the_group not-a-source-folder',],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture\'s split folder moves with a missing link and a link of its own',
        },),);
        /**
         The `missing-link` line the moved folder's files answer, the second of the two lines it fans out into, with the
         file that made the use and the moved file it named.
         */
        const missing: readonly AddedAllowLine[] = report.allowList?.added.filter(function isMissing(line): boolean {
          return line.line.startsWith('missing-link ',);
        },) ?? [];
        expect(missing,).toEqual([{
          line: 'missing-link src/native/needs_both -> src/native/target_two',
          usedBy: ['src/native/needs_both/needs_both.rs',],
          stoodBefore: ['src/native/split_folder/beta.rs',],
        }, {
          /**
           The pair the split makes visible between its own two target folders, which no link answers either.
           */
          line: 'missing-link src/native/target_one -> src/native/target_two',
          usedBy: ['src/native/split_folder/alpha.rs',],
          stoodBefore: ['src/native/split_folder/beta.rs',],
        },],);
        /**
         The `link` line the moved folder's own link answers, the second of the two lines it fans out into, with the
         moved files that used the group folder.
         */
        const links: readonly AddedAllowLine[] = report.allowList?.added.filter(function isLink(line): boolean {
          return line.line.startsWith('link ',);
        },) ?? [];
        expect(links,).toEqual([{
          line: 'link src/native/target_two/uses/the_group not-a-source-folder',
          usedBy: ['src/native/split_folder/beta.rs',],
          stoodBefore: ['src/native/split_folder/beta.rs',],
        },],);
        /**
         The list itself, which holds one line per target folder for each of the two shapes.
         */
        const allowText: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(allowText,).toContain('missing-link src/native/needs_both -> src/native/target_one',);
        expect(allowText,).toContain('missing-link src/native/needs_both -> src/native/target_two',);
        expect(allowText,).toContain('link src/native/target_one/uses/the_group not-a-source-folder',);
        expect(allowText,).toContain('link src/native/target_two/uses/the_group not-a-source-folder',);      },
    },),

    it({
      name: 'keeps the index a target folder already holds, its own `mod` lines and its own list, and gains the carried ones',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The target folder a move of another folder left standing: its own top doc, its own list and its own `mod` line,
         beside the file that line declares.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
            'standing_module.rs',
          ),
          '//! The module the standing index already declares.\npub fn standing() {}\n',
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
            'mod.rs',
          ),
          [
            '//! The target folder an earlier move filled.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `standing_module.rs`:',
            '//!   the module the earlier move left here.',
            '',
            'pub mod standing_module;',
            '',
          ].join('\n',),
        );
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture\'s split folder joins an index that already stands',
        },),);
        expect(report.splitIndexes.length,).toBe(2,);
        const second: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
            'mod.rs',
          ),
          'utf8',
        );
        /**
         The lines the standing index held, which it still holds: its own first sentence, its own `mod` line, and its
         own list entry with the sentence it wrote.
         */
        expect(second,).toContain('//! The target folder an earlier move filled.',);
        expect(second,).toContain('pub mod standing_module;');
        expect(second,).toContain('//! - `standing_module.rs`:',);
        expect(second,).toContain('//!   the module the earlier move left here.',);
        /**
         The lines the split carried into it, which follow the lines it held.
         */
        expect(second,).toContain('pub mod beta;');
        expect(second,).toContain('pub mod the_gamma;');
        expect(second,).toContain('pub use the_gamma::the_window as the_split_window;');
        expect(second.indexOf('pub mod standing_module;',),).toBeLessThan(second.indexOf('pub mod beta;',),);
        /**
         The list, which names every file the folder holds after the move, each once.
         */
        const listed: readonly string[] = second.split('\n',).filter(function isEntry(line): boolean {
          return line.trim().startsWith('//! - `',);
        },);
        expect(listed.length,).toBe(3,);
        expect(listed.join('\n',),).toContain('standing_module.rs',);
        expect(listed.join('\n',),).toContain('beta.rs',);
        expect(listed.join('\n',),).toContain('the_gamma.rs',);
      },
    },),

    it({
      name: 'carries a `mod` line with its visibility, its `#[cfg(test)]`, its `#[path]` and its doc lines, keeping the name the declaration gives and following the file',
      fn: async () => {
        const fixture = await makeFixture();
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture\'s split folder moves whole',
        },),);
        const first: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_one',
            'mod.rs',
          ),
          'utf8',
        );
        /**
         The declaration keeps the name the old index gave it: the module a `#[path]` declares is named by that line
         alone, and the file it reads is the attribute's own value, which follows the file to its target folder.
         */
        expect(first,).toContain([
          '/// The arm the fixture\'s index declares by a path of its own, which keeps the name its declaration gives.',
          '#[cfg(test)]',
          '#[path = "alpha_arm.rs"]',
          'pub(crate) mod extra_alpha;',
        ].join('\n',),);
        expect(first,).not.toContain('mod alpha_arm;',);
      },
    },),

    it({
      name: 'carries the gate the crate root put on a folder onto the declaration the move writes in its place',
      fn: async () => {
        const fixture = await makeSmallMoveFixture({
          declarations: ['the_folder',],
          placements: {
            the_reader: ['cli', 'the_moved', 'the_reader',],
          },
          folderPlacement: {
            'native/the_folder': [{ target: 'cli/the_moved', files: 2, },],
          },
          targetFolders: {
            the_moved: 'The small fixture\'s folder a test-only folder lands in.',
          },
          files: new Map([
            ['the_folder/mod.rs', [
              '//! The small fixture\'s folder whose root declaration is gated.',
              'pub mod the_reader;',
              '',
            ].join('\n',),],
            ['the_folder/the_reader.rs', '//! The module of the gated folder.\npub fn read() {}\n',],
          ],),
        },);
        /**
         The crate root as this crate writes a test-only folder: a doc line, the gate, and the declaration.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'lib.rs',
          ),
          [
            '//! The small fixture\'s crate root.',
            '/// The folder whose code only tests compile.',
            '#[cfg(test)]',
            'pub mod the_folder;',
            '',
          ].join('\n',),
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/the_folder',
          message: 'refactor(cli): the small fixture\'s gated folder moves whole',
        },),);
        const root: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'lib.rs',
          ),
          'utf8',
        );
        /**
         The declaration the move writes carries the gate: without it the folder's test-only modules compile into the
         release build, where the items they hold stand nowhere.
         */
        expect(root,).toContain('#[cfg(test)]\npub mod the_moved;',);
        expect(root,).not.toContain('pub mod the_folder;',);
      },
    },),

    it({
      name: 'leaves a super:: path alone where a second super:: stands before it',
      fn: async () => {
        /**
         A file that names a module of another folder through `super::super::<module>`, which a rewrite of `super::<module>`
         must not meet at its second `super::`: the path it would write is one super in front of a crate path.
         */
        expect(rewriteText({
          text: 'let inside = super::super::the_module::stands();\n',
          folder: 'the_folder',
          placements: [],
          paths: [],
          superRewrites: [{
            from: 'super::the_module',
            to: 'crate::the_shelf::the_target::the_module',
          },],
          bareFolder: true,
        },),).toBe('let inside = super::super::the_module::stands();\n',);
      },
    },),

    it({
      name: 'keeps the name a renamed module was written under, so no body naming it changes',
      fn: async () => {
        const fixture = await makeSmallMoveFixture({
          declarations: ['the_folder',],
          placements: {
            the_ledger: ['cli', 'the_moved', 'the_gaps',],
            the_reader: ['cli', 'the_moved', 'the_reader',],
          },
          folderPlacement: {
            'native/the_folder': [{ target: 'cli/the_moved', files: 3, },],
          },
          targetFolders: {
            the_moved: 'The small fixture\'s folder a renamed module lands in.',
          },
          files: new Map([
            ['the_folder/mod.rs', [
              '//! The small fixture\'s folder whose module takes another name where it lands.',
              '//!',
              '//! Files in this folder,',
              '//! each using only files listed before it:',
              '//!',
              '//! - `the_ledger.rs`:',
              '//!   the module that takes another name.',
              '//! - `the_reader.rs`:',
              '//!   the file that names it in a body.',
              '',
              'pub mod the_ledger;',
              'pub mod the_reader;',
              '',
            ].join('\n',),],
            ['the_folder/the_ledger.rs', '//! The module that takes another name.\npub fn note() {}\n',],
            ['the_folder/the_reader.rs', [
              '//! The file that names the renamed module in a body.',
              'use crate::the_folder::the_ledger;',
              '/// Names the module by the name the file wrote.',
              'pub fn read() { the_ledger::note(); }',
              '',
            ].join('\n',),],
          ],),
        },);
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/the_folder',
          message: 'refactor(cli): the small fixture\'s renamed module moves whole',
        },),);
        const reader: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'the_moved',
            'the_reader.rs',
          ),
          'utf8',
        );
        /**
         The `use` keeps the name the file wrote, and the body's bare name still names the module.
         */
        expect(reader,).toContain('use crate::the_moved::the_gaps as the_ledger;',);
        expect(reader,).toContain('the_ledger::note()',);
      },
    },),

    it({
      name: 'rewrites a path that names a module by the name a #[path] line declares in an index the move splits',
      fn: async () => {
        const fixture = await makeSmallMoveFixture({
          declarations: ['the_folder',],
          placements: {
            the_helpers_tests: ['cli', 'the_moved', 'the_helpers_tests',],
            the_reader: ['cli', 'the_moved', 'the_reader',],
            the_other: ['cli', 'the_other_target', 'the_other',],
          },
          folderPlacement: {
            'native/the_folder': [{ target: 'cli/the_moved', files: 4, },],
          },
          targetFolders: {
            the_moved: 'The small fixture\'s folder whose declared module lands beside its file.',
            the_other_target: 'The small fixture\'s second folder, which one file of the moved folder lands in.',
          },
          files: new Map([
            ['the_folder/mod.rs', [
              '//! The small fixture\'s folder whose module is declared by a name its file does not carry.',
              '//!',
              '//! Files in this folder,',
              '//! each using only files listed before it:',
              '//!',
              '//! - `the_helpers_tests.rs`:',
              '//!   the helpers, declared under another name.',
              '//! - `the_reader.rs`:',
              '//!   the file that names the declared name.',
              '',
              '#[path = "the_helpers_tests.rs"]',
              'pub(crate) mod the_helpers;',
              '',
              'pub mod the_reader;',
              'pub mod the_other;',
              '',
            ].join('\n',),],
            ['the_folder/the_helpers_tests.rs', '//! The helpers, declared under another name.\npub struct TheHelper;\n',],
            ['the_folder/the_other.rs', '//! The file that lands in the second target folder.\npub struct TheOther;\n',],
            ['the_folder/the_reader.rs', [
              '//! The file that names the declared name.',
              'use crate::the_folder::the_helpers::TheHelper;',
              '/// Names the declared name.',
              'pub fn read() -> Option<TheHelper> { None }',
              '',
            ].join('\n',),],
          ],),
        },);
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/the_folder',
          message: 'refactor(cli): the small fixture\'s declared module moves whole',
        },),);
        const reader: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'the_moved',
            'the_reader.rs',
          ),
          'utf8',
        );
        /**
         The path names the declared name, which the split index's move rewrites with the file's own target folder.
         */
        expect(reader,).toContain('use crate::the_moved::the_helpers::TheHelper;',);
        expect(reader,).not.toContain('crate::the_folder::',);
      },
    },),

    it({
      name: 'writes the path its own rewrite answered into an index whose list the move rewrites too',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The one-target folder's index with its list in the wrong order and one `pub use` line that names the folder
         whole: the move rewrites both, and the list's rewrite must not carry the text the rewrite already answered back
         to the folder the index left.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'source_folder',
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture\'s one-target folder.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `second_module.rs`:',
            '//!   the second module of the fixture.',
            '//! - `first_module.rs`:',
            '//!   the first module of the fixture.',
            '',
            'pub mod second_module;',
            'pub mod first_module;',
            '',
            'pub use crate::source_folder::second_module::Second;',
            '',
          ].join('\n',),
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the fixture\'s rewritten index moves whole',
        },),);
        const index: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'mod.rs',
          ),
          'utf8',
        );
        /**
         The `pub use` line the index's own rewrite answered, which a text read from disk leaves naming the folder the
         index never left.
         */
        expect(index,).toContain('pub use crate::target_folder::second_module::Second;',);
        expect(index,).not.toContain('crate::source_folder::second_module::Second',);
      },
    },),

    it({
      name: 'leaves the folder a quoted `include_str!` literal spells alone when a folder-form rewrite runs',
      fn: async () => {
        /**
         One literal that names a file by the folder it stands in, which the move's own include rewrite answered from the
         file's new folder: a folder-form rewrite of the folder's name must not reach into the quoted value.
         */
        expect(rewriteText({
          text: 'const THE_LIST: &str = include_str!("../source_guard/items_nameable_from_outside_release.txt");\n',
          folder: 'source_guard',
          placements: [],
          paths: [{
            from: 'source_guard/',
            to: 'checking_the_source_tree_against_the_rules/',
          },],
          bareFolder: true,
        },),).toBe('const THE_LIST: &str = include_str!("../source_guard/items_nameable_from_outside_release.txt");\n',);
      },
    },),

    it({
      name: 'rewrites a brace group that names several of a moved folder\'s own re-exports under the folder\'s new path',
      fn: async () => {
        const fixture = await makeSmallMoveFixture(NESTED_REEXPORT_FIXTURE,);
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/health',
          message: 'refactor(cli): the small fixture\'s folder moves whole',
        },),);
        /**
         The moved file that names two names the outer folder's own index re-exports in one brace group: the group writes
         the folder's path and no module of it, so the per-name rewrites reach no such line.
         */
        const report: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'the_doctor_report',
            'the_doctor_report_lines.rs',
          ),
          'utf8',
        );
        expect(report,).toContain('use crate::the_zfs_route::{',);
        expect(report,).not.toContain('crate::health::',);
      },
    },),

    it({
      name: 'leaves a sibling whose name begins another sibling\'s name unrewritten when the shorter one is renamed',
      fn: async () => {
        const fixture = await makeSmallMoveFixture(ALPHA_AND_ALPHA_EXTRA_FIXTURE,);
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/alpha_folder',
          message: 'refactor(cli): the small fixture\'s renamed module moves whole',
        },),);
        /**
         The file that names the sibling which keeps its name, whose name begins the renamed sibling's name: the rewrite
         of the short name reaches no path of the longer one.
         */
        const reader: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'the_alpha',
            'reader.rs',
          ),
          'utf8',
        );
        expect(reader,).toContain('super::alpha_extra::Extra;',);
        expect(reader,).toContain('super::the_alpha::Alpha;',);
      },
    },),

    it({
      name: 'rewrites a `#[path]` value that spells a path from the old folder into the sibling\'s path from the new one',
      fn: async () => {
        const fixture = await makeSmallMoveFixture(SPELLED_PATH_FIXTURE,);
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/directory_a',
          message: 'refactor(cli): the small fixture\'s spelling folder moves whole',
        },),);
        /**
         The declaring file, whose `#[path]` spells the way from the folder it stood in before the move.
         */
        const owner: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'the_owner',
            'the_record.rs',
          ),
          'utf8',
        );
        expect(owner,).toContain('#[path = "held_record_tests.rs"]',);
        expect(owner,).not.toContain('directory_b',);
      },
    },),

    it({
      name: 'renames a module whose name ends the folder\'s own name, and writes the folder\'s path in front of it once',
      fn: async () => {
        /**
         The module of the moved folder whose own name ends the folder's: rewriting the folder's path where it stands at
         the end of the module's name renames the module instead, and the path takes the folder's segments twice.
         */
        const placements: readonly FilePlacement[] = [
          {
            source: 'markdown/policy_markdown.rs',
            module: 'policy_markdown',
            target: 'running_every_check_in_order/fixing_markdown_in_process/policy_running_every_check_in_order.rs',
            targetModule: 'policy_running_every_check_in_order',
            targetFolder: 'fixing_markdown_in_process',
            modulePath: 'running_every_check_in_order::fixing_markdown_in_process',
            shelf: 'running_every_check_in_order',
            crate: 'cli',
            rule: 'the planning data\'s row for this module',
          },
        ];
        expect(rewriteText({
          text: 'use crate::markdown::policy_markdown::{A};\n',
          folder: 'markdown',
          placements,
          paths: [],
          reexports: [
            {
              from: 'crate::markdown::',
              to: 'crate::running_every_check_in_order::fixing_markdown_in_process::',
            },
            {
              from: 'markdown::',
              to: 'running_every_check_in_order::fixing_markdown_in_process::',
            },
          ],
          bareFolder: true,
        },),).toBe('use crate::running_every_check_in_order::fixing_markdown_in_process::policy_running_every_check_in_order::{A};\n',);
      },
    },),

    it({
      name: 'writes the path of a module that lands under a shelf once, and never prefixes the target folder a second time',
      fn: async () => {
        /**
         One module of a folder that moves bodily under a shelf: its target folder is the shelf's child, so every line
         that names it takes the shelf's segments in front, and a line that names the module itself takes them once.
         */
        const placements: readonly FilePlacement[] = [
          {
            source: 'the_zfs_kernel_gate/gate_verdict.rs',
            module: 'gate_verdict',
            target: 'the_parts_that_run_as_root_and_the_scans_they_make/the_zfs_kernel_gate/gate_verdict.rs',
            targetModule: 'gate_verdict',
            targetFolder: 'the_zfs_kernel_gate',
            modulePath: 'the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate',
            shelf: 'the_parts_that_run_as_root_and_the_scans_they_make',
            crate: 'cli',
            rule: 'the planning data\'s row for this module',
          },
        ];
        expect(rewriteText({
          text: 'use crate::the_zfs_kernel_gate::gate_verdict::LiveGate;\n',
          folder: 'the_zfs_kernel_gate',
          placements,
          paths: [],
          bareFolder: true,
        },),).toBe('use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::gate_verdict::LiveGate;\n',);
      },
    },),

    it({
      name: 'rewrites an `include_str!` path the file writes across lines, keeping the lines around it',
      fn: async () => {
        /**
         One included file a moved file reads, whose path the file writes on a line of its own below the macro's name:
         the literal names the same file from the folder the file lands in, and the lines the file wrote stand.
         */
        /**
         The text one Rust file holds after a formatter laid its macro call out over three lines, which is how a later
         move meets the call its earlier move rewrote.
         */
        const text: string = 'const TABLE: &str = include_str!(\n    "repository_link_shared_table.json"\n);\n';
        const includes: ReadonlyMap<string, string> = includeRewritesOf({
          source: 'rules_about_what_a_command_may_do/repository_link_probe_tests.rs',
          newSource: 'rules_about_what_a_command_may_do/checking_the_repository_link/repository_link_probe_tests.rs',
          text,
          movedPaths: new Map([
            ['rules_about_what_a_command_may_do/repository_link_shared_table.json', 'the_fixtures_and_controls/repository_link_shared_table.json'],
          ],),
        },);
        expect(rewriteText({
          text,
          folder: 'rules_about_what_a_command_may_do',
          placements: [],
          paths: [],
          includes,
          bareFolder: true,
        },),).toBe('const TABLE: &str = include_str!(\n    "../../the_fixtures_and_controls/repository_link_shared_table.json"\n);\n',);
      },
    },),

    it({
      name: 'rewrites a `#[path]` value that spells a path from the old folder into the sibling\'s path from the new one',
      fn: async () => {
        /**
         Two files of one crate whose `#[path]` spells the way from the old folder: the declaring file and the sibling
         land in one target folder, so the value becomes the sibling's bare name there.
         */
        const placements: readonly FilePlacement[] = [
          {
            source: 'transaction/transaction_owner.rs',
            module: 'transaction_owner',
            target: 'waits_logs_names_and_checksums_used_everywhere/who_owns_a_transaction_folder/owner_record_of_a_folder.rs',
            targetModule: 'owner_record_of_a_folder',
            targetFolder: 'who_owns_a_transaction_folder',
            modulePath: 'waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder',
            shelf: 'waits_logs_names_and_checksums_used_everywhere',
            crate: 'cli',
            rule: 'the planning data\'s row for this module',
          },
          {
            source: 'landing/held_push_holder_and_verdict_tests.rs',
            module: 'held_push_holder_and_verdict_tests',
            target: 'waits_logs_names_and_checksums_used_everywhere/who_owns_a_transaction_folder/held_push_holder_and_verdict_tests.rs',
            targetModule: 'held_push_holder_and_verdict_tests',
            targetFolder: 'who_owns_a_transaction_folder',
            modulePath: 'waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder',
            shelf: 'waits_logs_names_and_checksums_used_everywhere',
            crate: 'cli',
            rule: 'the sidecar rule, which follows transaction_owner',
          },
        ];
        expect(await pathAttributeRewritesOf({
          source: 'src/transaction/transaction_owner.rs',
          placements,
        },),).toContainEqual({
          from: '#[path = "../landing/held_push_holder_and_verdict_tests.rs"]',
          to: '#[path = "held_push_holder_and_verdict_tests.rs"]',
        },);
        /**
         The same value written into one file's text, which is how a move writes it.
         */
        expect(rewriteText({
          text: '#[path = "../landing/held_push_holder_and_verdict_tests.rs"]\nmod held_record_tests;\n',
          folder: 'transaction',
          placements,
          paths: [],
          pathAttributes: await pathAttributeRewritesOf({
            source: 'src/transaction/transaction_owner.rs',
            placements,
          },),
          bareFolder: true,
        },),).toBe('#[path = "held_push_holder_and_verdict_tests.rs"]\nmod held_record_tests;\n',);
      },
    },),

    it({
      name: 'leaves the crate root naming no folder a move takes out of it, whatever visibility its declaration had',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The crate root as this crate writes one of its folders' declarations: `pub(crate)`, with a doc and a gate above
         it, which the move removes with the declaration rather than leaving them above another item.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'lib.rs',
          ),
          [
            '//! The fixture\'s crate root.',
            '/// What one folder of the fixture does.',
            'pub mod grouped_source;',
            '',
            '/// The wrapper\'s own two commands.',
            '/// It is Linux only.',
            '#[cfg(target_os = "linux")]',
            'pub(crate) mod source_folder;',
            '',
          ].join('\n',),
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the fixture\'s pub(crate) folder moves out of the root',
        },),);
        const root: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'lib.rs',
          ),
          'utf8',
        );
        expect(root,).not.toContain('mod source_folder;',);
        /**
         The gate the old declaration carried rides with the new one: a folder the root gates is gated wherever its files
         land, or its test-only modules compile into the release build.
         */
        expect(root,).toContain('#[cfg(target_os = "linux")]\npub mod target_folder;',);
        expect(root,).toContain('pub mod grouped_source;',);
      },
    },),

    it({
      name: 'rewrites a `super::` path whose sibling stays in the folder under another module name',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         A file of the split folder naming the sibling that lands beside it under another name: `super::` reaches the
         name the declaration takes, not the one the file writes now.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'beta.rs',
          ),
          [
            '//! The beta module, which goes to the second target.',
            '/// The beta value.',
            'pub struct Beta;',
            '/// Names the item the sibling lands beside it with.',
            'pub fn beta_reads_the_renamed_sibling() { let _ = super::gamma::Gamma; }',
            '',
          ].join('\n',),
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture\'s split folder moves whole',
        },),);
        const beta: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
            'beta.rs',
          ),
          'utf8',
        );
        expect(beta,).toContain('super::the_gamma::Gamma',);
        expect(beta,).not.toContain('super::gamma::Gamma',);
      },
    },),

    it({
      name: 'writes the `#[path]` of a sibling that lands in another folder as that sibling\'s path from the attribute\'s own folder',
      fn: async () => {
        /**
         Two files of one moved folder, the first declaring the second by a `#[path]` of its own, which the placement
         data sends to another target folder.
         */
        const placements: readonly FilePlacement[] = [
          {
            source: 'repair/package_repair_cargo.rs',
            module: 'package_repair_cargo',
            target: 'fix_packages_after_copying_a_folder/repairing_installed_packages/package_repair_cargo.rs',
            targetModule: 'package_repair_cargo',
            targetFolder: 'repairing_installed_packages',
            modulePath: 'fix_packages_after_copying_a_folder::repairing_installed_packages',
            shelf: 'fix_packages_after_copying_a_folder',
            crate: 'cli',
            rule: 'the planning data\'s row for this module',
          },
          {
            source: 'repair/package_repair_cargo_hand_over.rs',
            module: 'package_repair_cargo_hand_over',
            target: 'the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_cargo_hand_over.rs',
            targetModule: 'package_repair_cargo_hand_over',
            targetFolder: 'repairs_the_service_runs_for_a_new_worktree',
            modulePath: 'the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree',
            shelf: 'the_background_commit_helper',
            crate: 'cli',
            rule: 'the planning data\'s row for this module',
          },
          {
            source: 'repair/package_repair.rs',
            module: 'package_repair',
            target: 'fix_packages_after_copying_a_folder/repairing_installed_packages/package_repair.rs',
            targetModule: 'package_repair',
            targetFolder: 'repairing_installed_packages',
            modulePath: 'fix_packages_after_copying_a_folder::repairing_installed_packages',
            shelf: 'fix_packages_after_copying_a_folder',
            crate: 'cli',
            rule: 'the planning data\'s row for this module',
          },
        ];
        /**
         One rewrite: the sibling that lands in its own folder keeps its bare name and needs none, and the one that lands
         in another folder takes the path from that folder.
         */
        expect(await pathAttributeRewritesOf({
          source: 'src/repair/package_repair_cargo.rs',
          placements,
        },),).toEqual([{
          from: '#[path = "package_repair_cargo_hand_over.rs"]',
          to: '#[path = "../../the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_cargo_hand_over.rs"]',
        },],);
        /**
         The same value written into one file's text, which is how a move writes it.
         */
        expect(rewriteText({
          text: '#[path = "package_repair_cargo_hand_over.rs"]\npub(crate) mod hand_over;\n',
          folder: 'repair',
          placements,
          paths: [],
          pathAttributes: await pathAttributeRewritesOf({
            source: 'src/repair/package_repair_cargo.rs',
            placements,
          },),
          bareFolder: true,
        },),).toBe('#[path = "../../the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_cargo_hand_over.rs"]\npub(crate) mod hand_over;\n',);
      },
    },),

    it({
      name: 'merges a folder\'s index into an index the tree already holds before the move',
      fn: async () => {
        const fixture = await makeFixture();
        await twoFoldersSharingOneTarget({ fixture, standingIndex: true, });
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/first_source',
          message: 'refactor(cli): the fixture\'s first source folder moves into an index that stands before it',
        },),);
        expect(report.index.map(function path(one): string {
          return one.path;
        },),).toEqual(['src/native/target_folder/mod.rs',],);
        /**
         The one index the folder holds, which keeps the top doc it had before the move, keeps the `mod` line its own
         file needs, and lists both files in the dependency order.
         */
        const index: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'mod.rs',
          ),
          'utf8',
        );
        expect(index,).toContain('//!  The target folder an earlier round filled.',);
        expect(index,).not.toContain('The first_source folder of the fixture.',);
        expect(index,).toContain('pub mod standing_module;',);
        expect(index,).toContain('pub mod first_source_module;',);
        expect(index.indexOf('`first_source_module.rs`',),).toBeLessThan(index.indexOf('`standing_module.rs`',),);
        expect((await readdir(join(
          fixture.root,
          'src',
          'native',
          'target_folder',
        ),)).toSorted(),).toEqual(['first_source_module.rs', 'mod.rs', 'standing_module.rs',],);
      },
    },),

    it({
      name: 'merges a second folder\'s index into the index an earlier move wrote, in the dependency order',
      fn: async () => {
        const fixture = await makeFixture();
        await twoFoldersSharingOneTarget({ fixture, });
        /**
         The first move, which writes the target folder's index, and the second, whose own index lands on it.
         */
        const first: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/first_source',
          message: 'refactor(cli): the fixture\'s first source folder moves',
        },),);
        expect(first.index.map(function path(one): string {
          return one.path;
        },),).toEqual(['src/native/target_folder/mod.rs',],);
        const second: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/second_source',
          message: 'refactor(cli): the fixture\'s second source folder moves into the index that stands',
        },),);
        expect(second.index.map(function path(one): string {
          return one.path;
        },),).toEqual(['src/native/target_folder/mod.rs',],);
        /**
         The one index the target folder holds, which is the first move's top doc and list, the second folder's `mod`
         line after the first, and a list in the dependency order rather than the order the two moves arrived in.
         */
        const index: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'mod.rs',
          ),
          'utf8',
        );
        expect(index,).toContain('//!  The first_source folder of the fixture.',);
        expect(index,).not.toContain('The second_source folder of the fixture.',);
        expect(index.indexOf('pub mod first_source_module;',),).toBeLessThan(index.indexOf('pub mod second_source_module;',),);
        expect(index.indexOf('`first_source_module.rs`',),).toBeLessThan(index.indexOf('`second_source_module.rs`',),);
        /**
         The folder itself, which holds one index and the two modules and no second index file.
         */
        expect((await readdir(join(
          fixture.root,
          'src',
          'native',
          'target_folder',
        ),)).toSorted(),).toEqual(['first_source_module.rs', 'mod.rs', 'second_source_module.rs',],);
      },
    },),

    it({
      name: 'refuses a line the merge into a standing index cannot place, naming the folder that brought it',
      fn: async () => {
        const fixture = await makeFixture();
        await twoFoldersSharingOneTarget({ fixture, secondIndexNamesNothingPlaced: true, });
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/first_source',
          message: 'refactor(cli): the fixture\'s first source folder moves',
        },),);
        let refused: unknown;
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/second_source',
            message: 'refactor(cli): the fixture\'s second source folder is refused',
          },),);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refused as Error).message,).toContain('The index of \'native/second_source\' holds',);
        expect((refused as Error).message,).toContain('a_module_nothing_places');
      },
    },),

    it({
      name: 'writes the `#[path]` of a sibling that lands in another target folder through the move itself',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         A row that sends one file of the split folder to the other target folder than its own folder's files, so the
         `#[path]` line of the file that declares it names a sibling that is no longer beside it.
         */
        const data = JSON.parse(await readFile(
          fixture.dataPath,
          'utf8',
        ),) as { after_the_reformat: { placements: Record<string, readonly string[]>; folder_placement: Record<string, unknown>; new_target_folders: Record<string, unknown>; rows_whose_file_is_gone: readonly unknown[]; }; };
        data.after_the_reformat.placements.an_arm = ['cli', 'target_one', 'an_arm',];
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify(data, null, 2,)  }\n`,
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'an_arm.rs',
          ),
          '//! The arm the fixture beta module declares by a path of its own, which lands in the other target.\npub fn the_arm() {}\n',
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'beta.rs',
          ),
          [
            '//! The beta module, which goes to the second target.',
            '/// The beta value.',
            'pub struct Beta;',
            '#[cfg(test)]',
            '#[path = "an_arm.rs"]',
            'pub(crate) mod an_arm;',
            '',
          ].join('\n',),
        );
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves with an arm of its own',
        },),);
        expect(report.placements.filter(function isTheArm(placement): boolean {
          return placement.module === 'an_arm';
        },).map(function target(placement): string {
          return placement.target;
        },),).toEqual(['native/target_one/an_arm.rs',],);
        /**
         The moved file's own text, whose `#[path]` names the arm by its path from the folder the attribute's file now
         stands in.
         */
        const moved: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
            'beta.rs',
          ),
          'utf8',
        );
        expect(moved,).toContain('#[path = "../target_one/an_arm.rs"]',);
        expect(moved,).not.toContain('#[path = "an_arm.rs"]',);
      },
    },),

    it({
      name: 'widens a `pub(super)` or `pub(in ...)` item a user reaches from another target folder, and leaves one whose users land beside it',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         Three narrow items in the split folder's second target folder: one a file of the first target folder names, one a
         file of the folder that stands still names, and one only its own folder's files name.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'beta.rs',
          ),
          [
            '//! The beta module, which goes to the second target.',
            '/// The beta value.',
            'pub struct Beta;',
            '/// A function a file of the other target folder names.',
            'pub(super) fn named_from_the_other_target() {}',
            '/// A function a file of the folder that stands still names.',
            'pub(in crate::split_folder) fn named_from_outside_the_folder() {}',
            '/// A function only its own folder\'s files name.',
            'pub(super) fn named_beside_it() {}',
            '/// A function another folder writes only as the name of its own item.',
            'pub(super) fn a_name_another_folder_has_its_own() {}',
            '/// A type whose restricted field takes the visibility the type ends with.',
            'pub(crate) struct Carried {',
            '    /// A field only its own module names today.',
            '    pub(super) kept_beside_it: u8,',
            '}',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'gamma.rs',
          ),
          [
            '//! The gamma module, which takes another name in its target folder.',
            '/// The gamma value.',
            'pub struct Gamma;',
            '/// Names the item its own target folder holds.',
            'pub fn gamma_reads_the_sibling() { crate::split_folder::beta::named_beside_it(); }',
            '',
          ].join('\n',),
        );
        /**
         The two users that stand in other folders after the move.
         */
        const alphaFile: string = join(
          fixture.root,
          'src',
          'native',
          'split_folder',
          'alpha.rs',
        );
        const alphaText: string = await readFile(
          alphaFile,
          'utf8',
        );
        await writeFile(
          alphaFile,
          [
            alphaText.trimEnd(),
            '/// Names an item of the folder\'s other target folder.',
            'pub fn alpha_reads_the_other_target() { crate::split_folder::beta::named_from_the_other_target(); }',
            '',
          ].join('\n',),
        );
        const readerFile: string = join(
          fixture.root,
          'src',
          'native',
          'reader_folder',
          'reader.rs',
        );
        const readerText: string = await readFile(
          readerFile,
          'utf8',
        );
        /**
         A file of the folder that stands still, which writes the same name as one of its own items and never names the
         moved folder's item of that name.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'reader_five.rs',
          ),
          [
            '//! The folder that writes a name its own item carries.',
            '/// The folder\'s own item, whose name the moved folder also carries.',
            'pub fn a_name_another_folder_has_its_own() {}',
            '/// Uses its own item only.',
            'pub fn reader_reads_its_own() { a_name_another_folder_has_its_own(); }',
            '',
          ].join('\n',),
        );
        await writeFile(
          readerFile,
          [
            readerText.trimEnd(),
            '/// Names an item the moved folder declares for its own subtree.',
            'pub fn reader_names_it() { crate::split_folder::beta::named_from_outside_the_folder(); }',
            '',
          ].join('\n',),
        );
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture\'s split folder widens what its users reach',
        },),);
        /**
         The two widenings, each with the user of another folder that proved it.
         */
        expect(report.widened.map(function line(one): string {
          return `${one.file}:${String(one.line,)} ${one.item} -> ${one.usedBy} in ${one.folder}`;
        },),).toEqual([
          'src/native/split_folder/beta.rs:5 named_from_the_other_target -> src/native/split_folder/alpha.rs in target_one',
          'src/native/split_folder/beta.rs:7 named_from_outside_the_folder -> src/native/reader_folder/reader.rs in native/reader_folder',
          'src/native/split_folder/beta.rs:11 a_name_another_folder_has_its_own -> src/native/reader_folder/reader_five.rs in native/reader_folder',
        ],);
        /**
         The moved file, whose two reached items are `pub(crate)` and whose own folder's item stands as it was.
         */
        const moved: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
            'beta.rs',
          ),
          'utf8',
        );
        expect(moved,).toContain('pub(crate) fn named_from_the_other_target() {}',);
        expect(moved,).toContain('pub(crate) fn named_from_outside_the_folder() {}',);
        expect(moved,).toContain('pub(super) fn named_beside_it() {}',);
        /**
         The item a folder writes only as the name of its own item, which the word rule widens too: that is the upper
         bound the run takes, and it is printed with its proof so a reader sees the file it counted.
         */
        expect(moved,).toContain('pub(crate) fn a_name_another_folder_has_its_own() {}',);
        expect(report.widened.some(function isTheNameOnly(one): boolean {
          return (one.item === 'a_name_another_folder_has_its_own')
            && (one.usedBy === 'src/native/reader_folder/reader_five.rs');
        },),).toBe(true,);
        /**
         The restricted field, which takes the visibility its type ends with, and the counts the run prints.
         */
        expect(moved,).toContain('pub(crate) kept_beside_it: u8,',);
        expect(report.widening,).toEqual({
          lines: 3,
          outsideTests: 3,
          fields: 1,
        },);
      },
    },),

    it({
      name: 'carries a `use` item with an alias, renames the module it names and keeps the alias',
      fn: async () => {
        const fixture = await makeFixture();
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture\'s split folder moves whole',
        },),);
        const second: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
            'mod.rs',
          ),
          'utf8',
        );
        expect(second,).toContain('pub use the_gamma::the_window as the_split_window;',);
        expect(second,).not.toContain('pub use gamma::the_window',);
      },
    },),

    it({
      name: 'rewrites a path that names an item the old index re-exported to the folder that now carries the re-export',
      fn: async () => {
        const fixture = await makeFixture();
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture\'s split folder moves whole',
        },),);
        const reader: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'reader_four.rs',
          ),
          'utf8',
        );
        expect(reader,).toContain('use crate::target_two::the_split_window;',);
        expect(reader,).not.toContain('crate::split_folder::',);
      },
    },),

    it({
      name: 'refuses an index the splitting module cannot split, naming the line and its reason, and writes nothing',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The old index with one more `mod` line, which names a file no placement holds.
         */
        const index = join(
          fixture.root,
          'src',
          'native',
          'split_folder',
          'mod.rs',
        );
        const text: string = await readFile(
          index,
          'utf8',
        );
        await writeFile(
          index,
          `${text}pub mod a_module_no_row_places;\n`,
        );
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        let refused: unknown;
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/split_folder',
            message: 'refactor(cli): a move that is refused',
          },),);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refused as Error).message,).toContain('The index of \'native/split_folder\' holds the line',);
        expect((refused as Error).message,).toContain('it names no placed module: pub mod a_module_no_row_places;',);
        expect((refused as Error).message,).toContain('holds the line 35 that this reading cannot split',);
        /**
         The tree, which no move was started on, and the stand-in `git`, which no commit was asked for.
         */
        expect([...await treeOf({ root: fixture.root, },),],).toEqual([...before,],);
        const calls = await gitCalls({ log: fixture.gitLog, },);
        expect(calls.some(function isCommit(words): boolean {
          return words[0] === 'commit';
        },),).toBe(false,);
      },
    },),

    it({
      name: 'answers a dry run of such a folder with each target folder and the lines its index carries, and writes nothing',
      fn: async () => {
        const fixture = await makeFixture();
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          dryRun: true,
          message: 'refactor(cli): a dry run of the split folder',
        },),);
        expect(report.splitIndexes.map(function one(split): string {
          return `${split.targetFolder}: ${split.carried.filter(function line(text): boolean {
            return text !== '';
          },).join(' | ')}`;
        },),).toEqual([
          'target_one: /// The arm the fixture\'s index declares by a path of its own, which keeps the name its declaration gives. | #[cfg(test)] | #[path = "alpha_arm.rs"] | pub(crate) mod extra_alpha; | pub mod alpha; | pub use alpha::alpha;',
          'target_two: pub mod beta; | pub mod the_gamma; | pub use the_gamma::the_window as the_split_window;',
        ],);
        expect(report.removed,).toEqual(['src/native/split_folder/mod.rs',],);
        expect(report.targetFolders,).toEqual(['target_one', 'target_two',],);
        /**
         The tree, which a dry run leaves as it met it, and the stand-in `git`, which no commit was asked for.
         */
        expect([...await treeOf({ root: fixture.root, },),],).toEqual([...before,],);
        const calls = await gitCalls({ log: fixture.gitLog, },);
        expect(calls.some(function isCommit(words): boolean {
          return words[0] === 'commit';
        },),).toBe(false,);
      },
    },),

    //endregion The refusals

    //region The whole path, and the level it takes

    it({
      name: 'moves a folder of a group, a lifted library and a folded one to their whole paths, and takes the source root\'s level with the crate root files and the manifest',
      fn: async () => {
        const fixture = await makeFixture();
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/grouped_source',
          message: 'refactor(cli): the fixture\'s grouped folder moves into the group the data gives it',
        },),);
        /**
         Each moved path, by the file it moves.
         */
        const moved: ReadonlyMap<string, string> = new Map(report.moved.map(function pair(path): [string, string] {
          return [path.from, path.to,];
        },),);
        expect(moved.get('src/native/grouped_source/grouped_module.rs',),).toBe('src/a_group_of_two_folders/a_group_folder/grouped_module.rs',);
        expect(moved.get('src/native/grouped_source/lifted_module.rs',),).toBe('src/a_lifted_crate/a_lifted_folder/lifted_module.rs',);
        expect(moved.get('src/native/grouped_source/folded_module.rs',),).toBe('src/a_folded_shelf/a_folded_folder/folded_module.rs',);
        /**
         The level the move takes: the crate root's two files and every other entry of the source root move up with it.
         */
        expect(moved.get('src/native/lib.rs',),).toBe('src/lib.rs',);
        expect(moved.get('src/native/main.rs',),).toBe('src/main.rs',);
        expect(moved.get('src/native/source_folder/first_module.rs',),).toBe('src/source_folder/first_module.rs',);
        expect(report.levelTake?.entries,).toBeGreaterThan(0,);
        /**
         The manifest's two paths, which follow the files they name.
         */
        const manifest: string = await readFile(
          join(
            fixture.root,
            'Cargo.toml',
          ),
          'utf8',
        );
        expect(manifest,).toContain('path = "src/lib.rs"',);
        expect(manifest,).toContain('path = "src/main.rs"',);
        expect(manifest,).not.toContain('src/native/',);
        /**
         The crate root, which gives the moved folder's declaration to its shelf and declares the other two levels.
         */
        const crateRoot: string = await readFile(
          join(
            fixture.root,
            'src',
            'lib.rs',
          ),
          'utf8',
        );
        expect(crateRoot,).not.toContain('pub mod grouped_source;');
        expect(crateRoot,).toContain('pub mod a_group_of_two_folders;');
        expect(crateRoot,).toContain('pub mod a_lifted_crate;');
        expect(crateRoot,).toContain('pub mod a_folded_shelf;');
        expect(crateRoot,).toContain('The fixture\'s group of two folders.',);
        /**
         Each shelf's own index, which the move writes: the shelf's one-sentence purpose and its child folder's line.
         */
        const group: string = await readFile(
          join(
            fixture.root,
            'src',
            'a_group_of_two_folders',
            'mod.rs',
          ),
          'utf8',
        );
        expect(group,).toBe('//! The fixture\'s group of two folders.\n\npub mod a_group_folder;\n',);
        const folded: string = await readFile(
          join(
            fixture.root,
            'src',
            'a_folded_shelf',
            'mod.rs',
          ),
          'utf8',
        );
        expect(folded,).toContain('pub mod a_folded_folder;');
        const lifted: string = await readFile(
          join(
            fixture.root,
            'src',
            'a_lifted_crate',
            'mod.rs',
          ),
          'utf8',
        );
        expect(lifted,).toContain('pub mod a_lifted_folder;');
        /**
         The folder the level took, which holds nothing once every entry has moved.
         */
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
          ),),
        ).toBe(false,);
        /**
         The commit, which names both ends of the move, the manifest and the shelf's index.
         */
        const calls = await gitCalls({ log: fixture.gitLog, },);
        const commit = calls.find(function isCommit(words): boolean {
          return words[0] === 'commit';
        },);
        expect(commit,).toContain('src/lib.rs',);
        expect(commit,).toContain('src/native/lib.rs',);
        expect(commit,).toContain('Cargo.toml',);
        expect(commit,).toContain('src/a_group_of_two_folders/mod.rs',);
      },
    },),

    it({
      name: 'moves a folder standing at an older reading of its place in one move, its paths and its links following',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The folder as an older reading leaves it: a folder named for a folded crate, holding the folder its row sends
         to the shelf, and a link of its own.
         */
        const older = join(
          fixture.root,
          'src',
          'native',
          'a_folded_crate',
          'a_folded_folder',
        );
        await mkdir(
          join(older, 'uses',),
          { recursive: true, },
        );
        await writeFile(
          join(older, 'folded_module.rs',),
          '//! The module one row sends to the shelf the group file gives it.\nuse crate::testing::test_support::fixture;\npub fn folded() { fixture(); }\n',
        );
        await symlink(
          join(
            '..',
            '..',
            '..',
            'testing',
          ),
          join(older, 'uses', 'testing',),
          'dir',
        );
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/a_folded_crate/a_folded_folder',
          message: 'refactor(cli): the fixture folder an older reading left under a folded name is regrouped',
        },),);
        const moved: ReadonlyMap<string, string> = new Map(report.moved.map(function pair(path): [string, string] {
          return [path.from, path.to,];
        },),);
        expect(moved.get('src/native/a_folded_crate/a_folded_folder/folded_module.rs',),).toBe('src/a_folded_shelf/a_folded_folder/folded_module.rs',);
        expect(moved.get('src/native/a_folded_crate/a_folded_folder/uses/testing',),).toBe('src/a_folded_shelf/a_folded_folder/uses/testing',);
        /**
         The one commit the move made, with both ends of the moved file on its pathspecs.
         */
        const calls = await gitCalls({ log: fixture.gitLog, },);
        const commits = calls.filter(function isCommit(words): boolean {
          return words[0] === 'commit';
        },);
        expect(commits.length,).toBe(1,);
        expect(commits[0],).toContain('src/native/a_folded_crate/a_folded_folder/folded_module.rs',);
        expect(commits[0],).toContain('src/a_folded_shelf/a_folded_folder/folded_module.rs',);
      },
    },),

    it({
      name: 'places a file that already stands at its row\'s target and moves nothing, and commits nothing when every file of the folder stands there',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The folder a move already made, which stands at the whole path its rows give it.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
          ),
          { recursive: true, },
        );
        for (const file of ['first_module.rs', 'second_module.rs', 'mod.rs',]) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          await writeFile(
            join(
              fixture.root,
              'src',
              'native',
              'target_folder',
              file,
            ),
            // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
            await readFile(join(
              fixture.root,
              'src',
              'native',
              'source_folder',
              file,
            ), 'utf8',),
          );
        }
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/target_folder',
          message: 'refactor(cli): a folder that already stands at its target',
        },),);
        expect(report.nothingToMove,).toBe(true,);
        expect(report.commit,).toBeUndefined();
        expect(report.moved.every(function identity(path): boolean {
          return path.from === path.to;
        },),).toBe(true,);
        /**
         The stand-in `git`, which was asked for nothing: no stage, no commit.
         */
        const calls = await gitCalls({ log: fixture.gitLog, },);
        expect(calls.some(function isCommit(words): boolean {
          return words[0] === 'commit';
        },),).toBe(false,);
      },
    },),

    //endregion The whole path, and the level it takes

    //region The allow list's lines for a folder that becomes several folders

    it({
      name: 'writes one `names-group` line, for the only target folder whose files name the group, with its proof',
      fn: async () => {
        const fixture = await makeFixture();
        await addUseTo({
          fixture,
          file: 'split_folder/alpha.rs',
          use: 'crate::the_group::a_module::Named',
        },);
        await appendAllowLines({
          fixture,
          lines: ['names-group src/native/split_folder src/native/the_group',],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        /**
         One line, for the target folder whose file names the group, and none for the other.
         */
        expect(allowList,).toContain('names-group src/native/target_one src/native/the_group',);
        expect(allowList,).not.toContain('names-group src/native/target_two src/native/the_group',);
        expect(report.allowList?.deleted,).not.toContain('names-group src/native/split_folder src/native/the_group',);
        expect(report.allowList?.added.filter(function isNamesGroup(line): boolean {
          return line.line.startsWith('names-group ',);
        },),).toEqual([{
          line: 'names-group src/native/target_one src/native/the_group',
          usedBy: ['src/native/split_folder/alpha.rs',],
          stoodBefore: ['src/native/split_folder/alpha.rs',],
        },],);
      },
    },),

    it({
      name: 'rewrites the group end of a `names-group` line when the group folder the line names moves',
      fn: async () => {
        const fixture = await makeFixture();
        await aShelfSourceFolder({
          fixture,
          folder: 'shelf_a',
          module: 'shelf_a_module',
          target: 'a_group_folder',
          dataKey: 'native/shelf_a',
        },);
        /**
         The line a folder's files make for the group folder itself, whose group end is the folder this move carries.
         */
        await appendAllowLines({
          fixture,
          lines: ['names-group src/native/reader_folder src/native/shelf_a',],
        },);
        /**
         The refusal the move gave, which is the empty text when it moved.
         */
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/shelf_a',
            message: 'refactor(cli): the fixture folder a names-group line names as its group moves',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        /**
         The ledger after the move, whose line names the shelf the group folder became.
         */
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(refusal,).toBe('',);
        expect(allowList,).toContain('names-group src/reader_folder src/a_group_of_two_folders',);
        expect(allowList,).not.toContain('src/native/shelf_a',);
      },
    },),

    it({
      name: 'rewrites the group end of a `summary-missing` line when the group folder the line names moves',
      fn: async () => {
        const fixture = await makeFixture();
        await aShelfSourceFolder({
          fixture,
          folder: 'shelf_a',
          module: 'shelf_a_module',
          target: 'a_group_folder',
          dataKey: 'native/shelf_a',
        },);
        /**
         The line the group folder's summary owes, whose group end is the folder this move carries.
         */
        await appendAllowLines({
          fixture,
          lines: ['summary-missing src/native/shelf_a src/native/reader_folder',],
        },);
        /**
         The refusal the move gave, which is the empty text when it moved.
         */
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/shelf_a',
            message: 'refactor(cli): the fixture folder a summary-missing line names as its group moves',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        /**
         The ledger after the move, whose line names the shelf the group folder became.
         */
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(refusal,).toBe('',);
        expect(allowList,).toContain('summary-missing src/a_group_of_two_folders src/reader_folder',);
        expect(allowList,).not.toContain('src/native/shelf_a',);
      },
    },),

    it({
      name: 'writes one `names-group` line for each of two target folders whose files name the group, each proved',
      fn: async () => {
        const fixture = await makeFixture();
        await addUseTo({
          fixture,
          file: 'split_folder/alpha.rs',
          use: 'crate::the_group::a_module::Named',
        },);
        await addUseTo({
          fixture,
          file: 'split_folder/beta.rs',
          use: 'crate::the_group::a_module::Named',
        },);
        await appendAllowLines({
          fixture,
          lines: ['names-group src/native/split_folder src/native/the_group',],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves',
        },),);
        expect(report.allowList?.added.filter(function isNamesGroup(line): boolean {
          return line.line.startsWith('names-group ',);
        },),).toEqual([
          {
            line: 'names-group src/native/target_one src/native/the_group',
            usedBy: ['src/native/split_folder/alpha.rs',],
            stoodBefore: ['src/native/split_folder/alpha.rs',],
          },
          {
            line: 'names-group src/native/target_two src/native/the_group',
            usedBy: ['src/native/split_folder/beta.rs',],
            stoodBefore: ['src/native/split_folder/beta.rs',],
          },
        ],);
      },
    },),


    it({
      name: 'writes a `missing-link` line for each target folder a moved folder\'s files stand in, and leaves no line naming the moved folder',
      fn: async () => {
        const fixture = await makeFixture();
        await aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture },);
        await appendAllowLines({
          fixture,
          lines: ['missing-link src/native/parent_folder -> src/native/the_group',],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/parent_folder',
          message: 'refactor(cli): the fixture parent folder moves, and the line naming it names its targets',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(allowList,).not.toContain('src/native/parent_folder',);
        expect(allowList,).toContain('missing-link src/native/target_one -> src/native/the_group',);
        expect(allowList,).toContain('missing-link src/native/target_two -> src/native/the_group',);
        expect(report.allowList?.renamed.filter(function fromThatLine(entry): boolean {
          return entry.from === 'missing-link src/native/parent_folder -> src/native/the_group';
        },),).toEqual([{
          from: 'missing-link src/native/parent_folder -> src/native/the_group',
          to: [
            'missing-link src/native/target_one -> src/native/the_group',
            'missing-link src/native/target_two -> src/native/the_group',
          ],
        },],);
      },
    },),

    it({
      name: 'rewrites a `names-group` line whose folder stands inside the moved folder, one line for each target folder, and leaves no line naming that folder',
      fn: async () => {
        const fixture = await makeFixture();
        await aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture },);
        await appendAllowLines({
          fixture,
          lines: ['names-group src/native/parent_folder/child_folder src/native/the_group',],
        },);
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/parent_folder',
            message: 'refactor(cli): the fixture parent folder moves, and the line naming its nested folder names its targets',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(refusal,).toBe('',);
        expect(allowList,).not.toContain('src/native/parent_folder',);
        expect(allowList,).toContain('names-group src/native/target_one src/native/the_group',);
        expect(allowList,).toContain('names-group src/native/target_two src/native/the_group',);
      },
    },),

    it({
      name: 'rewrites a `names-group` line whose group end is the moved folder and whose folder end stands inside it, and leaves neither name',
      fn: async () => {
        const fixture = await makeFixture();
        await aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture },);
        await appendAllowLines({
          fixture,
          lines: ['names-group src/native/parent_folder/child_folder src/native/parent_folder',],
        },);
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/parent_folder',
            message: 'refactor(cli): the fixture parent folder moves, and the group its nested folder names goes with it',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(refusal,).toBe('',);
        expect(allowList,).not.toContain('src/native/parent_folder',);
      },
    },),


    it({
      name: 'drops a `missing-link` line whose use stands between two folders a split makes, and names neither folder the move emptied',
      fn: async () => {
        const fixture = await makeFixture();
        await aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture },);
        /**
         The nested folder's own module, which names the parent folder's module: the use the line tolerates stands inside one
         folder before the move and between two target folders after it.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'parent_folder',
            'child_folder',
            'nested_one.rs',
          ),
          [
            '//! The first nested module.',
            'use crate::parent_folder::parent_module::parent;',
            '/// Uses the parent folder\'s own module.',
            'pub fn one() { parent(); }',
            '',
          ].join('\n',),
        );
        await appendAllowLines({
          fixture,
          lines: ['missing-link src/native/parent_folder/child_folder -> src/native/parent_folder',],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/parent_folder',
          message: 'refactor(cli): the fixture parent folder moves, and the pair its index read away now stands elsewhere',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(allowList,).not.toContain('src/native/parent_folder',);
        expect(allowList,).toContain('missing-link src/native/target_one -> src/native/target_folder',);
        expect(report.allowList?.deleted,).toContain('missing-link src/native/parent_folder/child_folder -> src/native/parent_folder',);
      },
    },),

    it({
      name: 'refuses a line whose group end stands inside the moved folder, naming the line and the folder it names',
      fn: async () => {
        const fixture = await makeFixture();
        await aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture },);
        await appendAllowLines({
          fixture,
          lines: ['names-group src/native/parent_folder src/native/parent_folder/child_folder',],
        },);
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/parent_folder',
            message: 'refactor(cli): the fixture parent folder moves, and a line names its own nested folder as a group',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        expect(refusal,).toBe(
          '\'layout-allow-list/folder-rule.txt\' holds the line '
            + '\'names-group src/native/parent_folder src/native/parent_folder/child_folder\', '
            + 'which names \'src/native/parent_folder/child_folder\' in a shape this tool does not rewrite: '
            + 'no file pair of the tree proves the use the line records, so write the line by hand for the folder its use '
            + 'lands in, or move the folder the line names as a folder of its own',
        );
      },
    },),

    it({
      name: 'writes one `summary-missing` line for each shelf the moved folder\'s files land under, proved, and none where the summary links nothing',
      fn: async () => {
        const fixture = await makeFixture();
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'the_group',
            'a_child',
            'reader.rs',
          ),
          [
            '//! The child of the group folder, whose uses a summary links.',
            'use crate::summary_entries::alpha_entry::alpha_entry;',
            '/// Uses the first module the summary links.',
            'pub fn reads() { alpha_entry(); }',
            '',
          ].join('\n',),
        );
        await appendAllowLines({
          fixture,
          lines: ['summary-missing src/native/the_group src/native/summary_entries',],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/summary_entries',
          message: 'refactor(cli): the fixture summary folder moves',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        /**
         One line, for the target folder the child uses, and none for the target folder it does not.
         */
        expect(allowList,).toContain('summary-missing src/native/the_group src/native/target_one',);
        expect(allowList,).not.toContain('summary-missing src/native/the_group src/native/target_two',);
        expect(report.allowList?.added,).toEqual([{
          line: 'summary-missing src/native/the_group src/native/target_one',
          usedBy: ['src/native/the_group/a_child/reader.rs',],
          stoodBefore: ['src/native/summary_entries/alpha_entry.rs',],
        }, {
          /**
           The pair the move makes visible: the group's child folder names the moved folder's `alpha_entry`, which lands
           in the first target folder, and the pair holds no `uses/` link.
           */
          line: 'missing-link src/native/the_group/a_child -> src/native/target_one',
          usedBy: ['src/native/the_group/a_child/reader.rs',],
          stoodBefore: ['src/native/the_group/a_child/reader.rs',],
        },],);
        /**
         The second fixture, whose target stands under a group shelf: the level goes with it, and the line names the
         shelf the target folder's files land under rather than the target folder.
         */
        const shelved = await makeFixture();
        await writeFile(
          join(
            shelved.root,
            'src',
            'native',
            'the_group',
            'a_child',
            'reader.rs',
          ),
          [
            '//! The child of the group folder, whose uses a summary links.',
            'use crate::summary_source::beta_summary::beta_summary;',
            '/// Uses the second module, which lands inside the fixture\'s group.',
            'pub fn reads() { beta_summary(); }',
            '',
          ].join('\n',),
        );
        await appendAllowLines({
          fixture: shelved,
          lines: ['summary-missing src/native/the_group src/native/summary_source',],
        },);
        const onAShelf: MoveReport = await moveSourceFolder(moveOptions({
          fixture: shelved,
          sourceFolder: 'native/summary_source',
          message: 'refactor(cli): the fixture summary folder moves onto a shelf',
        },),);
        expect(onAShelf.allowList?.added,).toEqual([{
          line: 'summary-missing src/the_group src/a_group_of_two_folders',
          usedBy: ['src/native/the_group/a_child/reader.rs',],
          stoodBefore: ['src/native/summary_source/beta_summary.rs',],
        }, {
          /**
           The pair the move makes visible between the group's child folder and the target folder it names, which no
           `uses/` link answers.
           */
          line: 'missing-link src/the_group/a_child -> src/a_group_of_two_folders/a_group_folder',
          usedBy: ['src/native/the_group/a_child/reader.rs',],
          stoodBefore: ['src/native/the_group/a_child/reader.rs',],
        },],);
      },
    },),

    it({
      name: 'deletes a `group-file` line for the file the move takes out, and keeps the line for a file the move leaves',
      fn: async () => {
        const fixture = await makeFixture();
        await appendAllowLines({
          fixture,
          lines: [
            'group-file src/native/group_source grouped_file.rs',
            'group-file src/native/group_source a_file_nothing_places.rs',
          ],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/group_source',
          message: 'refactor(cli): the fixture group folder moves',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        /**
         The file the move takes out leaves the group, so its finding is gone; the file nothing places stays.
         */
        expect(report.allowList?.deleted,).toEqual(['group-file src/native/group_source grouped_file.rs',],);
        expect(allowList,).not.toContain('group-file src/native/group_source grouped_file.rs',);
        expect(allowList,).toContain('group-file src/native/group_source a_file_nothing_places.rs',);
      },
    },),

    it({
      name: 'keeps a `link` line naming another folder whose name begins with the moved folder\'s name, and goes on',
      fn: async () => {
        const fixture = await makeFixture();
        await appendAllowLines({
          fixture,
          lines: ['link src/native/split_folder_different/uses/testing not-a-source-folder',],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves beside a folder whose name starts with its own',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        /**
         The line names a folder of another name, so it stands as it was and the move commits.
         */
        expect(allowList,).toContain('link src/native/split_folder_different/uses/testing not-a-source-folder',);
        expect(report.allowList?.renamed.map(function changed(line): string {
          return line.from;
        },),).not.toContain('link src/native/split_folder_different/uses/testing not-a-source-folder',);
        expect(report.commit?.hash,).toBe(STAND_IN_HASH,);
      },
    },),

    it({
      name: 'writes one `uses` line per target folder whose files make the use of a folder named by its whole path, each proved',
      fn: async () => {
        const fixture = await makeFixture();
        await addUseTo({
          fixture,
          file: 'split_folder/alpha.rs',
          use: 'crate::a_group_of_two_folders::a_group_folder::Reached',
        },);
        await appendAllowLines({
          fixture,
          lines: ['uses src/native/split_folder -> src/native/a_group_of_two_folders/a_group_folder',],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        /**
         No line at all: the group folder names nothing of the target folders, so the pair is in no loop and a `uses`
         line for it would tolerate nothing. The move reports the old line as lost rather than writing a dead one.
         */
        expect(allowList,).not.toContain('a_group_of_two_folders/a_group_folder',);
        expect(report.allowList?.deleted,).toContain('uses src/native/split_folder -> src/native/a_group_of_two_folders/a_group_folder',);
        /**
         The second fixture, where both target folders make the use: the pair is still in no loop, so no `uses` line is
         written for either target folder.
         */
        const second = await makeFixture();
        await addUseTo({
          fixture: second,
          file: 'split_folder/alpha.rs',
          use: 'crate::a_group_of_two_folders::a_group_folder::Reached',
        },);
        await addUseTo({
          fixture: second,
          file: 'split_folder/beta.rs',
          use: 'crate::a_group_of_two_folders::a_group_folder::Reached',
        },);
        await appendAllowLines({
          fixture: second,
          lines: ['uses src/native/split_folder -> src/native/a_group_of_two_folders/a_group_folder',],
        },);
        const both: MoveReport = await moveSourceFolder(moveOptions({
          fixture: second,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves',
        },),);
        expect(both.allowList?.added.filter(function isTheFarEnd(line): boolean {
          return line.line.startsWith('uses ',) && line.line.includes('a_group_of_two_folders',);
        },),).toEqual([],);
      },
    },),

    it({
      name: 'writes a line the list already holds once, reports it as no line it added, and reports the old line as lost',
      fn: async () => {
        const fixture = await makeFixture();
        await addUseTo({
          fixture,
          file: 'split_folder/alpha.rs',
          use: 'crate::a_group_of_two_folders::a_group_folder::Reached',
        },);
        /**
         The line the split writes for the first target stands already, so the move must not write it a second time.
         */
        await appendAllowLines({
          fixture,
          lines: [
            'uses src/native/split_folder -> src/native/a_group_of_two_folders/a_group_folder',
            'uses src/native/target_one -> src/native/a_group_of_two_folders/a_group_folder',
          ],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves onto a list that already holds one of its lines',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        /**
         Both lines go, and neither is written again: the pair is in no loop, so the line the list already held
         tolerates nothing either and is a dead entry the rule reports.
         */
        const held: readonly string[] = allowList.split('\n',).filter(function isTheLine(line): boolean {
          return line.includes('a_group_of_two_folders',);
        },);
        expect(held,).toEqual([],);
        expect(report.allowList?.added.filter(function isTheFarEnd(line): boolean {
          return line.line.includes('a_group_of_two_folders',);
        },),).toEqual([],);
        expect(report.allowList?.deleted,).toContain('uses src/native/split_folder -> src/native/a_group_of_two_folders/a_group_folder',);
        expect(report.allowList?.deleted,).toContain('uses src/native/target_one -> src/native/a_group_of_two_folders/a_group_folder',);
      },
    },),


    //region The states a real move of every folder met

    it({
      name: 'keeps the children an earlier move wrote into a shelf, and adds the next move\'s child in the group file\'s order',
      fn: async () => {
        const fixture = await makeFixture();
        await aShelfSourceFolder({
          fixture,
          folder: 'shelf_a',
          module: 'shelf_a_module',
          target: 'a_group_folder',
          dataKey: 'native/shelf_a',
        },);
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/shelf_a',
          message: 'refactor(cli): the first shelf folder moves',
        },),);
        /**
         The second move meets the level the first took, so its folder stands directly under `src/`.
         */
        await aShelfSourceFolder({
          fixture,
          folder: 'shelf_b',
          module: 'shelf_b_module',
          target: 'another_group_folder',
          dataKey: 'shelf_b',
        },);
        const second: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'shelf_b',
          message: 'refactor(cli): the second shelf folder moves',
        },),);
        const index: string = await readFile(
          join(
            fixture.root,
            'src',
            'a_group_of_two_folders',
            'mod.rs',
          ),
          'utf8',
        );
        expect(index,).toContain('pub mod a_group_folder;',);
        expect(index,).toContain('pub mod another_group_folder;',);
        expect(index.indexOf('pub mod a_group_folder;',),).toBeLessThan(index.indexOf('pub mod another_group_folder;',),);
        expect(second.splitIndexes,).toEqual([],);
      },
    },),

    it({
      name: 'writes no `uses` line for a pair whose only proof stands in a `_tests.rs` file, and drops the line the list held',
      fn: async () => {
        const fixture = await makeFixture();
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'split_folder',
            'quiet_tests.rs',
          ),
          [
            'use crate::the_group::a_module::Named;',
            '#[test]',
            'fn a_control() { let _ = Named; }',
            '',
          ].join('\n',),
        );
        /**
         The module that mounts the sidecar under `#[cfg(test)]`, which is what places a sidecar with its subject.
         */
        const alpha: string = join(
          fixture.root,
          'src',
          'native',
          'split_folder',
          'alpha.rs',
        );
        await writeFile(
          alpha,
          `${withoutTrailingNewlines({ text: await readFile(
            alpha,
            'utf8',
          ), },)}\n#[cfg(test)]\n#[path = "quiet_tests.rs"]\nmod quiet_tests;\n`,
        );
        await appendAllowLines({
          fixture,
          lines: ['uses src/native/split_folder -> src/native/the_group',],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves past a test-only use',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(report.allowList?.deleted,).toContain('uses src/native/split_folder -> src/native/the_group',);
        expect(allowList.split('\n',).filter(function isThatUse(line): boolean {
          return line.startsWith('uses ',) && line.includes('the_group',);
        },),).toEqual([],);
      },
    },),

    it({
      name: 'writes no line whose two ends are one folder, for a `uses` line and a `missing-link` line alike',
      fn: async () => {
        const fixture = await makeFixture();
        await appendAllowLines({
          fixture,
          lines: [
            'uses src/native/split_folder -> src/native/split_folder',
            'missing-link src/native/split_folder -> src/native/split_folder',
          ],
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves with a line of its own two ends',
        },),);
        expect(report.allowList?.deleted,).toContain('uses src/native/split_folder -> src/native/split_folder',);
        expect(report.allowList?.deleted,).toContain('missing-link src/native/split_folder -> src/native/split_folder',);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(allowList.split('\n',).filter(function isASelfPair(line): boolean {
          const words: readonly string[] = line.split(' ',);
          return ((words[0] === 'uses') || (words[0] === 'missing-link')) && (words.length > 3) && (words[1] === words[3]);
        },),).toEqual([],);
      },
    },),

    it({
      name: 'writes a `uses` line for every edge of the loop a split makes visible, each proved, and a `missing-link` line for a pair with no link',
      fn: async () => {
        const fixture = await makeFixture();
        await addUseTo({
          fixture,
          file: 'split_folder/beta.rs',
          use: 'crate::split_folder::alpha::alpha',
        },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves with a loop between its targets',
        },),);
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(allowList,).toContain('uses src/native/target_one -> src/native/target_two',);
        expect(allowList,).toContain('uses src/native/target_two -> src/native/target_one',);
        expect(allowList,).toContain('missing-link src/native/target_one -> src/native/target_two',);
        const proved: readonly AddedAllowLine[] = (report.allowList?.added ?? []).filter(function isTheLoopEdge(line): boolean {
          return line.line === 'uses src/native/target_two -> src/native/target_one';
        },);
        expect(proved.map(function files(line): readonly string[] {
          return line.usedBy;
        },),).toEqual([['src/native/split_folder/beta.rs',],],);
      },
    },),

    it({
      name: 're-aims a link whose target is the moved folder to the target folder its own name spells',
      fn: async () => {
        const fixture = await makeFixture();
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves its links',
        },),);
        for (const target of ['target_one', 'target_two',]) {
          /**
           The link the reader folder holds for one target folder, and the folder it resolves to.
           */
          const link: string = join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'uses',
            target,
          );
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          const held: string = await readlink(link,);
          expect(held,).toBe(`../../${target}`,);
          expect(resolve(
            dirname(link,),
            held,
          ),).toBe(join(
            fixture.root,
            'src',
            'native',
            target,
          ),);
        }
      },
    },),

    it({
      name: 'refuses a link whose new name the tree already holds, before its first write, and leaves the tree as it stood',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The link an earlier move left at the name this move would write.
         */
        const stood: string = join(
          fixture.root,
          'src',
          'native',
          'reader_folder',
          'uses',
          'target_one',
        );
        await symlink(
          join(
            '..',
            '..',
            'testing',
          ),
          stood,
          'dir',
        );
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/split_folder',
            message: 'refactor(cli): the fixture split folder moves onto a link another move left',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        expect(refusal,).toContain('src/native/reader_folder/uses/target_one',);
        expect(await treeOf({ root: fixture.root, },),).toEqual(before,);
        expect(await readlink(stood,),).toBe('../../testing',);
      },
    },),

    it({
      name: 'writes no link of a folder to the folder it becomes, which an earlier move left in its uses folder',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The entry an earlier move wrote into the moved folder's `uses/`, named for the folder this move makes it.
         */
        await symlink(
          join(
            '..',
            '..',
            'target_folder',
          ),
          join(
            fixture.root,
            'src',
            'native',
            'source_folder',
            'uses',
            'target_folder',
          ),
          'dir',
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the fixture folder an earlier move left its own name in moves',
        },),);
        /**
         The target folder's `uses/` folder, which holds no link named for the folder itself.
         */
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'uses',
            'target_folder',
          ),),
        ).toBe(false,);
        expect(
          await readlink(join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'uses',
            'testing',
          ),),
        ).toBe('../../testing',);
      },
    },),

    it({
      name: 'keeps a link that already points where the move would write it, so the folder that needs it still moves',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The link an earlier move of another folder left, at the name this move would write and pointing where this move
         would point it.
         */
        const stood: string = join(
          fixture.root,
          'src',
          'native',
          'reader_folder',
          'uses',
          'target_one',
        );
        await symlink(
          join(
            '..',
            '..',
            'target_one',
          ),
          stood,
          'dir',
        );
        /**
         The refusal the move gave, which is the empty text when it moved.
         */
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/split_folder',
            message: 'refactor(cli): the fixture split folder moves onto a link that points where it would',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        expect(refusal,).toBe('',);
        expect(await readlink(stood,),).toBe('../../target_one',);
      },
    },),

    it({
      name: 'puts back the target a link had when the move stops after re-aiming it',
      fn: async () => {
        const fixture = await makeFixture();
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/split_folder',
            message: 'refactor(cli): the fixture split folder stops after its links move',
            checkCommand: 'false',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        expect(refusal,).toContain('the check command',);
        /**
         The link the reader folder held, at its own name and pointing where it pointed before the move.
         */
        const back: string = join(
          fixture.root,
          'src',
          'native',
          'reader_folder',
          'uses',
          'split_folder',
        );
        const held: string = await readlink(back,);
        expect(held,).toBe('../../split_folder',);
        expect(resolve(
          dirname(back,),
          held,
        ),).toBe(join(
          fixture.root,
          'src',
          'native',
          'split_folder',
        ),);
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'uses',
            'target_one',
          ),),
        ).toBe(false,);
      },
    },),


    it({
      name: 're-aims a link that keeps its own name over itself, so the folder that holds the link still moves',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The first move, which takes the source root's own level: after it, a link stands at `src/<folder>/uses/<name>` and
         no later move shifts the folder it stands in.
         */
        await aShelfSourceFolder({
          fixture,
          folder: 'shelf_a',
          module: 'shelf_a_module',
          target: 'a_group_folder',
          dataKey: 'native/shelf_a',
        },);
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/shelf_a',
          message: 'refactor(cli): the fixture shelf folder takes the level',
        },),);
        /**
         The second move's data: one folder whose files go to a target folder of the same name, which stands under the
         fixture's group.
         */
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify({
            after_the_reformat: {
              placements: {
                same_name_module: ['cli', 'same_name_folder', 'same_name_module',],
              },
              folder_placement: {
                'same_name_folder': [{ target: 'cli/same_name_folder', files: 1, },],
              },
              new_target_folders: {},
              rows_whose_file_is_gone: [],
            },
          }, null, 2,)}\n`,
        );
        /**
         The group file, whose group gains the target folder this move writes and whose shelf lists it.
         */
        const group: {
          shelves: Record<string, { kind: string; purpose: string; children: string[]; }>;
          target_folders: Record<string, { crate: string; folder: string; stands_under: string; why: string; what_it_holds?: string; }>;
          libraries: typeof FIXTURE_GROUP.libraries;
        } = structuredClone(FIXTURE_GROUP,);
        group.shelves.a_group_of_two_folders?.children.push('same_name_folder',);
        group.target_folders['cli/same_name_folder'] = {
          crate: 'cli',
          folder: 'same_name_folder',
          stands_under: 'a_group_of_two_folders',
          why: 'The fixture puts this folder in its group of two folders.',
          what_it_holds: 'The fixture folder whose own name its target folder keeps.',
        };
        await writeFile(
          fixture.groupPath,
          `${JSON.stringify(group, null, 2,)}\n`,
        );
        /**
         The source folder the second move places.
         */
        const source: string = join(
          fixture.root,
          'src',
          'same_name_folder',
        );
        await mkdir(
          source,
          { recursive: true, },
        );
        await writeFile(
          join(
            source,
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder whose target folder keeps its name.',
            '//! Why:',
            '//!  A folder a move sends under a group, whose link name therefore stays.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `same_name_module.rs`:',
            '//!   the folder\'s one module.',
            '',
            'pub mod same_name_module;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            source,
            'same_name_module.rs',
          ),
          '//! The folder\'s one module, which the reader folder uses.\npub fn same_name() {}\n',
        );
        /**
         The reader folder's link to the folder, at the name the target folder keeps, and a file of the reader folder that
         uses it.
         */
        await symlink(
          join(
            '..',
            '..',
            'same_name_folder',
          ),
          join(
            fixture.root,
            'src',
            'reader_folder',
            'uses',
            'same_name_folder',
          ),
          'dir',
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'reader_folder',
            'reader_linked.rs',
          ),
          [
            '//! The file of the reader folder that uses the folder whose link keeps its name.',
            'use crate::same_name_folder::same_name_module::same_name;',
            '/// Uses the folder\'s one module.',
            'pub fn read_linked() { same_name(); }',
            '',
          ].join('\n',),
        );
        /**
         The refusal the second move gave, which is the empty text when it moved.
         */
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'same_name_folder',
            message: 'refactor(cli): the fixture folder whose target keeps its name moves',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        expect(refusal,).toBe('',);
        /**
         The link, which stands at the name it held and points where the moved folder now stands.
         */
        const link: string = join(
          fixture.root,
          'src',
          'reader_folder',
          'uses',
          'same_name_folder',
        );
        const held: string = await readlink(link,);
        expect(resolve(
          dirname(link,),
          held,
        ),).toBe(join(
          fixture.root,
          'src',
          'a_group_of_two_folders',
          'same_name_folder',
        ),);
      },
    },),

    it({
      name: 'reads the tree again after a move, so an item row is proved against the file where its module stands now',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         One row of a single item of the notes folder, which keeps its module's name and whose file the move sends to
         another folder.
         */
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify({
            after_the_reformat: {
              placements: {
                first_module: ['cli', 'target_folder', 'first_module',],
                second_module: ['cli', 'target_folder', 'second_module',],
                other: ['cli', 'the_notes', 'other',],
                sorts_after: ['cli', 'the_notes', 'sorts_after',],
              },
              folder_placement: {
                'native/source_folder': [{ target: 'cli/target_folder', files: 2, },],
                'native/notes_folder': [{ target: 'cli/the_notes', files: 2, },],
              },
              new_target_folders: {},
              rows_whose_file_is_gone: [],
            },
            items: {
              'other::Other': 'the_notes',
            },
          }, null, 2,)}\n`,
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/notes_folder',
          message: 'refactor(cli): the fixture notes folder moves',
        },),);
        /**
         The second reading, which stands where the first move left the tree: the notes folder's module stands at its
         target folder now, and the row of its item names the module it kept.
         */
        let refusal = '';
        let refusals: readonly string[] = [];
        try {
          const answer = await readPlacement({
            crateRoot: fixture.root,
            sourceFolder: 'native/source_folder',
            dataPath: fixture.dataPath,
            decidedPath: fixture.decidedPath,
            liftsPath: fixture.liftsPath,
            groupPath: fixture.groupPath,
          },);
          refusals = answer.refused.map(function sentence(one): string {
            return one.message;
          },);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        expect(refusal,).toBe('',);
        expect(refusals,).toEqual([],);
      },
    },),

    it({
      name: 'rewrites the data\'s item rows for a module it renames, so no row names a module the tree no longer holds',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The data, whose notes folder\'s `other` module the move sends to `renamed_other`, and one row of an item of it.
         */
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify({
            after_the_reformat: {
              placements: {
                first_module: ['cli', 'target_folder', 'first_module',],
                second_module: ['cli', 'target_folder', 'second_module',],
                other: ['cli', 'the_notes', 'renamed_other',],
                sorts_after: ['cli', 'the_notes', 'sorts_after',],
              },
              folder_placement: {
                'native/source_folder': [{ target: 'cli/target_folder', files: 2, },],
                'native/notes_folder': [{ target: 'cli/the_notes', files: 2, },],
              },
              new_target_folders: {},
              rows_whose_file_is_gone: [],
            },
            items: {
              'other::Other': 'the_notes',
            },
          }, null, 2,)}\n`,
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/notes_folder',
          message: 'refactor(cli): the fixture notes folder renames its module',
        },),);
        /**
         The data as the commit left it, and the refusal the next folder\'s reading gave, which is the empty text when it
         refused nothing.
         */
        const data: string = await readFile(
          fixture.dataPath,
          'utf8',
        );
        let refusal = '';
        try {
          await readPlacement({
            crateRoot: fixture.root,
            sourceFolder: 'native/source_folder',
            dataPath: fixture.dataPath,
            decidedPath: fixture.decidedPath,
            liftsPath: fixture.liftsPath,
            groupPath: fixture.groupPath,
          },);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        expect(data,).toContain('"renamed_other::Other"',);
        expect(data,).not.toContain('"other::Other"',);
        expect(refusal,).toBe('',);
      },
    },),

    it({
      name: 'rewrites a relative include path for the folder its file lands in, so a sibling that moves elsewhere is still read',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The split folder's first module, which includes its sibling by name and lands in another target folder than it.
         */
        const alpha: string = join(
          fixture.root,
          'src',
          'native',
          'split_folder',
          'alpha.rs',
        );
        await writeFile(
          alpha,
          `${await readFile(
            alpha,
            'utf8',
          )}/// The sibling's own text, included by the name it stands at before the move.\nconst BETA: &str = include_str!("beta.rs");\n`,
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/split_folder',
          message: 'refactor(cli): the fixture split folder moves two includes apart',
        },),);
        /**
         The moved module's text, whose include names its sibling from the folder it now stands in.
         */
        const moved: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_one',
            'alpha.rs',
          ),
          'utf8',
        );
        expect(moved,).toContain('include_str!("../target_two/beta.rs")',);
      },
    },),

    it({
      name: 'names an item a nested folder\'s own index declares by the folder chain it stands behind, not by a module called mod',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The data: one parent folder whose nested folder lands in one target folder, and the reader folder, which stays.
         */
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify({
            after_the_reformat: {
              placements: {
                child_module: ['cli', 'target_folder', 'child_module',],
              },
              folder_placement: {
                'native/parent_folder/child_folder': [{ target: 'cli/target_folder', files: 1, },],
              },
              new_target_folders: {},
              rows_whose_file_is_gone: [],
            },
          }, null, 2,)}\n`,
        );
        /**
         The parent folder, whose index declares the folder the move carries, and that nested folder.
         */
        const root: string = join(
          fixture.root,
          'src',
          'native',
          'parent_folder',
        );
        await mkdir(
          join(
            root,
            'child_folder',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            root,
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder whose one declared folder carries the item a folder beside it uses.',
            '//! Why:',
            '//!  A parent folder the move carries no file of its own from.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `mod.rs`:',
            '//!   the folder the declaration below names.',
            '',
            'pub mod child_folder;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'child_folder',
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder inside the parent folder.',
            '//! Why:',
            '//!  Its own index declares the item the reader folder names, so the item stands behind the folder chain alone.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `child_module.rs`:',
            '//!   the one module of the nested folder.',
            '',
            'pub mod child_module;',
            '',
            '/// The item the nested folder index re-exports, which stands at the folder chain alone.',
            'pub use child_module::from_the_module;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'child_folder',
            'child_module.rs',
          ),
          [
            '//! The one module of the nested folder.',
            '/// The item the nested folder index re-exports.',
            'pub fn from_the_module() {}',
            '',
          ].join('\n',),
        );
        /**
         The reader folder, whose one file names the item the nested folder index declares.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'reader_folder',
            'reader_index.rs',
          ),
          [
            '//! The file that uses an item a nested folder index declares.',
            'use crate::parent_folder::child_folder::from_the_module;',
            '/// Uses the item, so the ledger line that tolerates the pair has its proof.',
            'pub fn read_index() { from_the_module(); }',
            '',
          ].join('\n',),
        );
        /**
         The ledger line the folder rule writes for the pair, whose right end names the nested folder.
         */
        await appendAllowLines({
          fixture,
          lines: ['missing-link src/native/reader_folder -> src/native/parent_folder/child_folder',],
        },);
        /**
         The refusal the move gave, which is the empty text when it moved.
         */
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/parent_folder',
            message: 'refactor(cli): the fixture parent folder moves the index an item stands behind',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        /**
         The ledger after the move, whose line names the target folder the nested folder became.
         */
        const allowList: string = await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'folder-rule.txt',
          ),
          'utf8',
        );
        expect(refusal,).toBe('',);
        expect(allowList,).toContain('missing-link src/native/reader_folder -> src/native/target_folder',);
        expect(allowList,).not.toContain('src/native/parent_folder/child_folder',);
      },
    },),

    it({
      name: 'merges a group folder\'s index, whose only line names the child folder a former move wrote, into the index that stands',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The data: the child folder's own module, and both folders' indexes, land in the one target folder the child is named for.
         */
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify({
            after_the_reformat: {
              placements: {
                first_module: ['cli', 'target_folder', 'first_module',],
                child_module: ['cli', 'target_folder', 'child_module',],
              },
              folder_placement: {
                'native/first_folder': [{ target: 'cli/target_folder', files: 1, },],
                'native/parent_folder': [{ target: 'cli/target_folder', files: 1, },],
                'native/parent_folder/target_folder': [{ target: 'cli/target_folder', files: 1, },],
              },
              new_target_folders: {},
              rows_whose_file_is_gone: [],
            },
          }, null, 2,)}\n`,
        );
        /**
         The group folder whose index declares only the child folder, and the child folder's own index and module.
         */
        const root: string = join(
          fixture.root,
          'src',
          'native',
          'parent_folder',
        );
        await mkdir(
          join(
            root,
            'target_folder',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            root,
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture group folder whose index declares one child folder.',
            '//!',
            '//! Child folders,',
            '//! each using only child folders listed before it:',
            '//!',
            '//! - `target_folder/`',
            '',
            'pub mod target_folder;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'target_folder',
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder the group folder holds.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `child_module.rs`:',
            '//!   the child folder\'s one module.',
            '',
            'pub mod child_module;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'target_folder',
            'child_module.rs',
          ),
          '//! The child folder\'s one module.\npub fn child() {}\n',
        );
        /**
         A third folder's move, which writes the target folder's index before the group folder's index lands on it.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'first_folder',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'first_folder',
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder that reaches the target folder before the group folder does.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `first_module.rs`:',
            '//!   the first folder\'s one module.',
            '',
            'pub mod first_module;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'first_folder',
            'first_module.rs',
          ),
          '//! The first folder\'s one module.\npub fn first() {}\n',
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/first_folder',
          message: 'refactor(cli): the fixture first folder writes the target index',
        },),);
        /**
         The refusal the group folder's move gave, which is the empty text when it moved.
         */
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/parent_folder',
            message: 'refactor(cli): the fixture group folder moves after its child folder',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        /**
         The target folder's index, which the child folder's move wrote and the group folder's index adds nothing to.
         */
        const index: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_folder',
            'mod.rs',
          ),
          'utf8',
        );
        expect(refusal,).toBe('',);
        expect(index,).toContain('pub mod child_module;',);
        expect(index,).not.toContain('pub mod target_folder;',);
        /**
         The page that keeps the top docs of the indexes the moves replaced: the child folder's index stands below the folder
         the walk was handed, and its record names it by its own path.
         */
        const page: string = await readFile(
          join(
            fixture.root,
            'doc',
            'the-top-docs-of-the-folder-indexes-the-move-replaced.md',
          ),
          'utf8',
        );
        expect(page,).toContain('### `native/parent_folder/target_folder/mod.rs`',);
      },
    },),

    it({
      name: 'retires the index of a parent folder whose only line declares a child folder an earlier move carried away',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         The data: the parent folder and its child folder stand in one target folder, and the child folder's own module
         goes to a second one, which is the shape `safe_file_saving` met: both indexes are split, the child folder's own
         move writes one index for each target, and the parent's index carries nothing anywhere.
         */
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify({
            after_the_reformat: {
              placements: {
                child_module: ['cli', 'target_two', 'child_module',],
              },
              folder_placement: {
                'native/parent_folder': [{ target: 'cli/target_folder', files: 1, },],
                'native/parent_folder/child_folder': [{ target: 'cli/target_folder', files: 2, },],
              },
              new_target_folders: {},
              rows_whose_file_is_gone: [],
            },
          }, null, 2,)}\n`,
        );
        /**
         The parent folder, whose index holds a top doc, the child section the child folder's move left standing and the
         pseudocode fence, and the child folder's own index and module.
         */
        const root: string = join(
          fixture.root,
          'src',
          'native',
          'parent_folder',
        );
        await mkdir(
          join(
            root,
            'child_folder',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            root,
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder whose one child folder an earlier move carried away.',
            '//! Why:',
            '//!  A parent folder the sweep visits after the child folder it declares.',
            '//!',
            '//! Child folders,',
            '//! each using only child folders listed before it:',
            '//!',
            '//! - `child_folder/`',
            '//!',
            '//! In TS you\'d write (pseudocode):',
            '//! ```ts',
            '//! // parent_folder/index.ts: one `export * from \'./child\'` per child folder below.',
            '//! ```',
            '',
            'pub mod child_folder;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'child_folder',
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder the parent folder declares.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `child_module.rs`:',
            '//!   the child folder\'s one module.',
            '',
            'pub mod child_module;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'child_folder',
            'child_module.rs',
          ),
          '//! The child folder\'s one module.\npub fn child() {}\n',
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/parent_folder/child_folder',
          message: 'refactor(cli): the fixture child folder moves before its parent',
        },),);
        /**
         The refusal the parent folder's move gave, which is the empty text when it moved.
         */
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/parent_folder',
            message: 'refactor(cli): the fixture parent folder\'s index names only a folder that left',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        /**
         The index of each target folder the child folder's move wrote, which the parent folder's index adds no line to.
         */
        const index: string = await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'target_two',
            'mod.rs',
          ),
          'utf8',
        );
        expect(refusal,).toBe('',);
        expect(index,).toContain('pub mod child_module;',);
        expect(index,).not.toContain('pub mod child_folder;',);
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'parent_folder',
            'mod.rs',
          ),),
        ).toBe(false,);
        /**
         The page that keeps the top doc of every index a move replaced, which holds the parent index's paragraph and the
         fence that describes the index file the move retires: no sentence of an old index is lost.
         */
        const page: string = await readFile(
          join(
            fixture.root,
            'doc',
            'the-top-docs-of-the-folder-indexes-the-move-replaced.md',
          ),
          'utf8',
        );
        expect(page,).toContain('//!  The fixture folder whose one child folder an earlier move carried away.',);
        expect(page,).toContain('//! // parent_folder/index.ts: one `export * from \'./child\'` per child folder below.',);
        /**
         The record names the index it keeps by that index's own path, which is the page's spelling for every record: no
         other folder's path stands over it.
         */
        expect(page,).toContain('### `native/parent_folder/mod.rs`',);
        expect(page,).not.toContain('### `src/native/parent_folder/mod.rs`',);
      },
    },),

    it({
      name: 'refuses a folder whose retired index declares a child folder that still stands, and writes nothing',
      fn: async () => {
        /**
         A child folder whose own move refused, or whose row placed nothing, leaves its folder standing; retiring the
         parent's index would remove the module that folder's line declares. The move reads the tree and refuses before its
         first write, naming the child folder and where it stands.
         */
        const fixture = await makeFixture();
        await writeFile(
          fixture.dataPath,
          `${JSON.stringify({
            after_the_reformat: {
              placements: {
                child_module: ['cli', 'target_two', 'child_module',],
              },
              folder_placement: {
                'native/parent_folder': [{ target: 'cli/target_folder', files: 1, },],
                'native/parent_folder/child_folder': [{ target: 'cli/target_folder', files: 2, },],
              },
              new_target_folders: {},
              rows_whose_file_is_gone: [],
            },
          }, null, 2,)}\n`,
        );
        /**
         The parent folder's index, whose only line declares the child folder, and the child folder itself, which still
         stands because no move has taken it.
         */
        const root: string = join(
          fixture.root,
          'src',
          'native',
          'parent_folder',
        );
        await mkdir(
          join(
            root,
            'child_folder',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            root,
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder whose one child folder never left.',
            '//!',
            'pub mod child_folder;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'child_folder',
            'mod.rs',
          ),
          [
            '//! What:',
            '//!  The fixture folder the parent folder declares, which still stands.',
            '//!',
            '//! Files in this folder,',
            '//! each using only files listed before it:',
            '//!',
            '//! - `child_module.rs`:',
            '//!   the child folder\'s one module.',
            '',
            'pub mod child_module;',
            '',
          ].join('\n',),
        );
        await writeFile(
          join(
            root,
            'child_folder',
            'child_module.rs',
          ),
          '//! The child folder\'s one module.\npub fn child() {}\n',
        );
        /**
         The refusal the parent folder's move gave, and the index and the module that stand where they stood after it.
         */
        let refusal = '';
        try {
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/parent_folder',
            message: 'refactor(cli): the fixture parent folder\'s index names a folder that still stands',
          },),);
        }
        catch (error) {
          refusal = (error as Error).message;
        }
        expect(refusal,).toContain('native/parent_folder/mod.rs',);
        expect(refusal,).toContain('child_folder',);
        expect(refusal,).toContain('src/native/parent_folder/child_folder',);
        expect(await readFile(
          join(
            root,
            'mod.rs',
          ),
          'utf8',
        ),).toContain('pub mod child_folder;',);
        expect(
          existsSync(join(
            root,
            'child_folder',
            'child_module.rs',
          ),),
        ).toBe(true,);
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'target_folder',
          ),),
        ).toBe(false,);
      },
    },),

    it({
      name: 'keeps a child-only index that also holds a `use` item or a list entry nothing places, rather than retire it',
      fn: async () => {
        /**
         The two shapes no retirement may swallow: a child-only index that also carries a `use` item nothing places, and
         one that carries a list entry naming no placed file. Retirement removes the index file and keeps only its top doc,
         so a line the reading cannot place would be lost with it; the index is placed whole instead, its text as it
         stands.
         */
        const shapes: readonly { readonly name: string; readonly lines: readonly string[]; readonly holds: string; }[] = [
          {
            name: 'the `use` item',
            lines: ['pub use a_module_nothing_places::Thing;',],
            holds: 'pub use a_module_nothing_places::Thing;',
          },
          {
            name: 'the list entry',
            lines: ['//! - `a_module_nothing_places.rs`:', '//!   the entry nothing places.',],
            holds: '//! - `a_module_nothing_places.rs`',
          },
        ];
        for (const shape of shapes) {
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          const fixture = await makeFixture();
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          await writeFile(
            fixture.dataPath,
            `${JSON.stringify({
              after_the_reformat: {
                placements: {
                  child_module: ['cli', 'target_two', 'child_module',],
                },
                folder_placement: {
                  'native/parent_folder': [{ target: 'cli/target_folder', files: 1, },],
                  'native/parent_folder/child_folder': [{ target: 'cli/target_folder', files: 2, },],
                },
                new_target_folders: {},
                rows_whose_file_is_gone: [],
              },
            }, null, 2,)}\n`,
          );
          /**
           The parent folder's index, whose child folder an earlier move carries away and which holds the shape's own line
           beside that declaration.
           */
          const root: string = join(
            fixture.root,
            'src',
            'native',
            'parent_folder',
          );
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          await mkdir(
            join(
              root,
              'child_folder',
            ),
            { recursive: true, },
          );
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          await writeFile(
            join(
              root,
              'mod.rs',
            ),
            [
              '//! What:',
              '//!  The fixture folder whose index also holds a line nothing places.',
              '//!',
              '//! Child folders,',
              '//! each using only child folders listed before it:',
              '//!',
              '//! - `child_folder/`',
              '//!',
              ...shape.lines,
              '',
              'pub mod child_folder;',
              '',
            ].join('\n',),
          );
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          await writeFile(
            join(
              root,
              'child_folder',
              'mod.rs',
            ),
            [
              '//! What:',
              '//!  The fixture folder the parent folder declares.',
              '//!',
              '//! Files in this folder,',
              '//! each using only files listed before it:',
              '//!',
              '//! - `child_module.rs`:',
              '//!   the child folder\'s one module.',
              '',
              'pub mod child_module;',
              '',
            ].join('\n',),
          );
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          await writeFile(
            join(
              root,
              'child_folder',
              'child_module.rs',
            ),
            '//! The child folder\'s one module.\npub fn child() {}\n',
          );
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/parent_folder/child_folder',
            message: 'refactor(cli): the fixture child folder moves before its parent',
          },),);
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          await moveSourceFolder(moveOptions({
            fixture,
            sourceFolder: 'native/parent_folder',
            message: 'refactor(cli): the fixture parent folder\'s index holds a line nothing places',
          },),);
          /**
           The parent index's text where the move placed it, which still holds the line the reading cannot place: nothing
           the old index held is lost.
           */
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          expect(await readFile(
            join(
              fixture.root,
              'src',
              'native',
              'target_folder',
              'mod.rs',
            ),
            'utf8',
          ),).toContain(shape.holds,);
        }
      },
    },),

    it({
      name: 'lists a target folder\'s files in the order each uses the one before it, and names no test-only sidecar',
      fn: async () => {
        const fixture = await makeFixture();
        await aShelfFolderOfTwoModules({ fixture, },);
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/shelf_source',
          message: 'refactor(cli): the fixture folder of two modules moves into its shelf',
        },),);
        const index: string = await readFile(
          join(
            fixture.root,
            'src',
            'a_group_of_two_folders',
            'a_group_folder',
            'mod.rs',
          ),
          'utf8',
        );
        expect(index.indexOf('`shelf_second.rs`',),).toBeLessThan(index.indexOf('`shelf_first.rs`',),);
        expect(index,).not.toContain('shelf_hidden.rs',);
        expect(report.index.map(function order(reportOfIndex): readonly string[] {
          return reportOfIndex.writtenOrder;
        },),).toContainEqual(['shelf_second.rs', 'shelf_first.rs',],);
        /**
         The order reading itself: a sibling named by the path a shelf gives it is `crate::<shelf>::<folder>::<sibling>`,
         whose last segment may be an item rather than the module, so the reading takes every segment of the path.
         */
        expect(dependencyOrder({ files: [
          { name: 'shelf_first.rs', module: 'shelf_first', text: 'use crate::a_group::the_folder::shelf_second::Second;', },
          { name: 'shelf_second.rs', module: 'shelf_second', text: '', },
        ], },),).toEqual(['shelf_second.rs', 'shelf_first.rs',],);
      },
    },),

    it({
      name: 'breaks a shelf\'s one-sentence purpose into `///` lines under the line limit, each at a comma or a colon',
      fn: async () => {
        const fixture = await makeFixture();
        await aShelfFolderOfTwoModules({
          fixture,
          purpose: A_LONG_SHELF_PURPOSE,
        },);
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/shelf_source',
          message: 'refactor(cli): the fixture folder of two modules moves onto a long shelf sentence',
        },),);
        const crateRoot: string = await readFile(
          join(
            fixture.root,
            'src',
            'lib.rs',
          ),
          'utf8',
        );
        /**
         The doc lines the move wrote above the shelf's declaration, and no other doc line of the crate root.
         */
        const allLines: readonly string[] = crateRoot.split('\n',);
        const declaration: number = allLines.findIndex(function isTheShelf(line): boolean {
          return line.trim() === 'pub mod a_group_of_two_folders;';
        },);
        let start: number = declaration;
        while ((start > 0) && (allLines[start - 1] ?? '').startsWith('///',)) start -= 1;
        const docLines: readonly string[] = allLines.slice(start, declaration,);
        expect(docLines.length,).toBeGreaterThan(1,);
        for (const line of docLines) {
          expect(line.length,).toBeLessThanOrEqual(120,);
        }
        /**
         Every line but the last ends at the comma or the colon that closed its clause.
         */
        for (const line of docLines.slice(0, -1,)) {
          expect([':', ',',].some(function endsClause(mark): boolean {
            return line.trimEnd().endsWith(mark,);
          },),).toBe(true,);
        }
        expect(singleSpaced({ text: docLines.map(function textOf(line): string {
          return line.startsWith('/// ',) ? line.slice(4,) : line;
        },).join(' ',), },),).toBe(singleSpaced({ text: A_LONG_SHELF_PURPOSE, },),);
      },
    },),

    it({
      name: 'rewrites the manifest\'s `path` line, a file-rule key\'s own source and `crate::` paths, a published name below its module, and a note naming the folder',
      fn: async () => {
        const fixture = await makeFixture();
        await writeFile(
          join(
            fixture.root,
            'Cargo.toml',
          ),
          `[package]
name = "fixture"
version = "0.0.0"
edition = "2024"

[lib]
path = "src/native/lib.rs"

[[test]]
name = "fixture_moved"
path = "src/native/source_folder/first_module_tests.rs"
`,
        );
        /**
         The decided row that places the test target's root, which the crate's manifest names.
         */
        await writeFile(
          join(
            fixture.decidedPath,
            'source_folder_tests.json',
          ),
          `${JSON.stringify({
            'native/source_folder/first_module_tests.rs': { crate: 'cli', folder: 'target_folder', file: 'first_module_tests', why: 'The fixture keeps this test target\'s root beside the folder it controls.', },
          }, null, 2,)}\n`,
        );
        await writeFile(
          join(
            fixture.root,
            'layout-allow-list',
            'file-rule.txt',
          ),
          [
            '# The fixture\'s file-rule list.',
            'index-item src/native/source_folder/mod.rs private-use-crate::source_folder::first_module::First',
            '',
          ].join('\n',),
        );
        /**
         The published-name list, with a name below a moved file's module.
         */
        const published: string = join(
          fixture.root,
          'src',
          'native',
          'source_guard',
          'items_nameable_from_outside_release.txt',
        );
        await writeFile(
          published,
          `${withoutTrailingNewlines({ text: await readFile(
            published,
            'utf8',
          ), },)}\nsource_folder::first_module::Second field Second::new\n`,
        );
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'source_guard',
            'test_waits_not_yet_bounded',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'source_guard',
            'test_waits_not_yet_bounded',
            'foundation.txt',
          ),
          'The folder `source_folder/` pays this file, by one round that bounds its waits.\n',
        );
        const report: MoveReport = await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the fixture\'s one-target folder moves twice-rewritten paths',
        },),);
        expect(await readFile(
          join(
            fixture.root,
            'Cargo.toml',
          ),
          'utf8',
        ),).toContain('path = "src/native/target_folder/first_module_tests.rs"',);
        expect(await readFile(
          join(
            fixture.root,
            'layout-allow-list',
            'file-rule.txt',
          ),
          'utf8',
        ),).toContain('src/native/target_folder/mod.rs private-use-crate::target_folder::first_module::First',);
        expect(await readFile(
          published,
          'utf8',
        ),).toContain('target_folder::first_module::Second field Second::new',);
        expect(await readFile(
          join(
            fixture.root,
            'src',
            'native',
            'source_guard',
            'test_waits_not_yet_bounded',
            'foundation.txt',
          ),
          'utf8',
        ),).toContain('`target_folder/`',);
        expect(report.moved.map(function ends(moved): string {
          return moved.to;
        },),).toContain('src/native/target_folder/first_module_tests.rs',);
      },
    },),

    //endregion The states a real move of every folder met

    //region The folder paths the two release documents name

    it({
      name: 'writes the one target folder a page names by the moved folder\'s own path, with no file after it',
      fn: async () => {
        const fixture = await makeFixture();
        await aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture },);
        await writeFile(
          join(
            fixture.root,
            'README.md',
          ),
          'The fixture lists the folder in `src/native/parent_folder/` for a reader.\n',
        );
        await writeFile(
          join(
            fixture.root,
            'SPEC.md',
          ),
          '  in `src/native/parent_folder/`,\n',
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/parent_folder',
          message: 'refactor(cli): the fixture parent folder moves, and the pages name its target folder',
        },),);
        for (const page of ['README.md', 'SPEC.md',]) {
          /**
           The page the move rewrote.
           */
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          const text: string = await readFile(
            join(
              fixture.root,
              page,
            ),
            'utf8',
          );
          expect(text,).toContain('`src/native/target_folder/`',);
          expect(text,).not.toContain('src/native/parent_folder',);
        }
        expect(
          existsSync(join(
            fixture.root,
            'src',
            'native',
            'target_folder',
          ),),
        ).toBe(true,);
      },
    },),

    it({
      name: 'writes every target folder a page names by a folder whose files went to two of them, and no old path',
      fn: async () => {
        const fixture = await makeFixture();
        await aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture },);
        await writeFile(
          join(
            fixture.root,
            'README.md',
          ),
          'The fixture lists the nested folder in `src/native/parent_folder/child_folder/` for a reader.\n',
        );
        await writeFile(
          join(
            fixture.root,
            'SPEC.md',
          ),
          '  in `src/native/parent_folder/child_folder/`,\n',
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/parent_folder',
          message: 'refactor(cli): the fixture parent folder moves, and the pages name both target folders',
        },),);
        for (const page of ['README.md', 'SPEC.md',]) {
          /**
           The page the move rewrote.
           */
          // oxlint-disable-next-line eslint/no-await-in-loop -- the fixture writes each path before the next one is read
          const text: string = await readFile(
            join(
              fixture.root,
              page,
            ),
            'utf8',
          );
          expect(text,).toContain('`src/native/target_one/, src/native/target_two/`',);
          expect(text,).not.toContain('src/native/parent_folder',);
        }
        for (const target of ['target_one', 'target_two',]) {
          expect(
            existsSync(join(
              fixture.root,
              'src',
              'native',
              target,
            ),),
          ).toBe(true,);
        }
      },
    },),

    it({
      name: 'keeps a page\'s path that names a folder beneath the moved one, which the move carries nothing out of',
      fn: async () => {
        const fixture = await makeFixture();
        await aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture },);
        /**
         The folder beneath the moved one that the move carries nothing out of: its one file is no source file, so no
         row places it and it stands where it is.
         */
        await mkdir(
          join(
            fixture.root,
            'src',
            'native',
            'parent_folder',
            'fixtures',
          ),
          { recursive: true, },
        );
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'parent_folder',
            'fixtures',
            'one_fixture.json',
          ),
          '{}\n',
        );
        await writeFile(
          join(
            fixture.root,
            'README.md',
          ),
          [
            'The fixture lists the folder in `src/native/parent_folder/` for a reader,',
            'and its record in `src/native/parent_folder/fixtures/`.',
            '',
          ].join('\n',),
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/parent_folder',
          message: 'refactor(cli): the fixture parent folder moves, and the folder it leaves keeps its name',
        },),);
        /**
         The page the move rewrote.
         */
        const text: string = await readFile(
          join(
            fixture.root,
            'README.md',
          ),
          'utf8',
        );
        expect(text,).toContain('`src/native/target_folder/`',);
        expect(text,).toContain('`src/native/parent_folder/fixtures/`',);
      },
    },),

    it({
      name: 'keeps the path a code file names as a folder of its own, which a page would name by every target folder',
      fn: async () => {
        const fixture = await makeFixture();
        await aParentFolderWhoseNestedFolderGoesToTwoTargets({ fixture },);
        await writeFile(
          join(
            fixture.root,
            'bin',
            'fixture_paths.ts',
          ),
          [
            'export const folder: string = \'src/native/parent_folder/child_folder/\';',
            '',
          ].join('\n',),
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/parent_folder',
          message: 'refactor(cli): the fixture parent folder moves, and the code file keeps its own sentence',
        },),);
        /**
         The code file the move read, which keeps the path it wrote: a list of every target folder is a page's sentence,
         not a program's.
         */
        const text: string = await readFile(
          join(
            fixture.root,
            'bin',
            'fixture_paths.ts',
          ),
          'utf8',
        );
        expect(text,).toContain('src/native/parent_folder/child_folder/',);
        expect(text,).not.toContain('src/native/target_one/,',);
      },
    },),

    //endregion The folder paths the two release documents name

    //region A folder the move already wrote, read again

    it({
      name: 'finds every file of a folder the move already wrote again, at the folder its source folder\'s one target names',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         A file the data holds no row for, which its source folder's one target places: the move writes it where that
         target names, and this case reads the moved folder back.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'source_folder',
            'third_module.rs',
          ),
          '//! The third module of the fixture, which no row and no decided row places.\npub fn third() {}\n',
        );
        /**
         The folder's index, which now declares the file no row places and which the move takes with its folder.
         */
        const index: string = join(
          fixture.root,
          'src',
          'native',
          'source_folder',
          'mod.rs',
        );
        await writeFile(
          index,
          (await readFile(
            index,
            'utf8',
          )).replace('pub use first_module::first;', 'pub mod third_module;\n\npub use first_module::first;',),
        );
        await moveSourceFolder(moveOptions({
          fixture,
          sourceFolder: 'native/source_folder',
          message: 'refactor(cli): the fixture\'s one-target folder moves, and the file no row places goes with it',
        },),);
        /**
         What the data says about the folder the move wrote, read the way the every-folder dry run reads a folder.
         */
        const answer = await readPlacement({
          crateRoot: fixture.root,
          sourceFolder: 'native/target_folder',
          dataPath: fixture.dataPath,
          decidedPath: fixture.decidedPath,
          liftsPath: fixture.liftsPath,
          groupPath: fixture.groupPath,
        },);
        expect(answer.refused,).toEqual([],);
        expect(answer.placements
          .find(function isTheThird(placement): boolean {
            return placement.source === 'native/target_folder/third_module.rs';
          },)?.target,).toBe('native/target_folder/third_module.rs',);
        expect(answer.placements.every(function stands(placement): boolean {
          return placement.source === placement.target;
        },),).toBe(true,);
      },
    },),

    //endregion A folder the move already wrote, read again

    it({
      name: 'hands the stand-in git a search path that holds the Node this test runs under, so its env node line starts',
      fn: async () => {
        const fixture = await makeFixture();
        /**
         What the first `node` of the fixture's own search path is: the stand-in's `#!/usr/bin/env node` line starts it.
         */
        const found = spawnSync('node', ['--print', 'process.execPath',], {
          env: fixture.gitEnvironment,
          encoding: 'utf8',
        },);
        expect(found.error?.message ?? '',).toBe('',);
        expect((found.stdout ?? '').trim(),).toBe(process.execPath,);
        /**
         The stand-in itself, started the way a move starts it.
         */
        const standIn = spawnSync('git', ['rev-parse', 'HEAD',], {
          env: fixture.gitEnvironment,
          encoding: 'utf8',
        },);
        expect(standIn.error?.message ?? '',).toBe('',);
        expect(standIn.status,).toBe(0,);
        expect((standIn.stdout ?? '').trim(),).toBe(STAND_IN_HASH,);
      },
    }),

  ],
},);
