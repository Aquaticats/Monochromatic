/**
 The controls of the loops command: one fixture tree the test builds for itself, one shape of use per case, and one
 fault planted in the production code for each held shape, so a case shown red is shown red by name.

 The fixture is not this checkout, because a reading proved only by this checkout is proved by nothing: the tree changes
 under it every day, and a use resolved the wrong way would still print a number. So each case builds a tree of its own
 under the scratch folder every agent run keeps (`AGENTS.md`, rule `ATH`), reads it, and asserts the one fact the case is
 about.

 Each case names the production code it holds, so the round's kept logs can show the same case red on code that lacks the
 shape it holds.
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

import { runCommand, } from './native-verification-process.ts';
import { linesOf, } from './the-crate-split-loops-printed.ts';
import { readLoops, } from './the-crate-split-loops-reading.ts';

/**
 Every case of this file writes a tree of its own, so they run one at a time and never two at once.
 */
const ONE_AT_A_TIME = 1;

/**
 Minutes one case may take: writing a fixture tree and walking it is a few files.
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
 The fixture's manifest: one library target, whose name a use in an executable target would write the crate by.
 */
const FIXTURE_MANIFEST = `[package]
name = "monochromatic-git-policy-cli"
version = "0.0.0"

[lib]
name = "git_policy_cli"
path = "src/native/lib.rs"
`;

/**
 The fixture's decision about its libraries: nothing is lifted and no crate name folds into the program.
 */
const FIXTURE_LIFTED_LIBRARIES = `${JSON.stringify(
  {
    'lifted, in the order of the lifts': [],
    'folded into the program': [],
    decided: 'the fixture holds one crate only',
  },
  undefined,
  2,
)}
`;

/**
 The placement every module of the baseline fixture has: a crate, a target folder and a file name.

 The module names are unique across the fixture, because a row of the planning data is keyed by the module's own name.
 */
const BASELINE_PLACEMENTS: Readonly<Record<string, readonly [string, string, string]>> = {
  a: ['cli', 'the_definitions', 'a',],
  b: ['cli', 'one_re_export', 'b',],
  c: ['cli', 'a_chain_of_two', 'c',],
  d: ['cli', 'the_uses', 'd',],
  e: ['cli', 'another_definition', 'e',],
  m: ['cli', 'the_super_folder', 'm',],
  em_one: ['cli', 'the_super_folder', 'em_one',],
  em_two: ['cli', 'the_super_folder', 'em_two',],
  x: ['cli', 'ex', 'x',],
  ex_one: ['cli', 'ex', 'ex_one',],
  y: ['cli', 'why', 'y',],
  why_two: ['cli', 'why', 'why_two',],
  p: ['cli', 'pee', 'p',],
  pee_one: ['cli', 'pee', 'pee_one',],
  pee_three: ['cli', 'pee', 'pee_three',],
  q: ['cli', 'queue', 'q',],
  queue_two: ['cli', 'queue', 'queue_two',],
};

/**
 The placement of the one-folder fixture, which holds no pair of folders at all.
 */
const ONE_FOLDER_PLACEMENTS: Readonly<Record<string, readonly [string, string, string]>> = {
  only: ['cli', 'only', 'only',],
  only_one: ['cli', 'only', 'only_one',],
  only_two: ['cli', 'only', 'only_two',],
};

/**
 The fixture whose pair a cut over the between-uses alone does not end.

 The first folder holds `aitch_one`, `aitch_two` and `aitch_three`; the second holds `bee_one` and `bee_two`. The files
 use each other this way:

 - `aitch_one` uses `aitch_three`, which is a file of its own folder, and `bee_two`, of the other folder.
 - `aitch_two` uses `aitch_one`.
 - `bee_one` uses `aitch_one`.

 A cut over the uses that run between the two folders sees `aitch_one` to `bee_two` and `bee_one` to `aitch_one`, and
 names `aitch_one`. Moving that file to the second folder turns its use of `aitch_three` into a use of the first folder
 by the second, while `aitch_two` to `aitch_one` turns the other way, so both directions stand and the pair is not ended.
 A cut over every use among the pair's files names `bee_one`, and after that move every use runs one way.

 The files carry the folder's name in their own, because the placement data keys a row by the module's name and two
 folders of one fixture would otherwise share it.
 */
