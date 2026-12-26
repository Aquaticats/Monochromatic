/**
 Reading the repository paths source files name in strings and `new URL(..., import.meta.url)` expressions as edges of
 the import graph: a file named outright, a built path mapped to source, or a package folder named whole.

 Imports only `node:` builtins and sibling modules that do, because the plan runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import {
  builtSourceOf,
  workspaceFolderOf,
  type WorkspacePackageIndex,
} from './ci-push-checks-package-tests-import-paths.ts';
import { tokenizeSource, } from './import-specifier-tokenizer.ts';

/**
 Adds one edge from an imported file to its importer.

 @param importers of the loaded graph, by imported file

 @param imported - the imported file

 @param importer - the importing file

 @example
 ```ts
 addImporter({ importers, imported: 'package/a/core/src/index.ts', importer: 'package/b/core/src/x.ts' });
 ```
 */
export function addImporter({
  importers,
  imported,
  importer,
}: {
  readonly importers: Map<string, Set<string>>;
  readonly imported: string;
  readonly importer: string;
},): void {
  /**
   The importers already recorded for the file.
   */
  const held = importers.get(imported,);
  if (held === undefined) importers.set(
    imported,
    new Set([importer,],),
  );
  else held.add(importer,);
}

/**
 Adds one package edge from a package whose built file another names to the package naming it.

 @param readers of the graph, by target package folder

 @param target - the package whose built file is named

 @param importer - the package that names it

 @example
 ```ts
 addReader({ readers, target: 'package/logger/core', importer: 'package/wg/cli-quicker' });
 ```
 */
export function addReader({
  readers,
  target,
  importer,
}: {
  readonly readers: Map<string, Set<string>>;
  readonly target: string;
  readonly importer: string;
},): void {
  /**
   The readers already recorded for the package.
   */
  const held = readers.get(target,);
  if (held === undefined) readers.set(
    target,
    new Set([importer,],),
  );
  else held.add(importer,);
}

/**
 The pattern of a repository path a string names, starting at its package folder.
 */
export const PACKAGE_PATH_PATTERN = /package\/[A-Za-z0-9._-]+\/[A-Za-z0-9._-]+\/[A-Za-z0-9._/\-]+/g;



/**
 The repository-relative path a relative string names from the file holding it.

 @param token - the string token's text

 @param from - the file holding the string

 @returns the repository-relative path

 @example
 ```ts
 literalPathOf({ token: '../../../logger/core/dist/final/node/index.mjs', from: 'package/wg/cli-quicker/src/x.ts' });
 ```
 */
function literalPathOf({
  token,
  from,
}: {
  readonly token: string;
  readonly from: string;
},): string {
  /**
   The string without a query or hash suffix.
   */
  const clean = token.split(/[?#]/,)[0] ?? token;
  return posix.normalize(posix.join(
    posix.dirname(from,),
    clean,
  ),);
}

/**
 Adds the edges one repository path a file names carries: to the file itself, or to the source its built path maps to,
 or to the package whose built file it is.

 @param options - the named path, the importing file and its folder, and the graph being built

 @example
 ```ts
 noteNamedPath({ named: 'package/logger/core/dist/final/node/index.mjs', path: from, importerFolder: 'package/wg/cli-quicker', paths, packages, importers, readers });
 ```
 */
function noteNamedPath({
  named,
  path,
  importerFolder,
  paths,
  packages,
  importers,
  readers,
}: {
  readonly named: string;
  readonly path: string;
  readonly importerFolder: string;
  readonly paths: ReadonlySet<string>;
  readonly packages: WorkspacePackageIndex;
  readonly importers: Map<string, Set<string>>;
  readonly readers: Map<string, Set<string>>;
},): void {
  /**
   The path without trailing punctuation a sentence around it may have left.
   */
  const candidates = [
    named,
    named.replace(/[.,;:]+$/, ''),
  ];
  for (const candidate of candidates) {
    if (paths.has(candidate,)) {
      addImporter({
        importers,
        imported: candidate,
        importer: path,
      },);
      return;
    }
  }
  /**
   The trimmed path the built-file mapping and folder checks read.
   */
  const trimmed = candidates[1] ?? named;
  /**
   The package folder and source file of a built path.
   */
  const built = builtSourceOf({
    builtPath: trimmed,
    paths,
  },);
  if ((built.folder !== '') && packages.byFolder.has(built.folder,)) {
    if ((importerFolder !== '') && (built.folder !== importerFolder)) addReader({
      readers,
      target: built.folder,
      importer: importerFolder,
    },);
    if (built.file !== undefined) addImporter({
      importers,
      imported: built.file,
      importer: path,
    },);
    return;
  }
  /**
   The workspace folder the named path sits in, when it sits in another one.
   */
  const folder = workspaceFolderOf(trimmed + '/x',);
  if (!folder.present || (folder.value === importerFolder) || (!packages.byFolder.has(folder.value,))) return;
  /**
   The folder prefix this string names, when it names a folder rather than a file.
   */
  const prefix = trimmed.replace(/[\/]+$/, '') + '/';
  if (trimmed.endsWith('/',) || (!paths.has(trimmed,))) {
    let noted = false;
    for (const pathInTree of paths) {
      if (!pathInTree.startsWith(prefix,)) continue;
      addImporter({
        importers,
        imported: pathInTree,
        importer: path,
      },);
      noted = true;
    }
    if (noted) return;
  }
}

/**
 Adds the edges from the repository paths one file names in its strings and in `new URL(..., import.meta.url)`
 expressions.

 @param options - the file, its text and the graph being built

 @example
 ```ts
 noteLiteralPathEdges({ path, text, paths, packages, importers, readers });
 ```
 */
export function noteLiteralPathEdges({
  path,
  text,
  paths,
  packages,
  importers,
  readers,
}: {
  readonly path: string;
  readonly text: string;
  readonly paths: ReadonlySet<string>;
  readonly packages: WorkspacePackageIndex;
  readonly importers: Map<string, Set<string>>;
  readonly readers: Map<string, Set<string>>;
},): void {
  /**
   The importing file's package folder.
   */
  const importerFolder = workspaceFolderOf(path,);
  /**
   The folder name the importer sits in.
   */
  const folderName = importerFolder.present ? importerFolder.value : '';
  /**
   Every token the file holds.
   */
  const tokens = tokenizeSource({ sourceText: text, },);
  for (let index = 0; index < tokens.length; index += 1) {
    /**
     The token under the scan.
     */
    const token = tokens[index];
    if ((token === undefined) || ((token.kind !== 'string') && (token.kind !== 'template'))) continue;
    for (const match of token.text.matchAll(PACKAGE_PATH_PATTERN,)) {
      noteNamedPath({
        named: match[0],
        path,
        importerFolder: folderName,
        paths,
        packages,
        importers,
        readers,
      },);
    }
    /**
     Whether the token is the first argument of a `new URL(..., import.meta.url)` expression.
     */
    const isUrlArgument = (index >= 3)
      && (tokens[index - 3]?.text === 'new')
      && (tokens[index - 2]?.text === 'URL')
      && (tokens[index - 1]?.text === '(');
    if ((token.kind === 'string')
      && token.text.startsWith('.',)
      && (isUrlArgument || token.text.includes('/dist/',) || token.text.includes('/bundle/',))) {
      noteNamedPath({
        named: literalPathOf({
          token: token.text,
          from: path,
        },),
        path,
        importerFolder: folderName,
        paths,
        packages,
        importers,
        readers,
      },);
    }
  }
}
