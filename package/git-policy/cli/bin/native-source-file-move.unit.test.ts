/**
 The mover keyed by the file, run against a crate of the test's own.

 The fixture is a crate under a folder the test makes (`mkdtempDisposable`) whose folders have already been moved: every
 file stands in a target folder, and one row of the placement data names a folder the file no longer stands in. It is the
 state the previous round measured on a clone (`/home/user/temp/agent/…-scratch/keep/report.md`, section "A second move
 after the rows change"), made small enough to read: one row changed to a folder the tree holds, and one to a folder it
 does not.

 `git` is a stand-in the fixture writes: it records the words it was given and answers `rev-parse` with a made-up hash. The
 stand-in says nothing about a real repository, and what proves the commit's shape is the recorded words, whose pathspecs a
 control reads.

 Every test makes its own fixture, which goes with it, so two tests never share one folder (`AGENTS.md`, rule `THR`).
 */
import { spawnSync, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { existsSync, } from 'node:fs';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
  relative,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  type MoveReport,
  SourceFolderMoveRefusalError,
  moveSourceFiles,
  readFilesLeaving,
  readPlacement,
  rewriteText,
  stayingPlacement,
} from './native-source-folder-move.ts';
import { PlacementDataError, } from './native-source-folder-placement.ts';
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
 The planning-shaped data of the fixture: every file of the moved tree with the folder its row names now.
 */
const FIXTURE_PLACEMENTS: Record<string, readonly [string, string, string]> = {
  alpha: ['cli', 'second_folder', 'alpha',],
  beta: ['cli', 'first_folder', 'beta',],
  gamma: ['cli', 'second_folder', 'gamma',],
  delta: ['cli', 'third_folder', 'delta',],
  only_file: ['cli', 'second_folder', 'only_file',],
  keep: ['cli', 'shelf_parent/inner', 'keep',],
  reader: ['cli', 'reader', 'reader',],
  reader_braced: ['cli', 'reader', 'reader_braced',],
  test_support: ['cli', 'testing', 'test_support',],
  a_reader_of_the_folder: ['cli', 'reader', 'a_reader_of_the_folder',],
};

/**
 The group file the fixture writes: an entry of one folder for each target folder the cases use, so no target folder adds
 a shelf's own level and the three commands seen here differ only in where they put a file.
 */
const FIXTURE_GROUP = {
  shelves: {
    first_folder: { kind: 'entry', purpose: 'The fixture\'s folder that loses a file.', children: ['first_folder',], },
    second_folder: { kind: 'entry', purpose: 'The fixture\'s folder that gains a file.', children: ['second_folder',], },
    third_folder: { kind: 'entry', purpose: 'The fixture\'s folder no move has made yet.', children: ['third_folder',], },
    last_folder: { kind: 'entry', purpose: 'The fixture\'s folder whose one file leaves it.', children: ['last_folder',], },
    reader: { kind: 'entry', purpose: 'The fixture\'s folder that names the files it uses.', children: ['reader',], },
    'shelf_parent/inner': { kind: 'entry', purpose: 'The fixture\'s child folder a parent\'s own index names.', children: ['shelf_parent/inner',], },
    testing: { kind: 'entry', purpose: 'The fixture\'s folder of test support.', children: ['testing',], },
  },
  target_folders: {
    'cli/first_folder': { crate: 'cli', folder: 'first_folder', stands_under: 'first_folder', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The fixture\'s folder that loses a file.', },
    'cli/second_folder': { crate: 'cli', folder: 'second_folder', stands_under: 'second_folder', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The fixture\'s folder that gains a file.', },
    'cli/third_folder': { crate: 'cli', folder: 'third_folder', stands_under: 'third_folder', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The fixture\'s folder no move has made yet, which a file\'s row names before the tree holds it.', },
    'cli/last_folder': { crate: 'cli', folder: 'last_folder', stands_under: 'last_folder', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The fixture\'s folder whose one file leaves it, so the folder goes with its index.', },
    'cli/reader': { crate: 'cli', folder: 'reader', stands_under: 'reader', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The fixture\'s folder of files that name a module by a path.', },
    'cli/shelf_parent/inner': { crate: 'cli', folder: 'shelf_parent/inner', stands_under: 'shelf_parent/inner', why: 'The fixture keeps this child folder as an entry of one folder.', what_it_holds: 'The fixture\'s child folder a parent\'s own index names.', },
    'cli/testing': { crate: 'cli', folder: 'testing', stands_under: 'testing', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The fixture\'s folder of test support.', },
  },
  libraries: {},
};

/**
 The target tree's page the fixture writes: each target folder's block, with its job sentence and its file rows.
 */
const FIXTURE_TARGET_TREE = `# Target tree of the fixture

\`\`\`text
package/fixture/src/
  first_folder/
    mod.rs  (index: top doc lists the files below in this order, then one \`mod\` line each)
    (new folder of this round: The fixture's folder that loses a file.)
    beta.rs  <- src/native/first_folder/beta.rs
      The file that stays where it stands.
  second_folder/
    mod.rs  (index: top doc lists the files below in this order, then one \`mod\` line each)
    (new folder of this round: The fixture's folder that gains a file.)
    gamma.rs  <- src/native/second_folder/gamma.rs
      The second folder's own file.
    alpha.rs  <- src/native/first_folder/alpha.rs
      The file the changed row sends here.
    only_file.rs  <- src/native/last_folder/only_file.rs
      The file the folder that goes leaves behind.
  third_folder/
    mod.rs  (index: top doc lists the files below in this order, then one \`mod\` line each)
    (new folder of this round: The fixture's folder no move has made yet, which a file's row names before the tree holds it.)
    delta.rs  <- src/native/first_folder/delta.rs
      The file that makes a folder no move has made.
\`\`\`
`;

