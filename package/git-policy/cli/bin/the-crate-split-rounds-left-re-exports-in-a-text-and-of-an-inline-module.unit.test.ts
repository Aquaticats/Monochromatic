/**
 Round 6's two readings of lines that are not a re-export of another file's name: a `pub use` written inside a text
 literal, and a `pub use` of a module written inside the same file.

 Both are lines the command counted on `main` at `4e43eff366`, and neither can leave the tree: the first is the text a
 fixture is given and the second is the only name a build for another platform reaches the body by. So the reading is
 the thing that changes, and each case here plants one of the two in a fixture tree of its own (`AGENTS.md` rule `THR`).

 The tree is a program that is not finished: its library root declares no module, no manifest and no placement data stand
 beside it, and the one program file is in the shape the plan places one in. So every other round of the order reads it
 not done, and only round 6 is asked here.

 The controls are kept out of `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`, whose fixture is the one all
 thirteen rounds read done from and which a round of this split edits for its own readings.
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

import { textOutsideItsCommentsAndLiterals, } from './the-crate-split-rounds-left-code-scans.ts';
import { moduleShapeOf, } from './the-crate-split-rounds-left-inline-modules-in-a-text.ts';
import { reExportsANameOfAnInlineModule, } from './the-crate-split-rounds-left-whether-a-path-stays-inside-a-body.ts';
import { roundSix, } from './the-crate-split-rounds-left-code-readings.ts';
import type { RoundReading, } from './the-crate-split-rounds-left-reading.ts';
import { readCrateSources, } from './the-crate-split-rounds-left-sources.ts';

/**
 Minutes one case may take: a fixture read is a walk of three files.
 */
const CASE_MINUTES = 2;

/**
 Milliseconds in one minute.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 Milliseconds one case may take.
 */
const CASE_TIMEOUT_MS = CASE_MINUTES * MILLISECONDS_PER_MINUTE;

/**
 Where a scratch folder may be made, which every agent run on this machine keeps to (`AGENTS.md` rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 The words round 6's line ends with, about the re-export it reads and the one it leaves alone, which every run prints.

 The plan says two things about a `lib.rs` (`doc/planning/cli-git-source-layout-target-tree.md`, "no library `lib.rs`
 re-exports anything", and "every `lib.rs` in the target tree holds only `mod` lines and its top doc, with no
 re-exports"), and its decision excuses a re-export inside an index file, which the project's own guard names as the
 library root `lib.rs` or a folder's `mod.rs` (`src/checking_the_source_tree_against_the_rules/no_file_outside_an_index_re_exports_a_name_tests.rs`,
 line 28). So the line reads a `pub use` in a `lib.rs` and leaves one inside a folder's `mod.rs` alone, and says both.

 @param said - the sentence the reading found, without those words

 @returns the whole reason the line prints, with the words it ends with

 @example
 ```ts
 const reason = reExportReason({ said: 'no re-export stands outside a mod.rs' });
 ```
 */
function reExportReason({ said, }: {
  readonly said: string;
},): string {
  return `${said}; it reads a pub use in a lib.rs, the crate's root or a lifted package's, and not one inside a mod.rs`;
}

/**
 The repository root a reading of one text is given, which holds no lifted library's package, so that reading counts the
 crate's own one file and nothing else.
 */
const PROBE_ROOT = '/probe';

/**
 The group the plan's placement data gives the fixture's program file.
 */
const PROGRAM_GROUP = 'understanding_the_git_command_you_typed';

/**
 The target folder the plan's placement data gives it, below that group.
 */
const PROGRAM_FOLDER = 'reading_the_command';

/**
 The module of the fixture's program file.
 */
const PROGRAM_MODULE = 'one_module';

/**
 The folder the fixture's crate keeps its sources in, under the fixture's root.
 */
const SOURCE_FOLDER = 'package/git-policy/cli/src/native';

/**
 The path the fixture's program file stands at, under the fixture's root.
 */
const PROGRAM_FILE_PATH = `${SOURCE_FOLDER}/${PROGRAM_GROUP}/${PROGRAM_FOLDER}/${PROGRAM_MODULE}.rs`;

/**
 The fixture's library root, which declares no module: the plan has not placed this tree's module tree yet, which is what
 makes the fixture a program that is not finished.
 */
const FIXTURE_LIBRARY_ROOT = `//! The crate's library target, whose modules the plan has not placed yet.
`;

/**
 The fixture's program file, in the shape the plan places one in: a doc header, a number, a call, and the `#[path]` line
 that names the sidecar following it.
 */
const FIXTURE_PROGRAM_SOURCE = `//! A module the plan places in the program crate.

/// One number the program names.
pub const ONE: u8 = 1;

/// A call the program makes.
pub fn thing() {}

/// The controls of this module, named here because a sidecar follows its subject.
#[path = "one_module_tests.rs"]
mod one_module_tests;
`;

