/**
 What the Oxlint package check has to build before it lints a package: only the output its linted TypeScript imports.

 Oxlint's type-aware rules read the TypeScript project of a package, including the unit tests that import the package's
 built files and the workspace packages a source file imports through a package's own export map. A package whose
 sources reach neither its own built output nor a dependency's built output is linted from its sources alone.

 This module runs inside the push-checks quick job, so it imports `node:` builtins and sibling modules only. It reads
 TypeScript import specifiers with a small linear scanner rather than a parser so a fresh checkout needs no dependency.

 @module
 */

import { join, } from 'node:path';

import { importSpecifiersOf as scanImportSpecifiersOf, } from './ci-push-checks-oxlint-import-specifiers.ts';
import {
  noteBareImport,
  noteRelativeImport,
  type OxlintBuildNeed,
} from './ci-push-checks-oxlint-import-resolution.ts';
import {
  folderEntriesOf,
  textIfPresent,
  workspacePackagesOf,
} from './ci-push-checks-oxlint-workspace-packages.ts';

//region The answer a package's imports give

/**
 What one package's linted TypeScript imports need built before the linter can judge it.

 `ownOutput` is true when a source file imports a path this package's build writes, or a generated source module the
 checkout has never written. `dependencyFolders` names the workspace packages whose built export map target a source
 imports.
 */
export type OxlintBuildNeeds = {
  /**
   Whether this package's own build output or generated source is imported.
   */
  readonly ownOutput: boolean;
  /**
   Whether a relative import names a module the checkout does not hold, which a build step writes first.
   */
  readonly generatedSource: boolean;
  /**
   Repository-relative folders of workspace packages whose built export target is imported.
   */
  readonly dependencyFolders: readonly string[];
};

/**
 What a package with no import of built output needs.

 @returns the empty need
 */
function noBuildNeeds(): OxlintBuildNeeds {
  return {
    ownOutput: false,
    generatedSource: false,
    dependencyFolders: [],
  };
}

//endregion The answer a package's imports give

//region Reading TypeScript import specifiers

/**
 The extensions this scanner reads as TypeScript sources, which are the extensions oxlint lints.
 */
const TYPESCRIPT_EXTENSIONS: readonly string[] = [
  '.ts',
  '.tsx',
  '.mts',
  '.cts',
];

/**
 Folders under a package that hold no linted source: installed dependencies, build output, and ignored scratch or
 generated folders.
 */
const SKIPPED_FOLDERS: ReadonlySet<string> = new Set([
  'node_modules',
  'dist',
  'bundle',
  '.cache',
  'uses',
]);

//endregion Reading TypeScript import specifiers

//region Computing what a package's lint needs

/**
 What a package with no import of built output needs.

 @returns the empty build need
 */
function emptyNeed(): OxlintBuildNeed {
  return {
    ownOutput: false,
    generatedSource: false,
    dependencyFolders: new Set<string>(),
  };
}

/**
 Lists the TypeScript files under one package that oxlint reads, skipping output and dependency folders.

 @param folderAbs - the package's absolute folder

 @returns each file path
 */
