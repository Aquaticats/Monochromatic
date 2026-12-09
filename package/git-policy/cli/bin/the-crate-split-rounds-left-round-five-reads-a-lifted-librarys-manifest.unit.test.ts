/**
 The planted controls of round 5's reading of a lifted library's manifest: a dependency entry of the library's manifest
 that names the program's package, or a library the plan's order puts below the library's own, is a use round 5 counts,
 whatever key and whatever alias stands between.

 A library's file can name the program and write no path the reading can see: `extern crate monochromatic_git_policy_cli
 as program;` with `use program::a::B;`, a bare `use monochromatic_git_policy_cli;`, and a manifest that renames the
 dependency as `program = { package = "monochromatic-git-policy-cli" }` all leave the file writing `program::a::B`, which
 begins with no crate name the plan knows. So every case here asks the manifest, and each is read from a fixture tree of
 this test's own rather than from this checkout, whose own count changes every day (`AGENTS.md` rule `THR`).

 The fixture holds the shape the plan's data has: a row for each module of the crate, naming the crate, the target folder
 and the file, and the decision about which libraries the plan lifts, in the order it lifts them. A library's package
 holds the manifest and the source the lift gives it, under `package/<job>/core-rust`.
 */
import {
  mkdir,
  mkdtempDisposable,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { roundFive, } from './the-crate-split-rounds-left-round-five.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';

/**
 Milliseconds one case may take: a case writes a handful of files and walks them, and this host wakes a thread late.
 */
const CASE_TIMEOUT_MS = 120_000;

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The first library the fixture lifts, which the plan's order puts above the second.
 */
const FIRST_LIBRARY = 'first-library';

/**
 The second library the fixture lifts, which the plan's order puts below the first.
 */
const SECOND_LIBRARY = 'second-library';

/**
 The program crate of the fixture, which every library may not use.
 */
const PROGRAM = 'cli';

/**
 The package name the program's crate is published as, which a library's manifest names it by.
 */
const PROGRAM_PACKAGE = 'monochromatic-git-policy-cli';

/**
 The package of the first library, as a manifest names it.
 */
const FIRST_LIBRARY_PACKAGE = `monochromatic-${FIRST_LIBRARY}`;

/**
 The package of the second library, as a manifest names it.
 */
const SECOND_LIBRARY_PACKAGE = `monochromatic-${SECOND_LIBRARY}`;

/**
 A package whose name only begins with the program's, which is no crate of the split.
 */
const FUZZ_PACKAGE = `${PROGRAM_PACKAGE}-fuzz`;

/**
 The one target folder the fixture names for the program, so its rows read as the plan's does.
 */
const PROGRAM_FOLDER = 'reading_the_command';

/**
 The one target folder the fixture names for a library, so its rows read as the plan's does.
 */
const LIBRARY_FOLDER = 'reading_a_library';

/**
 The path the fixture's placement data is written at, which every reading of round 5 opens.
 */
const PLACEMENT_DATA_PATH = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The path the fixture's decision about its lifted libraries is written at, which the real one's own path too.
 */
const LIFTED_LIBRARIES_PATH = 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json';

/**
 The member the plan's decision lists its libraries under.
 */
const LIFTED_MEMBER = 'lifted, in the order of the lifts';

/**
 The folder a source of the crate stands under, which every file of the crate is named by.
 */
const SOURCE_FOLDER = 'package/git-policy/cli/src';

/**
 The folder a library's own package and crate stand in, under `package/<job>`.
 */
const CORE_RUST_FOLDER = 'core-rust';

/**
 The name of the manifest every Cargo package publishes itself with.
 */
const MANIFEST_FILE = 'Cargo.toml';

/**
 The ending a Rust source's name carries.
 */
const RUST_ENDING = '.rs';

/**
 The two places a line about the reading names a library file may stand in.
 */
const PLACES = `${SOURCE_FOLDER} or in a lifted library's package under package/<job>/${CORE_RUST_FOLDER}/src`;

/**
 One file of a fixture tree, at the path it stands at from the tree's root.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 The row that places one module: the crate, the target folder and the file name the plan gives it.
 */
type Row = readonly [string, string, string];

/**
 A folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'round-five-manifest-' });
 ```
 */
async function scratchFolder({ name, }: {
  readonly name: string;
},) {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  return await mkdtempDisposable(join(
    scratchParent,
    name,
  ),);
}

/**
 Write one file of the fixture tree, making the folders above it first.

 @param root - the fixture's root

 @param path - the file's path under that root

 @param text - the file's whole text

 @example
 ```ts
 await writeFixtureFile({ root, path: 'a/b.rs', text: '//! A file.\n' });
 ```
 */
async function writeFixtureFile({
  root,
  path,
  text,
}: {
  readonly root: string;
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  /**
   The file's absolute path.
   */
  const file = join(
    root,
    path,
  );
  await mkdir(dirname(file,), { recursive: true, },);
  await writeFile(
    file,
    text,
    'utf8',
  );
}

/**
 The fixture's decision about its libraries, as its own file holds it.

 @param lifted - the libraries the fixture lifts, in the order it lifts them

 @param folded - the crate names the fixture folds into the program

 @returns the decision as its own file holds it

 @example
 ```ts
 const decision = decisionOf({ lifted: ['first-library'], folded: [] });
 ```
 */
function decisionOf({
  lifted,
  folded,
}: {
  readonly lifted: readonly string[];
  readonly folded: readonly string[];
},): string {
  return `${JSON.stringify(
    {
      [LIFTED_MEMBER]: lifted,
      'folded into the program': folded,
      decided: 'the fixture\'s own decision',
    },
    undefined,
    2,
  )}\n`;
}

/**
 The plan's placement data as the fixture writes it.

 @param rows - the crate, the target folder and the file name of each module, by the module's name

 @returns the placement data as its own file holds it

 @example
 ```ts
 const written = placementsOf({ rows: { one_module: ['cli', 'reading_the_command', 'one_module'] } });
 ```
 */
function placementsOf({ rows, }: {
  readonly rows: Readonly<Record<string, Row>>;
},): string {
  return `${JSON.stringify(
    {
      after_the_reformat: {
        placements: rows,
        folder_placement: {},
      },
    },
    undefined,
    2,
  )}\n`;
}

/**
 The program's one module, which every case's fixture holds so the crate's `src` stands with a file of the program in it.

 @returns the file, at its path under the crate's `src` folder

 @example
 ```ts
 const file = theProgramsModule();
 ```
 */
function theProgramsModule(): FixtureFile {
  return {
    path: `${SOURCE_FOLDER}/one_module${RUST_ENDING}`,
    text: '//! A module the plan places in the program crate.\n\n/// A name a library file must not reach.\npub const ONE: u8 = 1;\n',
  };
}

/**
 The manifest one library publishes itself with, under its package folder.

 @param library - the library the package belongs to

 @param tables - the tables the manifest holds below its `[package]` table, as the case writes them

 @returns the file, at the path it stands at from the fixture's root

 @example
 ```ts
 const manifest = aLibraryManifest({ library: FIRST_LIBRARY, tables: '[dependencies]\n' });
 ```
 */
function aLibraryManifest({
  library,
  tables,
}: {
  readonly library: string;
  readonly tables: string;
},): FixtureFile {
  return {
    path: `package/${library}/${CORE_RUST_FOLDER}/${MANIFEST_FILE}`,
    text: `[package]\nname = "monochromatic-${library}"\nversion = "0.0.0"\n\n${tables}\n`,
  };
}

/**
 One source standing in a library's own package.

 @param library - the library the file belongs to

 @param text - the file's whole text

 @returns the file, at the path it stands at from the fixture's root

 @example
 ```ts
 const file = aPackageSource({ library: FIRST_LIBRARY, text: '//! A file.\n' });
 ```
 */
function aPackageSource({
  library,
  text,
}: {
  readonly library: string;
  readonly text: string;
},): FixtureFile {
  return {
    path: `package/${library}/${CORE_RUST_FOLDER}/src/lib${RUST_ENDING}`,
    text,
  };
}

/**
 The crate root of one library, which names no other package.

 @param library - the library the file belongs to

 @returns the file, at the path it stands at from the fixture's root

 @example
 ```ts
 const file = aCrateRoot({ library: FIRST_LIBRARY });
 ```
 */
function aCrateRoot({ library, }: {
  readonly library: string;
},): FixtureFile {
  return aPackageSource({
    library,
    text: `//! The crate root of ${library}, which names no other package.\n`,
  },);
}

/**
 Read round 5 of one fixture tree, in a scratch folder this case owns.

 @param name - what the case reads, in the scratch folder's own name

 @param decision - the decision about the libraries the fixture lifts

 @param files - the files that stand in the tree

 @returns the reading

 @example
 ```ts
 const reading = await readRoundFive({ name: 'round-five-manifest-', decision, files });
 ```
 */
async function readRoundFive({
  name,
  decision,
  files,
}: {
  readonly name: string;
  readonly decision: string;
  readonly files: readonly FixtureFile[];
},) {
  await using scratch = await scratchFolder({ name, },);
  /**
   The fixture's root.
   */
  const root = join(
    scratch.path,
    'tree',
  );
  await writeFixtureFile({
    root,
    path: PLACEMENT_DATA_PATH,
    text: placementsOf({ rows: { one_module: [
      PROGRAM,
      PROGRAM_FOLDER,
      'one_module',
    ], }, },),
  },);
  await writeFixtureFile({
    root,
    path: LIFTED_LIBRARIES_PATH,
    text: decision,
  },);
  await Promise.all(files.map(async function written(file) {
    await writeFixtureFile({
      root,
      path: file.path,
      text: file.text,
    },);
  },),);
  return await roundFive({
    root,
    sources: await readCrateSources({ root, },),
  },);
}

/**
 The decision of a case whose fixture lifts the first library alone.

 @returns the decision, as its own file holds it

 @example
 ```ts
 const decision = oneLibraryLifted();
 ```
 */
function oneLibraryLifted(): string {
  return decisionOf({
    lifted: [FIRST_LIBRARY,],
    folded: [],
  },);
}

/**
 The manifest of one library, as a line about the tree names it.

 @param library - the library the manifest belongs to

 @returns the manifest's path from the fixture's root

 @example
 ```ts
 const named = manifestPathOf({ library: FIRST_LIBRARY });
 ```
 */
function manifestPathOf({ library, }: {
  readonly library: string;
},): string {
  return `package/${library}/${CORE_RUST_FOLDER}/${MANIFEST_FILE}`;
}

await describe({
  name: 'the planted controls of round 5\'s reading of a lifted library\'s manifest',
  concurrency: 1,
  timeout: CASE_TIMEOUT_MS,
  children: [
    //region The program's package in the library's manifest

    it({
      name: 'round 5 does not read done when a lifted library\'s manifest lists the program under its own name in `[dependencies]`',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library depends on the program's package by its own name.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-own-name-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\n${PROGRAM_PACKAGE} = { path = "../../git-policy/cli" }\n`,
            },),
            aCrateRoot({ library: FIRST_LIBRARY, },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(1,);
        expect(reading.reason,).toContain(
          '1 name the program (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',
        );
        expect(reading.reason,).toContain(
          `first: ${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dependencies] ${PROGRAM_PACKAGE}`,
        );
      },
    },),

    it({
      name: 'round 5 does not read done when a lifted library\'s manifest lists the program under another key with its `package`',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library names the program as `program` and renames the package in the entry.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-renamed-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\nprogram = { package = "${PROGRAM_PACKAGE}", path = "../../git-policy/cli" }\n`,
            },),
            aCrateRoot({ library: FIRST_LIBRARY, },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',);
        expect(reading.reason,).toContain(
          `first: ${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dependencies] program`,
        );
      },
    },),

    it({
      name: 'round 5 does not read done when a lifted library\'s manifest lists the program under a key written `workspace = true`, whose shared entry holds its `package`',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library hands the entry to its own shared table, where the package stands.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-workspace-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\nprogram = { workspace = true }\n\n[workspace.dependencies]\nprogram = { package = "${PROGRAM_PACKAGE}" }\n`,
            },),
            aCrateRoot({ library: FIRST_LIBRARY, },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',);
        expect(reading.reason,).toContain(
          `first: ${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dependencies] program`,
        );
      },
    },),

    it({
      name: 'round 5 does not read done when a lifted library\'s manifest lists the program in `[dev-dependencies]` only',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library depends on the program's package as a development dependency.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-dev-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dev-dependencies]\n${PROGRAM_PACKAGE} = { path = "../../git-policy/cli" }\n`,
            },),
            aCrateRoot({ library: FIRST_LIBRARY, },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',);
        expect(reading.reason,).toContain(
          `first: ${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dev-dependencies] ${PROGRAM_PACKAGE}`,
        );
      },
    },),

    //endregion The program's package in the library's manifest

    //region A library of the plan's order in the library's manifest

    it({
      name: 'round 5 does not read done when a lifted library\'s manifest lists a library the order puts below its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose first library depends on the second, which the order puts below it.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-below-',
          decision: decisionOf({
            lifted: [
              FIRST_LIBRARY,
              SECOND_LIBRARY,
            ],
            folded: [],
          },),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\n${SECOND_LIBRARY_PACKAGE} = { path = "../${SECOND_LIBRARY}/core-rust" }\n`,
            },),
            aCrateRoot({ library: FIRST_LIBRARY, },),
            aLibraryManifest({
              library: SECOND_LIBRARY,
              tables: '',
            },),
            aCrateRoot({ library: SECOND_LIBRARY, },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(2,);
        expect(reading.reason,).toContain(
          '1 name a library the order puts below their own (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',
        );
        expect(reading.reason,).toContain(
          `first: ${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dependencies] ${SECOND_LIBRARY_PACKAGE}`,
        );
      },
    },),

    it({
      name: 'round 5 reads done when a lifted library\'s manifest lists a library the order puts above its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose second library depends on the first, which the order puts above it and the plan
         lets a library use.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-above-',
          decision: decisionOf({
            lifted: [
              FIRST_LIBRARY,
              SECOND_LIBRARY,
            ],
            folded: [],
          },),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: '',
            },),
            aCrateRoot({ library: FIRST_LIBRARY, },),
            aLibraryManifest({
              library: SECOND_LIBRARY,
              tables: `[dependencies]\n${FIRST_LIBRARY_PACKAGE} = { path = "../${FIRST_LIBRARY}/core-rust" }\n`,
            },),
            aCrateRoot({ library: SECOND_LIBRARY, },),
          ],
        },);
        expect(reading.done,).toBe(true,);
        expect(reading.read.count,).toBe(2,);
        expect(reading.reason,).not.toContain('a manifest entry',);
      },
    },),

    it({
      name: 'round 5 reads done when a lifted library\'s manifest lists a crate whose name only begins with the program\'s',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library depends on the program's fuzz crate, which is no crate of the split.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-fuzz-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\n${FUZZ_PACKAGE} = { path = "../../git-policy/cli.fuzz" }\n`,
            },),
            aCrateRoot({ library: FIRST_LIBRARY, },),
          ],
        },);
        expect(reading.done,).toBe(true,);
        expect(reading.read.count,).toBe(1,);
        expect(reading.reason,).not.toContain('a manifest entry',);
      },
    },),

    //endregion A library of the plan's order in the library's manifest

    //region A package that does not stand

    it({
      name: 'round 5 reads a package folder with sources and no manifest as not there, as it did before',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library holds a source that depends on the program in no manifest: nothing
         compiles such a folder, so no manifest of it is read.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-absent-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aPackageSource({
              library: FIRST_LIBRARY,
              text: '//! A file of a folder no manifest declares, which names the program crate.\n\nuse monochromatic_git_policy_cli::one_module::ONE;\n',
            },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(0,);
        expect(reading.reason,).toContain(
          `no library file stands in ${PLACES}, so no use of a library file was counted`,
        );
      },
    },),

    //endregion A package that does not stand

    //region The three forms of an alias, each with the manifest line it needs

    it({
      name: 'round 5 does not read done when a lifted library\'s file writes `extern crate monochromatic_git_policy_cli as program;` and the manifest lists the program',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library aliases the program on an `extern crate` line and reaches it as
         `program::a::B`.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-extern-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\n${PROGRAM_PACKAGE} = { path = "../../git-policy/cli" }\n`,
            },),
            aPackageSource({
              library: FIRST_LIBRARY,
              text: '//! The first form.\n\nextern crate monochromatic_git_policy_cli as program;\nuse program::a::B;\n',
            },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',);
        expect(reading.reason,).toContain(
          `first: ${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dependencies] ${PROGRAM_PACKAGE}`,
        );
      },
    },),

    it({
      name: 'round 5 does not read done when a lifted library\'s file writes `use monochromatic_git_policy_cli as program;` and reaches `program::a::B`',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library renames the crate as it imports it, so no path of the file begins with
         the crate's own name.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-alias-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\n${PROGRAM_PACKAGE} = { path = "../../git-policy/cli" }\n`,
            },),
            aPackageSource({
              library: FIRST_LIBRARY,
              text: '//! The second form.\n\nuse monochromatic_git_policy_cli as program;\n\n/// A use of the aliased crate.\npub fn reaches() -> u8 {\n    return program::one_module::ONE;\n}\n',
            },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',);
        expect(reading.reason,).toContain(
          `first: ${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dependencies] ${PROGRAM_PACKAGE}`,
        );
      },
    },),

    it({
      name: 'round 5 does not read done when a lifted library\'s file names the program only by a bare `use monochromatic_git_policy_cli;`',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library names the program by the import alone and by no path.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-bare-use-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\n${PROGRAM_PACKAGE} = { path = "../../git-policy/cli" }\n`,
            },),
            aPackageSource({
              library: FIRST_LIBRARY,
              text: '//! The second form, bare: the crate is named by the import and by no path.\n\nuse monochromatic_git_policy_cli;\n',
            },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',);
        expect(reading.reason,).toContain(
          `first: ${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dependencies] ${PROGRAM_PACKAGE}`,
        );
      },
    },),

    it({
      name: 'round 5 does not read done when a lifted library\'s manifest renames the program as `program` and the file writes `program::a::B`',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library names the dependency `program` in its manifest, so the file writes the
         program's path under that name and no line of Rust names the crate.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-renamed-file-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\nprogram = { package = "${PROGRAM_PACKAGE}", path = "../../git-policy/cli" }\n`,
            },),
            aPackageSource({
              library: FIRST_LIBRARY,
              text: '//! The third form.\n\n/// A use of the aliased crate.\npub fn reaches() -> u8 {\n    return program::one_module::ONE;\n}\n',
            },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 name the program (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',);
        expect(reading.reason,).toContain(
          `first: ${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dependencies] program`,
        );
      },
    },),

    //endregion The three forms of an alias, each with the manifest line it needs

    //region An entry whose inline table does not close on its line

    it({
      name: 'round 5 does not read done when a lifted library\'s manifest spreads the entry that renames the program over several lines',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library names the program under another key, in an inline table that closes three
         lines below the key, so the entry's own line holds no `package` key.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-spans-lines-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\nprogram = {\n  package = "${PROGRAM_PACKAGE}",\n  path = "../../git-policy/cli",\n}\n`,
            },),
            aCrateRoot({ library: FIRST_LIBRARY, },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 cannot be placed (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',);
        expect(reading.reason,).toContain(`${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dependencies] program`,);
      },
    },),

    it({
      name: 'round 5 does not read done when the shared entry a `workspace = true` key points at is spread over several lines',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library hands the key `program` to its shared table, where the entry of that key
         opens an inline table it closes two lines below.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-shared-spans-lines-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: `[dependencies]\nprogram.workspace = true\n\n[workspace.dependencies]\nprogram = {\n  package = "${PROGRAM_PACKAGE}",\n}\n`,
            },),
            aCrateRoot({ library: FIRST_LIBRARY, },),
          ],
        },);
        expect(reading.done,).toBe(false,);
        expect(reading.reason,).toContain('1 cannot be placed (crate::0, super::0, self::0, a crate name::0, a manifest entry::1)',);
        expect(reading.reason,).toContain(`${manifestPathOf({ library: FIRST_LIBRARY, },)}: [dependencies] program`,);
      },
    },),

    it({
      name: 'round 5 reads done when an entry of another crate closes its inline table on its line or lists its features over several lines in a table of its own',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The reading of a tree whose one library depends on two crates that are none of the split's: one written with an
         inline table that closes on its line before a comment holding a brace, one written as a table of its own whose
         list of features closes two lines below.
         */
        const reading = await readRoundFive({
          name: 'round-five-manifest-closes-on-its-line-',
          decision: oneLibraryLifted(),
          files: [
            theProgramsModule(),
            aLibraryManifest({
              library: FIRST_LIBRARY,
              tables: '[dependencies]\nsysinfo = { version = "1" } # {\n\n[dependencies.serde]\nversion = "1"\nfeatures = [\n  "derive",\n]\n',
            },),
            aCrateRoot({ library: FIRST_LIBRARY, },),
          ],
        },);
        expect(reading.done,).toBe(true,);
        expect(reading.reason,).not.toContain('a manifest entry',);
      },
    },),

    //endregion An entry whose inline table does not close on its line
  ],
},);
