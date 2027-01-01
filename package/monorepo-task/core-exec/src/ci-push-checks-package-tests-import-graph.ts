/**
 The file import graph of one commit's package sources: which file imports which, resolved through relative paths,
 workspace package names and their manifests' `exports`, private `#` imports, built output mapped back to source, and
 literal paths to another package's built file or program.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { stripTypeScriptTypes, } from 'node:module';
import { posix, } from 'node:path';

import { importSpecifiersOf, } from './ci-push-checks-oxlint-import-specifiers.ts';
import {
  addImporter,
  addReader,
  noteLiteralPathEdges,
} from './ci-push-checks-package-tests-import-paths-in-source.ts';
import type { ManifestFile, } from './ci-push-checks-manifests.ts';
import {
  isCodeFilePath,
  isParsedTypeScriptPath,
  workspaceFolderOf,
  workspacePackagesOf,
  type WorkspacePackageIndex,
} from './ci-push-checks-package-tests-import-paths.ts';
import {
  documentationPageReadingOf,
  isDocumentationPagePath,
} from './ci-push-checks-package-tests-documentation-page-readers.ts';
import { importResolutionOf, } from './ci-push-checks-package-tests-import-resolution.ts';
import {
  NOTHING_FOUND,
  present,
} from './ci-push-checks-types.ts';
import {
  basenameIndexOf,
  builtEntriesByFolderOf,
  documentationBasenameIndexOf,
  mentionedFilesOf,
} from './ci-push-checks-package-tests-mentioned-files.ts';

//region Constants

/**
 The syntax error code Node answers for TypeScript it cannot parse.
 */
const INVALID_TYPESCRIPT_SYNTAX = 'ERR_INVALID_TYPESCRIPT_SYNTAX';

/**
 The syntax error code Node answers for valid TypeScript that its strip-only mode does not transform.
 */
const UNSUPPORTED_TYPESCRIPT_SYNTAX = 'ERR_UNSUPPORTED_TYPESCRIPT_SYNTAX';

/**
 The import graph of one commit's package files.
 */
export type ImportGraph = {
  /**
   Every path the commit's tree holds.
   */
  readonly paths: ReadonlySet<string>;
  /**
   Each importing file's resolved imports, in source order.
   */
  readonly importsOf: ReadonlyMap<string, readonly string[]>;
  /**
   Each imported file's importers, in the order the files were scanned.
   */
  readonly importersOf: ReadonlyMap<string, readonly string[]>;
  /**
   Each package folder whose built file or program another package's real import reaches, and the importing packages.
   */
  readonly builtPathReadersOf: ReadonlyMap<string, readonly string[]>;
  /**
   Each repository path another package names in text, and the package folders holding that text. Such an edge selects
   the naming package alone and is not followed through its users.
   */
  readonly literalPathNamingPackagesOf: ReadonlyMap<string, readonly string[]>;
  /**
   The package folders that hold a file the graph could not parse, so the present rule decides for them.
   */
  readonly unparseablePackages: ReadonlySet<string>;
  /**
   The package folders that hold an import the graph could not resolve, so the present rule decides for them.
   */
  readonly unresolvedPackages: ReadonlySet<string>;
  /**
   The package folders whose manifest could not be read as a package.
   */
  readonly unreadableManifestFolders: ReadonlySet<string>;
  /**
   Each file's repository paths mentioned in its strings and templates.
   */
  readonly mentionsOf: ReadonlyMap<string, readonly string[]>;
  /**
   The files whose import of a built file could not be mapped to a source entry by the package's configuration.
   */
  readonly unmappedBuildFiles: ReadonlySet<string>;
  /**
   The package folders holding a file that reads pages in a form the scan cannot place, with one such file each.
   */
  readonly documentationPageReaderFallbackFolders: ReadonlyMap<string, string>;
};

/**
 Whether a TypeScript file's syntax is one the graph can trust.

 @param path - the file's repository-relative path

 @param text - the file's text

 @returns whether Node's TypeScript parser accepts it, or reports only a construct outside strip-only mode

 @example
 ```ts
 isParsableTypeScript({ path: 'package/a/core/src/index.ts', text: 'export const a = 1;' }); // true
 ```
 */
