/**
 The thirteen rounds of the Git wrapper's crate split, each read from the tree rather than from a merge, a branch name or
 a document.

 The order is the numbered list of `doc/planning/cli-git-source-layout-target-tree.md`, section "Next", and the measure is
 that page's own rule: progress is told against those thirteen rounds and against nothing else. Its hand-written status
 section stood for eleven days and read finished while rounds were open, so this file replaces that section's prose with
 a reading a command can take again.

 What a predicate may read, and what it may not:

 - A predicate reads the tree: the crate's sources under `package/git-policy/cli/src`, the program's manifest, the two
   layout allow lists, and the plan's own placement data. A document's sentence about how far a round got is never a
   reading.
 - The plan's placement data (`doc/planning/cli-git-source-layout-groups.json`) is a goal and not a status: it names the
   crates and the target folders a finished split has, and no row of it says whether a file has moved.
 - A predicate that read nothing is red, and so is one whose own tool failed, because a reading that reached no file
   proves nothing about the tree it meant to read.

 Each predicate is shown able to fail by a planted fault by
 `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`, in a fixture tree the test makes.
 */
import {
  readFile,
  stat,
} from 'node:fs/promises';
import {
  basename,
  join,
  relative,
  sep,
} from 'node:path';

import { runCommand, } from './native-verification-process.ts';
import { sourceTreeFiles, } from './source-tree-files.ts';

//region What one round's reading is

/**
 What one predicate read, in the noun its line prints it as.

 A count of zero is what a predicate that reached nothing reports, and the command reads it as a failure rather than as a
 round that happens to be done.
 */
export type ReadReading = {
  readonly count: number;
  /** `source file`, `entry` or `file`, written into the line beside the count. */
  readonly noun: string;
};

/**
 One round's answer: which round, what it is called, whether the tree reads it done, how much the predicate read, and why.

 `toolFailure` is kept apart from a finding, because a tool that could not answer is a different refusal from a tree that
 answered "not done": the first says the reading was not taken, and the second says it was taken and the round is open.
 */
export type RoundReading = {
  readonly number: number;
  readonly round: string;
  readonly done: boolean;
  readonly read: ReadReading;
  readonly reason: string;
  readonly toolFailure?: string;
};

/**
 What every predicate is told: the repository root to read, and the program the repository linter is found by.

 The root is a parameter so the planted controls read a fixture tree the test made rather than this checkout, and so a
 person can point the command at another copy of the tree.
 */
export type ReadingContext = {
  readonly root: string;
  /** Program name or path of the repository linter, which only round 2 starts. */
  readonly lintProgram?: string;
};

//endregion What one round's reading is

//region Where the plan's goals are written down

/**
 The plan's placement data: the crate, the target folder and the file name every module of the crate goes to.

 It is read as a goal. Nothing in it says whether a file has moved, so a predicate may compare the tree with it and may
 never read a status out of it.
 */
const PLACEMENT_DATA = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The program crate's own name in the placement data, which every other crate of the split is a library beside.
 */
const PROGRAM_CRATE = 'cli';

/**
 The library of test helpers step 9 lifts. Its name is the plan's own: "Step 9, `disposable-test-folders`".
 */
const TEST_FOLDERS_LIBRARY = 'disposable-test-folders';

/**
 The folder every library's package sits under, and the name the plan gives it: `package/<job>/core-rust`.
 */
const CORE_RUST_FOLDER = 'core-rust';

/**
 The prefix every crate of this repository shares, which a library's package name adds its job to.
 */
const PACKAGE_NAME_PREFIX = 'monochromatic-';

/**
 The package folder whose sources, manifest and allow lists every predicate reads.
 */
const PACKAGE_FOLDER = 'package/git-policy/cli';

/**
 The program crate's own manifest, which step 11 keeps as what is left of the program.
 */
const PROGRAM_MANIFEST = `${PACKAGE_FOLDER}/Cargo.toml`;

/**
 The file-loop allow list, which round 3 empties of `file-uses` lines.
 */
const FILE_RULE_ALLOW_LIST = `${PACKAGE_FOLDER}/layout-allow-list/file-rule.txt`;

/**
 The folder, link and file-list allow list, which round 9 empties.
 */
const FOLDER_RULE_ALLOW_LIST = `${PACKAGE_FOLDER}/layout-allow-list/folder-rule.txt`;

/**
 The entry name a file loop is written as in {@link FILE_RULE_ALLOW_LIST}, which round 3 deletes the last of.
 */
const FILE_USES_ENTRY = 'file-uses';

/**
 The name of the ledger that counts the test waits still given no bound, which round 12 empties.
 */
const UNBOUNDED_WAIT_LEDGER = 'test_waits_not_yet_bounded.txt';

/**
 The guard that reads that ledger, whose presence is what makes an empty ledger a reading rather than a missing file.
 */
const WAIT_GUARD = 'every_test_wait_is_bounded_tests.rs';

/**
 The file names an index file carries, which a re-export belongs in and which round 6 leaves alone.
 */
const INDEX_FILE_NAMES: readonly string[] = ['mod.rs', 'lib.rs', 'main.rs',];

//endregion Where the plan's goals are written down

//region The crate's sources, read once

/**
 Every file of the program crate's source tree, with the Rust sources' text, so the thirteen predicates read it once.

 The walk is `sourceTreeFiles`, which enters each folder once and never descends the `uses/` links every source folder
 holds, because a recursive read of this tree reaches one file once per chain of links above it.
 */
export type CrateSources = {
  /** Absolute paths of every file under `src`, which is where the wait ledger and its guard are found by name. */
  readonly files: readonly string[];
  /** Absolute paths of the Rust sources, in code unit order. */
  readonly sources: readonly string[];
  /** Each source's text, keyed by its absolute path, read once. */
  readonly texts: ReadonlyMap<string, string>;
};

