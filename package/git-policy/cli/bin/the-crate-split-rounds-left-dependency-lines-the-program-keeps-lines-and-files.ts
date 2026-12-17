/**
 The dependency lines, files and side readings the program keeps.
 */

import { textOutsideItsCommentsAndLiterals, } from './the-crate-split-rounds-left-code-scans.ts';
import { isTheProgram, } from './the-crate-split-rounds-left-library-uses.ts';
import {
  codeAt,
  isNameCode,
} from './the-crate-split-loops-source-characters.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import {
  placementsIn,
  placementTreeOf,
} from './the-crate-split-rounds-left-placements.ts';
import {
  type CrateSources,
  PACKAGE_NAME_PREFIX,
  type ReadingContext,
} from './the-crate-split-rounds-left-reading.ts';
import { sourceRootOf, } from './the-crate-split-rounds-left-sources.ts';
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
export function writesCratePath({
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
export async function filesOfTheTwoSides({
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
export function libraryCratesOf({ lifted, }: {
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
export function tookCratesOf({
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
export function linesToLose({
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
