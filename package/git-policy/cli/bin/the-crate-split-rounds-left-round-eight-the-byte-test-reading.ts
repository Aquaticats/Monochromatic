/**
 The byte-test reading and its excused reasons of round eight.
 */

import {
  byteTestDeclarationsIn,
  type ByteTestDeclaration,
} from './the-crate-split-rounds-left-byte-test-declarations.ts';
import { nameInTree, } from './the-crate-split-rounds-left-lines.ts';
import { librariesOf, } from './the-crate-split-rounds-left-round-eight-libraries.ts';
import {
  moduleNamesOf,
  publishedKeyOf,
  publishedNamesOf,
  THE_ROOT,
} from './the-crate-split-rounds-left-published-names.ts';
import type { CrateSources, } from './the-crate-split-rounds-left-reading.ts';
import { sourceRootOf, } from './the-crate-split-rounds-left-sources.ts';

//region The four bodies the shared home declares

/**
 How many declarations one file must hold to be the shared home item 12 asks for: one test for each of the four bodies
 (`*byte == 0`, `b'\n'`, `b'/'`, `b' '`).
 */
const BYTE_TESTS = 4;

//endregion The four bodies the shared home declares

//region One file's declarations, and the kinds of excuse

/**
 One file that declares a byte test, with what it declares.
 */
type DeclaringFile = {
  /**
   The file's absolute path.
   */
  readonly path: string;
  /**
   The file as a line of this command names it, under the repository root.
   */
  readonly named: string;
  /**
   Each declaration the file holds, in the order it writes them.
   */
  readonly declarations: readonly ByteTestDeclaration[];
};

/**
 One declaration of a file that is no shared home, with the file it stands in.
 */
type DeclarationInFile = {
  /**
   The file the declaration stands in.
   */
  readonly file: DeclaringFile;
  /**
   The declaration the file holds.
   */
  readonly declaration: ByteTestDeclaration;
};

/**
 One declaration the round excuses, named by the file it stands in and the name it declares.
 */
type Excused = {
  /**
   The file the declaration stands in, as a line of this command names it.
   */
  readonly file: string;
  /**
   The name the declaration declares.
   */
  readonly name: string;
};

/**
 What one reading found: every declaration, and the kinds it sorts them into.
 */
type ByteTestReading = {
  /**
   How many declarations of a byte test stand in the crate, and in how many files.
   */
  readonly declarations: number;
  readonly files: number;
  /**
   The one file that declares the four bodies, which is the shared home.
   */
  readonly shared?: DeclaringFile;
  /**
   Every file that declares the four bodies, which is no one file when there are several.
   */
  readonly sharedFiles: readonly DeclaringFile[];
  /**
   The declarations a release publishes and that are one line calling the shared file.
   */
  readonly published: readonly Excused[];
  /**
   The declarations that stand in a file the placement gives a library the plan lifts.
   */
  readonly library: readonly Excused[];
  /**
   The declarations that count against done.
   */
  readonly counting: readonly Excused[];
  /**
   Why no list of published names could be read, absent when the list answered.
   */
  readonly publishedProblem?: string;
  /**
   Why no library's placement could be read, absent when the placement data answered.
   */
  readonly liftedProblem?: string;
};

//endregion One file's declarations, and the kinds of excuse

//region Reading the crate's declarations

/**
 Whether one declaration's body is exactly one call of a function the shared file declares, handing that call the
 declaration's own argument.

 @param declaration - the declaration whose body is read

 @param shared - the file the round's tests are shared from

 @param sources - the crate's sources, read once for every predicate

 @param sourceRoot - absolute path of the crate's `src` folder

 @returns true when the body calls the shared file's own function with its own argument
 */
function isOneLineCallingTheShared({
  declaration,
  shared,
  sources,
  sourceRoot,
}: {
  readonly declaration: ByteTestDeclaration;
  readonly shared: DeclaringFile;
  readonly sources: CrateSources;
  readonly sourceRoot: string;
},): boolean {
  if (declaration.call === undefined)
    return false;
  /**
   The names the call writes, the function it calls last.
   */
  const names = declaration.call
    .path;
  /**
   The name the call gives the function it calls.
   */
  const called = names.at(-1) ?? '';
  if (!shared.declarations
    .some(function declares(declared) {
      return declared.name === called;
    },))
    return false;
  /**
   The path the shared file's own function takes from the crate root: `crate`, the file's own module path, and the name.
   */
  const expected = [
    THE_ROOT,
    ...moduleNamesOf({
      sources,
      sourceRoot,
      source: shared.path,
    },),
    called,
  ];
  return (names.length === expected.length) && names.every(function same(
    at,
    index
  ) {
    return at === expected[index];
  },);
}

/**
 Read every declaration of a byte test the crate holds, and sort each into the kind of excuse it has or into the ones that
 count against done.

 @param root - repository root the placement data and the list are read from

 @param sources - the crate's sources, read once for every predicate

 @returns the declarations, the kinds, and each refusal a reading met

 @example
 ```ts
 const reading = await byteTestReadingOf({ root: '/repo', sources });
 ```
 */