const CUT_FIXTURE_SOURCES: readonly FixtureFile[] = [
  {
    path: 'native/lib.rs',
    text: `//! The fixture's crate root.

pub mod aitch;
pub mod bee;
`,
  },
  {
    path: 'native/aitch/mod.rs',
    text: `//! The first folder of the pair.

pub mod aitch_one;
pub mod aitch_three;
pub mod aitch_two;
`,
  },
  {
    path: 'native/aitch/aitch_one.rs',
    text: `//! A file of the first folder that uses a file of its own folder and one of the other.

/// The number this file defines.
pub const ONE: u8 = 1;

/// A call of the third file of this folder, which stays where it is.
pub fn reads_three() -> u8 {
    return crate::aitch::aitch_three::THREE;
}

/// A call of the other folder's second file.
pub fn reads_bee_two() -> u8 {
    return crate::bee::bee_two::TWO;
}
`,
  },
  {
    path: 'native/aitch/aitch_three.rs',
    text: `//! The file of the first folder the moved file leaves behind.

/// The number this file defines.
pub const THREE: u8 = 3;
`,
  },
  {
    path: 'native/aitch/aitch_two.rs',
    text: `//! The file of the first folder that uses its first file.

/// A call of the first file of this folder.
pub fn reads_one() -> u8 {
    return crate::aitch::aitch_one::ONE;
}
`,
  },
  {
    path: 'native/bee/mod.rs',
    text: `//! The second folder of the pair.

pub mod bee_one;
pub mod bee_two;
`,
  },
  {
    path: 'native/bee/bee_one.rs',
    text: `//! The file of the second folder that uses the first folder's first file.

/// A call of the other folder's first file.
pub fn reads_aitch_one() -> u8 {
    return crate::aitch::aitch_one::ONE;
}
`,
  },
  {
    path: 'native/bee/bee_two.rs',
    text: `//! The file of the second folder the first folder's first file uses.

/// The number this file defines.
pub const TWO: u8 = 2;
`,
  },
];

/**
 How many files the cut fixture's first folder holds, which a row must move fewer of than that.
 */
const THE_FIRST_FOLDER_FILE_COUNT = 3;

/**
 The placement of the cut fixture, whose two folders are `cli/aitch` and `cli/bee`.
 */
const CUT_FIXTURE_PLACEMENTS: Readonly<Record<string, readonly [string, string, string]>> = {
  aitch_one: ['cli', 'aitch', 'aitch_one',],
  aitch_two: ['cli', 'aitch', 'aitch_two',],
  aitch_three: ['cli', 'aitch', 'aitch_three',],
  bee_one: ['cli', 'bee', 'bee_one',],
  bee_two: ['cli', 'bee', 'bee_two',],
};

/**
 The folder each file of the cut fixture stands in, which the case moves the named set against.
 */
const CUT_FIXTURE_FOLDERS: ReadonlyMap<string, string> = new Map([
  ['native/aitch/aitch_one.rs', 'cli/aitch',],
  ['native/aitch/aitch_two.rs', 'cli/aitch',],
  ['native/aitch/aitch_three.rs', 'cli/aitch',],
  ['native/bee/bee_one.rs', 'cli/bee',],
  ['native/bee/bee_two.rs', 'cli/bee',],
],);

/**
 The planning data a fixture is read with: its rows and the folder rules that place nothing else.

 @param rows - each module's crate, folder and file

 @returns the planning data's text

 @example
 ```ts
 const text = planningDataOf({ rows: BASELINE_PLACEMENTS });
 ```
 */
function planningDataOf({ rows, }: {
  readonly rows: Readonly<Record<string, readonly [string, string, string]>>;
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
  )}
