/**
 What a reading of the crate split's thirteen rounds is, and the paths where the plan's goals are written down.

 The predicates are in the sibling files this one is read by, one group for each way a reading is taken:
 `the-crate-split-rounds-left-code-readings.ts`, `the-crate-split-rounds-left-call-and-byte-readings.ts` and
 `the-crate-split-rounds-left-round-eight.ts` (the code),
 `the-crate-split-rounds-left-file-readings.ts` and `the-crate-split-rounds-left-round-twelve.ts` (one file of the tree
 each), `the-crate-split-rounds-left-round-five.ts`, `the-crate-split-rounds-left-round-seven.ts`,
 `the-crate-split-rounds-left-round-thirteen.ts` and `the-crate-split-rounds-left-library-and-folder-readings.ts` (the
 plan's placement data and the manifests), and `the-crate-split-rounds-left-linter-reading.ts` (the one count the
 repository linter owns). The placement of one file is read in
 `the-crate-split-rounds-left-placements.ts`, which rounds 5 and 7 both ask, from the data
 `the-crate-split-rounds-left-placement-data.ts` reads.
 */

//region What one round's reading is

/**
 What one predicate read, in the noun its line prints it as.

 A count of zero is what a predicate that reached nothing reports, and the command reads it as a failure rather than as a
 round that happens to be done.
 */
export type ReadReading = {
  readonly count: number;
  /**
   `source files`, `files`, `file` or `entry`, written into the line beside the count.
   */
  readonly noun: string;
};

/**
 One round's answer: which round, what it is called, whether the tree reads it done, how much it read, and why.

 `toolFailure` is kept apart from a finding, because a tool that could not answer is a different refusal from a tree that
 answered "not done".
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

 The root is a parameter so the planted controls read a fixture tree rather than this checkout, and so a person can point
 the command at another copy of the tree.
 */
export type ReadingContext = {
  /**
   Repository root every path of the tree is resolved against.
   */
  readonly root: string;
  /**
   Program name or path of the repository linter, which only the linter's round starts.
   */
  readonly lintProgram?: string;
};

/**
 Every file of the program crate's source tree, with the Rust sources' text, so the thirteen predicates read it once.
 */
export type CrateSources = {
  /**
   Absolute paths of every file under `src`, which is where the wait ledger and its guard are found by name.
   */
  readonly files: readonly string[];
  /**
   Absolute paths of the Rust sources, in code unit order.
   */
  readonly sources: readonly string[];
  /**
   Each source's text, keyed by its absolute path, read once.
   */
  readonly texts: ReadonlyMap<string, string>;
};

//endregion What one round's reading is

//region Where the plan's goals are written down

/**
 The plan's placement data: the crate, the target folder and the file name every module of the crate goes to.

 It is read as a goal. Nothing in it says whether a file has moved, so a predicate may compare the tree with it and may
 never read a status out of it.
 */
export const PLACEMENT_DATA: string = 'doc/planning/cli-git-source-layout-groups.json';

/**
 The program crate's own name in the placement data, which every other crate of the split is a library beside.
 */
export const PROGRAM_CRATE: string = 'cli';

/**
 The words both rounds that read a lift end every line with: the facts of the plan's stand-alone test that no reading of
 files answers, which are that the package builds, lints and passes its tests from its own manifest, and that its README
 states its job without naming the wrapper.
 */
export const UNREAD_LIFT: string = 'it does not read whether the package builds, lints and passes its tests from its own '
  + 'manifest, nor whether its README states its job without naming the wrapper';

/**
 The library of test helpers step 9 lifts, whose name is the plan's own: "Step 9, `disposable-test-folders`".
 */
export const TEST_FOLDERS_LIBRARY: string = 'disposable-test-folders';

/**
 The folder under `package/<job>` where the plan puts every library's crate: `package/<job>/core-rust`.
 */
export const CORE_RUST_FOLDER: string = 'core-rust';

/**
 The prefix every crate of this repository shares, which a library's package name adds its job to.
 */
export const PACKAGE_NAME_PREFIX: string = 'monochromatic-';

/**
 The program crate's own package name, which the plan's data calls `cli` and which every file that names the program
 crate writes.

 A library is published as `monochromatic-<its job name>`; the program's package is not named for its crate name in the
 data, so it stands here beside `PROGRAM_CRATE` and `PROGRAM_MANIFEST`.
 */
export const PROGRAM_PACKAGE: string = 'monochromatic-git-policy-cli';

/**
 The package folder whose sources, manifest and allow lists the predicates read.
 */
export const PACKAGE_FOLDER: string = 'package/git-policy/cli';

/**
 The program crate's own manifest, which step 11 keeps as what is left of the program.
 */
export const PROGRAM_MANIFEST: string = `${PACKAGE_FOLDER}/Cargo.toml`;

/**
 The file-loop allow list, which round 3 empties of `file-uses` entries.
 */
export const FILE_RULE_ALLOW_LIST: string = `${PACKAGE_FOLDER}/layout-allow-list/file-rule.txt`;

/**
 The folder, link and file-list allow list, which round 9 empties.
 */
export const FOLDER_RULE_ALLOW_LIST: string = `${PACKAGE_FOLDER}/layout-allow-list/folder-rule.txt`;

/**
 The entry name a file loop is written as in the file-loop allow list, which round 3 deletes the last of.
 */
export const FILE_USES_ENTRY: string = 'file-uses';

/**
 The folder holding the ledger that counts the test waits still given no bound, which round 12 empties.

 The ledger is one file for each source folder of the crate, named after that folder, so a round that pays one folder's
 lines touches no file another such round touches. The folder's own files are read by their lines and never by their
 names: the wait guard reads every file of it.
 */
export const UNBOUNDED_WAIT_LEDGER_FOLDER: string = 'test_waits_not_yet_bounded';

/**
 The guard that reads that ledger, whose presence is what makes an empty ledger a reading rather than a missing file.
 */
export const WAIT_GUARD: string = 'every_test_wait_is_bounded_tests.rs';

/**
 The repository linter's own configuration, which round 2 hands it so the exemptions are the project's.
 */
export const LINT_CONFIGURATION: string = 'monochromatic-lint.config.jsonc';

/**
 The file names an index file carries, which a re-export belongs in and which round 6 leaves alone.
 */
export const INDEX_FILE_NAMES: readonly string[] = [
  'mod.rs',
  'lib.rs',
  'main.rs',
];

//endregion Where the plan's goals are written down

/**
 One predicate, with a refusal of its own read as that round's tool failure rather than as the end of the whole run.

 @param number - the round's number in the plan's order

 @param round - the round's branch name, which the line prints

 @param read - the predicate to ask

 @returns the reading, or a red reading naming what could not be read

 @example
 ```ts
 const reading = await guarded({ number: 9, round: 'split-folder-lists-and-links', read: nine });
 ```
 */
export async function guarded({
  number,
  round,
  read,
}: {
  readonly number: number;
  readonly round: string;
  readonly read: () => Promise<RoundReading> | RoundReading;
},): Promise<RoundReading> {
  try {
    return await read();
  }
  catch (error) {
    /**
     What kind of refusal this was, which tells a thrown Error apart from a value thrown by something else.
     */
    const said = Error.isError(error,)
      ? 'the predicate threw an Error'
      : 'the predicate threw a value that is no Error';
    return {
      number,
      round,
      done: false,
      read: {
        count: 0,
        noun: 'entries',
      },
      reason: 'the predicate could not read the tree',
      toolFailure: said,
    };
  }
}
