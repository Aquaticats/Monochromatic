/**
 Reading the repository paths source files name in strings and `new URL(..., import.meta.url)` expressions as edges of
 the import graph: a file named outright, a built path mapped to source, or a package folder named whole.

 Imports only `node:` builtins and sibling modules that do, because the plan runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import {
  builtSourceOf,
  withoutQueryOrHash,
  workspaceFolderOf,
  type WorkspacePackageIndex,
} from './ci-push-checks-package-tests-import-paths.ts';
import { tokenizeSource, } from './import-specifier-tokenizer.ts';

/**
 How many tokens sit before the first argument of a `new URL(..., import.meta.url)` expression.
 */
const URL_ARGUMENT_TOKENS_BEFORE = 3;

/**
 The number of path parts in one package folder: `package`, its category and its name.
 */
const PACKAGE_FOLDER_PARTS = 3;

/**
 Adds one edge from an imported file to its importer.

 @param importers - the loaded graph's importers, by imported file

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

 @param readers - the graph's readers, by target package folder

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
 Whether one character can sit in a package path a string names.

 @param character - the character to test

 @returns whether it can sit inside a package path

 @example
 ```ts
 isPackagePathCharacter('a'); // true
 ```
 */
function isPackagePathCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '.')
    || (character === '_')
    || (character === '-')
    || (character === '/');
}

/**
 The repository paths a string names, each starting at its package folder.

 @param token - the string token's text

 @returns each path the string names

 @example
 ```ts
 packagePathsInToken('../../../logger/core/dist/final/node/index.mjs'); // ['../../logger/core/dist/final/node/index.mjs']
 ```
 */
function packagePathsInToken(token: string,): readonly string[] {
  /**
   The paths found so far.
   */
  const found: string[] = [];
  for (let start = token.indexOf(
    'package/',
    0,
  ); start !== (-1);) {
    /**
     The end of the path characters after that prefix.
     */
    let end = start + 'package/'.length;
    for (; (end < token.length) && isPackagePathCharacter(token.charAt(end,),); end += 1);
    /**
     The candidate path the scan found.
     */
    const candidate = token.slice(
      start,
      end,
    );
    /**
     The candidate's path parts.
     */
    const parts = candidate.split('/',);
    if ((parts.length >= (PACKAGE_FOLDER_PARTS + 1))
      && (parts.slice(PACKAGE_FOLDER_PARTS,)
        .join('/')
        .length
        > 0)) found.push(candidate,);
    start = token.indexOf(
      'package/',
      Math.max(
        end,
        start + 1,
      ),
    );
  }
  return found;
}

/**
 The text without trailing slashes, followed by one slash.

 @param text - the folder text

 @returns the folder prefix with exactly one trailing slash

 @example
 ```ts
 folderPrefixOf('package/logger/core//'); // 'package/logger/core/'
 ```
 */
function folderPrefixOf(text: string,): string {
  /**
   The path parts without trailing empty parts.
   */
  const parts = text.split('/',);
  while (parts.at(-1,) === '') parts.pop();
  return `${parts.join('/')}/`;
}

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
  const clean = withoutQueryOrHash(token,);
  return posix.normalize(posix.join(
    posix.dirname(from,),
    clean,
  ),);
}

/**
 Where one path's trailing sentence punctuation starts.

 @param path - the path text

 @returns the index before any trailing punctuation, or its length when it has none

 @example
 ```ts
 trailingPunctuationStartOf('package/core/index.ts,'); // 23
 ```
 */
function trailingPunctuationStartOf(path: string,): number {
  for (let end = path.length; end > 0; end -= 1) {
    /**
     The character under the scan.
     */
    const character = path.charAt(end - 1,);
    if ((character !== '.') && (character !== ',')
      && (character !== ';')
      && (character !== ':')) return end;
  }
  return 0;
}

/**
 One path without trailing sentence punctuation.

 @param path - the path text

 @returns the path without trailing commas, periods, semicolons or colons

 @example
 ```ts
 trimTrailingPunctuationOf('package/logger/core/index.ts,'); // 'package/logger/core/index.ts'
 ```
 */
function trimTrailingPunctuationOf(path: string,): string {
  return path.slice(
    0,
    trailingPunctuationStartOf(path,),
  );
}

/**
 Adds one edge from a repository path a file names in text to the package holding that file. The edge chooses that
 package alone and stops there: the naming file's own users do not read the named path through it.

 @param named - the graph's naming packages, by named repository path

 @param target - the repository path the text names

 @param packageFolder - the package folder holding the file with the text

 @example
 ```ts
 addLiteralPathNamingPackage({ named, target: 'package/logger/core/src/index.ts', packageFolder: 'package/wg/cli-quicker' });
 ```
 */
function addLiteralPathNamingPackage({
  named,
  target,
  packageFolder,
}: {
  readonly named: Map<string, Set<string>>;
  readonly target: string;
  readonly packageFolder: string;
},): void {
  /**
   The naming packages already recorded for the path.
   */
  const held = named.get(target,);
  if (held === undefined) named.set(
    target,
    new Set([packageFolder,],),
  );
  else held.add(packageFolder,);
}

