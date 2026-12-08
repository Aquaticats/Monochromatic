/**
 Round 13 of the crate split, read out of the program crate's own manifest: what step 11 keeps there, and what it loses.

 The step's sentence is that the program crate is what is left, that its `Cargo.toml` keeps the binary, the test target
 and the release profile, and that it "loses the dependencies the libraries took"
 (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order", item 11). The same page's "The program crate" says the
 program "depends on the eight libraries in its `Cargo.toml`", a count older than the owner's answer of
 2026-11-07T11:05:21-05:00 which lifts five, so the line is read as one line per library a file of the program names.

 Read together, the two sentences are the rule the line follows, and
 `the-crate-split-rounds-left-dependency-lines-the-program-keeps.ts` reads it from the tree:

 - the manifest holds a dependency line for every lifted library whose crate a file of the program names;
 - the manifest holds no dependency line for a crate no file of the program names that a lifted library's file names;
 - a crate neither side names is not this line's subject.

 A crate is taken by a library when a file the placing gives that library writes the crate's path
 (`<crate with underscores>::`) where it stands in the library's own package, and no file the program crate still holds
 writes it.

 A dependency list that is empty only because no library exists proves nothing, so the reading also asks that every library
 the plan names stands.
 */
import { join, } from 'node:path';

import {
  type DependencyLineToLose,
  dependencyLinesTheProgramKeeps,
} from './the-crate-split-rounds-left-dependency-lines-the-program-keeps.ts';
import { libraryManifestOf, } from './the-crate-split-rounds-left-library-and-folder-readings.ts';
import { liftedLibrariesReadingOf, } from './the-crate-split-rounds-left-lifted-libraries.ts';
import {
  type CrateSources,
  PROGRAM_MANIFEST,
  type ReadingContext,
  type RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import {
  manifestStands,
  readText,
} from './the-crate-split-rounds-left-sources.ts';

/**
 The sections step 11 keeps in the program's manifest.

 `[[test]]` stands for the one test target the step keeps; today's manifest holds two, and the step's own sentence is
 about the target the binary's tests run in rather than about a count.
 */
const KEPT_SECTIONS: readonly string[] = [
  '[[bin]]',
  '[[test]]',
  '[profile.release]',
];

/**
 One file of the program that writes a library's crate path, said as the line that reads it prints it.

 @param count - how many files of the program write that crate path

 @returns the clause that says how many, in words a reader is not left counting

 @example
 ```ts
 const said = filesOfTheProgramSaying({ count: 1 });
 ```
 */
function filesOfTheProgramSaying({ count, }: {
  readonly count: number;
},): string {
  return count === 1
    ? '1 file of the program names it'
    : `${String(count,)} files of the program name it`;
}

/**
 One dependency line that must go, said as the line that reads it prints it.

 @param toLose - the line, the library whose own crate it names, and the libraries whose files write the crate's path

 @returns the clause that says which line is wrong and which crate carried it away

 @example
 ```ts
 const said = lineToLoseSentenceOf({ toLose });
 ```
 */
function lineToLoseSentenceOf({ toLose, }: {
  readonly toLose: DependencyLineToLose;
},): string {
  if (toLose.namedLibrary !== undefined)
    return `still names ${toLose.crate}, which no file of the program names`;
  return `still names ${toLose.crate}, which ${toLose.tookBy
    .join(', ',)} took: no file the program crate holds names it`;
}

/**
 Round 13, `refactor/git-policy-cli-split-program-leftovers`: step 11, the program crate as what is left.

 @param context - repository root the manifest and the library folders are read from, and the crate's own sources when the
 caller has walked them already

 @returns the reading, done when the manifest keeps every section the step keeps, holds a dependency line for every lifted
 library a file of the program names, holds no line for a crate a library took, and every library stands

 @example
 ```ts
 const reading = await roundThirteen({ root: '/repo' });
 ```
 */
export async function roundThirteen(context: ReadingContext & { readonly sources?: CrateSources },): Promise<RoundReading> {
  /**
   The program's own manifest.
   */
  const manifest = await readText({ path: join(
    context.root,
    PROGRAM_MANIFEST,
  ), },);
  /**
   The decision about the libraries the plan lifts, and the refusal when it holds no list this round can read.
   */
  const decision = await liftedLibrariesReadingOf(context,);
  if (decision.problem !== undefined) {
    return {
      number: 13,
      round: 'split-program-leftovers',
      done: false,
      read: {
        count: 1,
        noun: 'entry',
      },
      reason: `no lift is known, so an empty dependency list proves nothing: ${decision.problem}`,
    };
  }
  /**
   The libraries the plan lifts, in the order it lifts them, which is the decision this round stands on.
   */
  const libraries = decision.lifted;
  /**
   The sections the manifest no longer holds.
   */
  const missing = KEPT_SECTIONS.filter(function absent(section) {
    return !manifest.includes(section,);
  },);
  /**
   Whether each library stands as a package folder of its own, asked together.
   */
  const answered = await Promise.all(libraries.map(async function stands(library) {
    return await manifestStands({ path: libraryManifestOf({
      root: context.root,
      library,
    },), },);
  },),);
  /**
   How many of them stand.
   */
  const standing = {
    count: answered
      .filter(function there(one) {
        return one;
      },)
      .length,
  };
  /**
   The lines the manifest owes the libraries, and the lines it must lose, read from the placing of every file.
   */
  const lines = await dependencyLinesTheProgramKeeps({
    root: context.root,
    lifted: libraries,
    folded: decision.folded,
    ...(context.sources === undefined ? {} : { sources: context.sources, }),
  },);
  return {
    number: 13,
    round: 'split-program-leftovers',
    done: (missing.length === 0)
      && (lines.owed
        .length
        === 0)
      && (lines.toLose
        .length
        === 0)
      && (libraries.length > 0)
      && (standing.count === libraries.length),
    read: {
      count: 1 + libraries.length,
      noun: 'entries',
    },
    reason: missing.length > 0
      ? `${PROGRAM_MANIFEST} no longer holds ${missing.join(', ',)}`
      : lines.owed
        .length
        > 0
        ? lines.owed
          .map(function owed(one) {
            return `${PROGRAM_MANIFEST} holds no line for ${one.crate}, which ${
            filesOfTheProgramSaying({ count: one.files
              .length, },)
          }`;
          },)
          .join('; ',)
        : lines.toLose
          .length
          > 0
          ? `${PROGRAM_MANIFEST} ${lines.toLose
            .map(function wrong(one) {
            return lineToLoseSentenceOf({ toLose: one, },);
          },)
            .join('; ',)}`
          : standing.count < libraries.length
            ? `only ${String(standing.count,)} of ${String(libraries.length,)} libraries stand, so a manifest with no `
              + 'line for a crate a library took proves nothing'
            : `${PROGRAM_MANIFEST} keeps its binary, its test target and its release profile, holds a line for every `
              + `library one of the ${String(lines.programFiles,)} files the placing gives the program names, and holds `
              + `no line for a crate one of the ${String(lines.libraryFiles,)} files the lifted packages hold names`,
  };
}