/**
 Read every file of the program crate's source tree once, and hold the Rust sources' text.

 @param context - repository root and, for round 2, the linter's program

 @returns every file, the Rust sources, and their text

 @throws Error when a folder of the tree cannot be read

 @example
 ```ts
 const sources = await readCrateSources({ root: '/repo' });
 ```
 */
export async function readCrateSources({ root, }: ReadingContext,): Promise<CrateSources> {
  /**
   Folder holding the program crate's sources.
   */
  const sourceRoot = join(
    root,
    PACKAGE_FOLDER,
    'src',
  );
  /**
   Everything under that folder, links not descended.
   */
  const files = await sourceTreeFiles({ root: sourceRoot, },);
  /**
   The Rust sources among them, which is what a reading of the code walks.
   */
  const sources = files.filter(function isRust(file) {
    return file.endsWith('.rs',);
  },);
  /**
   Each source's text, keyed by its own absolute path.
   */
  const texts = new Map<string, string>();
  for (const source of sources)
    texts.set(source, await readFile(source, 'utf8',),);
  return {
    files,
    sources,
    texts,
  };
}

/**
 A path of the tree as a line names it: relative to the repository root, with forward slashes.

 @param root - repository root the path sits under

 @param path - absolute path to name

 @returns the path a reader opens from the repository's top level

 @example
 ```ts
 const named = nameInTree({ root: '/repo', path: '/repo/package/git-policy/cli/src/native/lib.rs' });
 ```
 */
export function nameInTree({
  root,
  path,
}: {
  readonly root: string;
  readonly path: string;
},): string {
  return relative(
    root,
    path,
  ).split(sep,)
    .join('/',);
}

/**
 The lines of one record file that are entries rather than notes, which is how every allow list and ledger is read.

 A line that is blank or begins with `#` is a note, and every other line is one entry.

 @param text - the file's whole text

 @returns one string per entry line, trimmed

 @example
 ```ts
 const entries = entryLines({ text: '# note\nfile-uses a b -> c\n' });
 ```
 */
export function entryLines({ text, }: {
  readonly text: string;
},): readonly string[] {
  return text
    .split('\n',)
    .map(function trimmed(line) {
      return line.trim();
    },)
    .filter(function isEntry(line) {
      return line !== '' && !line.startsWith('#',);
    },);
}

//endregion The crate's sources, read once

//region Round 1: the rest of step 2

/**
 The changes of the plan's step 2 that round 1 places and re-points, each read by the name the tree spells.

 They are read by name and never by path, because round 7 moves every file again: a round that read done stays done when
 its reading names the item rather than the file the item sat in.
 */
const STEP_TWO_CHANGES: readonly string[] = [
  'worktree_command_facts',
  'copy_file_exclusive',
  'rename_noreplace',
  'engine_failure_hint',
  'push_hint_field',
];

/**
 Round 1, `refactor/git-policy-cli-split-single-item-moves`: the rest of step 2.

 @param context - repository root

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when every named change of step 2 is somewhere in the crate's code
 */
export function roundOne({
  sources,
}: {
  readonly sources: CrateSources;
},): RoundReading {
  /**
   The names no source file of the crate spells, which is what a not-done reading lists.
   */
  const absent = STEP_TWO_CHANGES.filter(function missing(name) {
    for (const text of sources.texts.values()) {
      if (text.includes(name,))
        return false;
    }
    return true;
  },);
  return {
    number: 1,
    round: 'split-single-item-moves',
    done: absent.length === 0,
    read: {
      count: sources.sources.length,
      noun: 'source files',
    },
    reason: absent.length === 0
      ? `every one of the ${String(STEP_TWO_CHANGES.length,)} named changes of step 2 is in the code`
      : `${String(absent.length,)} of ${String(STEP_TWO_CHANGES.length,)} named changes are absent: ${
        absent.join(', ',)
      }`,
  };
}

//endregion Round 1: the rest of step 2

//region Round 4: the call changes

/**
 The declarations step 4's call changes left in the tree, each read as a shape of the crate's own code.

 The four are `Finished` and `NextCommand` (`foundation`), the settings and attributes paths the scope builder takes
 (`ConversionEnvironment::from_variables`), and the step record riding the Git context. The fifth change, the after-stop
 action a caller builds, is a parameter shape with no name of its own in the tree; the reason says so rather than letting
 a reader take this line for a reading of all five.
 */
const CALL_CHANGES: readonly {
  readonly name: string;
  readonly pattern: RegExp;
}[] = [
  {
    name: 'Finished',
    pattern: /^[ \t]*(?:pub(?:\([^)\n]*\))?[ \t]+)?(?:struct|enum)[ \t]+Finished\b/mu,
  },
  {
    name: 'NextCommand',
    pattern: /^[ \t]*(?:pub(?:\([^)\n]*\))?[ \t]+)?(?:struct|enum)[ \t]+NextCommand\b/mu,
  },
  {
    name: 'the settings and attributes paths',
    pattern: /\bsystem_attributes[ \t]*:/u,
  },
  {
    name: 'the step record on the Git context',
    pattern: /^[ \t]*pub[ \t]+step_record[ \t]*:[ \t]*CurrentStepRecord\b/mu,
  },
];

/**
 Round 4, `refactor/git-policy-cli-split-call-changes`: step 4's call changes.

 @param context - repository root

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when each named shape is declared in the crate's code
 */
export function roundFour({
  sources,
}: {
  readonly sources: CrateSources;
},): RoundReading {
  /**
   The shapes no source file declares, which is what a not-done reading lists.
   */
  const absent = CALL_CHANGES.filter(function missing(change) {
    for (const text of sources.texts.values()) {
      if (change.pattern.test(text,))
        return false;
    }
    return true;
  },);
  return {
    number: 4,
    round: 'split-call-changes',
    done: absent.length === 0,
    read: {
      count: sources.sources.length,
      noun: 'source files',
    },
    reason: absent.length === 0
      ? `${String(CALL_CHANGES.length,)} call shapes are declared; the after-stop action is a parameter shape this `
        + 'reading cannot name'
      : `${String(absent.length,)} of ${String(CALL_CHANGES.length,)} call shapes are absent: ${
        absent.map(function nameOf(change) {
          return change.name;
        },).join(', ',)
      }`,
  };
}