/**
 One fixture crate and the paths a move of one of its folders reads.

 @returns the fixture's root, the paths a move needs and its git environment

 @example
 ```ts
 const fixture = await makeMovedTree();
 ```
 */
async function makeMovedTree(): Promise<{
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
    'native-source-file-move-',
  ),);
  const root: string = folder.path;
  const dataPath: string = join(
    root,
    'data.json',
  );
  await writeData({
    dataPath,
    placements: FIXTURE_PLACEMENTS,
  },);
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
      'lifted, in the order of the lifts': [],
      'folded into the program': [],
    }, null, 2,)}\n`,
  );
  const groupPath: string = join(
    root,
    'the-group-of-each-target-folder.json',
  );
  await writeFile(
    groupPath,
    `${JSON.stringify(FIXTURE_GROUP, null, 2,)}\n`,
  );
  /**
   The source tree, every file standing in the folder its row sends it to before the row that changed.
   */
  await mkdir(
    join(
      root,
      'src',
      'native',
      'first_folder',
      'uses',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'second_folder',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'last_folder',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'reader',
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
      '//! The fixture\'s crate root.',
      '/// The fixture\'s folder that loses a file.',
      'pub mod first_folder;',
      '',
      '/// The fixture\'s folder that gains a file.',
      'pub mod second_folder;',
      '',
      '/// The fixture\'s folder whose one file leaves it.',
      'pub mod last_folder;',
      '',
      '/// The fixture\'s folder of files that name a module by a path.',
      'pub mod reader;',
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
    '//! The fixture\'s entry file.\nfn main() {}\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'first_folder',
      'mod.rs',
    ),
    [
      '//! What:',
      '//!  The fixture\'s folder that loses a file.',
      '//! Why:',
      '//!  A moved tree whose one row changed after the folder was moved.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `alpha.rs`:',
      '//!   the file the changed row sends to the second folder.',
      '//! - `beta.rs`:',
      '//!   the file that stays where it stands.',
      '//! - `delta.rs`:',
      '//!   the file that makes a folder no move has made yet.',
      '',
      '/// The file the changed row sends away.',
      'pub mod alpha;',
      'pub mod beta;',
      'pub mod delta;',
      '',
      'pub use alpha::Alpha;',
      'pub use beta::{ the_name_one, the_name_two, Beta };',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'first_folder',
      'alpha.rs',
    ),
    [
      '//! The file the changed row sends to the second folder.',
      'use crate::testing::test_support::fixture;',
      '/// The alpha value.',
      'pub struct Alpha;',
      '/// The second item the braced list names.',
      'pub struct A2;',
      '/// Uses its own folder\'s sibling by `super::`, and the test support it links to.',
      'pub fn alpha() { let _ = (fixture(), super::beta::Beta); }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'first_folder',
      'alpha_tests.rs',
    ),
    [
      'use crate::first_folder::alpha::Alpha;',
      '#[test]',
      'fn a_control() { let _ = Alpha; }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'first_folder',
      'beta.rs',
    ),
    [
      '//! The file that stays where it stands.',
      'use super::alpha::Alpha;',
      '/// The beta value, which only the folder sees until a file of it leaves.',
      'pub(super) struct Beta;',
      '/// The first name the folder re-exports from this file.',
      'pub fn the_name_one() {}',
      '/// The second name the folder re-exports from this file.',
      'pub fn the_name_two() {}',
      '/// Names the sibling that leaves by `super::`.',
      'pub fn beta() { let _ = Alpha; }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'first_folder',
      'delta.rs',
    ),
    [
      '//! The file that makes a folder no move has made.',
      'use crate::first_folder::{ the_name_one, the_name_two };',
      'use crate::testing::test_support::fixture;',
      '/// The delta value.',
      'pub fn delta() { let _ = (fixture(), the_name_one, the_name_two); }',
      '',
    ].join('\n',),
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
      'first_folder',
      'uses',
      'testing',
    ),
    'dir',
  );
  await mkdir(
    join(
      root,
      'src',
      'native',
      'shelf_parent',
      'inner',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'shelf_parent',
      'mod.rs',
    ),
    [
      '//! What:',
      '//!  The fixture\'s parent folder whose own index names the child folder it holds.',
      '//! Why:',
      '//!  The sweep leaves such an index where it stands, because it contributes no line to the child folder.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `inner/keep.rs`:',
      '//!   the child folder\'s file, which stands where its row names.',
      '',
      'pub mod inner;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'shelf_parent',
      'inner',
      'keep.rs',
    ),
    '//! The child folder\'s file, which stands where its row names.\npub fn keep() {}\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'second_folder',
      'mod.rs',
    ),
    [
      '//! What:',
      '//!  The fixture\'s folder that gains a file.',
      '//! Why:',
      '//!  The folder a changed row names.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `gamma.rs`:',
      '//!   the second folder\'s own file.',
      '',
      'pub mod gamma;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'second_folder',
      'gamma.rs',
    ),
    '//! The second folder\'s own file.\npub fn gamma() {}\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'last_folder',
      'mod.rs',
    ),
    [
      '//! What:',
      '//!  The fixture\'s folder whose one file leaves it.',
      '//! Why:',
      '//!  The folder goes with its index when its only file leaves.',
      '//!',
      '//! Files in this folder,',
      '//! each using only files listed before it:',
      '//!',
      '//! - `only_file.rs`:',
      '//!   the fixture\'s only file of this folder.',
      '',
      'pub mod only_file;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'last_folder',
      'only_file.rs',
    ),
    [
      '//! The fixture\'s only file of the folder that goes.',
      'use crate::testing::test_support::fixture;',
      '/// The only file\'s own function.',
      'pub fn only() { fixture(); }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'reader',
      'mod.rs',
    ),
    [
      '//! The fixture\'s folder of files that name a module by a path.',
      'pub mod reader;',
      'pub mod reader_braced;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'reader',
      'reader.rs',
    ),
    [
      '//! The file that names the moved module by its `crate::` path.',
      'use crate::first_folder::alpha::Alpha;',
      '/// Reads the moved module.',
      'pub fn read() { let _ = Alpha; }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'reader',
      'reader_braced.rs',
    ),
    [
      '//! The file that names the moved module inside a braced `use` list.',
      'use crate::first_folder::{',
      '    alpha::Alpha,',
      '    alpha::A2,',
      '};',
      '/// Reads the two items the braced list names.',
      'pub fn read_braced() { let _ = (Alpha, A2); }',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'testing',
      'test_support.rs',
    ),
    '/// A test support helper the moving files use.\npub fn fixture() {}\n',
  );
  await writeFile(
    join(
      root,
      'src',
      'native',
      'source_guard',
      'items_nameable_from_outside_release.txt',
    ),
    '# The fixture\'s published names.\nfirst_folder::alpha fn alpha\nfirst_folder::inner::keep_inside fn keep\n',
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
    '# The fixture\'s allow list, which no move of this tree adds a line to.\n',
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
 The planning data the fixture writes, with the rows a case changes.

 @param options - the data's path and the rows, each module with its crate, folder and file

 @example
 ```ts
 await writeData({ dataPath, placements: FIXTURE_PLACEMENTS });
 ```
 */
async function writeData({ dataPath, placements, }: {
  readonly dataPath: string;
  readonly placements: Record<string, readonly [string, string, string]>;
},): Promise<void> {
  await writeFile(
    dataPath,
    `${JSON.stringify({
      after_the_reformat: {
        placements,
        folder_placement: {},
        new_target_folders: {},
        rows_whose_file_is_gone: [],
      },
    }, null, 2,)}\n`,
  );
}

/**
 The options a move of one fixture folder's files reads.

 @param options - the fixture, the folder the files stand in, the files a run names and the words a move needs

 @returns the options of `moveSourceFiles`

 @example
 ```ts
 const options = fileMoveOptions({ fixture, sourceFolder: 'native/first_folder', files: ['native/first_folder/alpha.rs'] });
 ```
 */
function fileMoveOptions({ fixture, sourceFolder, files, dryRun = false, message }: {
  readonly fixture: Awaited<ReturnType<typeof makeMovedTree>>;
  readonly sourceFolder: string;
  readonly files?: readonly string[];
  readonly dryRun?: boolean;
  readonly message?: string;
},) {
  return {
    crateRoot: fixture.root,
    repositoryRoot: fixture.root,
    sourceFolder,
    dataPath: fixture.dataPath,
    decidedPath: fixture.decidedPath,
    targetTreeFilesPath: fixture.targetTreePath,
    liftsPath: fixture.liftsPath,
    groupPath: fixture.groupPath,
    dryRun,
    message: message ?? `refactor(cli): the files of '${sourceFolder}' that its rows send elsewhere move`,
    ...(files === undefined ? {} : { files, }),
    gitEnvironment: fixture.gitEnvironment,
  };
}

/**
 Every file of one fixture tree with its bytes, keyed by its path relative to the fixture's root.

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
  const files = new Map<string, string>();
  for (const path of await sourceTreeFiles({ root, },)) {
    const name: string = relative(
      root,
      path,
    );
    if ((name === 'git.jsonl') || name.startsWith('stand-in/')) continue;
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
 The text one file of a fixture tree holds, and nothing when the tree does not hold it.

 @param root - the fixture's root

 @param path - the file's path under the root

 @returns the file's text, or the empty text when no file stands there

 @example
 ```ts
 await textOf({ root: fixture.root, path: 'src/native/second_folder/mod.rs' });
 ```
 */
async function textOf({ root, path, }: {
  readonly root: string;
  readonly path: string;
},): Promise<string> {
  /**
   The file's whole path in the fixture tree, which a control reads without a refusal of its own.
   */
  const full: string = join(
    root,
    path,
  );
  if (!existsSync(full,)) return '';
  return readFile(
    full,
    'utf8',
  );
}

/**
 What the fixture's stand-in `git` was given, one record per call.

 @param options - the file the stand-in appended its records to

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
 The line of the fixture's allow list that names a folder inside the moved one, which the refused shape writes.

The line's use reaches the nested folder through that folder's own index, which a move keyed by the folder holding it
 carries no placement for: `other/other.rs` names `crate::first_folder::inner::keep`, and `inner/mod.rs` re-exports
`keep` from the file that holds it with a `*`, so no name of a placed file spells what the use writes.
 */
const A_LINE_NAMING_A_FOLDER_INSIDE_THE_MOVED_ONE = 'missing-link src/native/other -> src/native/first_folder/inner';

/**
 A line of the fixture's allow list that names a folder under the moved one that no file of the tree stands under, which
 is the shape the move takes away and cannot write.
 */
const A_LINE_NAMING_A_FOLDER_NO_FILE_STANDS_UNDER = 'missing-link src/native/other -> src/native/first_folder/emptied';


/**
 Gives the fixture a nested folder, a folder that uses it through the nested folder's index, and the line that records
 that use.

 A move of `native/first_folder` carries the files that stand in it and the files of the folders under it, and the nested
 folder's files stand where their rows name them, so the line says the same thing before and after the move.

 @param options - the fixture to give them to

 @example
 ```ts
 await addANestedFolderAndTheLineThatNamesIt({ fixture });
 ```
 */
async function addANestedFolderAndTheLineThatNamesIt({ fixture, }: {
  readonly fixture: Awaited<ReturnType<typeof makeMovedTree>>;
},): Promise<void> {
  await mkdir(
    join(
      fixture.root,
      'src',
      'native',
      'first_folder',
      'inner',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      fixture.root,
      'src',
      'native',
      'first_folder',
      'inner',
      'mod.rs',
    ),
    [
      '//! The fixture\'s nested folder, which the move of the folder above it does not carry.',
      'pub mod keep_inside;',
      '',
      'pub use keep_inside::*;',
      '',
    ].join('\n',),
  );
  await writeFile(
    join(
      fixture.root,
      'src',
      'native',
      'first_folder',
      'inner',
      'keep_inside.rs',
    ),
    '//! The nested folder\'s file, which stands where its row names.\npub fn keep() {}\n',
  );
  await mkdir(
    join(
      fixture.root,
      'src',
      'native',
      'other',
    ),
    { recursive: true, },
  );
  await writeFile(
    join(
      fixture.root,
      'src',
      'native',
      'other',
      'other.rs',
    ),
    [
      '//! The fixture\'s file that uses the nested folder through its own index.',
      'use crate::first_folder::inner::keep;',
      '/// Reads the name the nested folder re-exports.',
      'pub fn other() { keep(); }',
      '',
    ].join('\n',),
  );
  /**
   The crate root's declaration of the folder that uses the nested one, and of the nested one under its parent.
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
      '/// The fixture\'s folder that loses a file.',
      'pub mod first_folder;',
      '',
      '/// The fixture\'s folder that gains a file.',
      'pub mod second_folder;',
      '',
      '/// The fixture\'s folder whose one file leaves it.',
      'pub mod last_folder;',
      '',
      '/// The fixture\'s folder of files that name a module by a path.',
      'pub mod reader;',
      '',
      '/// The fixture\'s folder that uses the nested folder through its own index.',
      'pub mod other;',
      '',
    ].join('\n',),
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
      ...(await readFile(
        join(
          fixture.root,
          'src',
          'native',
          'first_folder',
          'mod.rs',
        ),
        'utf8',
      )).split('\n',),
      'pub mod inner;',
      '',
    ].join('\n',),
  );
  /**
   The rows that place the two files this helper adds, and the group rows of the two folders they stand in.
   */
  await writeData({
    dataPath: fixture.dataPath,
    placements: {
      ...FIXTURE_PLACEMENTS,
      keep_inside: ['cli', 'first_folder/inner', 'keep_inside',],
      other: ['cli', 'other', 'other',],
    },
  },);
  const group: { shelves: Record<string, unknown>; target_folders: Record<string, unknown>; libraries: Record<string, unknown>; } = JSON.parse(await readFile(
    fixture.groupPath,
    'utf8',
  ),) as { shelves: Record<string, unknown>; target_folders: Record<string, unknown>; libraries: Record<string, unknown>; };
  group.shelves.other = { kind: 'entry', purpose: 'The fixture\'s folder that uses the nested folder.', children: ['other',], };
  group.target_folders['cli/other'] = { crate: 'cli', folder: 'other', stands_under: 'other', why: 'The fixture keeps this folder as an entry of one folder.', what_it_holds: 'The fixture\'s folder that uses the nested folder through its own index.', };
  group.target_folders['cli/first_folder/inner'] = { crate: 'cli', folder: 'inner', stands_under: 'first_folder', why: 'The fixture keeps this child folder as an entry of the folder it stands under.', what_it_holds: 'The fixture\'s nested folder, which the move of the folder above it does not carry.', };
  await writeFile(
    fixture.groupPath,
    `${JSON.stringify(group, null, 2,)}\n`,
  );
  /**
   The line the list holds, appended to the fixture's own one-line list.
   */
  const allowListPath: string = join(
    fixture.root,
    'layout-allow-list',
    'folder-rule.txt',
  );
  await writeFile(
    allowListPath,
    `${await readFile(
      allowListPath,
      'utf8',
    )}${A_LINE_NAMING_A_FOLDER_INSIDE_THE_MOVED_ONE}\n`,
  );
}

await describe({
  name: moveSourceFiles.name,
  children: [
    it({
      name: 'answers what a folder-keyed move cannot carry: the folder a changed row names is not in the crate, and the file\'s own reading places it',
      fn: async () => {
        const fixture = await makeMovedTree();
        /**
         The folder-keyed reading of the folder the row used to name, which the move that changed the row left behind.
         */
        let refusal: unknown;
        try {
          await readPlacement({
            crateRoot: fixture.root,
            sourceFolder: 'native/gone_folder',
            dataPath: fixture.dataPath,
            decidedPath: fixture.decidedPath,
            liftsPath: fixture.liftsPath,
            groupPath: fixture.groupPath,
          },);
        }
        catch (error) {
          refusal = error;
        }
        expect(refusal,).toBeInstanceOf(PlacementDataError,);
        expect((refusal as Error).message,).toContain('the source folder \'native/gone_folder\' is not in this crate',);
        /**
         The file-keyed reading of the same row: the file stands in the folder the move that changed its row put it in.
         */
        const read = await readFilesLeaving({
          crateRoot: fixture.root,
          folder: 'native/first_folder',
          files: ['native/first_folder/alpha.rs',],
          dataPath: fixture.dataPath,
          decidedPath: fixture.decidedPath,
          liftsPath: fixture.liftsPath,
          groupPath: fixture.groupPath,
        },);
        expect(read.answer.placements.map(function targetOf(placement): string {
          return `${placement.source} -> ${placement.target}`;
        },),).toEqual([
          'native/first_folder/alpha.rs -> native/second_folder/alpha.rs',
          'native/first_folder/alpha_tests.rs -> native/second_folder/alpha_tests.rs',
        ],);
        expect(read.leaving.theFolderGoes,).toBe(false,);
        expect(read.leaving.modules,).toEqual([
          'alpha',
          'alpha_tests',
        ],);
      },
    }),

    it({
      name: 'moves one file into a folder that already stands, writes both indexes, and makes one commit that names every path',
      fn: async () => {
        const fixture = await makeMovedTree();
        const report: MoveReport = await moveSourceFiles(fileMoveOptions({
          fixture,
          sourceFolder: 'native/first_folder',
          files: ['native/first_folder/alpha.rs',],
        },),);
        expect(report.commit?.hash,).toBe(STAND_IN_HASH,);
        /**
         The file and the sidecar that follows it stand in the target folder now.
         */
        expect(
          existsSync(join(fixture.root, 'src', 'native', 'second_folder', 'alpha.rs',)),
        ).toBe(true,);
        expect(
          existsSync(join(fixture.root, 'src', 'native', 'second_folder', 'alpha_tests.rs',)),
        ).toBe(true,);
        expect(
          existsSync(join(fixture.root, 'src', 'native', 'first_folder', 'alpha.rs',)),
        ).toBe(false,);
        /**
         The folder the file left keeps its own top doc, its sibling's `mod` line and its own list, and loses the file's.
         */
        const left: string = await textOf({ root: fixture.root, path: 'src/native/first_folder/mod.rs', },);
        expect(left,).toContain('//!  A moved tree whose one row changed after the folder was moved.',);
        expect(left,).toContain('pub mod beta;',);
        expect(left,).not.toContain('pub mod alpha;',);
        expect(left,).not.toContain('pub use alpha::Alpha;',);
        expect(left,).toContain('the_name_one',);
        expect(left,).toContain('pub use beta::',);
        expect(left,).not.toContain('`alpha.rs`',);
        expect(left,).toContain('`beta.rs`',);
        /**
         The folder the file landed in declares it and lists it after its own file.
         */
        const gained: string = await textOf({ root: fixture.root, path: 'src/native/second_folder/mod.rs', },);
        expect(gained,).toContain('pub mod gamma;',);
        expect(gained,).toContain('pub mod alpha;',);
        expect(gained,).toContain('`alpha.rs`',);
        expect(gained.indexOf('`alpha.rs`',),).toBeLessThan(gained.indexOf('`gamma.rs`',),);
        expect(gained,).toContain('pub use alpha::Alpha;',);
        /**
         The commit names both ends of each rename, the two indexes and every rewritten file, and nothing else.
         */
        const commit: readonly string[] = (await gitCalls({ log: fixture.gitLog, },))
          .filter(function isCommit(args): boolean {
            return args[0] === 'commit';
          },)
          .flatMap(function pathsOf(args): readonly string[] {
            const at: number = args.indexOf('--',);
            return at === (-1) ? [] : args.slice(at + 1,);
          },);
        expect(commit,).toContain('src/native/first_folder/alpha.rs',);
        expect(commit,).toContain('src/native/second_folder/alpha.rs',);
        expect(commit,).toContain('src/native/first_folder/alpha_tests.rs',);
        expect(commit,).toContain('src/native/second_folder/alpha_tests.rs',);
        expect(commit,).toContain('src/native/first_folder/mod.rs',);
        expect(commit,).toContain('src/native/second_folder/mod.rs',);
        expect(commit,).toContain('src/native/reader/reader.rs',);
        expect(commit,).toContain('src/native/reader/reader_braced.rs',);
        expect(commit,).toContain('src/native/first_folder/beta.rs',);
      },
    }),

    it({
      name: 'moves one file into a folder the tree did not hold, and writes its index, its link and the crate root\'s declaration',
      fn: async () => {
        const fixture = await makeMovedTree();
        await moveSourceFiles(fileMoveOptions({
          fixture,
          sourceFolder: 'native/first_folder',
          files: ['native/first_folder/delta.rs',],
        },),);
        /**
         The folder a move has not made stands now, with an index a folder's first move writes: the group file's sentence,
         the linter's marker, the file's entry and its `mod` line.
         */
        const created: string = await textOf({ root: fixture.root, path: 'src/native/third_folder/mod.rs', },);
        expect(created,).toContain('The fixture\'s folder no move has made yet',);
        expect(created,).toContain('Files in this folder,',);
        expect(created,).toContain('`delta.rs`',);
        expect(created,).toContain('pub mod delta;',);
        /**
         The file's `uses/` link stands in the new folder, pointing at the folder the file uses.
         */
        expect(
          existsSync(join(fixture.root, 'src', 'native', 'third_folder', 'uses', 'testing',)),
        ).toBe(true,);
        /**
         The crate root declares the new folder, because the folder's shelf is an entry of one folder.
         */
        const root: string = await textOf({ root: fixture.root, path: 'src/native/lib.rs', },);
        expect(root,).toContain('pub mod third_folder;',);
        expect(root,).toContain('pub mod first_folder;',);
        /**
         The folder the file left keeps the link its other file uses, and loses nothing else.
         */
        expect(
          existsSync(join(fixture.root, 'src', 'native', 'first_folder', 'uses', 'testing',)),
        ).toBe(true,);
      },
    }),

    it({
      name: 'moves the last file of a folder, and the folder goes with its index and the link only that file used',
      fn: async () => {
        const fixture = await makeMovedTree();
        const report: MoveReport = await moveSourceFiles(fileMoveOptions({
          fixture,
          sourceFolder: 'native/last_folder',
          files: ['native/last_folder/only_file.rs',],
        },),);
        expect(report.moved.map(function pathOf(path): string {
          return `${path.from} -> ${path.to}`;
        },).toSorted(),).toEqual([
          'src/native/last_folder/mod.rs -> src/native/second_folder/mod.rs',
          'src/native/last_folder/only_file.rs -> src/native/second_folder/only_file.rs',
        ],);
        expect(
          existsSync(join(fixture.root, 'src', 'native', 'last_folder',)),
        ).toBe(false,);
        expect(
          existsSync(join(fixture.root, 'src', 'native', 'second_folder', 'only_file.rs',)),
        ).toBe(true,);
        /**
         The index the folder gave up is merged into the index that already stood, so the folder holds one index.
         */
        const gained: string = await textOf({ root: fixture.root, path: 'src/native/second_folder/mod.rs', },);
        expect(gained,).toContain('pub mod gamma;',);
        expect(gained,).toContain('pub mod only_file;',);
        expect(gained,).toContain('`only_file.rs`',);
        /**
         The crate root declares no folder that is gone.
         */
        const root: string = await textOf({ root: fixture.root, path: 'src/native/lib.rs', },);
        expect(root,).not.toContain('pub mod last_folder;',);
      },
    }),

    it({
      name: 'rewrites the crate:: path, the augmented super:: path and the braced use list that name the file',
      fn: async () => {
        const fixture = await makeMovedTree();
        await moveSourceFiles(fileMoveOptions({
          fixture,
          sourceFolder: 'native/first_folder',
          files: ['native/first_folder/alpha.rs',],
        },),);
        /**
         The reader that names the module by its whole `crate::` path.
         */
        const reader: string = await textOf({ root: fixture.root, path: 'src/native/reader/reader.rs', },);
        expect(reader,).toContain('use crate::second_folder::alpha::Alpha;',);
        /**
         The reader that names it inside a braced `use` list: the item's folder follows the file.
         */
        const braced: string = await textOf({ root: fixture.root, path: 'src/native/reader/reader_braced.rs', },);
        expect(braced,).toContain('use crate::second_folder::{',);
        expect(braced,).toContain('alpha::Alpha',);
        /**
         The sibling that stays names the file that left by a `crate::` path, because `super::` no longer resolves.
         */
        const sibling: string = await textOf({ root: fixture.root, path: 'src/native/first_folder/beta.rs', },);
        expect(sibling,).toContain('use crate::second_folder::alpha::Alpha;',);
        /**
         The file that left names the sibling that stays by a `crate::` path.
         */
        const moved: string = await textOf({ root: fixture.root, path: 'src/native/second_folder/alpha.rs', },);
        expect(moved,).toContain('crate::first_folder::beta::Beta',);
        /**
         The item the sibling declared to the folder alone is widened, because a file of the folder now names it from
         another folder, and the dry run of the same move says the same line.
         */
        expect(sibling,).toContain('pub(crate) struct Beta;',);
        const preview = await moveSourceFiles(fileMoveOptions({
          fixture: await makeMovedTree(),
          sourceFolder: 'native/first_folder',
          files: ['native/first_folder/alpha.rs',],
          dryRun: true,
        },),);
        expect(preview.widened.map(function line(wide): string {
          return `${wide.file}: ${wide.item}`;
        },),).toEqual(['src/native/first_folder/beta.rs: Beta',],);
      },
    }),

    it({
      name: 'moves every file that does not stand in the folder its row names, and a second run moves nothing and says so',
      fn: async () => {
        const fixture = await makeMovedTree();
        /**
         The sweep: the changed rows of the tree are the three files a folder's move left where they stood.
         */
        const first: MoveReport = await moveSourceFiles(fileMoveOptions({
          fixture,
          sourceFolder: 'native/first_folder',
        },),);
        expect(first.placements.map(function targetOf(placement): string {
          return `${placement.source} -> ${placement.target}`;
        },),).toEqual([
          'native/first_folder/alpha.rs -> native/second_folder/alpha.rs',
          'native/first_folder/alpha_tests.rs -> native/second_folder/alpha_tests.rs',
          'native/first_folder/delta.rs -> native/third_folder/delta.rs',
        ],);
        /**
         The tree the first run left, which a second run reads and changes nothing of.
         */
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        const second: MoveReport = await moveSourceFiles(fileMoveOptions({
          fixture,
          sourceFolder: 'native/first_folder',
        },),);
        expect(second.nothingToMove,).toBe(true,);
        expect(second.commit,).toBeUndefined();
        expect(await treeOf({ root: fixture.root, },),).toEqual(before,);
      },
    }),

    it({
      name: 'leaves the crate path of a file that stays as it stands when the folder stands under a shelf',
      fn: async () => {
        /**
         The path a reader writes for a module the move does not carry: the shelf's segment stands once in it, and a
         rewrite that matched the folder's own name inside that path would write the shelf twice.
         */
        const text: string = 'use crate::a_group_of_two_folders::the_folder::beta::Beta;\n';
        const rewritten: string = rewriteText({
          text,
          folder: 'the_folder',
          sourceFolder: 'native/the_folder',
          placements: [
            {
              source: 'native/the_folder/beta.rs',
              module: 'beta',
              target: 'native/the_folder/beta.rs',
              targetModule: 'beta',
              targetFolder: 'the_folder',
              modulePath: 'a_group_of_two_folders::the_folder',
              shelf: 'a_group_of_two_folders',
              crate: 'cli',
              rule: 'the file stays in its folder',
            },
            {
              source: 'native/the_folder/alpha.rs',
              module: 'alpha',
              target: 'native/second_folder/alpha.rs',
              targetModule: 'alpha',
              targetFolder: 'second_folder',
              modulePath: 'second_folder',
              crate: 'cli',
              rule: 'the planning data\'s row for this module',
            },
          ],
          paths: [],
          bareFolder: true,
          theFolderGoes: false,
        },);
        expect(rewritten,).toBe(text,);
      },
    }),

    it({
      name: 'gives a file that stays its own folder path, in a crate whose source root is src itself',
      fn: async () => {
        /**
         The crate this round met: its source root is `src/` itself, so the folder's path is the crate path and no level
         stands in front of it. A file placed at an empty module path rewrites every sibling path to `crate::::module`.
         */
        const staying = stayingPlacement({
          file: {
            path: 'making_a_clone_of_a_worktree_with_zfs/companion_buffers_tests.rs',
            module: 'companion_buffers_tests',
            text: '',
            sidecar: true,
            testTarget: false,
            declaredBy: [],
          },
          sourceRoot: '',
          programCrate: 'cli',
        },);
        expect(staying.modulePath,).toBe('making_a_clone_of_a_worktree_with_zfs',);
        expect(staying.targetFolder,).toBe('making_a_clone_of_a_worktree_with_zfs',);
        expect(staying.target,).toBe('making_a_clone_of_a_worktree_with_zfs/companion_buffers_tests.rs',);
      },
    }),

    it({
      name: 'sweeps no folder\'s own index out of the folder that keeps the files its index names',
      fn: async () => {
        const fixture = await makeMovedTree();
        /**
         The parent's files name one target inside the parent, the child folder, so the index's own placement is that
         child's index while the parent keeps standing: a sweep leaves the index where it stands, as the folder move does.
         */
        const report: MoveReport = await moveSourceFiles(fileMoveOptions({
          fixture,
          sourceFolder: 'native/shelf_parent',
        },),);
        expect(report.nothingToMove,).toBe(true,);
        expect(report.placements,).toEqual([],);
        expect(report.commit,).toBeUndefined();
        expect(
          existsSync(join(fixture.root, 'src', 'native', 'shelf_parent', 'mod.rs',)),
        ).toBe(true,);
        expect(
          existsSync(join(fixture.root, 'src', 'native', 'shelf_parent', 'inner', 'mod.rs',)),
        ).toBe(false,);
      },
    }),

    it({
      name: 'leaves a braced item of a folder\'s re-exported names as it stands when no file of that folder leaves',
      fn: async () => {
        const fixture = await makeMovedTree();
        /**
         The moved file names two names the folder it names re-exports from a file that stays: the item's own folder
         keeps standing, so the braced item needs no rewrite, and a reader of the whole tree is no refusal.
         */
        const report: MoveReport = await moveSourceFiles(fileMoveOptions({
          fixture,
          sourceFolder: 'native/first_folder',
          files: ['native/first_folder/delta.rs',],
        },),);
        expect(report.placements.map(function targetOf(placement): string {
          return `${placement.source} -> ${placement.target}`;
        },),).toEqual(['native/first_folder/delta.rs -> native/third_folder/delta.rs',],);
        const moved: string = await textOf({ root: fixture.root, path: 'src/native/third_folder/delta.rs', },);
        expect(moved,).toContain('the_name_one',);
        expect(moved,).toContain('the_name_two',);
      },
    }),

    it({
      name: 'refuses a row that names a folder the group file holds no row for, and names the folder',
      fn: async () => {
        const fixture = await makeMovedTree();
        await writeData({
          dataPath: fixture.dataPath,
          placements: {
            ...FIXTURE_PLACEMENTS,
            alpha: ['cli', 'a_folder_no_row_holds', 'alpha',],
          },
        },);
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        let refusal: unknown;
        try {
          await moveSourceFiles(fileMoveOptions({
            fixture,
            sourceFolder: 'native/first_folder',
            files: ['native/first_folder/alpha.rs',],
          },),);
        }
        catch (error) {
          refusal = error;
        }
        expect(refusal,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refusal as Error).message,).toContain('which layout-placement/the-group-of-each-target-folder.json does not hold as a target folder',);
        expect(await treeOf({ root: fixture.root, },),).toEqual(before,);
      },
    }),

    it({
      name: 'refuses a braced use list whose leaves land in two folders, and writes nothing',
      fn: async () => {
        const fixture = await makeMovedTree();
        /**
         The reader whose braced list names one file that leaves and one that stays: one braced item names one folder, and
         no rewrite of it compiles.
         */
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'reader',
            'reader_braced.rs',
          ),
          [
            '//! The file that names the moved module and the one that stays in one braced `use` list.',
            'use crate::first_folder::{',
            '    alpha::Alpha,',
            '    beta::Beta,',
            '};',
            '/// Reads both items of the folder.',
            'pub fn read_braced() { let _ = (Alpha, Beta); }',
            '',
          ].join('\n',),
        );
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        let refusal: unknown;
        try {
          await moveSourceFiles(fileMoveOptions({
            fixture,
            sourceFolder: 'native/first_folder',
            files: ['native/first_folder/alpha.rs',],
          },),);
        }
        catch (error) {
          refusal = error;
        }
        expect(refusal,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refusal as Error).message,).toContain('a braced item names one folder',);
        expect(await treeOf({ root: fixture.root, },),).toEqual(before,);
      },
    }),

    it({
      name: 'moves both changed rows where the allow list holds a line naming a folder the move does not carry, and leaves the tree the form for one file leaves',
      fn: async () => {
        /**
         The sweep: two rows of the folder changed, one to a folder that stands and one to a folder no move has made, and
         a line of the list naming a folder inside the moved one that the move carries no file of.
         */
        const sweep: Awaited<ReturnType<typeof makeMovedTree>> = await makeMovedTree();
        await addANestedFolderAndTheLineThatNamesIt({ fixture: sweep, },);
        const moved: MoveReport = await moveSourceFiles(fileMoveOptions({
          fixture: sweep,
          sourceFolder: 'native/first_folder',
        },),);
        expect(moved.placements.map(function targetOf(placement): string {
          return `${placement.source} -> ${placement.target}`;
        },),).toEqual([
          'native/first_folder/alpha.rs -> native/second_folder/alpha.rs',
          'native/first_folder/alpha_tests.rs -> native/second_folder/alpha_tests.rs',
          'native/first_folder/delta.rs -> native/third_folder/delta.rs',
        ],);
        /**
         The same two rows by the form for one file, one file and one commit after the other.
         */
        const byFile: Awaited<ReturnType<typeof makeMovedTree>> = await makeMovedTree();
        await addANestedFolderAndTheLineThatNamesIt({ fixture: byFile, },);
        await moveSourceFiles(fileMoveOptions({
          fixture: byFile,
          sourceFolder: 'native/first_folder',
          files: ['native/first_folder/alpha.rs',],
        },),);
        await moveSourceFiles(fileMoveOptions({
          fixture: byFile,
          sourceFolder: 'native/first_folder',
          files: ['native/first_folder/delta.rs',],
        },),);
        /**
         The two trees, file by file: the allow list's lines, every index, every reader's own paths.
         */
        expect(await treeOf({ root: sweep.root, },),).toEqual(await treeOf({ root: byFile.root, },),);
        /**
         The line the refused shape writes stands as it stood, where both forms leave it: the nested folder's files
         stand where their rows name them, so the use the line records is the use it recorded.
         */
        const allowList: string = await textOf({
          root: sweep.root,
          path: 'layout-allow-list/folder-rule.txt',
        },);
        expect(allowList,).toContain(A_LINE_NAMING_A_FOLDER_INSIDE_THE_MOVED_ONE,);
      },
    }),

    it({
      name: 'moves a file out of a folder under the one a run walks in that folder\'s own pass, and leaves the tree the form for one file leaves',
      fn: async () => {
        /**
         The rows of the folder a run walks first name the folders their files already stand in, so the only file that
         leaves stands in the folder under it, and the pass over that folder is the one that carries it.
         */
        const rows: Record<string, readonly [string, string, string]> = {
          ...FIXTURE_PLACEMENTS,
          alpha: ['cli', 'first_folder', 'alpha',],
          delta: ['cli', 'first_folder', 'delta',],
          keep_inside: ['cli', 'second_folder', 'keep_inside',],
          other: ['cli', 'other', 'other',],
        };
        const sweep: Awaited<ReturnType<typeof makeMovedTree>> = await makeMovedTree();
        await addANestedFolderAndTheLineThatNamesIt({ fixture: sweep, },);
        await writeData({ dataPath: sweep.dataPath, placements: rows, },);
        const outside: MoveReport = await moveSourceFiles(fileMoveOptions({
          fixture: sweep,
          sourceFolder: 'native/first_folder',
        },),);
        expect(outside.nothingToMove,).toBe(true,);
        const moved: MoveReport = await moveSourceFiles(fileMoveOptions({
          fixture: sweep,
          sourceFolder: 'native/first_folder/inner',
        },),);
        expect(moved.placements.map(function targetOf(placement): string {
          return `${placement.source} -> ${placement.target}`;
        },),).toContain('native/first_folder/inner/keep_inside.rs -> native/second_folder/keep_inside.rs',);
        /**
         The index of the folder the file left loses the file's `mod` line, and the published names follow the file.
         */
        const left: string = await textOf({
          root: sweep.root,
          path: 'src/native/first_folder/inner/mod.rs',
        },);
        expect(left,).not.toContain('pub mod keep_inside;',);
        const published: string = await textOf({
          root: sweep.root,
          path: 'src/native/source_guard/items_nameable_from_outside_release.txt',
        },);
        expect(published,).toContain('second_folder::keep_inside fn keep',);
        expect(published,).not.toContain('first_folder::inner::keep_inside',);
        /**
         The same row by the form for one file, naming the file: one tree, file by file.
         */
        const byFile: Awaited<ReturnType<typeof makeMovedTree>> = await makeMovedTree();
        await addANestedFolderAndTheLineThatNamesIt({ fixture: byFile, },);
        await writeData({ dataPath: byFile.dataPath, placements: rows, },);
        await moveSourceFiles(fileMoveOptions({
          fixture: byFile,
          sourceFolder: 'native/first_folder/inner',
          files: ['native/first_folder/inner/keep_inside.rs',],
        },),);
        expect(await treeOf({ root: sweep.root, },),).toEqual(await treeOf({ root: byFile.root, },),);      },
    }),

    it({
      name: 'refuses a line naming a folder under the moved one that no file stands under, and says what to do about it',
      fn: async () => {
        const fixture = await makeMovedTree();
        await addANestedFolderAndTheLineThatNamesIt({ fixture, },);
        /**
         The line names a folder under the moved one that the tree does not hold, and the move takes the folder the line's
         other end stands for away: no file pair of the tree proves the use the line records.
         */
        /**
         The line that names a folder under the moved one that no file of the tree stands under.
         */
        const allowListPath: string = join(
          fixture.root,
          'layout-allow-list',
          'folder-rule.txt',
        );
        await writeFile(
          allowListPath,
          `${await readFile(
            allowListPath,
            'utf8',
          )}${A_LINE_NAMING_A_FOLDER_NO_FILE_STANDS_UNDER}\n`,
        );
        const before: ReadonlyMap<string, string> = await treeOf({ root: fixture.root, },);
        let refusal: unknown;
        try {
          await moveSourceFiles(fileMoveOptions({
            fixture,
            sourceFolder: 'native/first_folder',
          },),);
        }
        catch (error) {
          refusal = error;
        }
        expect(refusal,).toBeInstanceOf(SourceFolderMoveRefusalError,);
        expect((refusal as Error).message,).toContain(A_LINE_NAMING_A_FOLDER_NO_FILE_STANDS_UNDER,);
        expect((refusal as Error).message,).toContain('write the line by hand for the folder its use lands in',);
        expect(await treeOf({ root: fixture.root, },),).toEqual(before,);
      },
    }),

    it({
      name: 'hands the stand-in git a search path that holds the Node this test runs under, so its env node line starts',
      fn: async () => {
        const fixture = await makeMovedTree();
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
