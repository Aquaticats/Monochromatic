/**
 The repository files one source file names in its string and template literals: a path it builds or reads, a fixture
 file it starts as a program, or a source file's name it mentions.

 A test reaches a changed file through a module it imports that mentions it as well as through a module that imports it
 directly. The paths are resolved against the commit's tree, and a name without a folder matches the files of the
 mentioning file's own package with that base name.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import { tokenizeSource, } from './import-specifier-tokenizer.ts';
import {
  builtEntrySourcesOfPackage,
  ROLLDOWN_BROWSER_CONFIG_NAME,
  ROLLDOWN_NODE_CONFIG_NAME,
  type BuiltEntrySources,
} from './ci-push-checks-package-tests-built-entries.ts';
import { isDocumentationPagePath, } from './ci-push-checks-package-tests-documentation-page-readers.ts';
import {
  type WorkspacePackage,
  withoutQueryOrHash,
  workspaceFolderOf,
} from './ci-push-checks-package-tests-import-paths.ts';
import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Constants

/**
 The separator between a package folder and a file's base name in the mention index.
 */
const INDEX_KEY_SEPARATOR = '\n';

//endregion Constants

//region The mention index

/**
 The files of each package by their base name, keyed by package folder and base name with a newline between.

 @param paths - every path the commit's tree holds

 @returns each package file's base name mapped to its paths

 @example
 ```ts
 basenameIndexOf(['package/a/core/src/foo.ts']).get('package/a/core\nfoo.ts');
 ```
 */
export function basenameIndexOf(paths: Iterable<string>,): ReadonlyMap<string, readonly string[]> {
  /**
   The paths found so far by package and base name.
   */
  const found = new Map<string, string[]>();
  for (const path of paths) {
    /**
     The package folder the path sits in, when it sits in one.
     */
    const folder = workspaceFolderOf(path,);
    if (!folder.present) continue;
    /**
     The file's base name.
     */
    const base = posix.basename(path,);
    /**
     The index key of this package and base name.
     */
    const key = `${folder.value}${INDEX_KEY_SEPARATOR}${base}`;
    /**
     The paths already listed under this key.
     */
    const held = found.get(key,);
    if (held === undefined) found.set(
      key,
      [path,],
    );
    else held.push(path,);
  }
  return found;
}

/**
 The documentation pages of each package by their base name, so a bare page name such as `README.md` reaches every
 package's page with that name.

 @param paths - every path the commit's tree holds

 @returns each page base name mapped to its paths

 @example
 ```ts
 documentationBasenameIndexOf(['package/a/core/README.md']).get('README.md');
 ```
 */
export function documentationBasenameIndexOf(paths: Iterable<string>,): ReadonlyMap<string, readonly string[]> {
  /**
   The paths found so far by page base name.
   */
  const found = new Map<string, string[]>();
  for (const path of paths) {
    if (!isDocumentationPagePath(path,)) continue;
    /**
     The page's base name.
     */
    const base = posix.basename(path,);
    /**
     The paths already listed under this base name.
     */
    const held = found.get(base,);
    if (held === undefined) found.set(
      base,
      [path,],
    );
    else held.push(path,);
  }
  return found;
}

//endregion The mention index

//region Reading the paths one file names

/**
 Whether one character can sit inside a path word a string names.

 @param character - the character under the scan

 @returns whether it can sit inside a path

 @example
 ```ts
 isPathWordCharacter('a'); // true
 ```
 */
function isPathWordCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '-')
    || (character === '.')
    || (character === '/');
}

/**
 The path-like words one string token holds, split at whitespace and punctuation a path does not carry.

 @param text - the string or template token's text

 @returns each candidate word

 @example
 ```ts
 pathWordsOf('node src/foo.ts --flag'); // ['node', 'src/foo.ts', '--flag']
 ```
 */
function pathWordsOf(text: string,): readonly string[] {
  /**
   The words found so far.
   */
  const words: string[] = [];
  /**
   The characters of the word under the scan.
   */
  let start = 0;
  for (let at = 0; at <= text.length; at += 1) {
    /**
     The character at this position, or an empty string at the end.
     */
    const character = text.charAt(at,);
    if ((at < text.length) && isPathWordCharacter(character,)) continue;
    if (at > start) words.push(text.slice(
      start,
      at,
    ),);
    start = at + 1;
  }
  return words;
}

/**
 One path without trailing sentence punctuation, when it carries one.

 @param path - the candidate path

 @returns the path without trailing periods, commas, semicolons or colons

 @example
 ```ts
 withoutTrailingPunctuation('foo.ts,',); // 'foo.ts'
 ```
 */