`;
}

/**
 One file of a fixture tree, with the text it holds.
 */
type FixtureFile = {
  readonly path: string;
  readonly text: string;
};

/**
 The baseline fixture's sources: every shape of use the controls hold, and a pair of folders of each kind.

 - `a`, `b` and `c` carry one re-export and a chain of two, which a use at `d` reaches either way.
 - `d` writes the brace list, whose two entries stand in two files.
 - `m/em_one` reaches its sibling through `super::`.
 - `x` and `y` use each other, and their two files stand in one loop between files.
 - `p` and `q` use each other through files that share no loop, so a row ends them.
 */
const BASELINE_SOURCES: readonly FixtureFile[] = [
  {
    path: 'native/lib.rs',
    text: `//! The fixture's crate root.

pub mod a;
pub mod b;
pub mod c;
pub mod d;
pub mod e;
pub mod m;
pub mod p;
pub mod q;
pub mod x;
pub mod y;
`,
  },
  {
    path: 'native/a.rs',
    text: `//! The fixture's definitions.

pub fn item() {}

pub fn other() {}

pub const SPARE: u8 = 1;
`,
  },
  {
    path: 'native/b.rs',
    text: `//! One re-export of an item another file defines.

pub use crate::a::item;
`,
  },
  {
    path: 'native/c.rs',
    text: `//! A second re-export, which reaches the item through the first.

pub use crate::b::item;
`,
  },
  {
    path: 'native/d.rs',
    text: `//! The fixture's uses: one re-export, a chain of two, and a brace list.

use crate::b::item;
use crate::c::item;
use crate::a::{other, SPARE};

/// A function that names the item a re-export carries.
pub fn through_the_re_exports() {
    item();
}
`,
  },
  {
    path: 'native/e.rs',
    text: `//! One more definition, which a brace-list entry of \`d\` names.

pub const THING: u8 = 2;
`,
  },
  {
    path: 'native/m/mod.rs',
    text: `//! The folder whose files reach each other through \`super::\`.

pub mod em_one;
pub mod em_two;
`,
  },
  {
    path: 'native/m/em_one.rs',
    text: `//! A file that reaches its sibling through \`super::\`.

use super::em_two::thing;

/// A call the sibling defines.
pub fn reaches_the_sibling() {
    thing();
}
`,
  },
  {
    path: 'native/m/em_two.rs',
    text: `//! The sibling a \`super::\` path names.

pub fn thing() {}
`,
  },
  {
    path: 'native/x/mod.rs',
    text: `//! The first folder of the pair a change of code ends.

pub mod ex_one;
`,
  },
  {
    path: 'native/x/ex_one.rs',
    text: `//! A file that names the other folder's file, which names this one back.

/// The number this file defines.
pub const ONE: u8 = 1;

/// A call of the other folder's file, which closes the loop between the two files.
pub fn reads_the_other_folder() -> u8 {
    return crate::y::why_two::TWO;
}
`,
  },
  {
    path: 'native/y/mod.rs',
    text: `//! The second folder of the pair a change of code ends.

pub mod why_two;
`,
  },
  {
    path: 'native/y/why_two.rs',
    text: `//! A file that names the first folder's file, which names this one back.

/// The number this file defines.
pub const TWO: u8 = 2;

/// A call of the other folder's file, which closes the loop between the two files.
pub fn reads_the_other_folder() -> u8 {
    return crate::x::ex_one::ONE;
}
`,
  },
  {
    path: 'native/p/mod.rs',
    text: `//! The first folder of the pair a row ends.

pub mod pee_one;
pub mod pee_three;
`,
  },
  {
    path: 'native/p/pee_one.rs',
    text: `//! A file that names the second folder's file.

/// The number this file defines.
pub const ONE: u8 = 1;

/// A call of the other folder's file.
pub fn reads_the_other_folder() -> u8 {
    return crate::q::queue_two::TWO;
}
`,
  },
  {
    path: 'native/p/pee_three.rs',
    text: `//! The file a placement row moves, which shares no loop with the other folder's file.

