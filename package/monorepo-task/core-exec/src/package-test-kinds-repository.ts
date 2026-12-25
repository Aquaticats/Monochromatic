/**
 Everything the package test kinds check reads from a tree, loaded once: manifests, targets, test files and the sources
 those import.

 @module
 */

import { posix, } from 'node:path';

import {
  importedPathOf,
  packageNamesOf,
  type PackageNames,
} from './package-test-kinds-imports.ts';
import {
  kotlinFactsOf,
  type KotlinFacts,
} from './package-test-kinds-kotlin.ts';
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
import { scriptFactsFrom, } from './package-test-kinds-script-facts.ts';
import {
  namedPathsOf,
  taskTargetsOf,
  type TaskTarget,
} from './package-test-kinds-tasks.ts';
import {
  isFixtureCrateFile,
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
import type { TypeScriptFacts, } from './package-test-kinds-typescript.ts';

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
   Each workspace package's folder by its name.
   */
  readonly names: PackageNames;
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
   The facts of every Kotlin test file under a package.
   */
  readonly kotlin: ReadonlyMap<string, KotlinFacts>;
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

//endregion Shapes

//region Loading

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
        return ((name === 'BUILD') && ((path === 'BUILD') || path.startsWith('package/',)))
          || ((name === 'Cargo.toml') && path.startsWith('package/',))
          || (atPackage && ((name === 'package.json') || (name === 'README.md')
            || (name === STATEMENT_FILE)));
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

   @returns the parsed form alone, or nothing when there is no file or it cannot be read

   @example
   ```ts
   parsed({ path: 'package/a/b/package.json', parse: nodeManifestOf });
   ```
   */
  function parsed<const Parsed,>({
    path,
    parse,
  }: {
    readonly path: string;
    readonly parse: (input: { readonly text: string; },) => Parsed;
  },): readonly Parsed[] {
    /**
     The file's text.
     */
    const text = texts.get(path,);
    if (text === undefined) return [];
    try {
      return [parse({ text, },),];
    }
    catch (error) {
      unreadable.push(`${path}: ${String(error,)}`,);
      return [];
    }
  }
  /**
   Each package with what it declares.
   */
  const packages = new Map<string, PackageFolder>([...files,].map(function loadPackage([folder, ownFiles,]: readonly [
    string,
    readonly string[],
  ],): [
    string,
    PackageFolder,
  ] {
    /**
     The package's own manifest, when it has one.
     */
    const [node,] = parsed({
      path: `${folder}/package.json`,
      parse: nodeManifestOf,
    },);
    /**
     The crate's manifest, when it has one.
     */
    const [cargo,] = parsed({
      path: `${folder}/Cargo.toml`,
      parse: cargoManifestOf,
    },);
    /**
     The package's statement, when it has one.
     */
    const [statement,] = parsed({
      path: `${folder}/${STATEMENT_FILE}`,
      parse: packageStatementOf,
    },);
    return [
      folder,
      {
        folder,
        files: ownFiles,
        ...(node === undefined ? {} : { node, }),
        ...(cargo === undefined ? {} : { cargo, }),
        statement: statement ?? {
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
  const names = packageNamesOf(packages,);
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
  const rust = new Map([...rustTexts,].map(function factsOfFile([path, text,]: readonly [
    string,
    string,
  ],): [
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
      if (byName !== 'none') return isFixtureCrateFile({
        path,
        crateFolders,
      },)
        ? []
        : [[
          path,
          byName,
        ],];
      return (rust.get(path,)
        ?.holdsTests
        === true) && (!isTestData(path,))
        && (!isFixtureCrateFile({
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
   The Kotlin test files of the tree.
   */
  const kotlinPaths = [...testFiles,]
    .filter(function isKotlin([, language,]: readonly [
      string,
      TestLanguage,
    ],): boolean {
      return language === 'kotlin';
    },)
    .map(function pathOf([path,]: readonly [
      string,
      TestLanguage,
    ],): string {
      return path;
    },);
  /**
   Their texts.
   */
  const kotlinTexts = await textsOf({
    tree,
    paths: kotlinPaths,
  },);
  /**
   The facts of every Kotlin test file.
   */
  const kotlin = new Map<string, KotlinFacts>([...kotlinTexts,]
    .map(function factsOfKotlin([path, text,]: readonly [
      string,
      string,
    ],): readonly [
      string,
      KotlinFacts,
    ] {
      return [
        path,
        kotlinFactsOf({ sourceText: text, },),
      ];
    },),);
  /**
   Every target that runs something.
   */
  const targets = [...texts,].filter(function isTaskFile([path,]: readonly [
    string,
    string,
  ],): boolean {
    return posix.basename(path,) === 'BUILD';
  },)
    .flatMap(function targetsOfFile([path, text,]: readonly [
      string,
      string,
    ],): readonly TaskTarget[] {
      return taskTargetsOf({
        folder: path === 'BUILD' ? '' : posix.dirname(path,),
        buildText: text,
      },);
    },);
  return {
    paths,
    packages,
    names,
    targets,
    crates: new Map([...texts.keys(),].filter(function isCrate(path,): boolean {
      return posix.basename(path,) === 'Cargo.toml';
    },)
      .flatMap(function crateAt(path,): [
        string,
        CargoManifest,
      ][] {
        return parsed({
          path,
          parse: cargoManifestOf,
        },)
          .map(function atFolder(manifest,): [
            string,
            CargoManifest,
          ] {
            return [
              posix.dirname(path,),
              manifest,
            ];
          },);
      },),),
    rust,
    kotlin,
    scripts: await scriptFactsFrom({
      tree,
      roots: [
        ...new Set([
          ...[...testFiles,].filter(function isScriptTest([, language,]: readonly [
            string,
            TestLanguage,
          ],): boolean {
            return language === 'typescript';
          },)
            .map(function pathOf([path,]: readonly [
              string,
              TestLanguage,
            ],): string {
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
      resolve: function resolveImport(
        specifier,
        importer,
      ): string {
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
