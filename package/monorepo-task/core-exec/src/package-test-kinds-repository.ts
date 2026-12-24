/**
 Everything the package test kinds check reads from a tree, loaded once: manifests, targets, test files and the sources
 those import.

 @module
 */

import { posix, } from 'node:path';

import {
  cargoManifestOf,
  nodeManifestOf,
  STATEMENT_FILE,
  packageStatementOf,
  type CargoManifest,
  type NodeManifest,
  type PackageStatement,
} from './package-test-kinds-manifests.ts';
import {
  rustFactsOf,
  type RustFacts,
} from './package-test-kinds-rust.ts';
import {
  namedPathsOf,
  taskTargetsOf,
  type TaskTarget,
} from './package-test-kinds-tasks.ts';
import {
  isScript,
  isTestData,
  packageFolderOf,
  testLanguageByName,
  type TestLanguage,
} from './package-test-kinds-test-files.ts';
import {
  textsOf,
  type CheckoutTree,
} from './package-test-kinds-tree.ts';
import {
  typeScriptFactsOf,
  type TypeScriptFacts,
} from './package-test-kinds-typescript.ts';

//region Shapes

/**
 One package folder and what it declares.
 */
export type PackageFolder = {
  /**
   `package/<category>/<name>`.
   */
  readonly folder: string;
  /**
   Its tracked files, as paths from the repository root.
   */
  readonly files: readonly string[];
  /**
   Its `package.json`, when it has one.
   */
  readonly node?: NodeManifest;
  /**
   Its own `Cargo.toml`, when it has one.
   */
  readonly cargo?: CargoManifest;
  /**
   Its statement, empty lists when it has none.
   */
  readonly statement: PackageStatement;
  /**
   Its `README.md`, empty when it has none.
   */
  readonly readme: string;
};

/**
 The loaded repository.
 */
export type Repository = {
  /**
   Every tracked path.
   */
  readonly paths: ReadonlySet<string>;
  /**
   Every package folder, sorted.
   */
  readonly packages: ReadonlyMap<string, PackageFolder>;
  /**
   Every target that runs something.
   */
  readonly targets: readonly TaskTarget[];
  /**
   Every crate under a package, by the folder of its `Cargo.toml`.
   */
  readonly crates: ReadonlyMap<string, CargoManifest>;
  /**
   The facts of every Rust source under a package.
   */
  readonly rust: ReadonlyMap<string, RustFacts>;
  /**
   The facts of every TypeScript test file and of the sources they import.
   */
  readonly scripts: ReadonlyMap<string, TypeScriptFacts>;
  /**
   Each test file with its language.
   */
  readonly testFiles: ReadonlyMap<string, TestLanguage>;
  /**
   Files that could not be read, each with why.
   */
  readonly unreadable: readonly string[];
};

/**
 Packages the workspace names, by their package name.
 */
export type PackageNames = ReadonlyMap<string, string>;

/**
 The start of every workspace package's name.
 */
const WORKSPACE_SCOPE = '@monochromatic-dev/';

//endregion Shapes

//region Fixture crates

/**
 Whether a Rust file belongs to a crate that stands under another crate's `tests/` folder, which is data a test builds.

 @param path - a path

 @param crateFolders - every crate's folder

 @returns true for a file of such a crate

 @example
 ```ts
 isFixtureCrateFile({ path: 'package/a/b/tests/c/src/lib.rs', crateFolders: ['package/a/b/tests/c'] }); // true
 ```
 */
function isFixtureCrateFile({
  path,
  crateFolders,
}: {
  readonly path: string;
  readonly crateFolders: readonly string[];
},): boolean {
  return crateFolders.some(function holds(folder,): boolean {
    return folder.includes('/tests/',) && path.startsWith(`${folder}/`,);
  },);
}

//endregion Fixture crates

//region Resolving imports

/**
 The tracked file an import specifier names, empty when it names none: a relative path, or a workspace package's subpath.

 @param specifier - the specifier as written

 @param importer - the file that imports it

 @param paths - every tracked path

 @param names - each workspace package's folder by its name

 @param packages - the packages

 @returns the path, or an empty text

 @example
 ```ts
 importedPathOf({ specifier: './a.ts', importer: 'package/a/b/src/c.ts', paths, names, packages });
 ```
 */