/// The number this file defines, which the other folder's file names back.
pub const THREE: u8 = 3;
`,
  },
  {
    path: 'native/q/mod.rs',
    text: `//! The second folder of the pair a row ends.

pub mod queue_two;
`,
  },
  {
    path: 'native/q/queue_two.rs',
    text: `//! A file that names the first folder's third file, which names this one back.

/// The number this file defines.
pub const TWO: u8 = 2;

/// A call of the first folder's third file, which makes the pair mutual without a loop between files.
pub fn reads_the_other_folder() -> u8 {
    return crate::p::pee_three::THREE;
}
`,
  },
];

/**
 The one-folder fixture's sources: one file names the other, and nothing names it back.

 It is the tree a command must exit zero on, which is the case that proves the exit status is read from the tree rather
 than printed as one.
 */
const ONE_FOLDER_SOURCES: readonly FixtureFile[] = [
  {
    path: 'native/lib.rs',
    text: `//! The fixture's crate root.

pub mod only;
`,
  },
  {
    path: 'native/only/mod.rs',
    text: `//! The one folder of the tree.

pub mod only_one;
pub mod only_two;
`,
  },
  {
    path: 'native/only/only_one.rs',
    text: `//! A file that names its sibling, which names nothing back.

/// A call of the sibling's definition.
pub fn reads_the_sibling() -> u8 {
    return crate::only::only_two::TWO;
}
`,
  },
  {
    path: 'native/only/only_two.rs',
    text: `//! The sibling no file names a use back into.

/// The number this file defines.
pub const TWO: u8 = 2;
`,
  },
];

/**
 Write one file of a fixture tree, making the folders above it first.

 @param root - the fixture's root

 @param path - the file's path under that root

 @param text - the file's whole text

 @example
 ```ts
 await writeFixtureFile({ root, path: 'package/git-policy/cli/src/native/lib.rs', text: '' });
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
 Make one fixture tree in a scratch folder of its own.

 @param name - what the tree holds, so a leftover folder needs no context

 @param sources - the fixture's sources, by their paths under the crate's `src` folder

 @param rows - each module's placement row

 @returns the tree's root, and the scope that removes it

 @example
 ```ts
 await using scratch = await makeFixture({ name: 'loops-baseline-', sources: BASELINE_SOURCES, rows: BASELINE_PLACEMENTS });
 ```
 */
async function makeFixture({
  name,
  sources,
  rows,
}: {
  readonly name: string;
  readonly sources: readonly FixtureFile[];
  readonly rows: Readonly<Record<string, readonly [string, string, string]>>;
},): Promise<{ readonly root: string; readonly [Symbol.asyncDispose]: () => Promise<void> }> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: 0o700,
    },
  );
  /**
   The folder this fixture lives in, which the caller's scope ends.
   */
  const scratch = await mkdtempDisposable(join(
    scratchParent,
    name,
  ),);
  /**
   The fixture's root.
   */
  const root = join(
    scratch.path,
    'tree',
  );
  /**
   Every file of the tree that is not a source.
   */
  const others: readonly FixtureFile[] = [
    {
      path: 'package/git-policy/cli/Cargo.toml',
      text: FIXTURE_MANIFEST,
    },
    {
      path: 'doc/planning/cli-git-source-layout-groups.json',
      text: planningDataOf({ rows, },),
    },
    {
      path: 'package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json',
      text: FIXTURE_LIFTED_LIBRARIES,
    },
  ];
  await Promise.all([...others, ...sources.map(function underSource(source) {
    return {
      path: `package/git-policy/cli/src/${source.path}`,
      text: source.text,
    };
  },),].map(async function written(file) {
    await writeFixtureFile({
      root,
      path: file.path,
      text: file.text,
    },);
  },),);
  return {
    root,
    [Symbol.asyncDispose]: async function disposed() {
      await scratch[Symbol.asyncDispose]();
    },
  };
}

/**
 The item each use of one file names, as `<the file it defines> <the item>`.

 @param reading - the reading to ask

 @param from - the file whose uses are asked about

 @returns one entry per use, in the order the reading found them

 @example
 ```ts
 const named = usesOfFile({ reading, from: 'native/d.rs' });
 ```
 */