function withoutTrailingPunctuation(path: string,): string {
  for (let end = path.length; end > 0; end -= 1) {
    /**
     The character before the current end.
     */
    const character = path.charAt(end - 1,);
    if ((character !== '.') && (character !== ',')
      && (character !== ';')
      && (character !== ':')) return path.slice(
        0,
        end,
      );
  }
  return '';
}

/**
 The source file a built path maps to, when the package's Node build names it.

 @param builtPath - the repository-relative built path

 @param builtEntriesByFolder - each package's built entry sources

 @returns the source path, or an empty string when the built path maps to none

 @example
 ```ts
 builtSourceFor({ builtPath: 'package/a/core/dist/final/node/index.mjs', builtEntriesByFolder });
 ```
 */
function builtSourceFor({
  builtPath,
  builtEntriesByFolder,
}: {
  readonly builtPath: string;
  readonly builtEntriesByFolder: ReadonlyMap<string, BuiltEntrySources>;
}): string {
  /**
   The package folder the built path sits in, when one does.
   */
  const folder = workspaceFolderOf(`${builtPath}/x`,);
  if (!folder.present) return '';
  return builtEntriesByFolder.get(folder.value,)
    ?.sources
    .get(builtPath,)
    ?? '';
}

/**
 Adds one repository path to the found set when it exists or is a built file whose source exists.

 @param found - the paths found so far

 @param candidate - the candidate repository path

 @param paths - every path the commit's tree holds

 @param builtEntriesByFolder - each package's built entry sources

 @example
 ```ts
 addResolvedPath({ found, candidate: 'package/a/core/src/foo.ts', paths, builtEntriesByFolder });
 ```
 */
function addResolvedPath({
  found,
  candidate,
  paths,
  builtEntriesByFolder,
}: {
  readonly found: Set<string>;
  readonly candidate: string;
  readonly paths: ReadonlySet<string>;
  readonly builtEntriesByFolder: ReadonlyMap<string, BuiltEntrySources>;
}): void {
  /**
   The normalized candidate path.
   */
  const normalized = posix.normalize(candidate,);
  if (paths.has(normalized,)) {
    found.add(normalized,);
    return;
  }
  /**
   The source a built candidate maps to.
   */
  const source = builtSourceFor({
    builtPath: normalized,
    builtEntriesByFolder,
  },);
  if (source !== '') found.add(source,);
}

/**
 The repository files one string token mentions, resolved against the mentioning file's package and the commit's tree.

 @param tokenText - the string or template token's text

 @param from - the mentioning file

 @param paths - every path the commit's tree holds

 @param basenameIndex - each package file's base name mapped to its paths

 @param documentationBasenameIndex - each documentation page's base name mapped to its paths

 @param builtEntriesByFolder - each package's built entry sources

 @param found - the paths found so far

 @example
 ```ts
 noteMentionsInToken({ tokenText: 'src/foo.ts', from: 'package/a/core/src/x.unit.test.ts', paths, basenameIndex, documentationBasenameIndex, builtEntriesByFolder, found });
 ```
 */
function noteMentionsInToken({
  tokenText,
  from,
  paths,
  basenameIndex,
  documentationBasenameIndex,
  builtEntriesByFolder,
  found,
}: {
  readonly tokenText: string;
  readonly from: string;
  readonly paths: ReadonlySet<string>;
  readonly basenameIndex: ReadonlyMap<string, readonly string[]>;
  readonly documentationBasenameIndex: ReadonlyMap<string, readonly string[]>;
  readonly builtEntriesByFolder: ReadonlyMap<string, BuiltEntrySources>;
  readonly found: Set<string>;
}): void {
  /**
   The package folder the mentioning file sits in, or an empty string outside one.
   */
  const fromFolder = workspaceFolderOf(from,);
  /**
   The package folder's text, empty when outside one.
   */
  const folder = fromFolder.present ? fromFolder.value : '';
  for (const rawWord of pathWordsOf(tokenText,)) {
    /**
     The word with any query, hash or trailing sentence punctuation removed.
     */
    const word = withoutTrailingPunctuation(withoutQueryOrHash(rawWord,),);
    if ((word === '') || (word === '.')
      || (word === '..')
      || (word === './')
      || (word === '../')) continue;
    // A string may hold a repository path after some other text, as a message or command does.
    for (let start = word.indexOf('package/',);
      start !== (-1);
      start = word.indexOf(
        'package/',
        start + 'package/'.length,
      )) {
      addResolvedPath({
        found,
        candidate: word.slice(start,),
        paths,
        builtEntriesByFolder,
      },);
    }
    if (word.startsWith('./',) || word.startsWith('../',)) {
      addResolvedPath({
        found,
        candidate: posix.normalize(posix.join(
          posix.dirname(from,),
          word,
        ),),
        paths,
        builtEntriesByFolder,
      },);
    }
    else if (word.includes('/',)) {
      // A path written relative to the package root, to the file, or to the repository.
      addResolvedPath({
        found,
        candidate: word,
        paths,
        builtEntriesByFolder,
      },);
      if (folder !== '') addResolvedPath({
        found,
        candidate: `${folder}/${word}`,
        paths,
        builtEntriesByFolder,
      },);
      addResolvedPath({
        found,
        candidate: posix.normalize(posix.join(
          posix.dirname(from,),
          word,
        ),),
        paths,
        builtEntriesByFolder,
      },);
    }
    // A file name without a folder matches the file or files of the mentioning file's own package with that base name.
    if (folder !== '') {
      /**
       The word's base name.
       */
      const base = posix.basename(word,);
      for (const named of basenameIndex.get(`${folder}${INDEX_KEY_SEPARATOR}${base}`,) ?? []) {
        if (named !== from) found.add(named,);
      }
    }
    // A bare page name can mean another package's page, as README.md often does; selecting too much is safe.
    if (!word.includes('/',)) {
      /**
       The word's base name.
       */
      const base = posix.basename(word,);
      for (const named of documentationBasenameIndex.get(base,) ?? []) {
        if (named !== from) found.add(named,);
      }
    }
  }
}

