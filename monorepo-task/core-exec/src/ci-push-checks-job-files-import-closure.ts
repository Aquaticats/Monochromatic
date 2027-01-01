/**
 The files a job's programs import, directly or through other files: the exact files from the commit's tree, or, without
 the tree's paths and workspace packages, each relative import and each imported package's source folder. An import of types
 alone does not count, because the program that runs does not have it.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import { treePathsOf, } from './ci-push-checks-git.ts';
import {
  workspacePackagesOf,
  type WorkspacePackageIndex,
} from './ci-push-checks-package-tests-import-paths.ts';
import { specifiersAProgramLoads, } from './ci-push-checks-modules-a-program-loads.ts';
import { importResolutionOf, } from './ci-push-checks-package-tests-import-resolution.ts';
import type { ManifestFile, } from './ci-push-checks-manifests.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';

/**
 What following one file's imports found.
 */
type Imports = {
  /**
   The files its relative imports name.
   */
  readonly files: readonly string[];
  /**
   The workspace packages its other imports name.
   */
  readonly packages: readonly string[];
};

/**
 The files and workspace packages one program imports.

 @param path - the program's repository-relative path

 @param text - its text

 @returns the files its relative imports name and the packages its scoped ones do

 @example
 ```ts
 importsOf({ path: 'package/a/b/src/c.ts', text: "import './d.ts';" }); // { files: ['package/a/b/src/d.ts'], packages: [] }
 ```
 */
