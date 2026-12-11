/**
 The two names a move must not type, read from a crate of the test's own.

 The fixture is a folder the test makes (`mkdtempDisposable`): its own `Cargo.toml`, its own libraries file and its own
 planning-shaped data file. No test reads `package/git-policy/cli/src/`, and every fixture goes with the test that made
 it.
 */
import {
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
  type LiftedCrates,
  SourceLayoutError,
  dataCrateNames,
  manifestPaths,
  programCrate,
  readLiftedCrates,
  readSourceLayout,
  sourceFolder,
} from './native-source-layout.ts';

/**
 The crate's manifest a fixture writes: one `[lib]` and one `[[bin]]` under the same source root.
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

[profile.release]
lto = true
`;

/**
 The data one fixture writes: two crates, one the libraries file names and one it does not.
 */
const FIXTURE_DATA = {
  after_the_reformat: {
    placements: {
      a_program_module: ['the_program', 'the_folder', 'a_program_module',],
      a_library_module: ['a_library', 'the_library_folder', 'a_library_module',],
    },
    folder_placement: {
      'native/a_source_folder': [{ target: 'the_program/the_target', files: 1, },],
    },
    new_target_folders: {},
    rows_whose_file_is_gone: [],
  },
};

/**
 The libraries file one fixture writes: the crate that becomes a package of its own, and the one that folds in.
 */
const FIXTURE_LIFTS = {
  'lifted, in the order of the lifts': ['a_lifted_crate',],
  'folded into the program': ['a_library',],
};

/**
 One fixture crate, made under the run's scratch parent.

 @returns the fixture's root, its data file, its libraries file and its manifest

 @example
 ```ts
 const fixture = await makeFixture();
 ```
 */
async function makeFixture(): Promise<{
  readonly root: string;
  readonly dataPath: string;
  readonly liftsPath: string;
  readonly manifestPath: string;
}> {
  const root = await mkdtempDisposable(join(
    homedir(),
    'temp',
    'agent',
    'native-source-layout-',
  ),);
  const dataPath: string = join(
    root.path,
    'data.json',
  );
  await writeFile(
    dataPath,
    `${JSON.stringify(FIXTURE_DATA, null, 2,)}\n`,
  );
  const liftsPath: string = join(
    root.path,
    'lifts.json',
  );
  await writeFile(
    liftsPath,
    `${JSON.stringify(FIXTURE_LIFTS, null, 2,)}\n`,
  );
  const manifestPath: string = join(
    root.path,
    'Cargo.toml',
  );
  await writeFile(
    manifestPath,
    FIXTURE_MANIFEST,
  );
  return {
    root: root.path,
    dataPath,
    liftsPath,
    manifestPath,
  };
}

await describe({
  name: readSourceLayout.name,
  children: [
    //region The program crate's name

    it({
      name: 'reads the program crate as the one crate name the libraries file does not name',
      fn: async () => {
        const fixture = await makeFixture();
        const layout = await readSourceLayout({
          crateRoot: fixture.root,
          dataPath: fixture.dataPath,
          liftsPath: fixture.liftsPath,
        },);
        expect(layout.programCrate,).toBe('the_program',);
        expect(layout.sourceFolder,).toBe('native',);
        expect(layout.edition,).toBe('2024',);
      },
    },),

    it({
      name: 'reads each crate name the data spells, from its rows and its folder targets',
      fn: async () => {
        const names: readonly string[] = dataCrateNames({
          placements: new Map([['a_module', { crate: 'the_program', folder: 'a_folder', file: 'a_module', },],],),
          folderPlacement: new Map([['native/a_folder', [{ target: 'another_crate/a_target', files: 1, },],],],),
        },);
        expect(names,).toEqual(['another_crate', 'the_program',],);
      },
    },),

    it({
      name: 'refuses a data whose crate names leave two the libraries file does not name',
      fn: async () => {
        let refused: unknown;
        try {
          programCrate({
            dataCrates: ['the_program', 'a_crate_nobody_named',],
            lifts: {
              lifted: ['a_lifted_crate',],
              folded: ['a_library',],
            },
          },);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceLayoutError,);
        expect((refused as Error).message,).toContain('the program crate\'s name is the one name the libraries file does not',);
      },
    },),

    //endregion The program crate's name

    //region The source root

    it({
      name: 'reads the source root the manifest\'s [lib] and [[bin]] paths share',
      fn: async () => {
        const paths = manifestPaths({ text: FIXTURE_MANIFEST, },);
        expect(paths.paths,).toEqual(['src/native/lib.rs', 'src/native/main.rs',],);
        expect(paths.edition,).toBe('2024',);
        expect(sourceFolder({ paths: paths.paths, },),).toBe('native',);
      },
    },),

    it({
      name: 'refuses a manifest whose paths stand in two source roots, naming both',
      fn: async () => {
        let refused: unknown;
        try {
          sourceFolder({ paths: ['src/native/lib.rs', 'src/program/main.rs',], },);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceLayoutError,);
        expect((refused as Error).message,).toContain('source roots in 2 folders',);
        expect((refused as Error).message,).toContain('native, program',);
      },
    },),

    it({
      name: 'refuses a manifest that names no [lib] and no [[bin]] path',
      fn: async () => {
        let refused: unknown;
        try {
          sourceFolder({ paths: [], },);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceLayoutError,);
        expect((refused as Error).message,).toContain('gives no `[lib]` or `[[bin]]` path',);
      },
    },),

    it({
      name: 'refuses a manifest whose path stands outside src/, naming it',
      fn: async () => {
        let refused: unknown;
        try {
          sourceFolder({ paths: ['the_crate/lib.rs',], },);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceLayoutError,);
        expect((refused as Error).message,).toContain('stands outside \'src/\'',);
      },
    },),

    //endregion The source root

    //region The libraries file

    it({
      name: 'reads the two lists of the libraries file, and refuses a file that holds neither',
      fn: async () => {
        const fixture = await makeFixture();
        const lifts: LiftedCrates = await readLiftedCrates({ path: fixture.liftsPath, },);
        expect(lifts.lifted,).toEqual(['a_lifted_crate',],);
        expect(lifts.folded,).toEqual(['a_library',],);
        let refused: unknown;
        try {
          await readLiftedCrates({ path: join(
            fixture.root,
            'a_file_no_round_wrote.json',
          ), },);
        }
        catch (error) {
          refused = error;
        }
        expect(refused,).toBeInstanceOf(SourceLayoutError,);
        expect((refused as Error).message,).toContain('could not be read',);
      },
    },),

    //endregion The libraries file
  ],
},);