export async function byteTestReadingOf({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): Promise<ByteTestReading> {
  /**
   The folder the crate's sources sit in, which the placement data keys a file by.
   */
  const sourceRoot = sourceRootOf({ root, },);
  /**
   Every file that declares one of the names, with what it declares.
   */
  const declaring: DeclaringFile[] = [];
  for (const [path, text] of sources.texts) {
    /**
     What this file declares.
     */
    const declarations = byteTestDeclarationsIn({ text, },);
    if (declarations.length === 0)
      continue;
    declaring.push({
      path,
      named: nameInTree({
        root,
        path,
      },),
      declarations,
    },);
  }
  /**
   Every file that declares the four bodies, which is the shared home when there is exactly one of them.
   */
  const sharedFiles = declaring.filter(function declaresTheFour(file) {
    return file.declarations
      .length
      >= BYTE_TESTS;
  },);
  /**
   The one file every declaration may stand in, when one file holds the four bodies.
   */
  const shared = sharedFiles.length === 1 ? sharedFiles[0] : undefined;
  /**
   Every file that declares a name and is no shared home.
   */
  const others = declaring.filter(function isNoSharedHome(file) {
    return file !== shared;
  },);
  /**
   Where the placement puts the files that are no shared home: a file the placement gives a library the plan lifts keeps
   its own copies, because after the lift it cannot call a file of the program.
   */
  const placed = await librariesOf({
    root,
    sources,
    sourceRoot,
    paths: others.map(function pathOf(file) {
      return file.path;
    },),
  },);
  /**
   The files the placement gives a lifted library.
   */
  const {inLibraries} = placed;
  /**
   Each declaration of the files that are no shared home, with the file it stands in.
   */
  const rest = others.flatMap(function each(file): readonly DeclarationInFile[] {
    return file.declarations
      .map(function named(one): DeclarationInFile {
        return {
          file,
          declaration: one,
        };
      },);
  },);
  /**
   The declarations that need a line of the published list to be excused, which is what asks for the list to be read.
   */
  const needingTheList = rest.filter(function outsideALibrary(one) {
    return !inLibraries.has(one.file
      .path,);
  },);
  /**
   The list the release publishes, read only where a declaration stands that needs it.
   */
  const publishedNames = needingTheList.length === 0
    ? { entries: new Set<string>(), }
    : await publishedNamesOf({
      root,
      sources,
    },);
  /**
   The declarations a release publishes as one line calling the shared file.
   */
  const published: Excused[] = [];
  /**
   The declarations that count against done.
   */
  const counting: Excused[] = [];
  for (const one of needingTheList) {
    /**
     The file and the name this declaration is excused or counted under.
     */
    const excused = {
      file: one.file
        .named,
      name: one.declaration
        .name,
    };
    /**
     Whether the release publishes this function from the module the file publishes.
     */
    const isPublished = publishedNames.entries
      .has(publishedKeyOf({
        sources,
        sourceRoot,
        source: one.file
          .path,
        name: one.declaration
          .name,
      },),);
    if (isPublished && (shared !== undefined)
      && isOneLineCallingTheShared({
        declaration: one.declaration,
        shared,
        sources,
        sourceRoot,
      },)) {
      published.push(excused,);
      continue;
    }
    counting.push(excused,);
  }
  return {
    declarations: declaring.reduce(
      function counted(
        total,
        file
      ) {
        return total
          + file.declarations
            .length;
      },
      0,
    ),
    files: declaring.length,
    ...(shared === undefined ? {} : { shared, }),
    sharedFiles,
    published,
    library: rest.filter(function inALibrary(one) {
      return inLibraries.has(one.file
        .path,);
    },)
      .map(function named(one) {
        return {
          file: one.file
            .named,
          name: one.declaration
            .name,
        };
      },),
    counting,
    ...(publishedNames.problem === undefined ? {} : { publishedProblem: publishedNames.problem, }),
    ...(placed.liftedProblem === undefined ? {} : { liftedProblem: placed.liftedProblem }),
  };
}

//endregion Reading the crate's declarations

//region The line one reading prints

/**
 One clause naming the published names that keep one line calling the shared file.

 @param excused - the declarations that kind excuses

 @returns the clause, which says how many there are

 @example
 ```ts
 publishedClause();
 ```
 */
export function publishedClause({ excused, }: {
  readonly excused: readonly Excused[];
},): string {
  if (excused.length === 0)
    return 'no published name keeps one line that calls it';
  return `${String(excused.length,)} published ${
    excused.length === 1 ? 'name keeps' : 'names keep'
  } one line that calls it: ${excused.map(function named(one) {
    return `${one.file} ${one.name}`;
  },)
    .join(', ',)}`;
}

/**
 One clause naming the declarations that stand in a file the placement gives a lifted library.

 @param excused - the declarations that kind excuses

 @returns the clause, which says how many there are

 @example
 ```ts
 libraryClause();
 ```
 */
export function libraryClause({ excused, }: {
  readonly excused: readonly Excused[];
},): string {
  if (excused.length === 0)
    return 'no declaration stands in a file the placement gives a library the split lifts';
  return `${String(excused.length,)} ${
    excused.length === 1 ? 'declaration stands' : 'declarations stand'
  } in a file the placement gives a library the split lifts: ${excused.map(function named(one) {
    return `${one.file} ${one.name}`;
  },)
    .join(', ',)}`;
}

/**
 One clause naming the shared file, or saying why no one file is it.

 @param reading - what the reading found

 @returns the clause

 @example
 ```ts
 sharedClause();
 ```
 */
export function sharedClause({ reading, }: {
  readonly reading: ByteTestReading;
},): string {
  if (reading.shared !== undefined) {
    return `${String(reading.shared
      .declarations
      .length,)} byte tests stand in one shared file, ${
      reading.shared
        .named
    }`;
  }
  if (reading.sharedFiles
    .length
    === 0)
    return 'no file of the crate declares the four bodies of a shared home';
  return `${String(reading.sharedFiles
    .length,)} files declare the four bodies of a shared home, ${
    reading.sharedFiles
      .map(function named(file) {
      return file.named;
    },)
      .join(', ',)
  }, so none of them is the one shared file`;
}
