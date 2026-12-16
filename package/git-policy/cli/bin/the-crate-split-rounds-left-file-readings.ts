/**
 Rounds 3, 9 and 10 of the crate split, read out of the tree's own record files: the file-loop allow list round 3 empties
 with a list of the rule for each lifted package, the folder-rule allow list round 9 empties with a list of the rule for
 each lifted package, and the test-folders library's own lift beside the list of libraries the plan lifts.

 A library that leaves the program crate takes the findings it tolerated with it, and each lift writes its package's own
 two layout allow lists beside its crate. So rounds 3 and 9 read the program's list and the list of every standing lifted
 package, and a finding that drops out of the program's list because its file left the crate is still counted
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the
 crate").
 */
import { join, } from 'node:path';

import {
  type StandingLiftedPackage,
  standingLiftedPackagesOf,
} from './the-crate-split-rounds-left-allow-lists-of-the-lifted-packages.ts';
import {
  entryLines,
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import {
  FILE_RULE_ALLOW_LIST,
  FILE_USES_ENTRY,
  FOLDER_RULE_ALLOW_LIST,
  type CrateSources,
  type ReadingContext,
  type RoundReading,
  TEST_FOLDERS_LIBRARY,
  UNREAD_LIFT,
} from './the-crate-split-rounds-left-reading.ts';
import { liftedLibrariesReadingOf, } from './the-crate-split-rounds-left-lifted-libraries.ts';
import {
  liftedLibraryReadingsOf,
} from './the-crate-split-rounds-left-whether-a-library-has-left.ts';
import { oneLibrarySentenceOf, } from './the-crate-split-rounds-left-the-sentence-a-librarys-line-prints.ts';
import {
  exists,
  readText,
} from './the-crate-split-rounds-left-sources.ts';

/**
 What round 3's line says it did not read, which every run ends with: the same two lists hold `index-item` entries, a
 different finding of the same rule, which no step of the plan names
 (`doc/planning/cli-git-source-layout-target-tree.md`, the rescan's list of what the two allow lists tolerate, and
 "whether its code leaves the index is a change of its own").
 */
export const UNREAD_LOOP_BREAKS: string = 'it does not read the index-item entries of the same lists, which no step of '
  + 'the plan names';

/**
 What round 9's line says it did not read, which every run ends with: the folders' file lists, the `uses/` links and the
 group summaries are read by the folder rule, which reports each missing one as a finding the allow lists tolerate, and
 this line reads the lists.
 */
export const UNREAD_FOLDER_LISTS: string = 'it reads the allow lists and not the folders\' file lists, the uses/ links '
  + 'and the group summaries themselves, which the folder rule reports';

//region The list one layout rule owes for each lifted package

/**
 One lifted package's list of one of the two layout rules, as a round reads it: its entries, and nothing when the package
 stands and owes a list that is not there.

 A list that does not stand is the round's own finding and never a thrown error, because a round that threw would report
 a lift that wrote no list as a tool that failed.
 */
type PackageListReading = {
  /**
   The library whose list it is, which the line names.
   */
  readonly library: string;
  /**
   The list's path, as a reader opens it from the top of the repository.
   */
  readonly list: string;
  /**
   The list's entries, absent when no file stands at that path.
   */
  readonly entries?: readonly string[];
};

/**
 What one rule's lists answer: the lists of the packages that stand, and why no lifted package is known when the plan's
 list cannot be used.
 */
type PackageListsReading = {
  /**
   One list per standing package, in the order the plan lifts the packages.
   */
  readonly lists: readonly PackageListReading[];
  /**
   Why no lifted package is known, which is the plan's own refusal, absent when the plan's list was read.
   */
  readonly problem?: string;
};

/**
 Read the list one layout rule owes for each lifted package whose manifest stands.

 @param root - repository root the packages are read from

 @param listOf - which of a standing package's two lists this rule reads

 @returns each standing package's list in the order the plan lifts the packages, and the refusal when the plan's list
 cannot be used

 @example
 ```ts
 const lists = await packageListsOf({ root: '/repo', listOf: fileRuleListOf });
 ```
 */
async function packageListsOf({
  root,
  listOf,
}: ReadingContext & {
  readonly listOf: (one: StandingLiftedPackage,) => string;
},): Promise<PackageListsReading> {
  /**
   The packages the plan lifts whose manifest stands, which is every package this rule owes a list for, and why no
   package is known when the plan's list cannot be used.
   */
  const {
    packages,
    problem,
  } = await standingLiftedPackagesOf({ root, },);
  /**
   One reading per package, of the list this rule owes for it.
   */
  const lists = await Promise.all(packages.map(async function readingOf(one) {
    /**
     The absolute path of the list this rule owes for the package.
     */
    const path = listOf(one,);
    /**
     The same path as the line names it.
     */
    const list = nameInTree({
      root,
      path,
    },);
    if (!await exists({ path, },))
      return {
        library: one.library,
        list,
      };
    return {
      library: one.library,
      list,
      entries: entryLines({
        text: await readText({ path, },),
      },),
    };
  },),);
  return problem === undefined ? { lists, } : {
    lists,
    problem,
  };
}

/**
 The lists of a rule that stand and were read, whose entries are what the round counts.

 @param lists - every list the rule owes for a standing package

 @returns the ones a file stands at

 @example
 ```ts
 const read = listsThatStand({ lists });
 ```
 */
function listsThatStand({ lists, }: { readonly lists: readonly PackageListReading[] },): readonly PackageListReading[] {
  return lists.filter(function stands(one) {
    return one.entries !== undefined;
  },);
}

/**
 The packages that stand and owe a list of the rule that is not there.

 @param lists - every list the rule owes for a standing package

 @returns the packages whose list could not be read

 @example
 ```ts
 const missing = listsThatAreMissing({ lists });
 ```
 */
function listsThatAreMissing({
  lists,
}: {
  readonly lists: readonly PackageListReading[];
},): readonly PackageListReading[] {
  return lists.filter(function isMissing(one) {
    return one.entries === undefined;
  },);
}

/**
 Every entry the lists of one rule hold together, with a list that does not stand read as none.

 @param lists - the lists that stand and were read

 @returns their entries, one list after another in the order the plan lifts the packages

 @example
 ```ts
 const entries = entriesOfTheLists({ lists });
 ```
 */
function entriesOfTheLists({ lists, }: { readonly lists: readonly PackageListReading[] },): readonly string[] {
  return lists.flatMap(function entriesOf(one) {
    return one.entries ?? [];
  },);
}

/**
 The clause naming each standing package that owes a list of the rule and has none, with the path it was owed at.

 @param missing - the packages whose list could not be read

 @param rule - the list's name in the words of the rule it belongs to

 @returns one clause per package, joined into the line's sentence

 @example
 ```ts
 const said = missingListsSaid({ missing, rule: 'file-loop allow list' });
 ```
 */
function missingListsSaid({
  missing,
  rule,
}: {
  readonly missing: readonly PackageListReading[];
  readonly rule: string;
},): string {
  return missing.map(function said(one) {
    return `no ${rule} stands for ${one.library} at ${one.list}`;
  },)
    .join('; ',);
}

/**
 The entries of one file-loop allow list that record a file loop, which is the only entry round 3 counts.

 @param entries - the list's entries

 @returns the entries that begin with the file-loop entry's name

 @example
 ```ts
 const loops = fileLoopsOf({ entries });
 ```
 */
function fileLoopsOf({ entries, }: { readonly entries: readonly string[] },): readonly string[] {
  return entries.filter(function isFileLoop(entry) {
    return entry.startsWith(`${FILE_USES_ENTRY} `,);
  },);
}

/**
 The file-loop allow list of one standing package.

 @param one - the package

 @returns the absolute path of its file-loop allow list

 @example
 ```ts
 const list = fileRuleListOf({ library: 'safe-file-saving', fileRuleAllowList: '/repo/a', folderRuleAllowList: '/repo/b' });
 ```
 */
function fileRuleListOf(one: StandingLiftedPackage,): string {
  return one.fileRuleAllowList;
}

/**
 The folder-rule allow list of one standing package.

 @param one - the package

 @returns the absolute path of its folder-rule allow list

 @example
 ```ts
 const list = folderRuleListOf({ library: 'safe-file-saving', fileRuleAllowList: '/repo/a', folderRuleAllowList: '/repo/b' });
 ```
 */
function folderRuleListOf(one: StandingLiftedPackage,): string {
  return one.folderRuleAllowList;
}

//endregion The list one layout rule owes for each lifted package

/**
 Round 3, `refactor/git-policy-cli-split-loop-breaks`: step 3's file loops.

 A tolerated file loop is one entry of a file-loop allow list, and the record of 2026-12-07 reads this round done for files
 from exactly that: no list of the rule holds a `file-uses` entry. The `index-item` entries of the same lists are a
 different finding of the same rule, which no step of the plan names.

 The lists read are the program's own and the one each lifted package whose manifest stands owes beside its crate. A lift
 takes the files a finding is about out of the program crate, and its package writes a list of its own, so a count of the
 program's list alone would fall by every finding a lift carried away rather than by a round that worked it off
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the
 crate").

 The lists are read, not inspected: a list that holds no entry at all reads done with its count of 0, because the round's
 work is the removal of the last `file-uses` entry and the round that removes it deletes the line it stood on. A list a
 standing package owes and does not have is a finding of this line, named with the package and the path, and the line
 reads not done. A plan's list that cannot be used is the same: the line says so and is not done, because it cannot learn
 which packages to read and so has not read them. A file that cannot be read is a different answer, and the command reads
 it as this predicate's own refusal.

 @param root - repository root the allow lists are read from

 @returns the reading, done when every list was read and holds no file-loop entry

 @example
 ```ts
 const reading = await roundThree({ root: '/repo' });
 ```
 */
export async function roundThree({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The program's own allow list's entries.
   */
  const entries = entryLines({
    text: await readText({ path: join(
      root,
      FILE_RULE_ALLOW_LIST,
    ), },),
  },);
  /**
   The entries of the program's list that record a file loop.
   */
  const loops = fileLoopsOf({ entries, },);
  /**
   The file-loop lists the lifted packages owe, read beside the program's one, and why no lifted package is known when the
   plan's list cannot be used.
   */
  const packageLists = await packageListsOf({
    root,
    listOf: fileRuleListOf,
  },);
  /**
   The package lists that stand and were read.
   */
  const read = listsThatStand({ lists: packageLists.lists, },);
  /**
   The packages whose list the rule owes and no file stands at.
   */
  const missing = listsThatAreMissing({ lists: packageLists.lists, },);
  /**
   Every entry the read package lists hold.
   */
  const packageEntries = entriesOfTheLists({ lists: read, },);
  /**
   The file loops the read package lists tolerate, each with the library whose list holds it.
   */
  const packageLoops = read.flatMap(function loopsOf(one) {
    return fileLoopsOf({ entries: one.entries ?? [], },)
      .map(function named(entry) {
        return `${one.library}: ${entry}`;
      },);
  },);
  /**
   Every file loop the lists read tolerate, the program's and the packages'.
   */
  const everyLoop = loops.length + packageLoops.length;
  /**
   The line's one sentence, clause by clause: the program's list, the package lists that were read, and the package whose
   list is not there.
   */
  const said: string[] = [
    loops.length > 0
      ? `${String(loops.length,)} file loops are still tolerated in ${FILE_RULE_ALLOW_LIST}, of its ${
        String(entries.length,)
      } entries`
      : `${FILE_RULE_ALLOW_LIST} was read and holds ${String(entries.length,)} entries, none of them a file loop`,
  ];
  if (read.length > 0) {
    said.push(`the file-loop allow lists of ${String(read.length,)} lifted packages were read too: ${
      read.map(function pathOf(one) {
        return one.list;
      },)
        .join(', ',)
    }, holding ${String(packageEntries.length,)} entries, ${
      packageLoops.length === 0
        ? 'none of them a file loop'
        : `${String(packageLoops.length,)} of them file loops: ${firstFew(packageLoops,)}`
    }`);
  }
  if (missing.length > 0)
    said.push(missingListsSaid({
      missing,
      rule: 'file-loop allow list',
    },),);
  if (packageLists.problem !== undefined)
    said.push(`no lift is known: ${packageLists.problem}`);
  return {
    number: 3,
    round: 'split-loop-breaks',
    done: (everyLoop === 0)
      && (missing.length === 0)
      && (packageLists.problem === undefined),
    read: {
      count: 1 + read.length,
      noun: 'file',
    },
    reason: `${said.join('; ',)}; ${UNREAD_LOOP_BREAKS}`,
  };
}

/**
 Round 9, `refactor/git-policy-cli-split-folder-lists-and-links`: the rest of step 8.

 The plan's own measure is the folder rule's allow lists: done is no entry left in the program's list or in the list of
 any lifted package whose manifest stands. A lift writes its package's own list beside its crate, and a finding that left
 the program's list with the file it is about has not been worked off
 (`doc/planning/cli-git-source-layout-target-tree.md`, "What the split's command reads once a library has left the
 crate").

 A list a standing package owes and does not have is a finding of this line, named with the package and the path, and the
 line reads not done; a plan's list that cannot be used keeps it not done in the same way.

 @param root - repository root the allow lists are read from

 @returns the reading

 @example
 ```ts
 const reading = await roundNine({ root: '/repo' });
 ```
 */
export async function roundNine({ root, }: ReadingContext,): Promise<RoundReading> {
  /**
   The program's own allow list's entries.
   */
  const entries = entryLines({
    text: await readText({ path: join(
      root,
      FOLDER_RULE_ALLOW_LIST,
    ), },),
  },);
  /**
   The folder-rule lists the lifted packages owe, read beside the program's one, and why no lifted package is known when
   the plan's list cannot be used.
   */
  const packageLists = await packageListsOf({
    root,
    listOf: folderRuleListOf,
  },);
  /**
   The package lists that stand and were read.
   */
  const read = listsThatStand({ lists: packageLists.lists, },);
  /**
   The packages whose list the rule owes and no file stands at.
   */
  const missing = listsThatAreMissing({ lists: packageLists.lists, },);
  /**
   Every entry the read package lists hold, each of which this rule counts as one finding.
   */
  const packageEntries = entriesOfTheLists({ lists: read, },);
  /**
   Every finding the lists read tolerate, the program's and the packages'.
   */
  const everyFinding = entries.length + packageEntries.length;
  /**
   The line's one sentence, clause by clause: the program's list, the package lists that were read, and the package whose
   list is not there.
   */
  const said: string[] = [
    entries.length === 0
      ? `no line is left in ${FOLDER_RULE_ALLOW_LIST}`
      : `${String(entries.length,)} findings are still tolerated in ${FOLDER_RULE_ALLOW_LIST}`,
  ];
  if (read.length > 0) {
    said.push(`the folder-rule allow lists of ${String(read.length,)} lifted packages were read too: ${
      read.map(function pathOf(one) {
        return one.list;
      },)
        .join(', ',)
    }, holding ${String(packageEntries.length,)} findings`);
  }
  if (missing.length > 0)
    said.push(missingListsSaid({
      missing,
      rule: 'folder-rule allow list',
    },),);
  if (packageLists.problem !== undefined)
    said.push(`no lift is known: ${packageLists.problem}`);
  return {
    number: 9,
    round: 'split-folder-lists-and-links',
    done: (everyFinding === 0)
      && (missing.length === 0)
      && (packageLists.problem === undefined),
    read: {
      count: 1 + read.length,
      noun: 'file',
    },
    reason: `${said.join('; ',)}; ${UNREAD_FOLDER_LISTS}`,
  };
}

/**
 Round 10, `refactor/git-policy-cli-split-test-folders-library`: step 9's `disposable-test-folders`.

 The library has left the program crate when four things hold, which
 `the-crate-split-rounds-left-whether-a-library-has-left.ts` reads together: a manifest stands at
 `package/<job>/core-rust/Cargo.toml` and declares a package, the package holds source of its own, no file the placing
 gives the library still stands under the program crate's `src` folder, and the program's manifest names the library
 wherever a file of the program names its crate. A manifest alone is what a round can write before the files move, so a
 manifest in a folder no lift names is no proof that the move's own library stands either.

 This round is one of the rounds that read the list of lifted libraries
 (`layout-placement/the-libraries-the-split-lifts.json`), so a list that cannot be read keeps it not done beside the
 library's own reading.

 @param root - repository root the package folder and the decision are read from

 @param sources - the program crate's sources, read once for every predicate

 @returns the reading, done when the library has left the program crate and the list of lifted libraries was read

 @example
 ```ts
 const reading = await roundTen({ root: '/repo', sources });
 ```
 */
export async function roundTen({
  root,
  sources,
}: ReadingContext & {
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   The plan's own list of the libraries it lifts, and why it holds none when it does not.
   */
  const lists = await liftedLibrariesReadingOf({ root, },);
  /**
   The library's lift, as the four facts of the tree answer it.
   */
  const [reading,] = await liftedLibraryReadingsOf({
    root,
    sources,
    libraries: [TEST_FOLDERS_LIBRARY,],
  },);
  if (reading === undefined)
    throw new Error(`no reading of ${TEST_FOLDERS_LIBRARY} was taken`,);
  /**
   What the line says about the library's lift, which stands or does not.
   */
  const said = oneLibrarySentenceOf({ reading, },);
  return {
    number: 10,
    round: 'split-test-folders-library',
    done: reading.lifted && (lists.problem === undefined),
    read: {
      count: 1,
      noun: 'entry',
    },
    reason: `${lists.problem === undefined ? said : `${said}, and no lift is known: ${lists.problem}`}; ${UNREAD_LIFT}`,
  };
}
