// Holding that every guest test module is selected by the add suite or named with the driver that runs it.

import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  relative,
  sep,
} from 'node:path';

import {
  ADD_SUITE_MODULES,
} from './the-add-suite-selected-modules.ts';
import {
  namesInSource,
  testFolder,
  thisCheckout,
} from './the-add-suite-log-checks.ts';
import {
  GUEST_TEST_GUARD_MARKERS,
  unselectedGuestModuleProblems,
} from './the-guest-test-module-driver-list.ts';

/**
 The Rust source extension length.
 */
const RUST_EXTENSION_LENGTH = 3;

/**
 The `::mod` suffix length a file module path drops.
 */
const MOD_SUFFIX_LENGTH = 5;

//region Every guest test module is selected or has another driver

/**
 Remove the comment lines that may mention a guard without a test asking it.

 @param source - file text

 @returns the text without its comment lines
 */
function withoutCommentLines(source: string,): string {
  return source
    .split('\n',)
    .filter(function notComment(line: string,): boolean {
      return !line.trimStart()
        .startsWith('//',);
    },)
    .join('\n',);
}

/**
 Every Rust source under one folder, skipping one subtree.

 @param directory - folder to walk

 @param skipped - absolute folder to skip

 @returns the absolute file paths
 */
async function rustFilesUnder({
  directory,
  skipped,
}: {
  readonly directory: string;
  readonly skipped: string;
},): Promise<readonly string[]> {
  /**
   Every entry directly under the folder.
   */
  const entries = await readdir(
    directory,
    { withFileTypes: true, },
  );
  /**
   The nested folder walks in progress.
   */
  const nested = entries
    .filter(function isOtherFolder(entry: {
      readonly isDirectory: () => boolean;
      readonly name: string;
    },): boolean {
      return entry.isDirectory() && (join(
        directory,
        entry.name,
      ) !== skipped);
    },)
    .map(function walkOne(entry: { readonly name: string },): Promise<readonly string[]> {
      return rustFilesUnder({
        directory: join(
          directory,
          entry.name,
        ),
        skipped,
      },);
    },);
  /**
   This folder's own Rust files.
   */
  const here = entries
    .filter(function isRustFile(entry: {
      readonly isFile: () => boolean;
      readonly name: string;
    },): boolean {
      return entry.isFile()
        && entry.name
          .endsWith('.rs',);
    },)
    .map(function pathOf(entry: { readonly name: string },): string {
      return join(
        directory,
        entry.name,
      );
    },);
  return [
    ...here,
    ...(await Promise.all(nested,)).flat(),
  ];
}

/**
 A declared module path and its file.

 @param file - source file in the binary tests folder

 @param module - module path of that file

 @returns each file with its module path
 */
async function declaredModuleFiles({
  file,
  module,
}: {
  readonly file: string;
  readonly module: string;
},): Promise<readonly {
  readonly file: string;
  readonly module: string
}[]> {
  /**
   The file without its comment lines.
   */
  const source = withoutCommentLines(await readFile(
    join(
      testFolder,
      file,
    ),
    'utf8',
  ),);
  /**
   The tests and declared child modules of this file.
   */
  const found = namesInSource({
    source,
    module,
  },);
  /**
   The child files' module paths and files.
   */
  const children = await Promise.all(found.nested
    .map(function childOf(declared: {
      readonly file: string;
      readonly name: string
    },): Promise<readonly {
      readonly file: string;
      readonly module: string
    }[]> {
    /**
     The module path nextest prints for the child module.
     */
      const childModule = (module === '') ? declared.name : `${module}::${declared.name}`;
      return declaredModuleFiles({
        file: declared.file,
        module: childModule,
      },);
    },),);
  return [
    {
      file,
      module,
    },
    ...children.flat(),
  ];
}

/**
 Every test module whose source asks whether this run is inside its guest.

 @returns each guarded module path and its file, plus every declared module path
 */