function isParsableTypeScript({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): boolean {
  if (!isParsedTypeScriptPath(path,)) return true;
  try {
    stripTypeScriptTypes(
      text,
      { mode: 'strip', },
    );
    return true;
  }
  catch (error) {
    if (!Error.isError(error,)) return false;
    if (!('code' in error)) return false;
    return error.code === UNSUPPORTED_TYPESCRIPT_SYNTAX;
  }
}

/**
 The import graph of one commit's package sources.

 @param paths - every path the commit's tree holds

 @param texts - the text of each package source file the commit holds

 @param manifests - the commit's manifest files

 @returns the file and package edges, and the package folders whose files or imports made the graph unsure

 @example
 ```ts
 importGraphOf({ paths: ['package/a/core/src/index.ts'], texts: new Map([['package/a/core/src/index.ts', "import './b.ts';"]]), manifests: [] });
 ```
 */
export function importGraphOf({
  paths,
  texts,
  manifests,
}: {
  readonly paths: Iterable<string>;
  readonly texts: ReadonlyMap<string, string>;
  readonly manifests: readonly ManifestFile[];
},): ImportGraph {
  /**
   Every path the commit's tree holds.
   */
  const pathSet = new Set<string>(paths,);
  /**
   The workspace packages the manifests declare.
   */
  const packages = workspacePackagesOf(manifests,);
  /**
   Each package's built file sources, read from its rolldown configuration.
   */
  const builtEntriesByFolder = builtEntriesByFolderOf({
    folders: packages.byFolder
      .keys(),
    texts,
    workspacePackageOf: function workspacePackageOf(folder: string,) {
      /**
       The package's manifest entry, when the commit declares one.
       */
      const workspacePackage = packages.byFolder
        .get(folder,);
      return workspacePackage === undefined ? NOTHING_FOUND : present(workspacePackage,);
    },
  },);
  /**
   Every package file by its base name, for mentions that name a file without a folder.
   */
  const basenameIndex = basenameIndexOf(pathSet,);
  /**
   Every documentation page in the commit, in path order.
   */
  const documentationPages = [...pathSet,].filter(function isPage(path: string,): boolean {
    return isDocumentationPagePath(path,);
  },)
    .toSorted();
  /**
   Every documentation page by its base name, for bare page names.
   */
  const documentationBasenameIndex = documentationBasenameIndexOf(pathSet,);
  /**
   The package folders holding a page reader the scan cannot place.
   */
  const documentationPageReaderFallbackFolders = new Map<string, string>();
  /**
   The mentions of each file.
   */
  const mentions = new Map<string, string[]>();
  /**
   The files whose built import could not be mapped to a source entry.
   */
  const unmappedBuildFiles = new Set<string>();
  /**
   The importers of each file.
   */
  const importers = new Map<string, Set<string>>();
  /**
   The forward imports of each file.
   */
  const imports = new Map<string, string[]>();
  /**
   The package readers of each package's built paths that real imports reach.
   */
  const readers = new Map<string, Set<string>>();
  /**
   The naming packages of each repository path another package's text names.
   */
  const literalNamed = new Map<string, Set<string>>();
  /**
   The package folders holding a file the graph could not parse.
   */
  const unparseablePackages = new Set<string>();
  /**
   The package folders holding an import the graph could not resolve.
   */
  const unresolvedPackages = new Set<string>(packages.unreadableFolders,);
  for (const path of pathSet) {
    /**
     The package folder this path sits in, when it sits in one.
     */
    const folder = workspaceFolderOf(path,);
    if ((!folder.present) || (!isCodeFilePath(path,))
      || (!packages.byFolder
        .has(folder.value,))) continue;
    /**
     The file's text, when the tree read it.
     */
    const text = texts.get(path,);
    if (text === undefined) {
      unparseablePackages.add(folder.value,);
      continue;
    }
    if (!isParsableTypeScript({
      path,
      text,
    },)) unparseablePackages.add(folder.value,);
    /**
     The files this file imports.
     */
    const targets: string[] = [];
    for (const specifier of importSpecifiersOf({ text, },)) {
      /**
       The resolution of one specifier.
       */
      const resolution = importResolutionOf({
        from: path,
        specifier,
        paths: pathSet,
        packages,
        builtEntriesByFolder,
      },);
      if (resolution.kind === 'file') {
        if (resolution.unconfirmedBuilt === true) unmappedBuildFiles.add(path,);
        targets.push(resolution.file,);
        addImporter({
          importers,
          imported: resolution.file,
          importer: path,
        },);
      }
      else if (resolution.kind === 'own-built') {
        if ((resolution.file === undefined) || (resolution.unconfirmedBuilt === true)) unmappedBuildFiles.add(path,);
        if (resolution.file !== undefined) {
          targets.push(resolution.file,);
          addImporter({
            importers,
            imported: resolution.file,
            importer: path,
          },);
        }
      }
      else if (resolution.kind === 'unmapped-built') {
        unmappedBuildFiles.add(path,);
        if (packages.byFolder
          .has(resolution.folder,)) addReader({
            readers,
            target: resolution.folder,
            importer: folder.value,
          },);
      }
      else if (resolution.kind === 'unresolved') unresolvedPackages.add(folder.value,);
    }
    imports.set(
      path,
      targets,
    );
    /**
     The repository files this file mentions in its strings and templates.
     */
    const mentioned = new Set(mentionedFilesOf({
      path,
      text,
      paths: pathSet,
      basenameIndex,
      documentationBasenameIndex,
      builtEntriesByFolder,
    },),);
    /**
     How this file reads pages without naming one, when it does.
     */
    const pageReading = documentationPageReadingOf({
      path,
      text,
    },);
    if (pageReading.scope === 'unrecognized') {
      if (!documentationPageReaderFallbackFolders.has(folder.value,)) {
        documentationPageReaderFallbackFolders.set(
          folder.value,
          path,
        );
      }
    }
    else if (pageReading.scope !== 'none') {
      /**
       The package folder prefix when the reader is limited to its own package.
       */
      const ownPrefix = `${folder.value}/`;
      for (const page of documentationPages) {
        if ((pageReading.scope === 'package') && (!page.startsWith(ownPrefix,))) continue;
        mentioned.add(page,);
      }
    }
    if (mentioned.size > 0) mentions.set(
      path,
      [...mentioned,],
    );
    // A page named or read in another package selects the naming package alone.
    for (const target of mentioned) {
      if (!isDocumentationPagePath(target,)) continue;
      /**
       The package folder the named page sits in.
       */
      const targetFolder = workspaceFolderOf(target,);
      if ((!targetFolder.present) || (targetFolder.value === folder.value)) continue;
      /**
       The naming packages already recorded for the page.
       */
      const naming = literalNamed.get(target,);
      if (naming === undefined) literalNamed.set(
        target,
        new Set([folder.value,],),
      );
      else naming.add(folder.value,);
    }
    noteLiteralPathEdges({
      path,
      text,
      paths: pathSet,
      packages,
      literalNamed,
    },);
  }
  /**
   Every import map converted to readonly arrays.
   */
  const importsOf = new Map<string, readonly string[]>(imports,);
  /**
   Every importer set converted to readonly arrays.
   */
  const importersOf = new Map<string, readonly string[]>();
  for (const [path, readersOfPath,] of importers) importersOf.set(
    path,
    [...readersOfPath,],
  );
  /**
   Every package reader set converted to readonly arrays.
   */
  const builtPathReadersOf = new Map<string, readonly string[]>();
  for (const [folder, readerFolders,] of readers) builtPathReadersOf.set(
    folder,
    [...readerFolders,],
  );
  /**
   Every literal path naming package set converted to readonly arrays.
   */
  const literalPathNamingPackagesOf = new Map<string, readonly string[]>();
  for (const [target, namingPackages,] of literalNamed) literalPathNamingPackagesOf.set(
    target,
    [...namingPackages,],
  );
  return {
    paths: pathSet,
    importsOf,
    importersOf,
    builtPathReadersOf,
    literalPathNamingPackagesOf,
    unparseablePackages,
    unresolvedPackages,
    unreadableManifestFolders: packages.unreadableFolders,
    mentionsOf: mentions,
    unmappedBuildFiles,
    documentationPageReaderFallbackFolders,
  };
}

/**
 The import graph of one commit, reading the texts of its package source files with the caller's reader.

 @param paths - every path the commit's tree holds

 @param textsOf - reads the text of the named files, leaving out what the commit does not hold

 @param manifests - the commit's manifest files

 @returns the import graph

 @example
 ```ts
 await importGraphOfCommit({ paths, textsOf, manifests });
 ```
 */
export async function importGraphOfCommit({
  paths,
  textsOf,
  manifests,
}: {
  readonly paths: Iterable<string>;
  readonly textsOf: (paths: readonly string[],) => Promise<ReadonlyMap<string, string>>;
  readonly manifests: readonly ManifestFile[];
},): Promise<ImportGraph> {
  /**
   Every path the commit's tree holds.
   */
  const pathList = [...paths,];
  /**
   Every package source file whose text the graph reads.
   */
  const codePaths = pathList.filter(function isPackageCode(path: string,): boolean {
    return isCodeFilePath(path,)
      && workspaceFolderOf(path,)
        .present;
  },);
  /**
   The text of each package source file.
   */
  const texts = await textsOf(codePaths,);
  return importGraphOf({
    paths: pathList,
    texts,
    manifests,
  },);
}

/**
 Every file that imports one of some files, directly or through other files.

 @param files - the changed files

 @param graph - the import graph of the commit

 @returns every importing file reached, in the order it was reached

 @example
 ```ts
 importersClosureOf({ files: ['package/a/core/src/b.ts'], graph });
 ```
 */
export function importersClosureOf({
  files,
  graph,
}: {
  readonly files: Iterable<string>;
  readonly graph: ImportGraph;
},): ReadonlySet<string> {
  /**
   The importing files found so far.
   */
  const found = new Set<string>();
  /**
   The files whose importers still have to be followed.
   */
  const pending = [...files,];
  while (pending.length > 0) {
    /**
     The file taken off the stack.
     */
    const current = pending.pop() ?? '';
    for (const importer of graph.importersOf
      .get(current,)
      ?? []) {
      if (found.has(importer,)) continue;
      found.add(importer,);
      pending.push(importer,);
    }
  }
  return found;
}

//endregion The graph