//endregion Round 4: the call changes

//region Round 6: the flat re-exports

/**
 A re-export that publishes a name from outside an index file, which round 6 deletes the last of.

 The plan's sentence is "no `pub use`, `pub(crate) use` or `pub(super) use` outside an index file", so those three
 visibilities are read and `pub(in path) use` is not: a failure has to mean what the plan says.
 */
const RE_EXPORT_OUTSIDE_AN_INDEX_FILE = /^[ \t]*pub(?:\((?:crate|super)\))?[ \t]+use[ \t]/mu;

/**
 Round 6, `refactor/git-policy-cli-split-flat-re-exports`: step 6's deletion of the flat re-exports.

 @param context - repository root

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when no file but an index file re-exports a name
 */
export function roundSix({
  sources,
}: {
  readonly sources: CrateSources;
},): RoundReading {
  /**
   How many re-export lines stand outside an index file.
   */
  let lines = 0;
  /**
   How many files hold them.
   */
  let files = 0;
  for (const [path, text] of sources.texts) {
    if (INDEX_FILE_NAMES.includes(basename(path,),))
      continue;
    /**
     Every re-export line this file holds.
     */
    const found = text.match(new RegExp(RE_EXPORT_OUTSIDE_AN_INDEX_FILE.source, 'gmu',),);
    if (found === null)
      continue;
    lines += found.length;
    files += 1;
  }
  return {
    number: 6,
    round: 'split-flat-re-exports',
    done: lines === 0,
    read: {
      count: sources.sources.length,
      noun: 'source files',
    },
    reason: lines === 0
      ? 'no re-export stands outside an index file'
      : `${String(lines,)} re-export lines in ${String(files,)} files stand outside an index file`,
  };
}

//endregion Round 6: the flat re-exports

//region Round 8: the byte tests

/**
 The eight names the four one-line byte tests are copied under, which debt ledger item 12 counts a hundred definitions
 of.
 */
const BYTE_TEST_NAMES: readonly string[] = [
  'is_nul_byte',
  'is_nul',
  'is_line_feed_byte',
  'is_newline',
  'is_line_feed',
  'is_slash',
  'is_space_byte',
  'is_space',
];

/**
 How many of those names one file must declare to be the shared home item 12 asks for: one test for each of the four
 bodies (`*byte == 0`, `b'\n'`, `b'/'`, `b' '`).
 */
const BYTE_TESTS = 4;

/**
 A declaration of one of those names, read as a function either way the tree spells one.
 */
const BYTE_TEST_DECLARATION = new RegExp(
  String.raw`\bfn[ \t]+(?:${BYTE_TEST_NAMES.join('|',)})[ \t]*\(`,
  'gu',
);

/**
 Round 8, `refactor/git-policy-cli-split-byte-tests`: debt ledger item 12, the copied byte tests.

 Done when exactly one file declares any of the eight names and that file declares at least the four bodies, which is the
 one shared home the item asks for. A copy left in a second file is a finding whether the shared home exists or not.

 @param context - repository root

 @param sources - the crate's sources, read once for every predicate

 @returns the reading
 */
