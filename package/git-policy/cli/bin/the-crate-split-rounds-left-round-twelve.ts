/**
 Round 12 of the crate split, read out of the crate's own ledger of test waits given no bound, and out of the guard that
 reads that ledger.

 Debt ledger item 7 is the work: a test that waits without an end, and a sleep used where a wait belongs. The tree's own
 count of them is the ledger the guard reads, because the guard fails on a wait the ledger does not name and on a line
 whose site the file no longer holds. An empty ledger with the guard in place is therefore the round done, and an empty
 ledger with no guard is not.

 The ledger is a folder holding one file for each source folder of the crate, so a round that pays one folder's lines
 touches no file another such round touches. The folder is found by name, because round 7 moves every source folder, and
 its files are read by their lines: the file a line stands in is named in the line the round prints, and no reading
 turns on a file's own name.
 */
import {
  dirname,
} from 'node:path';

import {
  type CrateSources,
  type RoundReading,
  UNBOUNDED_WAIT_LEDGER_FOLDER,
  WAIT_GUARD,
} from './the-crate-split-rounds-left-reading.ts';
import {
  entryLines,
  lastSegmentOf,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { readText, } from './the-crate-split-rounds-left-sources.ts';
import { readLiftedLibrarySources, } from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';

/**
 The suffix a ledger file's name ends with, which is what makes it a ledger file of the folder rather than a page about
 them.
 */
const LEDGER_FILE_SUFFIX: string = '.txt';

/**
 The last folder name of a file's own folder, which is how a file of the ledger folder is found wherever the folder
 stands.

 @param path - absolute path of a file

 @returns the name of the folder it stands in

 @example
 ```ts
 const folder = folderNamedOf('/repo/package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded/binary.txt');
 ```
 */
function folderNamedOf(path: string,): string {
  return lastSegmentOf(dirname(path,),);
}

/**
 Every file of the crate's sources that stands in the ledger folder, in code unit order.

 The name is matched against the file's own folder rather than against a path, because round 7 moves every source folder
 and a path written here would go stale; it is not matched against the file's name, because a file may be named after a
 folder the move retires.

 @param sources - the crate's sources, read once for every predicate

 @returns absolute paths of the files of the ledger folder, which is empty when the crate holds no such folder

 @example
 ```ts
 const ledgers = ledgerFilesIn({ sources });
 ```
 */
function ledgerFilesIn({ sources, }: {
  readonly sources: CrateSources;
},): readonly string[] {
  return sources.files
    .filter(function standsInTheLedgerFolder(file) {
      return folderNamedOf(file,) === UNBOUNDED_WAIT_LEDGER_FOLDER;
    },);
}

/**
 One ledger file of the folder as round 12 reads it: its own name, and the entries its lines hold.
 */
type LedgerReading = {
  readonly name: string;
  readonly entries: readonly string[];
};

/**
 One ledger file a lifted package's own sources hold, with the library whose package it is.
 */
type LedgerFileOfAPackage = {
  /**
   The library whose package holds the ledger folder.
   */
  readonly library: string;
  /**
   The ledger file's absolute path.
   */
  readonly file: string;
};

/**
 One ledger file of a lifted package's own sources, which the plan's decision says does not exist: the ledger stays one, in
 the program, and a line of it follows its file when the file is lifted.
 */
type PackageLedgerReading = {
  /**
   The library whose package holds the ledger folder.
   */
  readonly library: string;
  /**
   The ledger file, as a reader opens it from the repository's top level.
   */
  readonly file: string;
  /**
   The entries the file's lines hold.
   */
  readonly entries: readonly string[];
};

/**
 The ledger files of every lifted package's own sources, each read.

 The plan keeps one ledger, in the program, and has a line of it follow its file when the file is lifted
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the crate":
 "The ledger of test waits given no bound, and its guard, stay one, in the program... A line of the ledger follows its file
 when the file is lifted."). A ledger folder a lift wrote into its own package is therefore a second ledger, and the waits
 it names are counted here rather than left to a folder nothing reads.

 @param root - repository root the packages are read from

 @returns one reading per ledger file a lifted package holds, in the order the plan lifts the packages

 @example
 ```ts
 const ledgers = await packageLedgersOf({ root: '/repo' });
 ```
 */
async function packageLedgersOf({ root, }: {
  readonly root: string;
},): Promise<readonly PackageLedgerReading[]> {
  /**
   Every lifted library's own sources, read where a lift leaves them.
   */
  const libraries = await readLiftedLibrarySources({ root, },);
  /**
   The ledger files those sources hold, and the entries of each.
   */
  const ledgers = libraries.flatMap(function ledgersOf(one) {
    return one.files
      .filter(function inTheLedgerFolder(file) {
        return folderNamedOf(file,) === UNBOUNDED_WAIT_LEDGER_FOLDER;
      },)
      .filter(function isALedger(file) {
        return file.endsWith(LEDGER_FILE_SUFFIX,);
      },)
      .map(function named(file) {
        return {
          library: one.library,
          file,
        };
      },);
  },);
  return await Promise.all(ledgers.map(async function read(one: LedgerFileOfAPackage,) {
    return {
      library: one.library,
      file: nameInTree({
        root,
        path: one.file,
      },),
      entries: entryLines({
        text: await readText({ path: one.file, },),
      },),
    };
  },),);
}

/**
 Round 12, `refactor/git-policy-cli-split-test-waits-<folder>`: debt ledger item 7.

 The ledger is one folder, in the program, and a line of it follows its file when the file is lifted, so the reading counts
 the program's ledger and every ledger file a lifted package holds: a second ledger is a ledger nothing reads, and the
 waits it names are waits given no bound that this round has not paid.

 What it does not read is whether the guard's scan reaches the lifted packages' sources, which the plan asks it to read
 ("the guard reads the lifted packages' sources too"): that is the guard's own run over source text and not a fact about a
 file, so a wait a lifted package's tests hold that the ledger does not name is the guard's finding. The line says so on
 every run.

 @param root - repository root, which the reason names the ledger against

 @param sources - the crate's sources, read once for every predicate

 @returns the reading

 @example
 ```ts
 const reading = await roundTwelve({ root: '/repo', sources });
 ```
 */
export async function roundTwelve({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   Every file of the ledger folder, which holds one ledger file for each source folder of the crate.
   */
  const found = ledgerFilesIn({ sources, },);
  /**
   Those of them that are ledger files, which is every `.txt` file of the folder: its `README.md` says what they hold and
   no entry.
   */
  const ledgers = found.filter(function isALedger(file) {
    return file.endsWith(LEDGER_FILE_SUFFIX,);
  },);
  /**
   The guard, when the crate holds one.
   */
  const guard = sources.files
    .find(function isTheGuard(file) {
      return lastSegmentOf(file,) === WAIT_GUARD;
    },);
  /**
   The ledger folder's own absolute path, which the reading names its entries against.
   */
  const folder = found[0] === undefined ? undefined : dirname(found[0],);
  if (folder === undefined) {
    return {
      number: 12,
      round: 'split-test-waits-<folder>',
      done: false,
      read: {
        count: sources.files
          .length,
        noun: 'files',
      },
      reason: `no folder named ${UNBOUNDED_WAIT_LEDGER_FOLDER} stands under the crate's sources`,
      toolFailure: `no folder named ${UNBOUNDED_WAIT_LEDGER_FOLDER} stands under the crate's sources, so the waits `
        + 'this round closes cannot be counted',
    };
  }
  /**
   The entries of every ledger file of the folder, and the file each of them stands in, read from the files themselves
   because the walk holds the Rust sources' text alone.
   */
  const held: readonly LedgerReading[] = await Promise.all(ledgers.map(
    async function entriesOf(ledger): Promise<LedgerReading> {
      return {
        name: lastSegmentOf(ledger,),
        entries: entryLines({ text: await readText({ path: ledger, },), },),
      };
    },
  ),);
  /**
   The files that still hold an entry, in the order the walk read them, which is what the line names.
   */
  const holding = held
    .filter(function holdsOne({ entries, }: LedgerReading) {
      return entries.length > 0;
    },);
  /**
   The ledger files the lifted packages hold, which the plan's one ledger leaves no room for.
   */
  const packageLedgers = await packageLedgersOf({ root, },);
  /**
   Those of them that hold an entry.
   */
  const packagesHolding = packageLedgers.filter(function holdsOne({ entries: waits, }: PackageLedgerReading) {
    return waits.length > 0;
  },);
  /**
   How many waits the folder's files still name.
   */
  const entries = holding
    .reduce(
    function total(
      count: number,
      { entries: waits, }: LedgerReading,
    ): number {
      return count + waits.length;
    },
    0,
    );
  /**
   How many waits the lifted packages' own ledger files name, which the plan's one ledger leaves no room for.
   */
  const packageEntries = packageLedgers
    .reduce(
    function total(
      count: number,
      { entries: waits, }: PackageLedgerReading,
    ): number {
      return count + waits.length;
    },
    0,
    );
  /**
   The files that still hold an entry, each with its own count, which is the part of the line that says where to pay.
   */
  const counts = holding
    .map(function counted({
      entries: waits,
      name,
    }: LedgerReading) {
      return `${name} ${String(waits.length,)}`;
    },)
    .join(', ',);
  /**
   The ledger folder as a reader opens it from the repository's top level.
   */
  const named = nameInTree({
    root,
    path: folder,
  },);
  /**
   What the line says about the lifted packages' ledgers, which is one clause per package that holds one.
   */
  const packagesSaid = packagesHolding.map(function said(one) {
    /**
     The library, the file and the count of waits, each named once.
     */
    const { entries: waits, } = one;
    return `${String(waits.length,)} waits are given no bound in a ledger file of ${one.library}, ${one.file}`;
  },);
  /**
   What the line says it did not read, which every run ends with.
   */
  const unread = 'it does not read whether the guard\'s scan reaches the lifted packages\' sources';
  /**
   What the program's own ledger says, which is the reading the round has always taken.
   */
  const own = entries > 0
    ? `${String(entries,)} waits are given no bound in ${named}: ${counts}`
    : guard === undefined
      ? 'the ledger is empty and no guard reads it'
      : 'the ledger of unbounded waits is empty and its guard stands';
  return {
    number: 12,
    round: 'split-test-waits-<folder>',
    done: ((entries + packageEntries) === 0) && (guard !== undefined),
    read: {
      count: sources.files
        .length,
      noun: 'files',
    },
    reason: [
      own,
      ...packagesSaid,
      unread,
    ].join('; ',),
  };
}
