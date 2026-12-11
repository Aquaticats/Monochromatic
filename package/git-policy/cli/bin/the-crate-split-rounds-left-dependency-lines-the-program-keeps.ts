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
import { isTheProgram, } from './the-crate-split-rounds-left-library-uses.ts';
import {
  codeAt,
  isNameCode,
} from './the-crate-split-loops-source-characters.ts';
import {
  linesOf,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import {
  dependencyLinesIn,
  dependencyOn,
} from './the-crate-split-rounds-left-manifest-dependency-lines.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import {
  placementsIn,
  placementTreeOf,
} from './the-crate-split-rounds-left-placements.ts';
import {
  type CrateSources,
  PACKAGE_NAME_PREFIX,
  PROGRAM_MANIFEST,
  type ReadingContext,
} from './the-crate-split-rounds-left-reading.ts';
import {
  readCrateSources,
  readText,
  sourceRootOf,
} from './the-crate-split-rounds-left-sources.ts';
import {
  liftedLibraryFilesOf,
  readLiftedLibrarySources,
} from './the-crate-split-rounds-left-sources-of-the-lifted-libraries.ts';

//region The crate path a Rust file writes

/**
 The path a Rust file writes one crate by: the crate's name with every hyphen spelled as an underscore, and a `::` after it.

 `cratePathOf` in `the-crate-split-rounds-left-whether-a-library-has-left.ts` answers the same text for one library's
 crate; this one takes any crate a manifest's dependency line names, which the plan's decision names no library as.

 @param crate - the crate's name, as a manifest or the plan's data spells it

 @returns the text a Rust file writes to name that crate's path

 @example
 ```ts
 const written = writtenCratePathOf({ crate: 'serde_json' });
 ```
 */
export function writtenCratePathOf({ crate, }: {
  readonly crate: string;
},): string {
  return `${crate.split('-',)
    .join('_',)}::`;
}

/**
 The path a Rust file writes a lifted library's crate by, which is its package name with underscores.

 @param library - the library's job name, which the plan gives its package folder

 @returns the text a file writes to name that library's crate

 @example
 ```ts
 const written = writtenCratePathOfALibrary({ library: 'parallel-work-within-a-budget' });
 ```
 */
export function writtenCratePathOfALibrary({ library, }: {
  readonly library: string;
},): string {
  return writtenCratePathOf({ crate: `${PACKAGE_NAME_PREFIX}${library}`, },);
}

/**
 Whether one file's code names a crate by its path, where the crate's name begins a word.

 The path is the crate's name with hyphens spelled as underscores and `::` after it, and a search that takes any
 occurrence of that text also finds it inside a longer name: `path_bytes::` holds `bytes::`, `hyper_rustls::` holds
 `rustls::`, and `policy_forbidden_strings::` holds `forbidden_strings::`. A file whose only mention of a crate stands
 inside another name uses no such crate, so the path counts only where the character before the crate's name is no name
 character, or where the code begins there.

 A module of the program named like a crate does not hide the crate: `crate::bytes::` writes the path after two colons,
 which are no name character, so the path counts. No file of this tree writes one today.

 Every search for a crate's path in this reading asks this function, so the rule stands in one place.

 @param code - one file's code, with its comments and its literals blanked

 @param path - the crate path a file writes, as `writtenCratePathOf` answers it

 @returns true when the code names the crate, with no name character before the crate's name

 @example
 ```ts
 const names = writesCratePath({ code: 'let b = bytes::Bytes::new();', path: 'bytes::' });
 ```
 */
function writesCratePath({
  code,
  path,
}: {
  readonly code: string;
  readonly path: string;
},): boolean {
  for (
    let at = code.indexOf(path,); at >= 0;
    at = code.indexOf(
      path,
      at + path.length,
    )
  ) {
    if (at === 0)
      return true;
    if (!isNameCode(codeAt({
      text: code,
      at: at - 1,
    },),))
      return true;
  }
  return false;
}

//endregion The crate path a Rust file writes

//region What the program's manifest owes, and what it must lose

/**
 A dependency line the program's manifest owes a library, and does not hold.
 */
export type DependencyLineOwed = {
  /**
   The library whose crate a file of the program writes.
   */
  readonly library: string;
  /**
   The crate name the manifest would write the line under, `monochromatic-<job>`.
   */
  readonly crate: string;
  /**
   The files of the program that write the library's crate path, by their path under the crate's `src` folder, in the
   order the walk found them.
   */
  readonly files: readonly string[];
};