/**
 The sidecar beside the fixture's program file, which follows the subject that names it.
 */
const FIXTURE_PROGRAM_SIDECAR = `//! The controls of the one module.

/// One control of the program module.
pub fn it_reads_one() {}
`;

/**
 The text a control appends to the program file when the line it plants stands inside a text literal.

 It is the shape `checking_the_source_tree_against_the_rules/surface_shapes_a_split_writes_tests.rs` writes: a fixture's own tree, held as one string
 whose lines run on with a reverse solidus, so a `pub use` of that tree stands on a line of this file's text without
 being a statement of it.
 */
const PLANTED_IN_A_TEXT_LITERAL = `/// The tree this control writes, as the text its own fixture is given.
#[test]
fn it_writes_a_tree() {
    let tree = [
        ("lib.rs", "pub mod one_module;\\n\\
                    pub use crate::one_module::thing;\\n"),
    ];
    assert_eq!(tree.len(), 1);
}
`;

/**
 The text a control appends to the program file when the line it plants is a re-export of a module written inside the
 same file.

 It is the shape `saving_copies_of_what_a_command_would_throw_away/keeping_the_copies_and_audit_of_discarded_work/discarded_store.rs` and `extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_ladder.rs` hold: a body only a build for another
 platform compiles, and the names it publishes from that body.
 */
const PLANTED_OF_AN_INLINE_MODULE = `/// The module a build for another platform compiles.
#[cfg(not(unix))]
mod other {
    /// Why a folder could not be opened as a store.
    #[derive(Debug)]
    pub enum OpenFailure {
        /// A symbolic link stands in the way.
        Link,
    }
}

/// The names such a build publishes from this file.
#[cfg(not(unix))]
pub use other::{
    OpenFailure,
};
`;

/**
 The text a control appends to the program file when the line it plants is a re-export of another file's name, which is
 what round 6 counts until a round deletes it.
 */
const PLANTED_OF_ANOTHER_FILE = `/// The name this file publishes from the module beside it.
pub use crate::one_module::thing;
`;

/**
 The text a control appends to the program file when a module's body stands inside a block comment above a `mod other;`
 that names another file.

 The body is the comment's text and declares nothing, and the file's own `mod other;` names another file's module, so the
 `pub use` below it re-exports that file's name and is counted.
 */
const PLANTED_IN_A_BLOCK_COMMENT = `/*
mod other {
    pub struct A;
}
*/
mod other;
pub use other::A;
`;

/**
 The text a control appends when a body of the name the `pub use` re-exports stands nested in another module, while the
 file's own `mod other;` names another file.

 The path the `pub use` writes begins at the file's own level, where `other` names a file, so the body one level down is
 no module the path can reach.
 */
const PLANTED_UNDER_ANOTHER_MODULE = `mod other;
pub use other::A;
mod outer {
    mod other {
        pub struct A;
    }
}
`;

/**
 The text a control appends when one platform's `mod other;` and another platform's body of the same name stand beside
 each other.

 On the platform whose line names a file, the path the `pub use` writes is that file's, so a body declared for another
 platform excuses nothing.
 */
const PLANTED_ON_TWO_PLATFORMS = `#[cfg(unix)]
mod other;
#[cfg(not(unix))]
mod other {
    pub struct A;
}
pub use other::A;
`;

/**
 The text a control appends when a body declares a module with no body of its own, which names a file.

 `mod inner;` inside `mod other`'s body names `other/inner.rs`, so `A`, which the path reaches through `inner`, is another
 file's name and the line is a re-export the round counts.
 */
const PLANTED_OVER_A_FILE_MODULE = `mod other {
    pub mod inner;
}
pub use other::inner::A;
`;

/**
 The same, with the file module published to its parent only.
 */
const PLANTED_OVER_A_FILE_MODULE_PUB_SUPER = `mod other {
    pub(super) mod inner;
}
pub use other::inner::A;
`;

/**
 The same, written as one brace list whose entries both reach through the file module.
 */
const PLANTED_OVER_A_FILE_MODULE_IN_A_BRACE_LIST = `mod other {
    pub mod inner;
}
pub use other::{
    inner::A,
    inner::B,
};
`;

/**
 The text a control appends when a file module stands two bodies deep, with the item of one of them beside it.
 */
const PLANTED_OVER_A_FILE_MODULE_TWO_DEEP = `mod other {
    pub mod inner {
        pub mod deep;
        pub struct B;
    }
}
pub use other::inner::deep::A;
`;

/**
 The same two bodies deep, for the item the inner body declares itself, which no file stands behind.
 */
const PLANTED_OVER_A_BODY_ITEM_TWO_DEEP = `mod other {
    pub mod inner {
        pub mod deep;
        pub struct B;
    }
}
pub use other::inner::B;
`;

