/**
 Finds the package source files that read documentation pages without naming one: a folder walk over `.md` files, a
 listing of files with Git whose contents are all read, or the tracked files of every package.

 The package tests check selects these files for any changed documentation page they can read, because no mention edge
 names the page they open. A reading the scan cannot place keeps every unit test file of its package on a changed page.

 Imports only `node:` builtins and sibling modules that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { workspaceFolderOf, } from './ci-push-checks-package-tests-import-paths.ts';
import {
  type SourceToken,
  tokenizeSource,
} from './import-specifier-tokenizer.ts';

//region Constants

/**
 The glob that selects Markdown files.
 */
const MARKDOWN_GLOB = '*.md';

/**
 The characters that continue a file extension.
 */
const EXTENSION_CONTINUATION = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789.';

/**
 The identifiers that list files in a folder or repository.
 */
const LISTING_IDENTIFIERS: ReadonlySet<string> = new Set([
  'Glob',
  'glob',
  'globSync',
  'listFilesWithGit',
  'opendir',
  'opendirSync',
  'readdir',
  'readdirSync',
  'trackedPackageFileSets',
  'trackedRepositoryFiles',
],);

/**
 The identifiers that open one file's contents.
 */
const FILE_READ_IDENTIFIERS: ReadonlySet<string> = new Set([
  'createReadStream',
  'open',
  'openSync',
  'readFile',
  'readFileSync',
],);

/**
 The identifiers that name a repository root or its package folder.
 */
const REPOSITORY_IDENTIFIERS: ReadonlySet<string> = new Set([
  'REPO_ROOT',
  'REPOSITORY_ROOT',
  'repoRoot',
  'repositoryRoot',
],);

/**
 The file endings whose string token shows a source scan that is narrowed to code files and leaves pages out.
 */
const CODE_ENDINGS: readonly string[] = [
  '.cjs',
  '.cts',
  '.js',
  '.jsx',
  '.json',
  '.lock',
  '.mjs',
  '.mts',
  '.mdx',
  '.rs',
  '.toml',
  '.ts',
  '.tsx',
  '.yaml',
  '.yml',
];

//endregion Constants

//region Read result type

/**
 How a source file reads documentation pages without naming one.
 */
export type DocumentationPageReading = {
  /**
   Whether the file reads the pages of its own package, of every package, in a way the scan cannot place, or none.
   */
  readonly scope: 'package' | 'repository' | 'unrecognized' | 'none';
  /**
   What the scan saw, in words a reader of the code understands.
   */
  readonly reason: string;
};

//endregion Read result type

//region Reading tokens

/**
 Whether one string token names the Markdown extension by itself or inside a glob pattern.

 @param text - the string or template token's text

 @returns whether the text selects Markdown pages

 @example
 ```ts
 isMarkdownSelector('.md'); // true
 ```
 */
function isMarkdownSelector(text: string,): boolean {
  if (text === '.md') return true;
  for (let from = 0;;) {
    /**
     Where the glob starts in the text.
     */
    const at = text.indexOf(
      MARKDOWN_GLOB,
      from,
    );
    if (at === (-1)) return false;
    /**
     The position right after the glob.
     */
    const end = at + MARKDOWN_GLOB.length;
    /**
     The text after the glob.
     */
    const after = text.slice(end,);
    if (after === '') return true;
    /**
     The first character after the glob.
     */
    const next = after.charAt(0,);
    if (!EXTENSION_CONTINUATION.includes(next,)) return true;
    from = end;
  }
}

/**
 Whether a path names a documentation page of a workspace package.

 @param path - one repository-relative path

 @returns whether a `.md` file sits anywhere below a package folder

 @example
 ```ts
 isDocumentationPagePath('package/logger/core/README.md'); // true
 ```
 */
export function isDocumentationPagePath(path: string,): boolean {
  if (!path.endsWith('.md',)) return false;
  return workspaceFolderOf(path,)
    .present;
}

/**
 Whether a regular expression token selects Markdown pages.

 @param text - the regular expression token's text

 @returns whether the expression matches the Markdown extension

 @example
 ```ts
 isMarkdownPattern('/\\.md$/'); // true
 ```
 */
function isMarkdownPattern(text: string,): boolean {
  return text.includes(String.raw`\.md`,) || text.includes('*.md',);
}

/**
 Whether some string token shows a scan narrowed to files other than pages.

 @param strings - the file's string token texts

 @returns whether the scan leaves documentation pages out

 @example
 ```ts
 hasNonPageFilter({ strings: ['.ts'] }); // true
 ```
 */
function hasNonPageFilter({ strings }: { readonly strings: readonly string[]; }): boolean {
  for (const text of strings) {
    if (text.startsWith('./',)) continue;
    if (text.startsWith('../',)) continue;
    if (text.startsWith('@',)) continue;
    /**
     Whether a code ending narrows this text.
     */
    const narrows = CODE_ENDINGS.some(function isCodeSuffix(ending: string,): boolean {
      if (text === ending) return true;
      if (text.endsWith(ending,)) return true;
      return text.includes(`*${ending}`);
    },);
    if (narrows) return true;
  }
  return false;
}

/**
 Whether the file names the repository or all packages rather than one package folder.

 @param identifiers - the file's identifier names

 @param strings - the file's string token texts

 @returns whether the file walks the repository or every package

 @example
 ```ts
 hasRepositoryMarker({ identifiers: new Set(['repositoryRoot']), strings: [] }); // true
 ```
 */
function hasRepositoryMarker({
  identifiers,
  strings,
}: {
  readonly identifiers: ReadonlySet<string>;
  readonly strings: readonly string[];
}): boolean {
  for (const identifier of identifiers) {
    if (REPOSITORY_IDENTIFIERS.has(identifier,)) return true;
  }
  return strings.some(function namesPackageTree(text: string,): boolean {
    return (text === 'package')
      || (text === 'package/')
      || text.startsWith('package/**',)
      || text.startsWith('package/*',);
  },);
}

