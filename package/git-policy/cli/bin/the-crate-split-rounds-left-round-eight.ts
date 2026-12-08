/**
 Round 8 of the crate split, `refactor/git-policy-cli-split-byte-tests`: debt ledger item 12, the copied byte tests.

 The round ends when the crate's one-line byte tests are calls of one shared file, and the plan decided two things that a
 count of files cannot hold on its own
 (`doc/planning/cli-git-source-layout-target-tree.md`, section "Round 8, the byte tests: three decisions taken ahead of its
 brief"):

 - "the program's files call the shared tests, and a site in a lifted library keeps its own line";
 - "The two published names `is_slash` stay published, each as one line that calls the shared test, because taking a name
   out of the published list is a change of the release's surface that this item does not ask for."

 So a declaration of one of the eight names counts against this round's done unless it is one of three kinds, and the line
 says how many of each kind it found:

 - the one shared file, which declares at least the four bodies (`*byte == 0`, `b'\n'`, `b'/'`, `b' '`);
 - a published name's one line: the release publishes the function, its module path and name are a line of
   `source_guard/items_nameable_from_outside_release.txt`, and its body is exactly one expression that calls a function of
   the shared file with the declaration's own argument;
 - a library's own copy: the placement gives the file a library the plan lifts, which after its lift cannot call a file of
   the program.

 Everything else counts, by file. A published name with a body of its own counts, and so does a one-line call of a function
 the release does not publish. A site in a lifted library keeps its own line, because the plan's section "What the split's
 command reads once a library has left the crate" says round 8 does not follow the files into the lifted packages.

 The reading is the crate's own. A declaration inside a comment or a text literal is a declaration to it, as it is to the
 count this round has always taken, and it answers no call, so such text cannot hide a copy.

 The three kinds, and why each is excused, are in
 `package/git-policy/cli/doc/the-round-8-line-the-three-kinds-of-declaration-it-excuses-2026-12-08.md`.
 */
import {
  byteTestDeclarationsIn,
  type ByteTestCall,
  type ByteTestDeclaration,
} from './the-crate-split-rounds-left-byte-test-declarations.ts';
import {
  firstFew,
  nameInTree,
} from './the-crate-split-rounds-left-lines.ts';
import { placementDataOf, } from './the-crate-split-rounds-left-placement-data.ts';
import {
  type Placements,
  placementTreeOf,
  placementsIn,
} from './the-crate-split-rounds-left-placements.ts';
import {
  moduleNamesOf,
  publishedKeyOf,
  publishedNamesOf,
  THE_ROOT,
} from './the-crate-split-rounds-left-published-names.ts';
import type {
  CrateSources,
  RoundReading,
} from './the-crate-split-rounds-left-reading.ts';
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

 @param call - the call the body holds, absent when the body is no one call

 @param shared - the file the round's tests are shared from

 @param sources - the crate's sources, read once for every predicate

 @param sourceRoot - absolute path of the crate's `src` folder

 @returns true when the body calls the shared file's own function with its own argument
 */