/**
 The text a control appends when a body of the path's name stands in one sibling module and the line in another at the
 same depth.

 A body excuses the line only in the module body it stands in, and this line's body holds no `other` at all.
 */
const PLANTED_IN_A_SIBLING_MODULE = `mod a {
    mod other {
        pub struct A;
    }
}
mod b {
    pub use other::A;
}
`;

/**
 The text a control appends when the body of the path's name is written inside a `macro_rules!` body whose delimiters
 are parentheses.
 */
const PLANTED_IN_A_MACRO_WITH_PARENTHESES = `macro_rules! make (
    () => (
        mod other {
            pub struct A;
        }
    );
);
pub use other::A;
`;

/**
 The same inside a `macro_rules!` body whose delimiters are square brackets.
 */
const PLANTED_IN_A_MACRO_WITH_BRACKETS = `macro_rules! make [
    () => [
        mod other {
            pub struct A;
        }
    ];
];
pub use other::A;
`;

/**
 One file of the fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 The files the fixture tree holds, with the text its program file is given.

 @param program - the program file's own text, which carries the line the case plants

 @returns every file of the fixture, in the order they are written

 @example
 ```ts
 const files = fixtureFiles({ program: FIXTURE_PROGRAM_SOURCE });
 ```
 */
function fixtureFiles({ program, }: {
  readonly program: string;
},): readonly FixtureFile[] {
  return [
    {
      path: `${SOURCE_FOLDER}/lib.rs`,
      text: FIXTURE_LIBRARY_ROOT,
    },
    {
      path: PROGRAM_FILE_PATH,
      text: program,
    },
    {
      path: `${SOURCE_FOLDER}/${PROGRAM_GROUP}/${PROGRAM_FOLDER}/one_module_tests.rs`,
      text: FIXTURE_PROGRAM_SIDECAR,
    },
  ];
}

/**
 A temporary folder of this test's own, under the place every agent run keeps its scratch.

 @param name - what the folder holds, in a word a stranger needs no context for

 @returns the folder, removed when the caller's scope ends

 @example
 ```ts
 await using scratch = await scratchFolder({ name: 'split-re-export-lines-' });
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
 Write the fixture tree, with one case's planted text appended to its program file.

 @param where - the folder this tree is written under

 @param planted - the text to append to the program file, which is what the case is about

 @returns the tree's root

 @example
 ```ts
 const root = await makeFixture({ where: scratch.path, planted: PLANTED_OF_AN_INLINE_MODULE });
 ```
 */
async function makeFixture({
  where,
  planted,
}: {
  readonly where: string;
  readonly planted: string;
},): Promise<string> {
  /**
   The fixture's files, with the case's own text on the end of the program file.
   */
  const files = fixtureFiles({ program: `${FIXTURE_PROGRAM_SOURCE}\n${planted}`, },);
  await Promise.all(files.map(async function written(file) {
    await writeFixtureFile({
      root: where,
      path: file.path,
      text: file.text,
    },);
  },),);
  return where;
}

/**
 Read round 6 of one fixture tree.

 @param root - the fixture's root

 @returns the round's reading

 @example
 ```ts
 const reading = await readSix(root);
 ```
 */
async function readSix(root: string,): Promise<Awaited<ReturnType<typeof roundSix>>> {
  return await roundSix({
    root,
    sources: await readCrateSources({ root, },),
  },);
}

/**
 The place in one code just after the `use` of a statement's line, where its use tree begins.

 @param code - one file's code

 @param line - the index of the statement's line, the first line being 0

 @returns that place

 @example
 ```ts
 const at = placeAfterUse({ code: 'pub use other::A;', line: 0 });
 ```
 */
function placeAfterUse({
  code,
  line,
}: {
  readonly code: string;
  readonly line: number;
},): number {
  /**
   The code's lines.
   */
  const lines = code.split('\n',);
  /**
   The place the statement's line starts at, which is the length of every line before it and its own line ending.
   */
  const start = lines.slice(
    0,
    line,
  )
    .reduce(function after(length, earlier) {
      return (length + earlier.length) + 1;
    }, 0,);
  /**
   The statement's own line.
   */
  const standing = lines[line] ?? '';
  return (start + standing.indexOf('use ',)) + 'use '.length;
}

/**
 What round 6 reads of one text handed to it as the only file of a crate.

 The path is a file no index file is named after, so the line the reading gives is this text's own.

 @param text - the one file's whole text

 @returns the reading, whose `reason` is the line the command prints for round 6

 @example
 ```ts
 const reading = await oneTextRead({ text: 'mod other { pub struct A; }\npub use other::A;\n' });
 ```
 */
function oneTextRead({ text, }: {
  readonly text: string;
},): Promise<RoundReading> {
  /**
   The one file of this reading, which stands outside every index file.
   */
  const file = '/probe/package/git-policy/cli/src/native/probe/a_file.rs';
  return roundSix({
    root: PROBE_ROOT,
    sources: {
      files: [file,],
      sources: [file,],
      texts: new Map([[file, text,],],),
    },
  },);
}

