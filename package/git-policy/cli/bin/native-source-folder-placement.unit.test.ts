/**
 Where the files of one source folder go, read from a planning-shaped data file of the test's own.

 The fixture is a folder the test makes, holding a `doc/planning`-shaped data file, a `layout-placement/decided/` folder
 of rows, and a `src/` tree with one folder per case. No test reads `package/git-policy/cli/src/`, and every fixture goes
 with the test that made it (`mkdtempDisposable`).
 */
import {
  mkdir,
  mkdtempDisposable,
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
  readPlacementData,
  readSourceFiles,
} from './native-source-folder-placement.ts';

/**
 The planning data one fixture writes, with a row, a split child, a one-target folder and a decided row.
 */
const FIXTURE_DATA = {
  after_the_reformat: {
    placements: {
      placed_module: ['cli', 'target_folder', 'placed_module',],
      renamed_module: ['cli', 'target_folder', 'the_new_name',],
      a_module_of_a_folded_crate: ['a_folded_crate', 'a_folded_folder', 'a_module_of_a_folded_crate',],
    },
    folder_placement: {
      'native/one_target_folder': [{ target: 'cli/other_target', files: 1, },],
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
 The crate's own manifest, which gives the source root and the edition.

 A manifest the reading can place sources by: `[lib]` and `[[bin]]` share `src/native`, the root the fixture's folders
 stand under.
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
  ]) {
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
  return {
    root: root.path,
    dataPath,
    decidedPath,
    liftsPath,
  };
}

await describe({
  name: 'placeSourceFiles',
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
        },);
        expect(answer.refused.map(function source(refused): string {
          return refused.source;
        },),).toEqual(['native/decided_folder/mystery_module.rs',],);
        expect(answer.refused[0]?.message,).toContain('has no placement',);
      },
    },),

    it({
      name: 'refuses a sidecar whose subject neither a name nor a #[path] line gives',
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
        },);
        /**
         The refusal, which names the sidecar and the two readings that found no subject.
         */
        const refused = answer.refused.find(function isLonely(entry): boolean {
          return entry.source.endsWith('lonely_tests.rs',);
        },);
        expect(refused?.message,).toContain('so its subject cannot be found',);
      },
    },),

    it({
      name: 'refuses a module the data places into a crate the libraries file names, naming the crate',
      fn: async () => {
        const fixture = await makeFixture();
        await writeFile(
          join(
            fixture.root,
            'src',
            'native',
            'decided_folder',
            'a_module_of_a_folded_crate.rs',
          ),
          'pub fn folded() {}\n',
        );
        const data = await readPlacementData({ path: fixture.dataPath, },);
        const read = await readSourceFiles({
          crateRoot: fixture.root,
          folder: 'native/decided_folder',
        },);
        /**
         The refusal, which names the file, the crate the row places and the split that has not run.
         */
        let refused: unknown;
        try {
          placeSourceFiles({
            programCrate: 'cli',
            sourceFolder: 'native',
            data,
            decided: new Map(),
            folder: 'native/decided_folder',
            files: read.files,
            declarations: read.declarations,
          },);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(PlacementDataError,);
        expect((refused as Error).message,).toContain('places into crate \'a_folded_crate\'');
        expect((refused as Error).message,).toContain('the crate split has not lifted \'a_folded_crate\' yet',);
      },
    },),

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

    //endregion Refusals
  ],
},);