/**
 The repository files one source file mentions in its string and template literals.

 @param path - the mentioning file's repository-relative path

 @param text - the mentioning file's text

 @param paths - every path the commit's tree holds

 @param basenameIndex - each package file's base name mapped to its paths

 @param documentationBasenameIndex - each documentation page's base name mapped to its paths, built from paths when absent

 @param builtEntriesByFolder - each package's built entry sources, including the mentioning package's configuration

 @returns each mentioned file, once

 @example
 ```ts
 mentionedFilesOf({ path: 'package/a/core/src/a.unit.test.ts', text: "spawn('node', ['src/prog.ts']);", paths, basenameIndex, builtEntriesByFolder });
 ```
 */
export function mentionedFilesOf({
  path,
  text,
  paths,
  basenameIndex,
  documentationBasenameIndex,
  builtEntriesByFolder,
}: {
  readonly path: string;
  readonly text: string;
  readonly paths: ReadonlySet<string>;
  readonly basenameIndex: ReadonlyMap<string, readonly string[]>;
  readonly documentationBasenameIndex?: ReadonlyMap<string, readonly string[]>;
  readonly builtEntriesByFolder: ReadonlyMap<string, BuiltEntrySources>;
}): ReadonlySet<string> {
  /**
   The paths found so far.
   */
  const found = new Set<string>();
  /**
   The documentation pages by base name.
   */
  const pagesByBase = documentationBasenameIndex ?? documentationBasenameIndexOf(paths,);
  for (const token of tokenizeSource({ sourceText: text, },)) {
    if ((token.kind !== 'string') && (token.kind !== 'template')) continue;
    noteMentionsInToken({
      tokenText: token.text,
      from: path,
      paths,
      basenameIndex,
      documentationBasenameIndex: pagesByBase,
      builtEntriesByFolder,
      found,
    },);
  }
  return found;
}

/**
 The source of every built entry of every readable package in one commit's texts.

 @param folders - each package folder

 @param texts - the commit's code file texts

 @param workspacePackageOf - reads one folder's workspace package, absent when its manifest is unreadable

 @returns each package's built entry sources

 @example
 ```ts
 builtEntriesByFolderOf({ folders: ['package/a/core'], texts, workspacePackageOf });
 ```
 */
export function builtEntriesByFolderOf({
  folders,
  texts,
  workspacePackageOf,
}: {
  readonly folders: Iterable<string>;
  readonly texts: ReadonlyMap<string, string>;
  readonly workspacePackageOf: (folder: string,) => Absence<WorkspacePackage>;
}): ReadonlyMap<string, BuiltEntrySources> {
  /**
   The built entries of each package found so far.
   */
  const result = new Map<string, BuiltEntrySources>();
  for (const folder of folders) {
    /**
     The package's Node build configuration text.
     */
    const configText = texts.get(`${folder}/${ROLLDOWN_NODE_CONFIG_NAME}`,)
      ?? '';
    /**
     The package's neutral browser build configuration text.
     */
    const browserConfigText = texts.get(`${folder}/${ROLLDOWN_BROWSER_CONFIG_NAME}`,)
      ?? '';
    /**
     The package's manifest, when the tree's manifests declare one.
     */
    const workspacePackage = workspacePackageOf(folder,);
    result.set(
      folder,
      builtEntrySourcesOfPackage({
        folder,
        configText,
        browserConfigText,
        ...(workspacePackage.present ? { workspacePackage: workspacePackage.value, } : {}),
      },),
    );
  }
  return result;
}

//endregion Reading the paths one file names