async function typescriptFilesOf({ folderAbs, }: { readonly folderAbs: string; },): Promise<readonly string[]> {
  /**
   Files collected so far.
   */
  const files: string[] = [];
  /**
   Folders still to walk.
   */
  const pending: string[] = [folderAbs,];
  /* oxlint-disable eslint/no-await-in-loop -- the directory walk reads one wave of folders at a time: each wave's folders are listed before their children are pushed. */
  while (pending.length > 0) {
    /**
     The folders of this wave, taken from the stack at once.
     */
    const wave = pending.splice(
      0,
    );
    /**
     Each folder of the wave and its entries, empty when it cannot be read.
     */
    const listings = await Promise.all(wave.map(async function listingOf(folder,) {
      return {
        folder,
        entries: await folderEntriesOf({ path: folder, },),
      };
    },),);
    for (const listing of listings) {
      for (const entry of listing.entries) {
        if (entry.isSymbolicLink()) continue;
        if (entry.isDirectory()) {
          if (SKIPPED_FOLDERS.has(entry.name,)) continue;
          pending.push(join(
            listing.folder,
            entry.name,
          ),);
          continue;
        }
        if (!entry.isFile()) continue;
        if (!TYPESCRIPT_EXTENSIONS.some(function isTypeScript(extension,) {
          return entry.name
            .endsWith(extension,);
        },)) continue;
        files.push(join(
          listing.folder,
          entry.name,
        ),);
      }
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  files.sort(function byPath(
    left,
    right
  ) {
    return left.localeCompare(right,);
  },);
  return files;
}

/**
 Reads every import specifier of one TypeScript source, skipping comments, strings and template literals.

 @param text - one TypeScript file's text

 @returns each specifier the file imports, in source order

 @example
 ```ts
 importSpecifiersOf({ text: `import { a } from './a.ts';\n` }); // ['./a.ts']
 ```
 */
export function importSpecifiersOf({ text, }: { readonly text: string; },): readonly string[] {
  return scanImportSpecifiersOf({ text, },);
}

/**
 Computes what one package's linted TypeScript imports need built before oxlint can judge it.

 @param folder - repository-relative package folder

 @param cwd - the checkout root

 @returns what to build, empty when the package is linted from its sources

 @example
 ```ts
 await oxlintBuildNeeds({ folder: 'package/array-at/core', cwd: process.cwd(), });
 ```
 */
export async function oxlintBuildNeeds({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<OxlintBuildNeeds> {
  /**
   The package's absolute folder.
   */
  const folderAbs = join(
    cwd,
    folder,
  );
  /**
   TypeScript files the package holds, empty when the folder is absent.
   */
  const files = await typescriptFilesOf({ folderAbs, },);
  if (files.length === 0) return noBuildNeeds();
  /**
   The workspace packages whose manifests resolve bare imports.
   */
  const packages = await workspacePackagesOf({ cwd, },);
  /**
   The need accumulated from each file's imports.
   */
  const fileNeeds = await Promise.all(files.map(async function needsOfFile(file,): Promise<OxlintBuildNeed> {
    /**
     The file's text, empty when it cannot be read.
     */
    const text = await textIfPresent({ path: file, },);
    /**
     The need this file's imports give.
     */
    const fileNeed = emptyNeed();
    if (text === '') return fileNeed;
    /**
     The specifiers this file imports.
     */
    const specifiers = scanImportSpecifiersOf({ text, },);
    await Promise.all(specifiers.filter(function isRelative(relativeSpecifier,) {
      return relativeSpecifier.startsWith('.',);
    },)
      .map(async function noteRelative(relativeSpecifier,) {
        await noteRelativeImport({
          specifier: relativeSpecifier,
          file,
          folderAbs,
          cwd,
          packages,
          need: fileNeed,
        },);
      },),);
    for (const bareSpecifier of specifiers.filter(function isBare(candidate,) {
      return !candidate.startsWith('.',);
    },)) {
      noteBareImport({
        specifier: bareSpecifier,
        folder,
        packages,
        need: fileNeed,
      },);
    }
    return fileNeed;
  },),);
  /**
   The need accumulated over every file.
   */
  const need = emptyNeed();
  for (const fileNeed of fileNeeds) {
    need.ownOutput ||= fileNeed.ownOutput;
    need.generatedSource ||= fileNeed.generatedSource;
    for (const dependency of fileNeed.dependencyFolders) {
      need.dependencyFolders
        .add(dependency,);
    }
  }
  return {
    ownOutput: need.ownOutput,
    generatedSource: need.generatedSource,
    dependencyFolders: [...need.dependencyFolders,].toSorted(function byFolder(
      left,
      right
    ) {
      return left.localeCompare(right,);
    },),
  };
}

/**
 Whether one package's lint needs its own build output or generated source.

 @param folder - repository-relative package folder

 @param cwd - the checkout root

 @returns whether the package's own build is needed

 @example
 ```ts
 await packageNeedsOwnBuild({ folder: 'package/array-at/core', cwd: process.cwd(), });
 ```
 */
export async function packageNeedsOwnBuild({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<boolean> {
  /**
   What the package's imports need.
   */
  const needs = await oxlintBuildNeeds({
    folder,
    cwd,
  },);
  return needs.ownOutput || needs.generatedSource;
}

/**
 The workspace package folders whose built output one package's linted imports read.

 @param folder - repository-relative package folder

 @param cwd - the checkout root

 @returns the dependency folders, ordered

 @example
 ```ts
 await dependencyBuildFolders({ folder: 'package/array-at/core', cwd: process.cwd(), });
 ```
 */
export async function dependencyBuildFolders({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<readonly string[]> {
  /**
   What the package's imports need.
   */
  const needs = await oxlintBuildNeeds({
    folder,
    cwd,
  },);
  return needs.dependencyFolders;
}

//endregion Computing what a package's lint needs