export function roundEight({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): RoundReading {
  /**
   Each file that declares one of the names, and how many declarations it holds.
   */
  const declaring = new Map<string, number>();
  for (const [path, text] of sources.texts) {
    /**
     The declarations this file holds.
     */
    const found = text.match(new RegExp(BYTE_TEST_DECLARATION.source, 'gu',),);
    if (found === null)
      continue;
    declaring.set(path, found.length,);
  }
  /**
   The one file every declaration stands in, when there is exactly one such file.
   */
  const only = declaring.size === 1 ? [...declaring.entries(),][0] : undefined;
  /**
   Whether that single file is the shared home the item asks for.
   */
  const done = only !== undefined && (only[1] ?? 0) >= BYTE_TESTS;
  /**
   How many declarations stand in the tree.
   */
  let declarations = 0;
  for (const count of declaring.values())
    declarations += count;
  return {
    number: 8,
    round: 'split-byte-tests',
    done,
    read: {
      count: sources.sources.length,
      noun: 'source files',
    },
    reason: done && only !== undefined
      ? `${String(only[1] ?? 0,)} byte tests stand in one file, ${
        nameInTree({
          root,
          path: only[0],
        },)
      }`
      : `${String(declarations,)} declarations of a byte test stand in ${String(declaring.size,)} files`,
  };
}

//endregion Round 8: the byte tests

//region Round 12: the test waits

/**
 Round 12, `refactor/git-policy-cli-split-test-waits-<folder>`: debt ledger item 7, the test waits given no bound.

 The tree's own count of those waits is the ledger the guard reads: a line is one site, the guard fails on a wait the
 ledger does not name and on a line whose site the file no longer holds, so an empty ledger with the guard in place is
 the round done, and an empty ledger with no guard is not.

 The ledger and the guard are found by name and never by path, because round 7 moves every source folder.

 @param context - repository root

 @param sources - the crate's sources, read once for every predicate

 @returns the reading
 */
export async function roundTwelve({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The ledger file, when the crate holds one.
   */
  const ledger = sources.files.find(function isLedger(file) {
    return basename(file,) === UNBOUNDED_WAIT_LEDGER;
  },);
  /**
   The guard, when the crate holds one.
   */
  const guard = sources.files.find(function isGuard(file) {
    return basename(file,) === WAIT_GUARD;
  },);
  if (ledger === undefined) {
    return {
      number: 12,
      round: 'split-test-waits-<folder>',
      done: false,
      read: {
        count: sources.files.length,
        noun: 'files',
      },
      reason: `no file named ${UNBOUNDED_WAIT_LEDGER} stands under the crate's sources`,
      toolFailure: `no file named ${UNBOUNDED_WAIT_LEDGER} stands under the crate's sources, so the waits this round `
        + 'closes cannot be counted',
    };
  }
  /**
   The ledger's own entries, read from the file itself because the walk holds the text of the Rust sources alone.
   */
  const entries = entryLines({ text: await readText({ path: ledger, },), },);
  return {
    number: 12,
    round: 'split-test-waits-<folder>',
    done: entries.length === 0 && guard !== undefined,
    read: {
      count: sources.files.length,
      noun: 'files',
    },
    reason: entries.length > 0
      ? `${String(entries.length,)} waits are given no bound in ${
        nameInTree({
          root,
          path: ledger,
        },)
      }`
      : guard === undefined
        ? 'the ledger is empty and no guard reads it'
        : 'the ledger of unbounded waits is empty and its guard stands',
  };
}

//endregion Round 12: the test waits

//region The allow lists, the manifest and the plan's data, each read by the round that needs it

/**
 Read one file of the tree as text.

 @param path - absolute path of the file

 @returns its text

 @throws Error when the file cannot be read, which the caller reports as the tool failure it is
 */
async function readText({ path, }: {
  readonly path: string;
},): Promise<string> {
  return await readFile(
    path,
    'utf8',
  );
}

/**
 Round 3, `refactor/git-policy-cli-split-loop-breaks`: step 3's file loops.

 A tolerated file loop is one line of the file-loop allow list, and the record of 2026-12-07 reads this round done for
 files from exactly that: the list holds no `file-uses` line. The `index-item` lines of the same file are a different
 finding of the same rule, which no step of the plan names.

 @param context - repository root

 @returns the reading, done when the allow list holds no file-loop entry
 */
export async function roundThree({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The allow list's whole text.
   */
  const text = await readText({ path: join(root, FILE_RULE_ALLOW_LIST,), },);
  /**
   Its entries, one per tolerated finding.
   */
  const entries = entryLines({ text, },);
  /**
   The entries that record a file loop.
   */
  const loops = entries.filter(function isFileLoop(entry) {
    return entry.startsWith(`${FILE_USES_ENTRY} `,);
  },);
  return {
    number: 3,
    round: 'split-loop-breaks',
    done: loops.length === 0 && entries.length > 0,
    read: {
      count: 1,
      noun: 'file',
    },
    reason: loops.length > 0
      ? `${String(loops.length,)} file loops are still tolerated in ${FILE_RULE_ALLOW_LIST}`
      : entries.length === 0
        ? `${FILE_RULE_ALLOW_LIST} holds no entry at all, so nothing proves the file loops are gone`
        : `no file loop is tolerated in ${FILE_RULE_ALLOW_LIST}; its ${String(entries.length,)} entries are other `
          + 'findings of the same rule',
  };
}

/**
 Round 9, `refactor/git-policy-cli-split-folder-lists-and-links`: the rest of step 8.

 The plan's own measure is the folder rule's allow list, which tolerates every link, file list and group summary the
 round has not written yet: done is no entry left.

 @param context - repository root

 @returns the reading
 */
export async function roundNine({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The allow list's entries.
   */
  const entries = entryLines({
    text: await readText({ path: join(root, FOLDER_RULE_ALLOW_LIST,), },),
  },);
  return {
    number: 9,
    round: 'split-folder-lists-and-links',
    done: entries.length === 0,
    read: {
      count: 1,
      noun: 'file',
    },
    reason: entries.length === 0
      ? `no line is left in ${FOLDER_RULE_ALLOW_LIST}`
      : `${String(entries.length,)} findings are still tolerated in ${FOLDER_RULE_ALLOW_LIST}`,
  };
}

/**
 Round 10, `refactor/git-policy-cli-split-test-folders-library`: step 9's `disposable-test-folders`.

 The library stands when its package folder holds a manifest of its own, under the location the owner answered for on
 2026-11-15: `package/<job>/core-rust`.

 @param context - repository root

 @returns the reading
 */
export async function roundTen({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The manifest the library would publish itself with.
   */
  const manifest = join(
    root,
    'package',
    TEST_FOLDERS_LIBRARY,
    CORE_RUST_FOLDER,
    'Cargo.toml',
  );
  /**
   Whether that manifest stands.
   */
  const stands = await manifestStands({ path: manifest, },);
  return {
    number: 10,
    round: 'split-test-folders-library',
    done: stands,
    read: {
      count: 1,
      noun: 'entry',
    },
    reason: stands
      ? `${nameInTree({
        root,
        path: manifest,
      },)} stands`
      : `no manifest stands at ${
        nameInTree({
          root,
          path: manifest,
        },)
      }`,
  };
}

/**
 Whether a file of the tree stands.

 @param path - absolute path to ask about

 @returns true when the kernel answers that a file is there
 */
async function exists({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  try {
    /**
     What stands at the path, which a folder is told apart from by the kernel's own answer.
     */
    const info = await stat(path,);
    return info.isFile();
  }
  catch {
    return false;
  }
}

/**
 Whether a library stands: its package folder holds a manifest of its own, and that manifest declares a package.

 A file named `Cargo.toml` that declares no package is not a library the plan lifted, so the reading asks for the
 declaration rather than for the name.

 @param path - absolute path of the manifest the library would publish itself with

 @returns true when the manifest stands and declares a package
 */
async function manifestStands({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  if (!await exists({ path, },))
    return false;
  return (await readText({ path, },)).includes('[package]',);
}

/**
 The crates the plan places files in, as `after_the_reformat.placements` names them, minus the program crate.

 @param context - repository root

 @returns the library crate names, sorted

 @throws Error when the placement data cannot be read or does not hold the placements the plan describes
 */
export async function libraryCrates({ root, }: ReadingContext,): Promise<readonly string[]> {
  /**
   The plan's data.
   */
  const data = JSON.parse(await readText({ path: join(root, PLACEMENT_DATA,), },),) as {
    after_the_reformat?: { placements?: Record<string, readonly string[]> };
  };
  /**
   Every placement row, keyed by the module the plan knows.
   */
  const placements = data.after_the_reformat?.placements;
  if (placements === undefined)
    throw new Error(`${PLACEMENT_DATA} holds no after_the_reformat.placements map`,);
  /**
   Every crate those rows name, which is where the split's crates are written down.
   */
  const crates = new Set<string>();
  for (const row of Object.values(
    placements,
  )) {
    if (row[0] !== undefined)
      crates.add(row[0],);
  }
  crates.delete(PROGRAM_CRATE,);
  return [...crates,].toSorted();
}

/**
 Round 11, `refactor/git-policy-cli-split-lift-<library>`: step 10's lifts.

 Each library the plan places files in stands when its own package folder holds a manifest. The names and the count come
 from the plan's data, so the line does not go stale as a library is added to the order.

 @param context - repository root

 @returns the reading, done when every library crate has a manifest under `package/<job>/core-rust`
 */
export async function roundEleven({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The libraries the plan names.
   */
  const libraries = await libraryCrates({ root, },);
  /**
   Those that hold no manifest of their own.
   */
  const absent: string[] = [];
  for (const library of libraries) {
    if (!await manifestStands({ path: join(
      root,
      'package',
      library,
      CORE_RUST_FOLDER,
      'Cargo.toml',
    ), },))
      absent.push(library,);
  }
  return {
    number: 11,
    round: 'split-lift-<library>',
    done: absent.length === 0 && libraries.length > 0,
    read: {
      count: libraries.length,
      noun: 'entries',
    },
    reason: libraries.length === 0
      ? `${PLACEMENT_DATA} names no library crate, so nothing proves a lift`
      : absent.length === 0
        ? `each of the ${String(libraries.length,)} libraries the plan names holds a manifest of its own`
        : `${String(absent.length,)} of ${String(libraries.length,)} libraries hold no manifest: ${absent.join(', ',)}`,
  };
}

/**
 Round 7, `refactor/git-policy-cli-split-group-into-folders`: step 7's move into the target folders.

 Done is no source folder of the plan's table standing under `src/native`: the move takes every file of every placed
 source folder into a target folder, so a source folder still there is a folder still to move.

 @param context - repository root

 @returns the reading
 */
export async function roundSeven({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The plan's data.
   */
  const data = JSON.parse(await readText({ path: join(root, PLACEMENT_DATA,), },),) as {
    after_the_reformat?: { folder_placement?: Record<string, readonly unknown[]> };
  };
  /**
   The source folder table, keyed by each folder's path under `src`.
   */
  const folderPlacement = data.after_the_reformat?.folder_placement;
  if (folderPlacement === undefined)
    throw new Error(`${PLACEMENT_DATA} holds no after_the_reformat.folder_placement map`,);
  /**
   The source folders of that table, by the name each carries under `src/native`.
   */
  const folders = Object.keys(folderPlacement,)
    .filter(function isNative(folder) {
      return folder.startsWith('native/',);
    },)
    .map(function underNative(folder) {
      return folder.slice('native/'.length,);
    },);
  /**
   Those still standing under `src/native`.
   */
  const standing: string[] = [];
  for (const folder of folders) {
    if (await isDirectory({ path: join(
      root,
      PACKAGE_FOLDER,
      'src',
      'native',
      folder,
    ), },))
      standing.push(folder,);
  }
  return {
    number: 7,
    round: 'split-group-into-folders',
    done: standing.length === 0 && folders.length > 0,
    read: {
      count: folders.length,
      noun: 'entries',
    },
    reason: folders.length === 0
      ? `${PLACEMENT_DATA} names no source folder, so nothing proves the move`
      : standing.length === 0
        ? `none of the ${String(folders.length,)} source folders the plan places stands under src/native`
        : `${String(standing.length,)} of ${String(folders.length,)} placed source folders still stand under `
          + `src/native: ${standing.slice(
            0,
            3,
          ).join(', ',)}${standing.length > 3 ? ', ...' : ''}`,
  };
}

/**
 Whether a path of the tree is a folder.

 @param path - absolute path to ask about

 @returns true when the kernel answers that a directory is there, and never whether a link to one is
 */
async function isDirectory({ path, }: {
  readonly path: string;
},): Promise<boolean> {
  try {
    /**
     What stands at the path, asked of the path itself rather than of a recursive read of it.
     */
    const info = await stat(path,);
    return info.isDirectory();
  }
  catch {
    return false;
  }
}

/**
 Round 13, `refactor/git-policy-cli-split-program-leftovers`: step 11, the program crate as what is left.

 Done when the program's manifest keeps its binary, its test target and its release profile, names none of the libraries
 the plan names as a dependency, and every one of the libraries that could have been named stands: a dependency list
 that is empty because no library exists proves nothing.

 @param context - repository root

 @returns the reading
 */
export async function roundThirteen({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The program's own manifest.
   */
  const manifest = await readText({ path: join(root, PROGRAM_MANIFEST,), },);
  /**
   The libraries the plan names, each of which the program's manifest must not depend on.
   */
  const libraries = await libraryCrates({ root, },);
  /**
   What the manifest lost: a section step 11 keeps, or the absence of a library the plan names.
   */
  const missing: string[] = [];
  for (const section of ['[[bin]]', '[[test]]', '[profile.release]',]) {
    if (!manifest.includes(section,))
      missing.push(section,);
  }
  /**
   Whether a library the plan names stands as a package folder, which is what makes an empty dependency list a reading.
   */
  let librariesStanding = 0;
  for (const library of libraries) {
    if (await manifestStands({ path: join(
      root,
      'package',
      library,
      CORE_RUST_FOLDER,
      'Cargo.toml',
    ), },))
      librariesStanding += 1;
  }
  /**
   The libraries the manifest still depends on, read from the dependency tables the package manager reads.
   */
  const depended: string[] = [];
  for (const library of libraries) {
    if (new RegExp(String.raw`^[ \t]*${PACKAGE_NAME_PREFIX}${library}[ \t]*=`, 'mu',).test(manifest,))
      depended.push(library,);
  }
  const done = missing.length === 0
    && depended.length === 0
    && libraries.length > 0
    && librariesStanding === libraries.length;
  return {
    number: 13,
    round: 'split-program-leftovers',
    done,
    read: {
      count: 1 + libraries.length,
      noun: 'entries',
    },
    reason: missing.length > 0
      ? `${PROGRAM_MANIFEST} no longer holds ${missing.join(', ',)}`
      : depended.length > 0
        ? `${PROGRAM_MANIFEST} still depends on ${depended.join(', ',)}`
        : librariesStanding < libraries.length
          ? `only ${String(librariesStanding,)} of ${String(libraries.length,)} libraries stand, so an empty `
            + 'dependency list proves nothing'
          : `${PROGRAM_MANIFEST} keeps its binary, its test target and its release profile and depends on none of the `
            + `${String(libraries.length,)} libraries`,
  };
}

//endregion The allow lists, the manifest and the plan's data, each read by the round that needs it

//region Round 5: the uses that keep a library from standing alone

/**
 What a use of another module looks like at the crate root, which is how this crate names its own modules.
 */
const CRATE_PATH_AT_THE_ROOT = /\bcrate::([A-Za-z0-9_]+)/gu;

/**
 The crate each module of the plan's data goes to, and the crate each source folder goes to when all its targets agree.

 Built from the plan's `after_the_reformat` maps. A module the data does not know takes the crate its source folder
 shares, and a folder the data gives several crates to leaves the file unplaced, which is read as the program's own so
 that an unknown file is never counted as a library's.
 */
type CratePlacement = {
  readonly byModule: ReadonlyMap<string, string>;
  readonly byFolder: ReadonlyMap<string, string>;
};

/**
 Read the plan's placement maps as the crate lookup round 5 needs.

 @param context - repository root

 @returns each module's crate and each source folder's one crate

 @throws Error when the placement data cannot be read or does not hold the maps the plan describes
 */
async function cratePlacement({ root, }: ReadingContext,): Promise<CratePlacement> {
  /**
   The plan's data.
   */
  const data = JSON.parse(await readText({ path: join(root, PLACEMENT_DATA,), },),) as {
    after_the_reformat?: {
      placements?: Record<string, readonly string[]>;
      folder_placement?: Record<string, readonly { readonly target?: string }[]>;
    };
  };
  /**
   Every placed module.
   */
  const placements = data.after_the_reformat?.placements;
  /**
   Every placed source folder.
   */
  const folderPlacement = data.after_the_reformat?.folder_placement;
  if (placements === undefined || folderPlacement === undefined) {
    throw new Error(`${PLACEMENT_DATA} holds no after_the_reformat.placements and folder_placement maps`,);
  }
  /**
   Each placed module's crate.
   */
  const byModule = new Map<string, string>();
  for (const [module, row] of Object.entries(
    placements,
  )) {
    if (row[0] !== undefined)
      byModule.set(module, row[0],);
  }
  /**
   Each source folder's one crate, where its targets agree on it.
   */
  const byFolder = new Map<string, string>();
  for (const [folder, targets] of Object.entries(
    folderPlacement,
  )) {
    /**
     The crates this folder's targets name.
     */
    const crates = new Set<string>();
    for (const target of targets) {
      /**
       The target's first path segment, which is its crate.
       */
      const crate = target.target?.split('/',)[0];
      if (crate !== undefined)
        crates.add(crate,);
    }
    if (crates.size === 1) {
      /**
       The one crate every target of this folder names.
       */
      const only = [...crates,][0];
      if (only !== undefined)
        byFolder.set(folder, only,);
    }
  }
  return {
    byModule,
    byFolder,
  };
}

/**
 The crate one source file goes to, as the plan's own data places it.

 @param placement - the plan's placement maps

 @param source - absolute path of the source

 @param sourceRoot - absolute path of the crate's `src` folder

 @returns the crate name, defaulting to the program's own for a file the data does not place
 */
function crateOfSource({
  placement,
  source,
  sourceRoot,
}: {
  readonly placement: CratePlacement;
  readonly source: string;
  readonly sourceRoot: string;
},): string {
  /**
   The source's path under `src`, which is how the plan's folder map is keyed.
   */
  const under = relative(
    sourceRoot,
    source,
  ).split(sep,)
    .join('/',);
  /**
   The file's name without its extension, which is the module it declares.
   */
  const moduleName = basename(source,).replace(/\.rs$/u, '',);
  /**
   The folder the file sits in, keyed the way the plan's folder map is.
   */
  const folder = under.slice(
    0,
    Math.max(
      0,
      under.lastIndexOf('/',),
    ),
  );
  return placement.byModule.get(moduleName,)
    ?? placement.byFolder.get(folder,)
    ?? PROGRAM_CRATE;
}

/**
 Round 5, `refactor/git-policy-cli-split-libraries-stand-alone`: step 5's changes, which remove the uses that keep a
 library from standing alone.

 The reading is the plan's own relation: a source file the plan places in a library names a module the plan places in the
 program crate, through `crate::`, which is how this crate names its own modules at the root. A lifted library names
 another crate instead, so the count falls to zero as the uses close.

 The record's own number (51 uses in 23 files on 2026-12-07) was taken by a script of that round which is not kept, so
 this predicate counts the relation itself rather than agreeing with a count no file holds.

 @param context - repository root

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when no library-placed file names a program-placed module
 */
export async function roundFive({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The plan's placement maps.
   */
  const placement = await cratePlacement({ root, },);
  /**
   The crate's `src` folder, which is where the plan's paths start.
   */
  const sourceRoot = join(
    root,
    PACKAGE_FOLDER,
    'src',
  );
  /**
   How many uses stand.
   */
  let uses = 0;
  /**
   How many files make them.
   */
  let files = 0;
  /**
   The first few, which the reason names.
   */
  const examples: string[] = [];
  /**
   How many of the crate's sources the plan's data places in a library at all, which sizes the count this line gives.
   */
  let placedInALibrary = 0;
  /**
   How many paths name a module the plan's data does not place in one crate, which this reading cannot count either way.
   */
  let inNoPlacement = 0;
  for (const source of sources.sources) {
    if (crateOfSource({
      placement,
      source,
      sourceRoot,
    },) === PROGRAM_CRATE)
      continue;
    placedInALibrary += 1;
    /**
     This file's text.
     */
    const text = sources.texts.get(source,) ?? '';
    /**
     How many program-placed modules it names.
     */
    let inThisFile = 0;
    for (const match of text.matchAll(CRATE_PATH_AT_THE_ROOT,)) {
      /**
       The first segment of the path, which is the module the path names at the crate root.
       */
      const segment = match[1];
      if (segment === undefined)
        continue;
      /**
       The crate the plan places that module in, and nothing when it places the module in no one crate.
       */
      const crate = placement.byModule.get(segment,)
        ?? placement.byFolder.get(`native/${segment}`,);
      if (crate === undefined) {
        inNoPlacement += 1;
        continue;
      }
      if (crate !== PROGRAM_CRATE)
        continue;
      inThisFile += 1;
    }
    if (inThisFile === 0)
      continue;
    uses += inThisFile;
    files += 1;
    if (examples.length < 3) {
      examples.push(
        nameInTree({
          root,
          path: source,
        },),
      );
    }
  }
  return {
    number: 5,
    round: 'split-libraries-stand-alone',
    done: uses === 0,
    read: {
      count: sources.sources.length,
      noun: 'source files',
    },
    reason: uses === 0
      ? `no file the plan places in a library names a module the plan places in the program; it places ${String(
        placedInALibrary,
      )} of these ${String(sources.sources.length,)} sources in a library, and ${
        String(inNoPlacement,)
      } paths name a module it places in no one crate, which this reading cannot count`
      : `${String(uses,)} uses in ${String(files,)} files keep a library from standing alone: ${
        examples.join(', ',)
      }; the plan places ${String(placedInALibrary,)} of these ${String(sources.sources.length,)} sources in a `
        + `library, and ${String(inNoPlacement,)} paths name a module it places in no one crate, which this reading `
        + 'cannot count',
  };
}

//endregion Round 5: the uses that keep a library from standing alone

//region Round 2: the files over the line budget

/**
 The rule whose findings round 2 counts: the repository linter's own reading of a file's code lines.
 */
const MAX_LINES_RULE = 'rust/max-lines';

/**
 The finding the linter reports when one of its rules could not run at all, which is the linter's own way of saying a
 reading is incomplete rather than a finding about the tree.
 */
const PROCESSING_FAILURE = 'core/processing-failure';

/**
 One finding of the repository linter, as its JSONL output spells it.
 */
type LinterFinding = {
  readonly code?: string;
  readonly message?: string;
  readonly filename?: string;
};

/**
 Minutes the linter may read this package before its deadline ends it.

 The whole-package read of 2026-12-07 took about two minutes by hand on this workstation; this bound stops a hung read
 without waiting for one a person would.
 */
const LINTER_DEADLINE_MINUTES = 30;

/**
 Milliseconds in one minute.
 */
const MILLISECONDS_PER_MINUTE = 60_000;

/**
 Round 2, `refactor/git-policy-cli-split-oversized-files`: debt ledger item 15, the files over the line budget.

 The count comes from the repository linter alone: `rust/max-lines`, read over the crate's sources with the repository's
 own configuration, so the exemptions that keep test files out of the budget are the project's and not this file's. A
 hand-written count of code lines is not a substitute, which the measuring round of 2026-12-07 said in as many words.

 The linter exits 1 when it finds anything and 2 when a rule could not run, and on this repository it exits 2 because
 `rust/avoidable-closure` cannot link here. That is why the reading is judged by which rule a processing failure names and
 by the rule this round counts, and not by the exit status: a failure that names no other rule is this predicate's own.

 @param context - repository root and the linter's program

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when the linter reports no file over the budget
 */
export async function roundTwo({
  root,
  sources,
  lintProgram = 'monochromatic-lint',
}: {
  readonly root: string;
  readonly sources: CrateSources;
  readonly lintProgram?: string;
},): Promise<RoundReading> {
  /**
   The configuration the linter is handed, which is the repository's own when this root holds one.
   */
  const configuration = join(
    root,
    'monochromatic-lint.config.jsonc',
  );
  /**
   Whether that configuration stands, which a fixture supplies for itself.
   */
  const configured = await exists({ path: configuration, },);
  /**
   What the linter answered.
   */
  const outcome = await runCommand({
    command: lintProgram,
    args: [
      ...configured ? ['--config', configuration,] : [],
      join(
        root,
        PACKAGE_FOLDER,
        'src',
      ),
    ],
    capture: true,
    allowFailure: true,
    deadlineMilliseconds: LINTER_DEADLINE_MINUTES * MILLISECONDS_PER_MINUTE,
  },);
  /**
   Every finding the linter wrote, one JSON object per line.
   */
  const findings: LinterFinding[] = [];
  /**
   Whether a line of the output was not a finding, which a broken linter does.
   */
  let unreadable = false;
  for (const line of outcome.stdout.split('\n',)) {
    if (line.trim() === '')
      continue;
    try {
      findings.push(JSON.parse(line,) as LinterFinding,);
    }
    catch {
      unreadable = true;
    }
  }
  /**
   The lines the linter wrote that this reading counts.
   */
  const overBudget = findings.filter(function isOverBudget(finding) {
    return finding.code === MAX_LINES_RULE;
  },);
  /**
   The rules this run could not run at all.
   */
  const failedRules = findings.filter(function isProcessingFailure(finding) {
    return finding.code === PROCESSING_FAILURE;
  },);
  /**
   The one that is this round's own measure, which makes the reading unusable.
   */
  const thisRuleFailed = failedRules.some(function namesThisRule(finding) {
    return finding.message?.includes(MAX_LINES_RULE,) === true;
  },);
  /**
   What went wrong with the tool itself, or an empty string when it answered.
   */
  const toolFailure = outcome.status === undefined && outcome.signal !== undefined
    ? `${lintProgram} was ended by ${outcome.signal}`
    : unreadable
      ? `${lintProgram} wrote a line that is not a finding of its JSONL output`
      : thisRuleFailed
        ? `${lintProgram} could not run ${MAX_LINES_RULE}, so the count is unknown`
        : sources.sources.length === 0
          ? 'no Rust source stands under the package, so nothing was read'
          : '';
  return {
    number: 2,
    round: 'split-oversized-files',
    done: toolFailure === '' && overBudget.length === 0,
    read: {
      count: sources.sources.length,
      noun: 'source files',
    },
    reason: overBudget.length === 0
      ? `${lintProgram} reports no file over the budget; it exited ${String(outcome.status,)} with `
        + `${String(findings.length,)} findings of every rule`
      : `${String(overBudget.length,)} files are over the code-line budget: ${overBudget.slice(
        0,
        3,
      ).map(function name(finding) {
        return finding.filename ?? '(a file the linter did not name)';
      },).join(', ',)}`,
    ...toolFailure === '' ? {} : { toolFailure, },
  };
}

//endregion Round 2: the files over the line budget

//region The thirteen rounds, in the order they run

/**
 Read every round of the split's order from one tree, in the order the plan gives them.

 @param context - repository root and the linter's program

 @returns one reading per round, numbered one to thirteen in the plan's order

 @throws Error when the crate's source tree cannot be walked, which no predicate can do without

 @example
 ```ts
 const readings = await readEveryRound({ root: '/repo' });
 ```
 */
export async function readEveryRound(context: ReadingContext,): Promise<readonly RoundReading[]> {
  /**
   The crate's sources, read once for the predicates that walk the code.
   */
  const sources = await readCrateSources(context,);
  /**
   The predicates that read one file of the tree each, guarded so one unreadable file reports its own round rather than
   ending the whole reading.
   */
  const fromOneFile = await Promise.all([
    guarded({
      number: 3,
      round: 'split-loop-breaks',
      read: async function three() {
        return await roundThree(context,);
      },
    },),
    guarded({
      number: 9,
      round: 'split-folder-lists-and-links',
      read: async function nine() {
        return await roundNine(context,);
      },
    },),
    guarded({
      number: 10,
      round: 'split-test-folders-library',
      read: async function ten() {
        return await roundTen(context,);
      },
    },),
  ],);
  /**
   The predicates that read a map of the plan's data, guarded the same way. The order is each reading's own, which the
   returned list puts back in the plan's order.
   */
  const fromThePlan = await Promise.all([
    guarded({
      number: 5,
      round: 'split-libraries-stand-alone',
      read: async function five() {
        return await roundFive({
          ...context,
          sources,
        },);
      },
    },),
    guarded({
      number: 7,
      round: 'split-group-into-folders',
      read: async function seven() {
        return await roundSeven(context,);
      },
    },),
    guarded({
      number: 11,
      round: 'split-lift-<library>',
      read: async function eleven() {
        return await roundEleven(context,);
      },
    },),
    guarded({
      number: 13,
      round: 'split-program-leftovers',
      read: async function thirteen() {
        return await roundThirteen(context,);
      },
    },),
  ],);
  /**
   The ledger of unbounded waits, which is not a Rust source and so is read from its own file.
   */
  const fromTheLedger = await guarded({
    number: 12,
    round: 'split-test-waits-<folder>',
    read: async function twelve() {
      return await roundTwelve({
        ...context,
        sources,
      },);
    },
  },);
  /**
   The linter's reading, which is the one predicate that starts a program.
   */
  const fromTheLinter = await guarded({
    number: 2,
    round: 'split-oversized-files',
    read: async function two() {
      return await roundTwo({
        ...context,
        sources,
      },);
    },
  },);
  return [
    roundOne({ sources, },),
    fromTheLinter,
    fromOneFile[0]!,
    roundFour({ sources, },),
    fromThePlan[0]!,
    roundSix({ sources, },),
    fromThePlan[1]!,
    roundEight({
      root: context.root,
      sources,
    },),
    fromOneFile[1]!,
    fromOneFile[2]!,
    fromThePlan[2]!,
    fromTheLedger,
    fromThePlan[3]!,
  ];
}

/**
 One predicate, with a refusal of its own file read as that round's tool failure rather than as the run's end.

 @param ask - the round's number and name, and the predicate to ask

 @returns the reading, or a red reading naming what could not be read

 @example
 ```ts
 const reading = await guarded({ number: 9, round: 'split-folder-lists-and-links', read: nine });
 ```
 */
async function guarded({
  number,
  round,
  read,
}: {
  readonly number: number;
  readonly round: string;
  readonly read: () => Promise<RoundReading>;
},): Promise<RoundReading> {
  try {
    return await read();
  }
  catch (error) {
    return {
      number,
      round,
      done: false,
      read: {
        count: 0,
        noun: 'entries',
      },
      reason: 'the predicate could not read the tree',
      toolFailure: error instanceof Error ? error.message : String(error,),
    };
  }
}

//endregion The thirteen rounds, in the order they run