function importsOf({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): Imports {
  /**
   Every specifier the program loads.
   */
  const specifiers = specifiersAProgramLoads(text,);
  return {
    files: specifiers.filter(function isRelative(specifier: string,): boolean {
      return specifier.startsWith('.',);
    },)
      .map(function fileOf(specifier: string,): string {
        return posix.join(
          posix.dirname(path,),
          specifier,
        );
      },),
    packages: specifiers.filter(function isScoped(specifier: string,): boolean {
      return specifier.startsWith('@',);
    },)
      .map(function packageOf(specifier: string,): string {
        return specifier.split('/',)
          .slice(
          0,
          2,
          )
          .join('/',);
      },),
  };
}

/**
 What resolves the files a job's programs import against one commit's tree: its paths and its workspace packages.
 */
export type JobFileResolution = {
  /**
   Every path the commit's tree holds.
   */
  readonly paths: ReadonlySet<string>;
  /**
   The workspace packages of the commit.
   */
  readonly packages: WorkspacePackageIndex;
};

/**
 The tree's paths and workspace packages at one commit, which resolve the files a job's programs import.

 @param runner - runs Git on the commit

 @param commit - the commit under test

 @param manifests - the commit's manifest files

 @returns the commit's paths and workspace packages

 @example
 ```ts
 await jobFileResolutionOf({ runner, commit: 'HEAD', manifests });
 ```
 */
export async function jobFileResolutionOf({
  runner,
  commit,
  manifests,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
  readonly manifests: readonly ManifestFile[];
},): Promise<JobFileResolution> {
  return {
    paths: new Set(await treePathsOf({
      runner,
      commit,
    },),),
    packages: workspacePackagesOf(manifests,),
  };
}

/**
 The files one import of a program reaches: the file it names, and every file of a package of this workspace whose import
 no export map leads to a file, so that a form this cannot follow counts for too much and never for nothing.

 @param from - the importing file

 @param specifier - what it imports

 @param resolution - the tree's paths and workspace packages

 @returns the files, none for a registry's package and for a relative import of a file the commit does not hold

 @example
 ```ts
 filesReachedBy({ from: 'package/a/b/src/c.ts', specifier: './d.ts', resolution }); // ['package/a/b/src/d.ts']
 ```
 */
function filesReachedBy({
  from,
  specifier,
  resolution,
}: {
  readonly from: string;
  readonly specifier: string;
  readonly resolution: JobFileResolution;
},): readonly string[] {
  /**
   What the import resolves to.
   */
  const found = importResolutionOf({
    from,
    specifier,
    paths: resolution.paths,
    packages: resolution.packages,
  },);
  if (found.kind === 'file') return [found.file,];
  if (found.kind === 'own-built') return found.file === undefined ? [] : [found.file,];
  /**
   The scope and the name of the package the import names.
   */
  const [
    scope = '',
    name = '',
  ] = specifier.split('/',);
  /**
   The package whose files all count.
   */
  const folder = found.kind === 'unmapped-built'
    ? found.folder
    : resolution.packages
      .byName
      .get(`${scope}/${name}`,)
      ?.folder;
  if (folder === undefined) return [];
  return [...resolution.paths,].filter(function isOfPackage(path: string,): boolean {
    return path.startsWith(`${folder}/`,);
  },);
}

/**
 The files some programs import, directly or through other files, resolved against the tree's paths and the workspace
 packages' export maps.

 @param entries - the programs started

 @param textsOf - reads the files of the commit under test, leaving out what it does not hold

 @param resolution - the tree's paths and workspace packages

 @returns each file the programs import, and no whole package source folder

 @example
 ```ts
 await exactImportClosureOf({ entries: ['package/a/b/src/c.ts'], textsOf, resolution });
 ```
 */
async function exactImportClosureOf({
  entries,
  textsOf,
  resolution,
}: {
  readonly entries: readonly string[];
  readonly textsOf: (paths: readonly string[],) => Promise<ReadonlyMap<string, string>>;
  readonly resolution: JobFileResolution;
},): Promise<readonly string[]> {
  /**
   The files found so far.
   */
  const files = new Set(entries,);
  /**
   The files still to read, one wave of imports at a time.
   */
  const wave = { paths: [...new Set(entries,),], };
  /* oxlint-disable eslint/no-await-in-loop -- each wave of files is named by the one before it. */
  while (wave.paths
    .length
    > 0) {
    /**
     This wave's texts.
     */
    const texts = await textsOf(wave.paths,);
    /**
     The files the next wave reads.
     */
    const next: string[] = [];
    for (const [path, text,] of texts) {
      files.add(path,);
      for (const specifier of specifiersAProgramLoads(text,)) {
        for (const reached of filesReachedBy({
          from: path,
          specifier,
          resolution,
        },)) {
          if (files.has(reached,)) continue;
          files.add(reached,);
          next.push(reached,);
        }
      }
    }
    wave.paths = next;
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return [...files,];
}

/**
 The programs some entries start and everything they import, as paths of this repository: a file for each relative import,
 and the source folder of each workspace package imported by name. With a resolution, the exact files the imports reach
 are returned instead, with no whole source folder.

 @param entries - the programs started

 @param textsOf - reads the files of the commit under test, leaving out what it does not hold

 @param folderOfName - the folder of each workspace package by name

 @param resolution - the tree's paths and workspace packages, which makes the closure exact files

 @returns each file, and, without a resolution, each imported package's source folder with a closing `/`

 @example
 ```ts
 await importClosureOf({ entries: ['package/a/b/src/c.ts'], textsOf, folderOfName });
 ```
 */
export async function importClosureOf({
  entries,
  textsOf,
  folderOfName,
  resolution,
}: {
  readonly entries: readonly string[];
  readonly textsOf: (paths: readonly string[],) => Promise<ReadonlyMap<string, string>>;
  readonly folderOfName: ReadonlyMap<string, string>;
  readonly resolution?: JobFileResolution;
},): Promise<readonly string[]> {
  if (resolution !== undefined) return await exactImportClosureOf({
    entries,
    textsOf,
    resolution,
  },);
  /**
   The files found so far.
   */
  const files = new Set<string>();
  /**
   The package source folders found so far.
   */
  const folders = new Set<string>();
  /**
   The files still to read, one wave of imports at a time.
   */
  const wave = { paths: [...new Set(entries,),], };
  /* oxlint-disable eslint/no-await-in-loop -- each wave of files is named by the one before it. */
  while (wave.paths
    .length
    > 0) {
    /**
     This wave's texts.
     */
    const texts = await textsOf(wave.paths,);
    for (const path of texts.keys()) files.add(path,);
    /**
     What this wave imports.
     */
    const imported = [...texts.keys(),].map(function importsOfFile(path: string,): Imports {
      return importsOf({
        path,
        text: texts.get(path,) ?? '',
      },);
    },);
    for (const found of imported) {
      for (const name of found.packages) {
        /**
         The folder of a package of this workspace, or nothing for one from a registry.
         */
        const folder = folderOfName.get(name,);
        if (folder !== undefined) folders.add(`${folder}/src/`,);
      }
    }
    wave.paths = [
      ...new Set(imported.flatMap(function filesOfImports(found: Imports,): readonly string[] {
        return found.files;
      },),),
    ].filter(function isUnread(path: string,): boolean {
      return !files.has(path,);
    },);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return [
    ...files,
    ...folders,
  ];
}
