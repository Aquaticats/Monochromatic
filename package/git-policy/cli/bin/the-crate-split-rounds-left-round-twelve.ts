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
 Round 12, `refactor/git-policy-cli-split-test-waits-<folder>`: debt ledger item 7.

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
  return {
    number: 12,
    round: 'split-test-waits-<folder>',
    done: (entries === 0) && (guard !== undefined),
    read: {
      count: sources.files
        .length,
      noun: 'files',
    },
    reason: entries > 0
      ? `${String(entries,)} waits are given no bound in ${named}: ${counts}`
      : guard === undefined
        ? 'the ledger is empty and no guard reads it'
        : 'the ledger of unbounded waits is empty and its guard stands',
  };
}