/**
 A dependency line the program's manifest holds, and must lose.
 */
export type DependencyLineToLose = {
  /**
   The crate name the line is written under.
   */
  readonly crate: string;
  /**
   The line's own text, with its leading indentation taken off.
   */
  readonly line: string;
  /**
   The lifted library whose own crate the line names, and nothing when the line names a crate of another kind.
   */
  readonly namedLibrary?: string;
  /**
   The lifted libraries whose files write the crate's path, in the order the plan lifts them.
   */
  readonly tookBy: readonly string[];
};

/**
 What the program's manifest owes, what it must lose, and the counts that show the reading reached both sides.
 */
export type DependencyLinesReading = {
  /**
   How many files the placing gives the program.
   */
  readonly programFiles: number;
  /**
   How many files the lifted libraries' packages hold, which is none while no library has left the crate.
   */
  readonly libraryFiles: number;
  /**
   One entry per lifted library whose crate a file of the program writes and whose line the manifest does not hold.
   */
  readonly owed: readonly DependencyLineOwed[];
  /**
   One entry per dependency line of the manifest that must go: the line of a lifted library no file of the program names,
   and the line of a crate a lifted library took.
   */
  readonly toLose: readonly DependencyLineToLose[];
};

/**
 One file of one side of the split, with its code.
 */
type SideFile = {
  /**
   The file's absolute path.
   */
  readonly file: string;
  /**
   The file's code: its text with its comments and its literals blanked, which is what a crate's path is read from.
   */
  readonly code: string;
};

/**
 One file of the program, with its path under the crate's `src` folder, which a line prints.
 */
type ProgramFile = SideFile & {
  /**
   The file's path under the program crate's `src` folder.
   */
  readonly under: string;
};

/**
 The files the placing gives the program, and every file each lifted library's package holds.

 The placing reads each file's crate from the plan's data, so a file the move has placed in a library is the library's even
 while it still stands under the program crate's `src` folder; the crate names that fold into the program are the
 program's.

 @param root - repository root the plan's data and the packages are read from

 @param sources - the program crate's own sources

 @param folded - the crate names whose files fold into the program

 @returns the files of the program, and every lifted library's files, each with the library whose package it stands in

 @throws Error when the plan's data cannot be read, or the placing cannot say which file a key names

 @example
 ```ts
 const sides = await filesOfTheTwoSides({ root: '/repo', sources, folded: [] });
 ```
 */
async function filesOfTheTwoSides({
  root,
  sources,
  folded,
}: ReadingContext & {
  readonly sources: CrateSources;
  readonly folded: readonly string[];
},): Promise<{
  readonly program: readonly ProgramFile[];
  readonly libraries: readonly (SideFile & { readonly library: string })[];
}> {
  /**
   The folder the program crate's sources sit in.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   The plan's data, whose rows say which crate the placing gives each file.
   */
  const data = await placementDataOf({ root, },);
  /**
   The placing of one file of the crate, over the tree's own facts.
   */
  const placements = placementsIn({
    data,
    tree: placementTreeOf({
      sources,
      sourceRoot,
    },),
  },);
  /**
   The files of the program found so far.
   */
  const program: ProgramFile[] = [];
  for (const file of sources.sources) {
    /**
     This file's path under the crate's `src` folder.
     */
    const under = nameInTree({
      root: sourceRoot,
      path: file,
    },);
    /**
     Where the plan puts this file, and nothing when none of the placing's rules places it.
     */
    const { row, } = placements.rowOf(under,);
    if (row === undefined)
      continue;
    if (!isTheProgram({
      crate: row.crate,
      folded,
    },))
      continue;
    program.push({
      file,
      under,
      code: textOutsideItsCommentsAndLiterals({
        text: sources.texts
          .get(file,)
          ?? '',
      },),
    },);
  }
  return {
    program,
    libraries: liftedLibraryFilesOf({ libraries: await readLiftedLibrarySources({ root, },), },)
      .map(function coded(file) {
        return {
          file: file.file,
          library: file.library,
          code: textOutsideItsCommentsAndLiterals({ text: file.text, },),
        };
      },),
  };
}

/**
 The crate name each lifted library is depended on by, with the library it belongs to.

 @param lifted - the libraries the plan lifts, in the order it lifts them

 @returns the crate name of each library, by the name

 @example
 ```ts
 const crates = libraryCratesOf({ lifted: ['safe-file-saving'] });
 ```
 */