function usesOfFile({
  reading,
  from,
}: {
  readonly reading: Awaited<ReturnType<typeof readLoops>>;
  readonly from: string;
},): readonly string[] {
  return reading.uses
    .filter(function writtenBy(use) {
      return use.from === from;
    },)
    .map(function named(use) {
      return `${use.to} ${use.item}`;
    },);
}

/**
 The pair of folders one reading holds, by the two folders' ids.

 @param reading - the reading to ask

 @param first - the first folder of the pair

 @param second - the second folder of the pair

 @returns the pair, and nothing when the two folders do not use each other

 @example
 ```ts
 const pair = pairOf({ reading, first: 'cli/ex', second: 'cli/why' });
 ```
 */
function pairOf({
  reading,
  first,
  second,
}: {
  readonly reading: Awaited<ReturnType<typeof readLoops>>;
  readonly first: string;
  readonly second: string;
},): { readonly pair?: Awaited<ReturnType<typeof readLoops>>['pairs'][number] } {
  /**
   The pair the two folders make, when they use each other.
   */
  const found = reading.pairs.find(function thePair(pair) {
    return ((pair.first === first) && (pair.second === second))
      || ((pair.first === second) && (pair.second === first));
  },);
  return found === undefined ? {} : { pair: found, };
}

/**
 Start the command the task runs, pointed at one fixture tree, and answer what it printed and how it ended.

 @param root - the fixture's root

 @returns what the command wrote and the status it ended with

 @example
 ```ts
 const outcome = await runTheCommand({ root });
 ```
 */
async function runTheCommand({ root, }: {
  readonly root: string;
},): ReturnType<typeof runCommand> {
  return await runCommand({
    command: process.execPath,
    args: [
      join(
        import.meta.dirname,
        'the-crate-split-loops-from-the-tree.ts',
      ),
      '--repository',
      root,
    ],
    capture: true,
    allowFailure: true,
    deadlineMilliseconds: CASE_TIMEOUT_MS,
  },);
}