export function importedPathOf({
  specifier,
  importer,
  paths,
  names,
  packages,
}: {
  readonly specifier: string;
  readonly importer: string;
  readonly paths: ReadonlySet<string>;
  readonly names: PackageNames;
  readonly packages: ReadonlyMap<string, PackageFolder>;
},): string {
  /**
   The paths the specifier may stand for.
   */
  const candidates: string[] = [];
  if (specifier.startsWith('.',)) {
    /**
     The path as written.
     */
    const written = posix.join(
      posix.dirname(importer,),
      specifier,
    );
    candidates.push(
      written,
      `${written}.ts`,
      posix.join(
        written,
        'index.ts',
      ),
      written.endsWith('.js',) ? `${written.slice(
        0,
        -'.js'.length,
      )}.ts` : written,
    );
  }
  else if (specifier.startsWith(WORKSPACE_SCOPE,)) {
    /**
     Where the subpath begins.
     */
    const slashAt = specifier.indexOf(
      '/',
      WORKSPACE_SCOPE.length,
    );
    /**
     The package's name and the subpath after it.
     */
    const name = slashAt === (-1) ? specifier : specifier.slice(
      0,
      slashAt,
    );
    /**
     The subpath, empty for the package itself.
     */
    const subpath = slashAt === (-1) ? '' : specifier.slice(slashAt + 1,);
    /**
     The package's folder.
     */
    const folder = names.get(name,) ?? '';
    if (folder === '') return '';
    if ((subpath === 'ts') || (subpath === '')) candidates.push(posix.join(
      folder,
      'src/index.ts',
    ),);
    else if (subpath.startsWith('ts/',)) candidates.push(posix.join(
      folder,
      'src',
      subpath.slice('ts/'.length,),
    ),);
    else candidates.push(...(packages.get(folder,)
      ?.node
      ?.exports[`./${subpath}`] ?? []).map(function inFolder(path,): string {
      return posix.join(
        folder,
        path,
      );
    },),);
  }
  return candidates.find(function isTracked(path,): boolean {
    return paths.has(path,);
  },) ?? '';
}

//endregion Resolving imports

//region Loading

/**
 The facts of the script test files and of everything they import inside the repository.

 @param tree - the checkout

 @param roots - the test files

 @param resolve - names the file an import stands for

 @returns the facts by path

 @example
 ```ts
 await scriptFactsFrom({ tree, roots, resolve });
 ```
 */
async function scriptFactsFrom({
  tree,
  roots,
  resolve,
}: {
  readonly tree: CheckoutTree;
  readonly roots: readonly string[];
  readonly resolve: (specifier: string, importer: string,) => string;
},): Promise<ReadonlyMap<string, TypeScriptFacts>> {
  /**
   The facts read and the files still to read.
   */
  const state = {
    facts: new Map<string, TypeScriptFacts>(),
    queue: roots,
  };
  while (state.queue
    .length > 0) {
    /**
     The texts of this round's files.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- each round reads what the round before it named.
    const texts = await textsOf({
      tree,
      paths: state.queue,
    },);
    /**
     The files the round's imports name and no round has read.
     */
    const found = new Set<string>();
    for (const [path, text,] of texts) state.facts
      .set(
        path,
        typeScriptFactsOf({ sourceText: text, },),
      );
    for (const path of texts.keys()) {
      for (const specifier of state.facts
        .get(path,)
        ?.imports ?? []) {
        /**
         The imported file.
         */
        const imported = resolve(
          specifier,
          path,
        );
        if ((imported !== '') && isScript(imported,) && (!state.facts
          .has(imported,))) found.add(imported,);
      }
    }
    state.queue = [...found,];
  }
  return state.facts;
}

/**
 Loads everything the check reads.

 @param tree - the checkout

 @returns the loaded repository

 @example
 ```ts
 await repositoryOf({ tree: plantedTreeOf({ files }) });
 ```
 */