async function guestGuardModulesInSources(): Promise<{
  readonly guarded: readonly {
    readonly module: string;
    readonly file: string
  }[];
  readonly declared: ReadonlySet<string>;
}> {
  /**
   The binary tests root without its comment lines.
   */
  const rootSource = withoutCommentLines(await readFile(
    join(
      testFolder,
      'binary_tests.rs',
    ),
    'utf8',
  ),);
  /**
   The root's tests and declared modules.
   */
  const root = namesInSource({
    source: rootSource,
    module: '',
  },);
  /**
   Every module file the root declares.
   */
  const declaredFiles = (await Promise.all(root.nested
    .map(function rootChild(child: {
      readonly file: string;
      readonly name: string
    },): Promise<readonly {
      readonly file: string;
      readonly module: string
    }[]> {
      return declaredModuleFiles({
        file: child.file,
        module: child.name,
      },);
    },),)).flat();
  /**
   Every guarded file's source, read together.
   */
  const declaredSources = await Promise.all(declaredFiles.map(async function readDeclared(entry: {
    readonly file: string;
    readonly module: string
  },): Promise<{
    readonly entry: {
      readonly file: string;
      readonly module: string
    };
    readonly source: string;
  }> {
    /**
     The module source without its comment lines.
     */
    const source = withoutCommentLines(await readFile(
      join(
        testFolder,
        entry.file,
      ),
      'utf8',
    ),);
    return {
      entry,
      source,
    };
  },),);
  /**
   The cli crate source folder.
   */
  const sourceFolder = join(
    thisCheckout,
    'package/git-policy/cli/src',
  );
  /**
   The binary tests folder, skipped in the outside walk.
   */
  const fixtureFolder = join(
    thisCheckout,
    'package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses',
  );
  /**
   Every Rust file outside the binary tests folder.
   */
  const outsideFiles = await rustFilesUnder({
    directory: sourceFolder,
    skipped: fixtureFolder,
  },);
  /**
   Those files with module paths and comment-free source.
   */
  const outsideSources = await Promise.all(outsideFiles.map(async function readOne(file: string,): Promise<{
    readonly module: string;
    readonly source: string;
  }> {
    /**
     The file without its comment lines.
     */
    const source = withoutCommentLines(await readFile(
      file,
      'utf8',
    ),);
    /**
     The source-relative path written with colons.
     */
    const withSuffix = relative(
      sourceFolder,
      file,
    )
      .split(sep,)
      .join('::',);
    /**
     That path without its Rust extension.
     */
    const withoutExtension = withSuffix.endsWith('.rs',)
      ? withSuffix.slice(
        0,
        -RUST_EXTENSION_LENGTH,
      )
      : withSuffix;
    /**
     The module path nextest prints for this file.
     */
    const module = withoutExtension.endsWith('::mod',)
      ? withoutExtension.slice(
        0,
        -MOD_SUFFIX_LENGTH,
      )
      : withoutExtension;
    return {
      module,
      source,
    };
  },),);
  /**
   Every test module that asks whether it is inside its guest.
   */
  const guarded: {
    readonly module: string;
    readonly file: string
  }[] = [];
  for (const {
    entry,
    source,
  } of declaredSources) {
    if ((!source.includes('#[test]',)) || (!GUEST_TEST_GUARD_MARKERS.some(function holds(marker: string,): boolean {
      return source.includes(marker,);
    },)))
      continue;
    guarded.push(entry,);
  }
  for (const entry of outsideSources) {
    if (entry.source
      .includes('#[test]',)
      && entry.source
        .includes('guest()',))
      guarded.push({
        module: entry.module,
        file: entry.module,
      },);
  }
  return {
    guarded,
    declared: new Set(declaredFiles.map(function nameOf(entry: { readonly module: string },): string {
      return entry.module;
    },),),
  };
}

/**
 Hold that every selected module holds tests its selection takes in.

 Every cli.e2e driver in this list is manual: no workflow or task starts one by itself, and the three modules whose
 entry says no driver have nothing that starts them at all.

 @throws Error when a module holds no test, a selected module is not declared, or a guarded module is unlisted

 @example
 ```ts
 await checkGuestModulesAreSelectedOrHaveADriver();
 ```
 */
export async function checkGuestModulesAreSelectedOrHaveADriver(): Promise<void> {
  /**
   The selected modules' test names, read together.
   */
  const selectedTests = await Promise.all(ADD_SUITE_MODULES.map(async function testsOfModule(entry: {
    readonly name: string;
    readonly sourceFile: string
  },): Promise<readonly string[]> {
    /**
     The source without comment lines.
     */
    const source = withoutCommentLines(await readFile(
      join(
        testFolder,
        entry.sourceFile,
      ),
      'utf8',
    ),);
    if (!source.includes('#[test]',))
      throw new Error(`the add suite module ${entry.name} holds no test in ${entry.sourceFile}`,);
    return [entry.name,];
  },),);
  if (selectedTests.length === 0)
    throw new Error('the add suite selection names no module',);
  /**
   The guarded modules and every declared module path.
   */
  const {
    guarded,
    declared,
  } = await guestGuardModulesInSources();
  /**
   Every problem the guard lists name.
   */
  const problems = [
    ...unselectedGuestModuleProblems({
      modules: guarded.map(function moduleOf(entry: { readonly module: string },): string {
        return entry.module;
      },),
    },),
    ...ADD_SUITE_MODULES
      .filter(function notDeclared(entry: { readonly name: string },): boolean {
        return !declared.has(entry.name,);
      },)
      .map(function missing(entry: { readonly name: string },): string {
        return `the add suite selection names module ${entry.name}, which binary_tests.rs does not declare`;
      },),
  ];
  /**
   Whether a made-up new module is refused.
   */
  const newModuleProblems = unselectedGuestModuleProblems({
    modules: ['a_guest_module_no_selection_or_driver_names',],
  },);
  if (newModuleProblems.length === 0)
    throw new Error('a new guest test module that nobody runs was not refused',);
  if (problems.length > 0)
    throw new Error(problems.join('; ',),);
  console.log('The add suite selection or another driver list holds every guest test module.',);
}

//endregion Every guest test module is selected or has another driver