function libraryCratesOf({ lifted, }: {
  readonly lifted: readonly string[];
},): ReadonlyMap<string, string> {
  return new Map(lifted.map(function crateOf(library) {
    return [
      `${PACKAGE_NAME_PREFIX}${library}`,
      library,
    ] as const;
  },),);
}

/**
 Which lifted library's files write each crate's path, by the crate name.

 A lifted library's own crate name is read by `linesToLose` from the files of the program instead, so a library's file that
 writes another library's crate is what this counts.

 @param lines - every dependency line of the manifest, with the crate it is written under

 @param libraries - every file of every lifted library's package

 @param libraryCrates - the crate name of each lifted library

 @returns the lifted libraries that write each crate's path, in the order the plan lifts them, and no entry for a crate no
 library writes

 @example
 ```ts
 const took = tookCratesOf({ lines, libraries, libraryCrates });
 ```
 */
function tookCratesOf({
  lines,
  libraries,
  libraryCrates,
}: {
  readonly lines: readonly { readonly crate: string }[];
  readonly libraries: readonly (SideFile & { readonly library: string })[];
  readonly libraryCrates: ReadonlyMap<string, string>;
},): ReadonlyMap<string, readonly string[]> {
  /**
   The libraries that write each crate's path so far.
   */
  const took = new Map<string, string[]>();
  for (const one of lines) {
    if (libraryCrates.has(one.crate,))
      continue;
    /**
     The crate path this line's crate is written by.
     */
    const path = writtenCratePathOf({ crate: one.crate, },);
    for (const file of libraries) {
      if (!writesCratePath({
        code: file.code,
        path,
      },))
        continue;
      /**
       The libraries that took this crate so far.
       */
      const by = took.get(one.crate,)
        ?? [];
      if (!by.includes(file.library,))
        by.push(file.library,);
      took.set(
        one.crate,
        by,
      );
    }
  }
  return took;
}

/**
 The manifest's dependency lines that must go: the line of a lifted library no file of the program names, and the line of a
 crate a lifted library took which no file the program crate still holds writes.

 @param lines - every dependency line of the manifest, with the crate it is written under

 @param program - the files the placing gives the program

 @param held - the text of every file the program crate still holds

 @param libraryCrates - the crate name of each lifted library

 @param took - the lifted libraries that write each crate's path

 @returns the lines that must go, in the order the manifest writes them

 @example
 ```ts
 const toLose = linesToLose({ lines, program, held, libraryCrates, took });
 ```
 */
function linesToLose({
  lines,
  program,
  held,
  libraryCrates,
  took,
}: {
  readonly lines: readonly {
    readonly line: string;
    readonly crate: string
  }[];
  readonly program: readonly ProgramFile[];
  readonly held: readonly string[];
  readonly libraryCrates: ReadonlyMap<string, string>;
  readonly took: ReadonlyMap<string, readonly string[]>;
},): readonly DependencyLineToLose[] {
  /**
   The lines that must go so far.
   */
  const toLose: DependencyLineToLose[] = [];
  for (const one of lines) {
    /**
     The library whose own crate this line names, and nothing when it names a crate of another kind.
     */
    const namedLibrary = libraryCrates.get(one.crate,);
    if (namedLibrary !== undefined) {
      /**
       The crate path a file of the program writes to name that library.
       */
      const path = writtenCratePathOfALibrary({ library: namedLibrary, },);
      if (program.some(function names(file) {
        return writesCratePath({
          code: file.code,
          path,
        },);
      },))
        continue;
      toLose.push({
        crate: one.crate,
        line: one.line,
        namedLibrary,
        tookBy: took.get(one.crate,)
          ?? [],
      },);
      continue;
    }
    /**
     The lifted libraries whose files write this crate's path, and none when no library names it.
     */
    const by = took.get(one.crate,)
      ?? [];
    if (by.length === 0)
      continue;
    /**
     The crate path this line's crate is written by.
     */
    const path = writtenCratePathOf({ crate: one.crate, },);
    if (held.some(function names(code) {
      return writesCratePath({
        code,
        path,
      },);
    },))
      continue;
    toLose.push({
      crate: one.crate,
      line: one.line,
      tookBy: by,
    },);
  }
  return toLose;
}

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