await describe({
  name: '',
  children: [
    //region The two lines that are no re-export of another file's name

    it({
      name: 'a pub use line written inside a text literal is no re-export of another file\'s name',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-in-a-literal-', },);
        /**
         Round 6 of a tree whose only counted line is the one a fixture's own text holds.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_IN_A_TEXT_LITERAL,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
        expect(reading.done,).toBe(true,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    it({
      name: 'a pub use of a module written inside the same file is no re-export of another file\'s name',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-of-an-inline-module-', },);
        /**
         Round 6 of a tree whose only counted line publishes the names of a body this file holds itself.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_OF_AN_INLINE_MODULE,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
        expect(reading.done,).toBe(true,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    //endregion The two lines that are no re-export of another file's name

    //region The three shapes that hide a real re-export behind a body

    it({
      name: 'a body written inside a block comment excuses nothing, and the mod the code declares is counted',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-in-a-block-comment-', },);
        /**
         Round 6 of a tree whose program file declares `mod other;` in code and writes a body of that name in a comment.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_IN_A_BLOCK_COMMENT,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    it({
      name: 'a body nested in another module excuses no re-export at the file\'s own level, where the name is a file',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-over-a-nested-body-', },);
        /**
         Round 6 of a tree whose program file names a file at its own level and nests a body of the same name.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_UNDER_ANOTHER_MODULE,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    it({
      name: 'a body declared for one platform excuses no re-export while another platform names a file of that name',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-on-two-platforms-', },);
        /**
         Round 6 of a tree whose program file names a file for one platform and writes a body for another.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_ON_TWO_PLATFORMS,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    //endregion The three shapes that hide a real re-export behind a body

    //region A file module inside a body, and a body that excuses nothing where the line stands

    it({
      name: 'a body that declares a file module two names deep is no module the line stays inside, so the line counts',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-over-a-file-module-', },);
        /**
         Round 6 of a tree whose program file reaches a name through a file module the body declares.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_OVER_A_FILE_MODULE,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    it({
      name: 'the same with the file module published to its parent only, which still names another file',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-over-a-pub-super-file-module-', },);
        /**
         Round 6 of a tree whose program file publishes its file module to its parent.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_OVER_A_FILE_MODULE_PUB_SUPER,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    it({
      name: 'the same written as one brace list whose entries both reach through the file module',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-over-a-file-module-in-a-list-', },);
        /**
         Round 6 of a tree whose program file writes the file module's names as a brace list.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_OVER_A_FILE_MODULE_IN_A_BRACE_LIST,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    it({
      name: 'a file module two bodies deep is counted, and the body\'s own item beside it is left out',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-two-bodies-deep-', },);
        /**
         Round 6 of a tree whose program file reaches a name through a file module two bodies deep.
         */
        const counted = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_OVER_A_FILE_MODULE_TWO_DEEP,
        },),);
        expect(counted.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        /**
         Round 6 of the same body, asked for the item it declares itself.
         */
        const leftOut = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'second tree',
          ),
          planted: PLANTED_OVER_A_BODY_ITEM_TWO_DEEP,
        },),);
        expect(leftOut.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
        expect(leftOut.done,).toBe(true,);
      },
    },),

    it({
      name: 'a body in one sibling module excuses nothing in another at the same depth',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-in-a-sibling-', },);
        /**
         Round 6 of a tree whose program file holds the body in one module and the line in another.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_IN_A_SIBLING_MODULE,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    it({
      name: 'a body written inside a macro_rules! body of parentheses declares no module, so the line counts',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-in-a-macro-with-parentheses-', },);
        /**
         Round 6 of a tree whose program file writes the body inside a macro that is never invoked.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_IN_A_MACRO_WITH_PARENTHESES,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    it({
      name: 'the same inside a macro_rules! body of square brackets',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-in-a-macro-with-brackets-', },);
        /**
         Round 6 of a tree whose program file writes the body inside a macro of square brackets, never invoked.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_IN_A_MACRO_WITH_BRACKETS,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    //endregion A file module inside a body, and a body that excuses nothing where the line stands

    //region The line the round is about

    it({
      name: 'a pub use of another file\'s name is still counted, and names the file that holds it',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using scratch = await scratchFolder({ name: 'split-re-export-of-another-file-', },);
        /**
         Round 6 of a tree whose program file publishes a name the module beside it declares.
         */
        const reading = await readSix(await makeFixture({
          where: join(
            scratch.path,
            'tree',
          ),
          planted: PLANTED_OF_ANOTHER_FILE,
        },),);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        expect(reading.done,).toBe(false,);
        expect(reading.read.count,).toBe(3,);
      },
    },),

    //endregion The line the round is about

    //region The reader the literal and comment rule stands on

    describe({
      name: textOutsideItsCommentsAndLiterals.name,
      timeout: CASE_TIMEOUT_MS,
      children: [
        it({
          name: 'blanks a string, a raw string, a character literal and a comment of either kind, and keeps every line',
          async fn() {
            /**
             One file's text whose three literals and two comments hold a re-export each, and whose last line writes a
             real one.
             */
            const text = 'let one = "pub use crate::one::thing;";\n'
              + 'let two = r#"pub use crate::two::other;"#;\n'
              + 'let three = \'a\';\n'
              + '/*\npub use crate::three::third;\n*/\n'
              + '// pub use crate::four::fourth;\n'
              + 'pub use crate::five::fifth;\n';
            /**
             The same text with its literals and its comments blanked.
             */
            const code = textOutsideItsCommentsAndLiterals({ text, },);
            expect(code.split('\n',),).toHaveLength(text.split('\n',).length,);
            /**
             The lines of the blanked text that still start a re-export.
             */
            const counted = code.split('\n',)
              .filter(function reExports(line) {
                return line.trim()
                  .startsWith('pub use ',);
              },);
            expect(counted,).toEqual(['pub use crate::five::fifth;',],);
          },
        },),

        it({
          name: 'blanks a note that holds an unbalanced quote, and no line below it, which a copy of the note would eat',
          async fn() {
            /**
             One file's text whose note holds an unbalanced quote and whose next line writes a real re-export.
             */
            const text = '/// The note a control leaves: "pub use crate::one::thing;\npub use crate::two::other;\n';
            /**
             The same text with its literals and its comments blanked.
             */
            const code = textOutsideItsCommentsAndLiterals({ text, },);
            /**
             The blanked text's lines.
             */
            const lines = code.split('\n',);
            expect(lines[0]?.trim(),).toBe('',);
            expect(lines[1],).toBe('pub use crate::two::other;',);
          },
        },),
      ],
    },),

    //endregion The reader the literal and comment rule stands on

    //region The readers the inline-module rule stands on

    describe({
      name: moduleShapeOf.name,
      timeout: CASE_TIMEOUT_MS,
      children: [
        it({
          name: 'gives each mod the body it stands in and the body it opens, and each line the body it starts in',
          async fn() {
            /**
             One file's text holding a body at the file's own level, a body inside it, and a declaration of another
             file under an attribute.
             */
            const text = 'mod other {\n    pub(crate) mod deeper {\n    }\n}\n'
              + '#[cfg(unix)]\npub mod reached;\n';
            /**
             What that text says, whose bracket indices count every bracket the code opens, a visibility's own
             parentheses among them.
             */
            const shape = moduleShapeOf({ text, },);
            expect(shape.declarations.map(function named(declaration) {
              return [
                declaration.name,
                declaration.namesAFile,
                declaration.enclosing,
              ];
            },),).toEqual([
              ['other', false, -1,],
              ['deeper', false, 0,],
              ['reached', true, -1,],
            ],);
            expect(shape.enclosingOfLine,).toEqual([-1, 0, 2, 0, -1, -1, -1,],);
            expect(shape.offsetOfLine,).toEqual([0, 12, 40, 46, 48, 61, 78,],);
            expect(shape.declarations[0]?.body,).toBe(0,);
            expect(shape.declarations[1]?.body,).toBe(2,);
            expect(shape.declarations[2]?.body,).toBe(-1,);
          },
        },),

        it({
          name: 'reads a mod written inside a macro_rules! body of any delimiter as no declaration',
          async fn() {
            /**
             One file's text writing the same body inside a macro of parentheses and one of square brackets, and one
             body of its own after both.
             */
            const text = 'macro_rules! make (\n  () => (\n    mod in_parens {\n    }\n  );\n);\n'
              + 'macro_rules! other [\n  () => [\n    mod in_brackets {\n    }\n  ];\n];\n'
              + 'mod declared {\n}\n';
            /**
             What that text says.
             */
            const shape = moduleShapeOf({ text, },);
            expect(shape.declarations.map(function named(declaration) {
              return declaration.name;
            },),).toEqual(['declared',],);
            expect(shape.declarations[0]?.enclosing,).toBe(-1,);
            expect(shape.enclosingOfLine.at(-2,),).toBe(shape.declarations[0]?.body,);
          },
        },),
      ],
    },),

    describe({
      name: reExportsANameOfAnInlineModule.name,
      timeout: CASE_TIMEOUT_MS,
      children: [
        it({
          name: 'leaves out a path that stays inside a body of the file, by its name or after `self::`',
          async fn() {
            /**
             One file's code writing a body at its own level, and the two statements that name it.
             */
            const code = 'mod other { pub struct Link; }\n'
              + 'pub use other::{Link};\n'
              + 'pub(crate) use self::other::Link;\n';
            /**
             What that code says.
             */
            const shape = moduleShapeOf({ text: code, },);
            for (const line of [1, 2,]) {
              expect(reExportsANameOfAnInlineModule({
                code,
                at: placeAfterUse({ code, line },),
                enclosing: shape.enclosingOfLine[line] ?? 0,
                shape,
              },),).toBe(true,);
            }
          },
        }),

        it({
          name: 'counts a path of another file, a path above the file, and a name the body does not hold',
          async fn() {
            /**
             One file's code writing a body at its own level and three statements beside it.
             */
            const code = 'mod other { pub struct Link; }\n'
              + 'pub use crate::other::Link;\n'
              + 'pub use super::other::Link;\n'
              + 'pub use other_thing::Link;\n';
            /**
             What that code says.
             */
            const shape = moduleShapeOf({ text: code, },);
            for (const line of [1, 2, 3,]) {
              expect(reExportsANameOfAnInlineModule({
                code,
                at: placeAfterUse({ code, line },),
                enclosing: shape.enclosingOfLine[line] ?? 0,
                shape,
              },),).toBe(false,);
            }
          },
        }),

        it({
          name: 'counts a body declared in another body, and one beside a `mod name;` of the same name',
          async fn() {
            /**
             One file's code whose body of that name stands inside another module.
             */
            const nested = 'mod outer { mod other { pub struct Link; } }\n'
              + 'pub use other::Link;\n';
            expect(reExportsANameOfAnInlineModule({
              code: nested,
              at: placeAfterUse({ code: nested, line: 1 },),
              enclosing: -1,
              shape: moduleShapeOf({ text: nested, },),
            },),).toBe(false,);
            /**
             One file's code whose body of that name stands beside a file module of it.
             */
            const both = 'mod other;\nmod other { pub struct Link; }\npub use other::Link;\n';
            expect(reExportsANameOfAnInlineModule({
              code: both,
              at: placeAfterUse({ code: both, line: 2 },),
              enclosing: -1,
              shape: moduleShapeOf({ text: both, },),
            },),).toBe(false,);
            /**
             One file's code whose body of that name stands in the body the statement stands in, while a file module
             of it stands at the file's own level.
             */
            const inside = 'mod other;\nmod outer {\n    mod other { pub struct Link; }\n    '
              + 'pub use other::Link;\n}\n';
            expect(reExportsANameOfAnInlineModule({
              code: inside,
              at: placeAfterUse({ code: inside, line: 3 },),
              enclosing: moduleShapeOf({ text: inside, },)
                .enclosingOfLine[3] ?? 0,
              shape: moduleShapeOf({ text: inside, },),
            },),).toBe(true,);
          },
        }),

        it({
          name: 'counts a statement whose body declares a file module further along the path, and leaves out a body item',
          async fn() {
            /**
             One file's code whose body declares another body, a file module inside that one, and an item beside it.
             */
            const code = 'mod other {\n    pub mod inner {\n        pub mod deep;\n        '
              + 'pub struct B;\n    }\n}\n'
              + 'pub use other::inner::deep::A;\n'
              + 'pub use other::inner::B;\n';
            /**
             What that code says.
             */
            const shape = moduleShapeOf({ text: code, },);
            expect(reExportsANameOfAnInlineModule({
              code,
              at: placeAfterUse({ code, line: 6 },),
              enclosing: shape.enclosingOfLine[6] ?? 0,
              shape,
            },),).toBe(false,);
            expect(reExportsANameOfAnInlineModule({
              code,
              at: placeAfterUse({ code, line: 7 },),
              enclosing: shape.enclosingOfLine[7] ?? 0,
              shape,
            },),).toBe(true,);
          },
        }),

        it({
          name: 'counts a brace list with one entry that counts, and leaves out one whose every entry stays inside',
          async fn() {
            /**
             One file's code whose brace list runs over several lines, one entry naming an item of the body and the
             other naming a file module the body declares.
             */
            const code = 'mod other { pub struct A; pub mod third; }\npub use other::{A};\n'
              + 'pub use other::{\n    A,\n    third::B,\n};\n';
            /**
             What that code says.
             */
            const shape = moduleShapeOf({ text: code, },);
            expect(reExportsANameOfAnInlineModule({
              code,
              at: placeAfterUse({ code, line: 1 },),
              enclosing: shape.enclosingOfLine[1] ?? 0,
              shape,
            },),).toBe(true,);
            expect(reExportsANameOfAnInlineModule({
              code,
              at: placeAfterUse({ code, line: 2 },),
              enclosing: shape.enclosingOfLine[2] ?? 0,
              shape,
            },),).toBe(false,);
          },
        }),
      ],
    },),

    //endregion The readers the inline-module rule stands on

    //region The default: a statement counts unless the walk is certain

    it({
      name: 'two bodies of one name excuse nothing when the second holds a file module the path reaches',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The merge owner's text: one gate's body holds an item, the other gate's a file module, and the line is gated
         like the second.
         */
        const reading = await oneTextRead({ text: '#[cfg(unix)]\n'
          + 'mod other {\n'
          + '    pub struct B;\n'
          + '}\n'
          + '#[cfg(not(unix))]\n'
          + 'mod other {\n'
          + '    pub mod inner;\n'
          + '}\n'
          + '#[cfg(not(unix))]\n'
          + 'pub use other::inner::A;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'the same two bodies excuse nothing when the path ends on the file module',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        const reading = await oneTextRead({ text: '#[cfg(unix)]\n'
          + 'mod other {\n'
          + '    pub struct B;\n'
          + '}\n'
          + '#[cfg(not(unix))]\n'
          + 'mod other {\n'
          + '    pub mod inner;\n'
          + '}\n'
          + 'pub use other::inner;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'two bodies of one name one level down excuse nothing when the second holds the file module',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    #[cfg(unix)]\n'
          + '    pub mod inner {\n'
          + '        pub struct B;\n'
          + '    }\n'
          + '    #[cfg(not(unix))]\n'
          + '    pub mod inner {\n'
          + '        pub mod deep;\n'
          + '    }\n'
          + '}\n'
          + 'pub use other::inner::deep::A;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'three bodies of one name excuse nothing when only the third holds the file module',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        const reading = await oneTextRead({ text: '#[cfg(a)]\n'
          + 'mod other { pub struct B; }\n'
          + '#[cfg(b)]\n'
          + 'mod other { pub struct C; }\n'
          + '#[cfg(c)]\n'
          + 'mod other { pub mod inner; }\n'
          + 'pub use other::inner::A;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'a glob over a body that declares a file module publishes that module, so it counts',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         One body holding a file module beside an item, globbed whole.
         */
        const globbed = await oneTextRead({ text: 'mod other { pub mod inner; pub struct A; }\npub use other::*;\n', },);
        expect(globbed.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
        /**
         The same glob written inside a brace list.
         */
        const listed = await oneTextRead({ text: 'mod other { pub mod inner; pub struct A; }\npub use other::{*};\n', },);
        expect(listed.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'one body of items keeps a glob over it left out, and so does a path through two bodies to an item',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         One body holding only items, globbed whole.
         */
        const globbed = await oneTextRead({ text: 'mod other { pub struct A; pub struct B; }\npub use other::*;\n', },);
        expect(globbed.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
        /**
         One body holding another body, whose item the path reaches through both.
         */
        const through = await oneTextRead({ text: 'mod other { pub mod inner { pub struct A; } }\npub use other::inner::A;\n', },);
        expect(through.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
        /**
         One brace list whose every entry is an item of one body.
         */
        const listed = await oneTextRead({
          text: 'mod other { pub struct A; pub struct B; }\npub use {other::A, other::B};\n',
        },);
        expect(listed.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
      },
    },),

    it({
      name: 'a macro a body holds makes its walk uncertain, so a glob over that body counts',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    macro_rules! make {\n'
          + '        () => {\n'
          + '            mod inner;\n'
          + '        };\n'
          + '    }\n'
          + '    pub struct A;\n'
          + '}\n'
          + 'pub use other::*;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    //endregion The default: a statement counts unless the walk is certain

    //region An item of the body, found rather than concluded

    it({
      name: 'an import of a visibility the plan does not read makes the outer line count',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         One body importing another file's name under `pub(in …)`, which is no re-export line of its own, and the line
         the body's name is re-exported by.
         */
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    pub(in crate) use crate::elsewhere::B;\n'
          + '}\n'
          + 'pub(crate) use other::B;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'an import of one of the three visibilities counts inside the body, and the line that names it counts too',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         One body importing another file's name under each visibility the command reads, and the line naming it, whose
         count is the import's own line and the outer statement both.
         */
        const readings = await Promise.all(['pub(crate) use crate::elsewhere::B;', 'pub use crate::elsewhere::B;',]
          .map(async function readOf(inner) {
            return await oneTextRead({ text: `mod other {\n    ${inner}\n}\npub(crate) use other::B;\n`, },);
          },),);
        for (const reading of readings)
          expect(reading.reason,).toBe(reExportReason({ said: '2 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'a private import of the body makes the line that names it count',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    use crate::elsewhere::B;\n'
          + '}\n'
          + 'pub(crate) use other::B;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'a name a body imports under another name is no item of it either',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    pub(crate) use crate::elsewhere::B as C;\n'
          + '}\n'
          + 'pub(crate) use other::C;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '2 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'a brace list whose one entry is an import of the body counts, beside the entry that is an item',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    pub struct A;\n'
          + '    pub(crate) use crate::elsewhere::B;\n'
          + '}\n'
          + 'pub use other::{A, B};\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '2 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'a glob over a body that imports a name under a visibility publishes it, so it counts',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    pub struct A;\n'
          + '    pub(crate) use crate::elsewhere::B;\n'
          + '}\n'
          + 'pub use other::*;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '2 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'one item by each keyword the rule reads, and a glob over items with private imports only, stay left out',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         One body declaring one name by each item keyword, each with a visibility or an attribute before it, and an
         outer brace list naming all eight.
         */
        const items = await oneTextRead({ text: 'mod other {\n'
          + '    pub fn a() {}\n'
          + '    #[derive(Debug)]\n'
          + '    pub struct B;\n'
          + '    pub enum C { One }\n'
          + '    pub union D { one: u8 }\n'
          + '    pub trait E {}\n'
          + '    pub type F = u8;\n'
          + '    pub const G: u8 = 1;\n'
          + '    pub static H: u8 = 2;\n'
          + '}\n'
          + 'pub use other::{a, B, C, D, E, F, G, H};\n', },);
        expect(items.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
        /**
         One body holding items and private imports only, globbed whole.
         */
        const globbed = await oneTextRead({ text: 'mod other {\n'
          + '    use crate::elsewhere::B;\n'
          + '    pub struct A;\n'
          + '}\n'
          + 'pub use other::*;\n', },);
        expect(globbed.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
      },
    },),

    it({
      name: 'the two real statements of the tree stay left out, with their bodies as they stand',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         The store's body, its three names as the file declares them.
         */
        const store = await oneTextRead({ text: '#[cfg(not(unix))]\n'
          + 'mod other {\n'
          + '    #[derive(Debug)]\n'
          + '    pub enum OpenFailure {\n'
          + '        Link,\n'
          + '    }\n'
          + '    #[derive(Debug)]\n'
          + '    pub struct Directory(std::convert::Infallible);\n'
          + '    #[derive(Debug)]\n'
          + '    pub struct Store(std::convert::Infallible);\n'
          + '}\n'
          + '#[cfg(not(unix))]\n'
          + 'pub use other::{\n'
          + '    Directory,\n'
          + '    OpenFailure,\n'
          + '    Store,\n'
          + '};\n', },);
        expect(store.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
        /**
         The ladder's body, its four names as the file declares them.
         */
        const ladder = await oneTextRead({ text: '#[cfg(not(target_os = "linux"))]\n'
          + 'mod other {\n'
          + '    pub struct Ladder;\n'
          + '    pub struct LadderResult {\n'
          + '        pub git: u8,\n'
          + '    }\n'
          + '    pub fn begin_ladder() -> Ladder {\n'
          + '        return Ladder;\n'
          + '    }\n'
          + '    pub fn begin_ladder_holding() -> Ladder {\n'
          + '        return Ladder;\n'
          + '    }\n'
          + '}\n'
          + '#[cfg(not(target_os = "linux"))]\n'
          + 'pub use other::{\n'
          + '    Ladder,\n'
          + '    LadderResult,\n'
          + '    begin_ladder,\n'
          + '    begin_ladder_holding,\n'
          + '};\n', },);
        expect(ladder.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
      },
    },),

    it({
      name: 'a name the body declares as an item under one gate and as a module with no body under another counts',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         One body whose name is an item of this file under one gate and a file of its own under the other, so the line
         that names it re-exports another file's module where the second gate holds.
         */
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    #[cfg(unix)]\n'
          + '    pub struct inner;\n'
          + '    #[cfg(not(unix))]\n'
          + '    pub mod inner;\n'
          + '}\n'
          + 'pub use other::inner;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'the same name as one entry of a brace list counts, beside the entry that is an item alone',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    pub struct A;\n'
          + '    #[cfg(unix)]\n'
          + '    pub struct inner;\n'
          + '    #[cfg(not(unix))]\n'
          + '    pub mod inner;\n'
          + '}\n'
          + 'pub use other::{A, inner};\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '1 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'an item of the body beside an import the body publishes under another gate makes the outer line count too',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         One body whose name is an item of this file under one gate and another file's name under the other, so the
         count is the import's own line and the line that names it both.
         */
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    #[cfg(unix)]\n'
          + '    pub struct B;\n'
          + '    #[cfg(not(unix))]\n'
          + '    pub(crate) use crate::elsewhere::B;\n'
          + '}\n'
          + 'pub(crate) use other::B;\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: '2 re-export lines in 1 files stand outside a mod.rs', },),);
      },
    },),

    it({
      name: 'a const fn of the body is one declaration of its name, so the line that names it stays left out',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        /**
         One body whose two functions each write `const` before their own keyword, which is one declaration each.
         */
        const reading = await oneTextRead({ text: 'mod other {\n'
          + '    pub const fn constant() {}\n'
          + '    pub const unsafe fn unsafely() {}\n'
          + '}\n'
          + 'pub use other::{constant, unsafely};\n', },);
        expect(reading.reason,).toBe(reExportReason({ said: 'no re-export stands outside a mod.rs', },),);
      },
    },),

    //endregion An item of the body, found rather than concluded
  ],
},);