/**
 Adds the edges one repository path a file names carries: to the package holding the text for the file itself, for the
 source its built path maps to, or for the package whose built file it is. Each edge ends at that package and is not
 followed through the users of the naming file.

 @param named - the path the string names

 @param path - the naming file

 @param importerFolder - the naming file's package folder

 @param paths - every path the commit's tree holds

 @param packages - the workspace packages by name and folder

 @param literalNamed - the naming packages map being built

 @example
 ```ts
 noteNamedPath({ named: 'package/logger/core/dist/final/node/index.mjs', path: from, importerFolder: 'package/wg/cli-quicker', paths, packages, literalNamed });
 ```
 */
function noteNamedPath({
  named,
  path,
  importerFolder,
  paths,
  packages,
  literalNamed,
}: {
  readonly named: string;
  readonly path: string;
  readonly importerFolder: string;
  readonly paths: ReadonlySet<string>;
  readonly packages: WorkspacePackageIndex;
  readonly literalNamed: Map<string, Set<string>>;
},): void {
  /**
   The path without trailing punctuation a sentence around it may have left.
   */
  const candidates = [
    named,
    trimTrailingPunctuationOf(named,),
  ];
  for (const candidate of candidates) {
    if (paths.has(candidate,)) {
      /**
       The package folder the named file sits in, when one holds it.
       */
      const targetFolder = workspaceFolderOf(candidate,);
      if ((importerFolder !== '') && targetFolder.present
        && (targetFolder.value !== importerFolder)) addLiteralPathNamingPackage({
        named: literalNamed,
        target: candidate,
        packageFolder: importerFolder,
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
  if ((built.folder !== '')
    && packages.byFolder
      .has(built.folder,)) {
    if ((importerFolder !== '') && (built.folder !== importerFolder)) {
      if (built.file !== undefined) addLiteralPathNamingPackage({
        named: literalNamed,
        target: built.file,
        packageFolder: importerFolder,
      },);
      else {
        /**
         The folder prefix of the built file whose source could not be mapped.
         */
        const prefix = `${built.folder}/`;
        for (const pathInTree of paths) {
          if (!pathInTree.startsWith(prefix,)) continue;
          addLiteralPathNamingPackage({
            named: literalNamed,
            target: pathInTree,
            packageFolder: importerFolder,
          },);
        }
      }
    }
    return;
  }
  /**
   The workspace folder the named path sits in, when it sits in another one.
   */
  const folder = workspaceFolderOf(`${trimmed}/x`,);
  if ((!folder.present) || (folder.value === importerFolder)
    || (!packages.byFolder
      .has(folder.value,))) return;
  /**
   The folder prefix this string names, when it names a folder rather than a file.
   */
  const prefix = folderPrefixOf(trimmed,);
  if (trimmed.endsWith('/',) || (!paths.has(trimmed,))) {
    for (const pathInTree of paths) {
      if (!pathInTree.startsWith(prefix,)) continue;
      addLiteralPathNamingPackage({
        named: literalNamed,
        target: pathInTree,
        packageFolder: importerFolder,
      },);
    }
  }
}

/**
 Adds the edges from the repository paths one file names in its strings and in `new URL(..., import.meta.url)`
 expressions. Each edge chooses the package holding the text and stops at that package.

 @param path - the naming file

 @param text - the naming file's text

 @param paths - every path the commit's tree holds

 @param packages - the workspace packages by name and folder

 @param literalNamed - the naming packages map being built

 @example
 ```ts
 noteLiteralPathEdges({ path, text, paths, packages, literalNamed });
 ```
 */
export function noteLiteralPathEdges({
  path,
  text,
  paths,
  packages,
  literalNamed,
}: {
  readonly path: string;
  readonly text: string;
  readonly paths: ReadonlySet<string>;
  readonly packages: WorkspacePackageIndex;
  readonly literalNamed: Map<string, Set<string>>;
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
    for (const named of packagePathsInToken(token.text,)) {
      noteNamedPath({
        named,
        path,
        importerFolder: folderName,
        paths,
        packages,
        literalNamed,
      },);
    }
    /**
     Whether the token is the first argument of a `new URL(..., import.meta.url)` expression.
     */
    const isUrlArgument = (index >= URL_ARGUMENT_TOKENS_BEFORE)
      && (tokens[index - URL_ARGUMENT_TOKENS_BEFORE]
        ?.text
        === 'new')
      && (tokens[(index - URL_ARGUMENT_TOKENS_BEFORE) + 1]
        ?.text
        === 'URL')
      && (tokens[(index - URL_ARGUMENT_TOKENS_BEFORE) + 2]
        ?.text
        === '(');
    if ((token.kind === 'string')
      && token.text
        .startsWith('.',)
      && (isUrlArgument
        || token.text
          .includes('/dist/',)
        || token.text
          .includes('/bundle/',))) {
      noteNamedPath({
        named: literalPathOf({
          token: token.text,
          from: path,
        },),
        path,
        importerFolder: folderName,
        paths,
        packages,
        literalNamed,
      },);
    }
  }
}