await describe({
  name: 'the split\'s loops command, read from a tree this file builds',
  concurrency: ONE_AT_A_TIME,
  timeout: CASE_TIMEOUT_MS,
  children: [
    //region One use followed to the file that defines the item

    it({
      name: 'a use through one re-export and through a chain of two is counted at the defining file',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using fixture = await makeFixture({
          name: 'loops-through-re-exports-',
          sources: BASELINE_SOURCES,
          rows: BASELINE_PLACEMENTS,
        },);
        /**
         The reading of the fixture.
         */
        const reading = await readLoops({ root: fixture.root, },);
        /**
         What the uses written by `d` name.
         */
        const named = usesOfFile({
          reading,
          from: 'native/d.rs',
        },);
        expect(named,).toContain('native/a.rs item',);
        expect(named,).toContain('native/a.rs other',);
      },
    },),

    it({
      name: 'each entry of a brace list is a use of its own, at the file that defines it',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using fixture = await makeFixture({
          name: 'loops-brace-list-',
          sources: BASELINE_SOURCES,
          rows: BASELINE_PLACEMENTS,
        },);
        /**
         The reading of the fixture.
         */
        const reading = await readLoops({ root: fixture.root, },);
        /**
         Every use the brace list of `d` writes, by the path it was written with.
         */
        const braceList = reading.uses
          .filter(function writtenBy(use) {
            return (use.from === 'native/d.rs')
              && ((use.written === 'crate::a::other') || (use.written === 'crate::a::SPARE'));
          },);
        expect(braceList.map(function defined(use) {
          return `${use.written} ${use.item}`;
        },),).toEqual(['crate::a::other other', 'crate::a::SPARE SPARE',],);
      },
    },),

    it({
      name: 'a super path is resolved to the sibling module it names',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using fixture = await makeFixture({
          name: 'loops-super-path-',
          sources: BASELINE_SOURCES,
          rows: BASELINE_PLACEMENTS,
        },);
        /**
         The reading of the fixture.
         */
        const reading = await readLoops({ root: fixture.root, },);
        /**
         What the super path of the sibling file names.
         */
        const named = usesOfFile({
          reading,
          from: 'native/m/em_one.rs',
        },);
        expect(named,).toContain('native/m/em_two.rs thing',);
        expect(reading.unfollowed,).toEqual([],);
      },
    },),

    //endregion One use followed to the file that defines the item

    //region What ends a pair of folders

    it({
      name: 'two files that use each other across two folders read CODE',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using fixture = await makeFixture({
          name: 'loops-code-pair-',
          sources: BASELINE_SOURCES,
          rows: BASELINE_PLACEMENTS,
        },);
        /**
         The reading of the fixture.
         */
        const reading = await readLoops({ root: fixture.root, },);
        /**
         The pair of the two folders that end through a change of code.
         */
        const { pair, } = pairOf({
          reading,
          first: 'cli/ex',
          second: 'cli/why',
        },);
        expect(pair,).toBeDefined();
        expect(pair?.ends,).toBe('CODE',);
        expect(pair?.fileLoop,).toEqual(['native/x/ex_one.rs', 'native/y/why_two.rs',],);
        expect(pair?.firstToSecond.length,).toBeGreaterThan(0,);
        expect(pair?.secondToFirst.length,).toBeGreaterThan(0,);
      },
    },),

    it({
      name: 'two folders that use each other through files that share no loop read ROW with the file to move',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using fixture = await makeFixture({
          name: 'loops-row-pair-',
          sources: BASELINE_SOURCES,
          rows: BASELINE_PLACEMENTS,
        },);
        /**
         The reading of the fixture.
         */
        const reading = await readLoops({ root: fixture.root, },);
        /**
         The pair of the two folders that end through a placement row.
         */
        const { pair, } = pairOf({
          reading,
          first: 'cli/pee',
          second: 'cli/queue',
        },);
        expect(pair,).toBeDefined();
        expect(pair?.ends,).toBe('ROW',);
        expect(pair?.moved,).toEqual(['native/p/pee_three.rs',],);
        expect(pair?.firstToSecond.length,).toBeGreaterThan(0,);
        expect(pair?.secondToFirst.length,).toBeGreaterThan(0,);
      },
    },),

    it({
      name: 'a row names a set whose move leaves no use in one of the pair\'s two directions',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using fixture = await makeFixture({
          name: 'loops-cut-over-every-use-',
          sources: CUT_FIXTURE_SOURCES,
          rows: CUT_FIXTURE_PLACEMENTS,
        },);
        /**
         The reading of the fixture.
         */
        const reading = await readLoops({ root: fixture.root, },);
        /**
         The pair the fixture's two folders make.
         */
        const { pair, } = pairOf({
          reading,
          first: 'cli/aitch',
          second: 'cli/bee',
        },);
        expect(pair,).toBeDefined();
        if (pair === undefined)
          throw new Error('the fixture\'s two folders do not use each other',);
        expect(pair.ends,).toBe('ROW',);
        /**
         The folder a file of the fixture stands in once the named set has moved, which is the other folder for a
         moved file.
         */
        const sideOf = (file: string,): string => {
          const folder = CUT_FIXTURE_FOLDERS.get(file,);
          if (folder === undefined)
            throw new Error(`the fixture holds no ${file}`,);
          if (!pair.moved.includes(file,))
            return folder;
          return folder === pair.first ? pair.second : pair.first;
        };
        /**
         The uses that still run each way once the named set has moved, counted in the fixture's own graph.
         */
        const after = {
          firstToSecond: 0,
          secondToFirst: 0,
        };
        for (const use of reading.uses) {
          if ((!CUT_FIXTURE_FOLDERS.has(use.from,)) || (!CUT_FIXTURE_FOLDERS.has(use.to,)))
            continue;
          const from = sideOf(use.from,);
          const to = sideOf(use.to,);
          if ((from === pair.first) && (to === pair.second))
            after.firstToSecond += 1;
          if ((from === pair.second) && (to === pair.first))
            after.secondToFirst += 1;
        }
        expect(Math.min(after.firstToSecond, after.secondToFirst,),).toBe(0,);
        expect(pair.moved.length,).toBeLessThan(THE_FIRST_FOLDER_FILE_COUNT,);
        expect(pair.afterTheMove.firstToSecond,).toBe(after.firstToSecond,);
        expect(pair.afterTheMove.secondToFirst,).toBe(after.secondToFirst,);
      },
    },),

    //endregion What ends a pair of folders

    //region The command a person runs

    it({
      name: 'the command prints the loops of the baseline and exits one, naming both papers of a pair',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using fixture = await makeFixture({
          name: 'loops-command-baseline-',
          sources: BASELINE_SOURCES,
          rows: BASELINE_PLACEMENTS,
        },);
        /**
         What the command answered for the fixture.
         */
        const outcome = await runTheCommand({ root: fixture.root, },);
        expect(outcome.status,).toBe(1,);
        expect(outcome.stdout,).toContain('loops between files: 1 of two or more',);
        expect(outcome.stdout,).toContain(
          'pairs of target folders that use each other: 2; CODE ends 1 (1 by a loop between files and 0 because no set '
            + 'of files ends it without moving every file of one folder), ROW ends 1',
        );
        expect(outcome.stdout,).toContain('read ');
        expect(outcome.stdout,).toContain('followed ');
      },
    },),

    it({
      name: 'a tree with no loop exits zero and says so',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using fixture = await makeFixture({
          name: 'loops-none-',
          sources: ONE_FOLDER_SOURCES,
          rows: ONE_FOLDER_PLACEMENTS,
        },);
        /**
         What the command answered for a tree that holds no loop.
         */
        const outcome = await runTheCommand({ root: fixture.root, },);
        /**
         The reading that tree gives.
         */
        const reading = await readLoops({ root: fixture.root, },);
        expect(reading.anyLoop,).toBe(false,);
        expect(linesOf({ reading, },),).toContain('loops between files: 0 of two or more, holding 0 of the 4 release files',);
        expect(outcome.status,).toBe(0,);
      },
    },),

    //endregion The command a person runs

    //region The lines the command prints

    it({
      name: 'the command says the group level is absent when the group data does not stand',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using fixture = await makeFixture({
          name: 'loops-group-absent-',
          sources: ONE_FOLDER_SOURCES,
          rows: ONE_FOLDER_PLACEMENTS,
        },);
        /**
         The reading of a tree whose group data the other round has not written.
         */
        const reading = await readLoops({ root: fixture.root, },);
        expect(reading.groups.stands,).toBe(false,);
        expect(reading.groupLoops,).toEqual([],);
        expect(linesOf({ reading, },),).toContain(
          'loops between groups: the group data does not stand at '
            + 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json, so this reading prints the '
            + 'loops between files and between target folders and no group level',
        );
      },
    },),

    it({
      name: 'the command reads the loops between groups when the group data stands',
      timeout: CASE_TIMEOUT_MS,
      async fn() {
        await using fixture = await makeFixture({
          name: 'loops-group-stands-',
          sources: BASELINE_SOURCES,
          rows: BASELINE_PLACEMENTS,
        },);
        await writeFixtureFile({
          root: fixture.root,
          path: 'package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json',
          text: `${JSON.stringify(
            {
              'cli/ex': 'the_two_folders_that_use_each_other',
              'cli/why': 'the_two_folders_that_use_each_other',
            },
            undefined,
            2,
          )}
`,
        },);
        /**
         The reading of a tree whose group data puts both folders of the code pair in one group.
         */
        const reading = await readLoops({ root: fixture.root, },);
        expect(reading.groups.stands,).toBe(true,);
        expect(reading.groups.ungroupedFolders.length,).toBe(reading.read.targetFolders - 2,);
        expect(reading.groupLoops,).toEqual([],);
      },
    },),

    //endregion The lines the command prints
  ],
},);
