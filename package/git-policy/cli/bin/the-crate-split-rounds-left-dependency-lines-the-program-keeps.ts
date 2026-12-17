/**
 Which dependency lines of the program's manifest step 11 keeps, and which it loses, read from the tree.

 The plan's sentence for the last round of the split is
 "The program crate is what is left; its `Cargo.toml` keeps `[[bin]]`, the one `[[test]]` target for the built program, the
 binstall metadata and the release profile, and loses the dependencies the libraries took"
 (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order", item 11).
 The same page's "The program crate" says the program "depends on the eight libraries in its `Cargo.toml`",
 a count older than the owner's answer of 2026-11-07T11:05:21-05:00 which lifts five
 (same page, "Which libraries are lifted"),
 so that sentence is read as "a line for each library a file of the program names",
 and the libraries are read from `package/git-policy/cli/layout-placement/the-libraries-the-split-lifts.json`
 and never from a count written here.

 Read together, the two sentences are one rule:

 - the manifest holds a dependency line for every lifted library whose crate a file of the program names;
 - the manifest holds no dependency line for a crate no file of the program names that a lifted library's file names;
 - a crate neither side names is not this reading's subject.

 A crate is taken by a library when a file the placing gives that library writes the crate's path
 (`<crate with underscores>::`) where it stands in the library's own package, and no file the program crate still holds
 writes it. The second half is what keeps a line the crate still needs: a dependency line removed while a file inside the
 crate writes that crate's path leaves a program that cannot build, and until the move carries a library's files out of the
 crate those files are the crate's own.

 A crate's path is read from a file's code, which is its text with its comments and its literals blanked
 (`textOutsideItsCommentsAndLiterals`, `the-crate-split-rounds-left-code-scans.ts`): a comment names no crate, so a mention
 inside one neither keeps a line a library took nor asks for a line no file uses. Rounds 1, 5, 6 and 8 read the same
 helper, and so does round 11's reading of the paths a lifted package's files write.

 The path counts only where the crate's name begins a word, which `writesCratePath` answers for all four searches: a
 search for any occurrence of `bytes::` also finds it inside `path_bytes::`, `hyper_rustls::` and
 `policy_forbidden_strings::`, and a file whose only mention of a crate stands inside another name uses no such crate.
 A module of the program named like a crate does not hide the crate: `crate::bytes::` writes the path after two colons,
 which are no name character, and no file of this tree writes one today.

 A file's crate is read from the placing (`placementsIn` over the plan's own data
 `doc/planning/cli-git-source-layout-groups.json`) and never from where the file stands, so a file the move has placed in a
 library counts as that library's. The crate names that fold into the program are the program's, as `isTheProgram` reads
 them, so their files count as files of the program and no folded name is ever a library that took something.

 What reading the code does not see is stated here rather than read. A crate named only in a string literal, in an
 attribute's string (`#[serde(with = "sysinfo::m")]`), in a doc test (`/// use sysinfo::System;`) or in a raw string
 (`r#"sysinfo::System"#`) is no use of that crate, so a library whose only mention of a crate stands in one of those is
 not read as having taken it, and a program file that needs a crate only through one of those has its line named as one
 to lose; and a crate reached only through an alias (`use sysinfo as sys;`) is not found in the alias's name. The tree
 holds no alias line for a manifest crate and no path of one written after two colons, and every crate a mention outside
 the code names is named in code by another file, so no line of this tree is kept, demanded or lost by such a mention, and
 the reading states those shapes and holds no code for them.

 The library files are read where a lift leaves them, in each library's own package, by the reading round 5 added
 (`the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts`); the program crate's own walk stays the crate's walk.
 */
import { join, } from 'node:path';

import { textOutsideItsCommentsAndLiterals, } from './the-crate-split-rounds-left-code-scans.ts';

import { linesOf, } from './the-crate-split-rounds-left-lines.ts';
import {
  dependencyLinesIn,
  dependencyOn,
} from './the-crate-split-rounds-left-manifest-dependency-lines.ts';

import {
  type CrateSources,
  PACKAGE_NAME_PREFIX,
  PROGRAM_MANIFEST,
  type ReadingContext,
} from './the-crate-split-rounds-left-reading.ts';
import {
  readCrateSources,
  readText,
} from './the-crate-split-rounds-left-sources.ts';