function isOneLineCallingTheShared({
  call,
  shared,
  sources,
  sourceRoot,
}: {
  readonly call: ByteTestCall | undefined;
  readonly shared: DeclaringFile;
  readonly sources: CrateSources;
  readonly sourceRoot: string;
},): boolean {
  if (call === undefined)
    return false;
  /**
   The names the call writes, the function it calls last.
   */
  const names = call.path;
  /**
   The name the call gives the function it calls.
   */
  const called = names[names.length - 1] ?? '';
  if (!shared.declarations.some(function declares(declaration) {
    return declaration.name === called;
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
  return (names.length === expected.length) && names.every(function same(at, index) {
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
async function byteTestReadingOf({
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
    return file.declarations.length >= BYTE_TESTS;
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
   Where the placement puts each file: a file the placement gives a library the plan lifts keeps its own copies, because
   after the lift it cannot call a file of the program.
   */
  const inLibraries = new Set<string>();
  /**
   Why no library's placement could be read, which leaves every declaration to the kinds that are known.
   */
  let liftedProblem: string | undefined;
  if (others.length > 0) {
    /**
     The plan's placement data, whose lifted libraries say which files may keep their own copy.
     */
    const data = await placementDataOf({ root, },);
    liftedProblem = data.liftedLibrariesProblem;
    if (data.liftedLibrariesProblem === undefined) {
      /**
       The tree's facts about the crate, which the placing reads beside the data.
       */
      const placements: Placements = placementsIn(
        data,
        placementTreeOf({
          sources,
          sourceRoot,
        },),
      );
      for (const file of others) {
        /**
         The crate the placement gives this file.
         */
        const crate = placements.rowOf(nameInTree({
          root: sourceRoot,
          path: file.path,
        },),).row?.crate;
        if ((crate !== undefined) && data.lifted.includes(crate,))
          inLibraries.add(file.path,);
      }
    }
  }
  /**
   Each declaration of the files that are no shared home, with the file it stands in.
   */
  const rest = others.flatMap(function each(file) {
    return file.declarations.map(function named(declaration) {
      return {
        file,
        declaration,
      };
    },);
  },);
  /**
   The declarations that need a line of the published list to be excused, which is what asks for the list to be read.
   */
  const needingTheList = rest.filter(function outsideALibrary(one) {
    return !inLibraries.has(one.file.path,);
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
   The declarations a release publishes as one line calling the shared file, and the ones that count against done.
   */
  const published: Excused[] = [];
  const counting: Excused[] = [];
  for (const one of needingTheList) {
    /**
     The file and the name this declaration is excused or counted under.
     */
    const excused = {
      file: one.file.named,
      name: one.declaration.name,
    };
    /**
     Whether the release publishes this function from the module the file publishes.
     */
    const isPublished = publishedNames.entries.has(publishedKeyOf({
      sources,
      sourceRoot,
      source: one.file.path,
      name: one.declaration.name,
    },),);
    if (isPublished && (shared !== undefined) && isOneLineCallingTheShared({
      call: one.declaration.call,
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
    declarations: declaring.reduce(function counted(total, file) {
      return total + file.declarations.length;
    }, 0,),
    files: declaring.length,
    ...(shared === undefined ? {} : { shared, }),
    sharedFiles,
    published,
    library: rest.filter(function inALibrary(one) {
      return inLibraries.has(one.file.path,);
    },)
      .map(function named(one) {
        return {
          file: one.file.named,
          name: one.declaration.name,
        };
      },),
    counting,
    ...(publishedNames.problem === undefined ? {} : { publishedProblem: publishedNames.problem, }),
    ...(liftedProblem === undefined ? {} : { liftedProblem, }),
  };
}

//endregion Reading the crate's declarations

//region The line one reading prints

/**
 One clause naming the published names that keep one line calling the shared file.

 @param excused - the declarations that kind excuses

 @returns the clause, which says how many there are
 */
function publishedClause({ excused, }: {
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
 */
function libraryClause({ excused, }: {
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
 */
function sharedClause({ reading, }: {
  readonly reading: ByteTestReading;
},): string {
  if (reading.shared !== undefined) {
    return `${String(reading.shared.declarations.length,)} byte tests stand in one shared file, ${
      reading.shared.named
    }`;
  }
  if (reading.sharedFiles.length === 0)
    return 'no file of the crate declares the four bodies of a shared home';
  return `${String(reading.sharedFiles.length,)} files declare the four bodies of a shared home, ${
    reading.sharedFiles.map(function named(file) {
      return file.named;
    },)
      .join(', ',)
  }, so none of them is the one shared file`;
}

/**
 The line round 8 answers for one tree.

 @param root - repository root the reason names a file against

 @param sources - the crate's sources, read once for every predicate

 @returns the reading, done when the one shared file holds the tests and no other declaration counts against it

 @example
 ```ts
 const reading = await roundEight({ root: '/repo', sources });
 ```
 */
export async function roundEight({
  root,
  sources,
}: {
  readonly root: string;
  readonly sources: CrateSources;
},): Promise<RoundReading> {
  /**
   What the crate's declarations are, sorted into the kinds of excuse.
   */
  const reading = await byteTestReadingOf({
    root,
    sources,
  },);
  /**
   Whether every declaration is one of the three kinds, and the shared home stands.
   */
  const done = (reading.shared !== undefined) && (reading.counting.length === 0);
  /**
   The files the declarations that count stand in, each named once.
   */
  const countingFiles = [...new Set(reading.counting.map(function fileOf(one) {
    return one.file;
  },),),];
  /**
   The clauses the line prints after the count of declarations, each refusal among them.
   */
  const clauses = [
    sharedClause({ reading, },),
    publishedClause({ excused: reading.published, },),
    libraryClause({ excused: reading.library, },),
    ...(reading.publishedProblem === undefined
      ? []
      : [`the list of published names could not be read: ${reading.publishedProblem}`]),
    ...(reading.liftedProblem === undefined
      ? []
      : [`the placement data could not be read: ${reading.liftedProblem}`]),
  ];
  return {
    number: 8,
    round: 'split-byte-tests',
    done,
    read: {
      count: sources.sources.length,
      noun: 'source files',
    },
    reason: done
      ? clauses.join('; ',)
      : `${
        String(reading.declarations,)
      } declarations of a byte test stand in ${String(reading.files,)} files; ${clauses.join('; ',)}; ${
        String(reading.counting.length,)
      } count against done, in ${String(countingFiles.length,)} ${
        countingFiles.length === 1 ? 'file' : 'files'
      }: ${firstFew(countingFiles,)}`,
  };
}

//endregion The line one reading prints