export async function repositoryOf({ tree, }: { readonly tree: CheckoutTree; },): Promise<Repository> {
  /**
   Every tracked path.
   */
  const paths = new Set(tree.paths,);
  /**
   Each package folder's files.
   */
  const files = new Map<string, string[]>();
  for (const path of tree.paths
    .toSorted()) {
    /**
     The package the path stands in.
     */
    const folder = packageFolderOf(path,);
    if (folder === '') continue;
    files.set(
      folder,
      files.get(folder,) ?? [],
    );
    files.get(folder,)
      ?.push(path,);
  }
  /**
   The manifests, statements, read me files and task files.
   */
  const texts = await textsOf({
    tree,
    paths: tree.paths
      .filter(function isDeclaration(path,): boolean {
        /**
         The file's own name.
         */
        const name = posix.basename(path,);
        /**
         Whether it stands directly in a package folder.
         */
        const atPackage = posix.dirname(path,) === packageFolderOf(path,);
        return (name === 'BUILD') && ((path === 'BUILD') || path.startsWith('package/',))
          || ((name === 'Cargo.toml') && path.startsWith('package/',))
          || (atPackage && ((name === 'package.json') || (name === 'README.md') || (name === STATEMENT_FILE)));
      },),
  },);
  /**
   What could not be read.
   */
  const unreadable: string[] = [];
  /**
   A declaration's parsed form, or nothing and a line when it cannot be read.

   @param path - the file

   @param parse - reads its text

   @returns the parsed form, absent when there is no file or it cannot be read

   @example
   ```ts
   parsed('package/a/b/package.json', nodeManifestOf);
   ```
   */
  function parsed<const Parsed,>(
    path: string,
    parse: (input: { readonly text: string; },) => Parsed,
  ): Parsed | undefined {
    /**
     The file's text.
     */
    const text = texts.get(path,);
    if (text === undefined) return undefined;
    try {
      return parse({ text, },);
    }
    catch (error) {
      unreadable.push(`${path}: ${String(error,)}`,);
      return undefined;
    }
  }
  /**
   Each package with what it declares.
   */
  const packages = new Map<string, PackageFolder>([...files,].map(function loadPackage([folder, ownFiles,],): [
    string,
    PackageFolder,
  ] {
    /**
     The two manifests.
     */
    const node = parsed(
      `${folder}/package.json`,
      nodeManifestOf,
    );
    /**
     The crate's manifest.
     */
    const cargo = parsed(
      `${folder}/Cargo.toml`,
      cargoManifestOf,
    );
    return [
      folder,
      {
        folder,
        files: ownFiles,
        ...(node === undefined ? {} : { node, }),
        ...(cargo === undefined ? {} : { cargo, }),
        statement: parsed(
          `${folder}/${STATEMENT_FILE}`,
          packageStatementOf,
        ) ?? {
          alsoIs: [],
          largeOrHostileInputTests: [],
        },
        readme: texts.get(`${folder}/README.md`,) ?? '',
      },
    ];
  },),);
  /**
   Each workspace package's folder by its name.
   */
  const names = new Map([...packages.values(),].flatMap(function nameOf(entry,): [
    string,
    string,
  ][] {
    return entry.node === undefined ? [] : [[
      entry.node
        .name,
      entry.folder,
    ],];
  },),);
  /**
   The Rust sources.
   */
  const rustTexts = await textsOf({
    tree,
    paths: tree.paths
      .filter(function isRust(path,): boolean {
        return path.startsWith('package/',) && path.endsWith('.rs',);
      },),
  },);
  /**
   Their facts.
   */
  const rust = new Map([...rustTexts,].map(function factsOfFile([path, text,],): [
    string,
    RustFacts,
  ] {
    return [
      path,
      rustFactsOf({ sourceText: text, },),
    ];
  },),);
  /**
   The folder of every crate.
   */
  const crateFolders = [...texts.keys(),].filter(function isCrateManifest(path,): boolean {
    return posix.basename(path,) === 'Cargo.toml';
  },)
    .map(function folderOf(path,): string {
      return posix.dirname(path,);
    },);
  /**
   Each test file with its language: by its name, or for Rust by what it declares.
   */
  const testFiles = new Map<string, TestLanguage>(tree.paths
    .filter(function inPackage(path,): boolean {
      return packageFolderOf(path,) !== '';
    },)
    .flatMap(function asTestFile(path,): [
      string,
      TestLanguage,
    ][] {
      /**
       What the name says.
       */
      const byName = testLanguageByName(path,);
      if (byName !== '') return isFixtureCrateFile({
        path,
        crateFolders,
      },)
        ? []
        : [[
          path,
          byName,
        ],];
      return (rust.get(path,)
          ?.holdsTests === true) && (!isTestData(path,)) && (!isFixtureCrateFile({
          path,
          crateFolders,
        },))
        ? [[
          path,
          'rust',
        ],]
        : [];
    },),);
  /**
   Every target that runs something.
   */
  const targets = [...texts,].filter(function isTaskFile([path,],): boolean {
    return posix.basename(path,) === 'BUILD';
  },)
    .flatMap(function targetsOfFile([path, text,],): readonly TaskTarget[] {
      return taskTargetsOf({
        folder: path === 'BUILD' ? '' : posix.dirname(path,),
        buildText: text,
      },);
    },);
  return {
    paths,
    packages,
    targets,
    crates: new Map([...texts.keys(),].filter(function isCrate(path,): boolean {
      return posix.basename(path,) === 'Cargo.toml';
    },)
      .flatMap(function crateAt(path,): [
        string,
        CargoManifest,
      ][] {
        /**
         The crate's manifest.
         */
        const manifest = parsed(
          path,
          cargoManifestOf,
        );
        return manifest === undefined ? [] : [[
          posix.dirname(path,),
          manifest,
        ],];
      },),),
    rust,
    scripts: await scriptFactsFrom({
      tree,
      roots: [
        ...new Set([
          ...[...testFiles,].filter(function isScriptTest([, language,],): boolean {
            return language === 'typescript';
          },)
            .map(function pathOf([path,],): string {
              return path;
            },),
          ...targets.flatMap(function scriptsNamed(target,): readonly string[] {
            return namedPathsOf({ target, },)
              .filter(function isTrackedScript(path,): boolean {
                return paths.has(path,) && isScript(path,);
              },);
          },),
        ],),
      ],
      resolve: function resolveImport(specifier, importer,): string {
        return importedPathOf({
          specifier,
          importer,
          paths,
          names,
          packages,
        },);
      },
    },),
    testFiles,
    unreadable,
  };
}

//endregion Loading