import {
  type DependencyLinesReading,
  writtenCratePathOfALibrary,
  writesCratePath,
  filesOfTheTwoSides,
  libraryCratesOf,
  tookCratesOf,
  linesToLose,
} from './the-crate-split-rounds-left-dependency-lines-the-program-keeps-lines-and-files.ts';

export {
  type DependencyLineOwed,
  type DependencyLineToLose,
  type DependencyLinesReading,
  writtenCratePathOf,
  writtenCratePathOfALibrary,
} from './the-crate-split-rounds-left-dependency-lines-the-program-keeps-lines-and-files.ts';

/**
 Read what the program's manifest owes the libraries, and which of its dependency lines the libraries took away.

 A crate is taken by a library when a file of that library's own package writes the crate's path and no file the program
 crate still holds writes it. A lifted library's own crate is read the other way round: the manifest holds its line exactly
 when a file of the program writes that crate's path, because a program that names a library's crate and holds no line for
 it cannot build, and a line for a library the program names nowhere is a dependency nothing uses.

 @param root - repository root the manifest, the plan's data and the packages are read from

 @param lifted - the libraries the plan lifts, in the order it lifts them, as the caller read them

 @param folded - the crate names whose files fold into the program, as the caller read them

 @param sources - the program crate's sources, read once for every predicate, and taken here when the caller hands none

 @returns the counts of both sides, the lines the manifest owes, and the lines it must lose

 @throws Error when the manifest, the plan's data or a package folder cannot be read

 @example
 ```ts
 const read = await dependencyLinesTheProgramKeeps({ root: '/repo', lifted, folded, sources });
 ```
 */
export async function dependencyLinesTheProgramKeeps({
  root,
  lifted,
  folded,
  sources,
}: ReadingContext & {
  readonly lifted: readonly string[];
  readonly folded: readonly string[];
  readonly sources?: CrateSources;
},): Promise<DependencyLinesReading> {
  /**
   The program crate's own sources, taken here when the caller hands none.
   */
  const crate = sources ?? await readCrateSources({ root, },);
  /**
   The files the placing gives the program, and every file each lifted library's package holds.
   */
  const sides = await filesOfTheTwoSides({
    root,
    sources: crate,
    folded,
  },);
  /**
   The program's manifest, read once for both questions asked of it.
   */
  const manifest = await readText({ path: join(
    root,
    PROGRAM_MANIFEST,
  ), },);
  /**
   Every dependency line of the manifest, wherever its tables stand.
   */
  const lines = dependencyLinesIn({ text: manifest, },);
  /**
   The crate name of each lifted library.
   */
  const libraryCrates = libraryCratesOf({ lifted, },);
  /**
   The code of every file the program crate still holds, which is what keeps a line a file inside the crate still needs.
   */
  const held = crate.sources
    .map(function codeOf(file) {
      return textOutsideItsCommentsAndLiterals({
        text: crate.texts
          .get(file,)
          ?? '',
      },);
    },);
  /**
   Which lifted library's files write each crate's path.
   */
  const took = tookCratesOf({
    lines,
    libraries: sides.libraries,
    libraryCrates,
  },);
  /**
   The lines the manifest owes: one per library whose crate a file of the program writes and whose line it does not hold.
   */
  const owed = lifted.flatMap(function owedFor(library) {
    /**
     The crate path a file of the program writes to name this library.
     */
    const path = writtenCratePathOfALibrary({ library, },);
    /**
     The files of the program that write it.
     */
    const named = sides.program
      .filter(function names(file) {
        return writesCratePath({
          code: file.code,
          path,
        },);
      },);
    if (named.length === 0)
      return [];
    /**
     Whether the manifest holds this library's line, asked by the reader rounds 10 and 11 ask the same question with.
     */
    const holdsTheLine = linesOf({ text: manifest, },)
      .some(function dependsOn(line) {
        return dependencyOn({
          line,
          libraries: [library,],
        },)
          .library
          === library;
      },);
    return holdsTheLine
      ? []
      : [
        {
          library,
          crate: `${PACKAGE_NAME_PREFIX}${library}`,
          files: named.map(function each(file) {
            return file.under;
          },),
        },
      ];
  },);
  return {
    programFiles: sides.program
      .length,
    libraryFiles: sides.libraries
      .length,
    owed,
    toLose: linesToLose({
      lines,
      program: sides.program,
      held,
      libraryCrates,
      took,
    },),
  };
}

//endregion What the program's manifest owes, and what it must lose
