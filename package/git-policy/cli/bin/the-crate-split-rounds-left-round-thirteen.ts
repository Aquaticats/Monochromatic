/**
 Round 13 of the crate split, read out of the program crate's own manifest: what step 11 keeps there, and what it loses.

 The step's sentence is that the program crate is what is left, that its `Cargo.toml` keeps the binary, the test target
 and the release profile, and that it loses the dependencies the libraries took. A dependency list that is empty only
 because no library exists proves nothing, so the reading also asks that every library the plan names stands.
 */
import { join, } from 'node:path';

import {
  libraryManifestOf,
  namedInTree,
} from './the-crate-split-rounds-left-library-and-folder-readings.ts';
import { liftedLibrariesReadingOf, } from './the-crate-split-rounds-left-lifted-libraries.ts';
import {
  PACKAGE_NAME_PREFIX,
  PROGRAM_MANIFEST,
  type ReadingContext,
  type RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
import { linesOf, } from './the-crate-split-rounds-left-lines.ts';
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
 Whether one line of a manifest names one of the libraries as a dependency.

The reading is exported because rounds 10 and 11 ask the same question of the program's manifest, and one definition of
what a dependency line is keeps their lines and this one from disagreeing about it.

 @param line - the line to read

 @param libraries - the library job names the plan gives

 @returns the library the line depends on, which is absent when it depends on none of them

 @example
 ```ts
 const depended = dependencyOn({ line: 'monochromatic-safe-file-saving = "=0.1.0"', libraries: ['safe-file-saving'] });
 ```
 */
export function dependencyOn({
  line,
  libraries,
}: {
  readonly line: string;
  readonly libraries: readonly string[];
},): { readonly library?: string } {
  /**
   The line without its leading indentation.
   */
  const trimmed = line.trim();
  for (const library of libraries) {
    /**
     The name this library's package would be depended on by.
     */
    const name = `${PACKAGE_NAME_PREFIX}${library}`;
    if (!trimmed.startsWith(name,))
      continue;
    /**
     What follows the name, with the spaces and tabs before it taken off.
     */
    const after = trimmed.slice(name.length,)
      .trimStart();
    if (after.startsWith('=',))
      return { library, };
  }
  return {};
}

/**
 Round 13, `refactor/git-policy-cli-split-program-leftovers`: step 11, the program crate as what is left.

 @param context - repository root the manifest and the library folders are read from

 @returns the reading, done when the manifest keeps every section the step keeps, depends on none of the libraries, and
 every library stands

 @example
 ```ts
 const reading = await roundThirteen({ root: '/repo' });
 ```
 */
export async function roundThirteen(context: ReadingContext,): Promise<RoundReading> {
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
   The program's manifest as a line names it, which every refusal of this reading prints.
   */
  const manifestPath = join(
    context.root,
    PROGRAM_MANIFEST,
  );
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
   The libraries the manifest still depends on.
   */
  const depended = linesOf({ text: manifest, },)
    .map(function dependencyOf(line) {
      return dependencyOn({
        line,
        libraries,
      },);
    },)
    .flatMap(function named(dependency) {
      return dependency.library === undefined ? [] : [dependency.library,];
    },);
  return {
    number: 13,
    round: 'split-program-leftovers',
    done: (missing.length === 0)
      && (depended.length === 0)
      && (libraries.length > 0)
      && (standing.count === libraries.length),
    read: {
      count: 1 + libraries.length,
      noun: 'entries',
    },
    reason: missing.length > 0
      ? `${namedInTree({
            root: context.root,
            path: manifestPath,
          },)} no longer holds ${missing.join(', ',)}`
      : depended.length > 0
        ? `${namedInTree({
            root: context.root,
            path: manifestPath,
          },)} still depends on ${
          depended.join(', ',)
        }`
        : standing.count < libraries.length
          ? `only ${String(standing.count,)} of ${String(libraries.length,)} libraries stand, so an empty `
            + 'dependency list proves nothing'
          : `${namedInTree({
            root: context.root,
            path: manifestPath,
          },)} keeps its binary, its test target and `
            + `its release profile and depends on none of the ${String(libraries.length,)} libraries`,
  };
}