/**
 Whether a `git ls-files` argument list reads more than one folder, rather than a named folder or pattern.

 @param tokens - the file's tokens

 @returns whether the listing has no narrowing pathspec or only the repository's game exclusion

 @example
 ```ts
 lsFilesReadsBroadly({ tokens });
 ```
 */
function lsFilesReadsBroadly({ tokens }: { readonly tokens: readonly SourceToken[]; }): boolean {
  for (let index = 0; index < tokens.length; index += 1) {
    /**
     The token at this position.
     */
    const token = tokens[index];
    if ((token?.kind !== 'string') || (token.text !== 'ls-files')) continue;
    for (let after = index + 1; after < tokens.length; after += 1) {
      /**
       The token after the listing verb.
       */
      const later = tokens[after];
      if ((later === undefined) || (later.text === ']')) break;
      if (later.text !== '--') continue;
      /**
       Where the pathspec after the separator starts.
       */
      let pathspecAt = after + 1;
      /**
       The token at the pathspec position.
       */
      let pathspec = tokens[pathspecAt];
      while ((pathspec !== undefined)
        && (pathspec.kind === 'punctuation')
        && (pathspec.text === ',')) {
        pathspecAt += 1;
        pathspec = tokens[pathspecAt];
      }
      if ((pathspec === undefined) || (pathspec.text === ']')) return true;
      if (pathspec.kind === 'identifier') {
        return pathspec.text
          .includes('EXCLUDE',);
      }
      if (pathspec.kind === 'string') {
        return pathspec.text
          .includes('exclude',);
      }
      return false;
    }
  }
  return true;
}

//endregion Reading tokens

//region Classifying one file

/**
 How one source file reads documentation pages without naming one, when it does.

 @param path - the file's repository-relative path

 @param text - the file's source text

 @returns the reading and its scope, or nothing when the file names every page it reads or reads none

 @example
 ```ts
 documentationPageReadingOf({ path: 'package/a/core/src/walk.unit.test.ts', text: "readdir('..').then((names) => names.filter((name) => name.endsWith('.md')));" });
 ```
 */
export function documentationPageReadingOf({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
}): DocumentationPageReading {
  /**
   The file's tokens.
   */
  const tokens = tokenizeSource({ sourceText: text, },);
  /**
   Its identifiers.
   */
  const identifiers = new Set<string>();
  for (const token of tokens) {
    if (token.kind === 'identifier') identifiers.add(token.text,);
  }
  /**
   Its string token texts.
   */
  const strings: string[] = [];
  /**
   Its regular expression token texts.
   */
  const patterns: string[] = [];
  for (const token of tokens) {
    if ((token.kind === 'string') || (token.kind === 'template')) strings.push(token.text,);
    else if (token.kind === 'regex') patterns.push(token.text,);
  }
  /**
   Whether the file opens one file's contents.
   */
  const readsFiles = [...identifiers,].some(function reads(identifier: string,): boolean {
    return FILE_READ_IDENTIFIERS.has(identifier,);
  },);
  /**
   Whether the file lists folders or files.
   */
  const listsFolders = [...identifiers,].some(function lists(identifier: string,): boolean {
    return LISTING_IDENTIFIERS.has(identifier,);
  },);
  /**
   Whether the file lists folders or opens listed files.
   */
  const listsFiles = listsFolders || (strings.includes('ls-files',) && readsFiles);
  /**
   Whether the file selects Markdown pages without naming one.
   */
  const selectsMarkdown = strings.some(function selectsPageName(value: string,): boolean {
    return isMarkdownSelector(value,);
  },) || patterns.some(function selectsPagePattern(pattern: string,): boolean {
    return isMarkdownPattern(pattern,);
  },);
  /**
   Whether a filter narrows the scan to code or manifests, leaving pages out.
   */
  const narrowedAway = hasNonPageFilter({ strings, },);
  // A folder walk that filters names by the Markdown extension reads every page of the walked folder.
  if (selectsMarkdown && listsFolders) {
    if (hasRepositoryMarker({
      identifiers,
      strings,
    },)) {
      return {
        scope: 'repository',
        reason: 'walks folders and selects Markdown pages in the repository',
      };
    }
    return {
      scope: 'package',
      reason: 'walks folders and selects Markdown pages in its package',
    };
  }
  // A scan of every tracked package file reads every documentation page of every package.
  if (identifiers.has('trackedPackageFileSets',) || identifiers.has('trackedRepositoryFiles',)) {
    if (!readsFiles) {
      return {
        scope: 'none',
        reason: '',
      };
    }
    if (narrowedAway) {
      return {
        scope: 'none',
        reason: '',
      };
    }
    return {
      scope: 'repository',
      reason: 'reads every tracked file of every package',
    };
  }
  // A listing of tracked files whose contents are read without a code filter reads every documentation page too.
  if (strings.includes('ls-files',)
    && readsFiles
    && (!narrowedAway)
    && path.endsWith('.test.ts',)
    && hasRepositoryMarker({
      identifiers,
      strings,
    },)
    && lsFilesReadsBroadly({ tokens, },)) {
    return {
      scope: 'repository',
      reason: 'lists tracked files with Git and reads each one',
    };
  }
  // A Markdown selection with a file read but no recognised listing keeps every test file of its package on a page change.
  if (selectsMarkdown && (readsFiles || listsFiles)) {
    return {
      scope: 'unrecognized',
      reason: `reads pages in a form the scan cannot place in ${path}`,
    };
  }
  return {
    scope: 'none',
    reason: '',
  };
}

//endregion Classifying one file
