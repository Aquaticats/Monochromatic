/**
 Lists the repository text files and classifies the file a task reference sits in.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  readdir,
} from 'node:fs/promises';
import {
  join,
  relative,
} from 'node:path';
import { promisify, } from 'node:util';

/**
 Text file extensions worth reading.
 */
const TEXT_EXTENSIONS = new Set([
  '.ts',
  '.tsx',
  '.mts',
  '.cts',
  '.js',
  '.jsx',
  '.mjs',
  '.cjs',
  '.json',
  '.jsonc',
  '.md',
  '.mdx',
  '.toml',
  '.yml',
  '.yaml',
  '.sh',
  '.bash',
  '.zsh',
  '.fish',
  '.rs',
  '.kt',
  '.kts',
  '.java',
  '.py',
  '.rb',
  '.go',
  '.c',
  '.h',
  '.cpp',
  '.hpp',
  '.css',
  '.html',
  '.xml',
  '.txt',
  '.nix',
  '.lua',
  '.sql',
  '.env',
  '.conf',
  '.cfg',
  '.ini',
  '.service',
  '.timer',
  '.desktop',
  '.svg',
],);

/**
 Directories never walked when git is unavailable.
 */
const SKIPPED_DIRECTORIES = new Set([
  '.git',
  'node_modules',
  'dist',
  'target',
  '.cache',
  '.claude',
  '.pnpm',
  'build',
  '.turbo',
],);

/**
 Characters of a task name token.
 */
const TOKEN_CHARACTERS = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_./:-*';

/**
 The CI catalogue file: GitHub's push-checks plan reads its task names at run time.
 */
const CI_CATALOGUE_FILE = 'package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts';

/**
 Marks a file path that belongs to no package.
 */
export const NO_PACKAGE_PATH: unique symbol = Symbol('file path belongs to no package');

/**
 Mebibytes the git file list buffer holds.
 */
const FILE_LIST_BUFFER_MIB = 64;

/**
 Mebibytes in one mebibyte of byte multipliers.
 */
const KIBIBYTES_PER_MEBIBYTE = 1_024;

/**
 Longest one git file listing command runs, in milliseconds.
 */
const GIT_LIST_TIMEOUT_MS = 60_000;

/**
 Segment count of one package path.
 */
const PACKAGE_PATH_SEGMENTS = 3;

/**
 Smallest segment count of a file inside a package.
 */
const FILE_SEGMENTS_IN_PACKAGE = 4;

/**
 Promisifies `execFile` with its declared callback contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;

/**
 Promisified `execFile`.
 */
const execFileAsync = promisifyExecFile(execFile,);

/**
 Whether one file extension is text worth scanning.

 @param file - repository-relative path

 @returns whether the file should be read

 @example
 ```ts
 isTextFile({ file: 'doc/page.md' }); // true
 ```
 */
export function isTextFile({ file, }: { readonly file: string; },): boolean {
  if (file.endsWith('mise.toml',))
    return true;
  /**
   The dot value.
   */
  const dot = file.lastIndexOf('.',);
  if (dot === (-1))
    return false;
  return TEXT_EXTENSIONS.has(file.slice(dot,)
    .toLowerCase(),);
}

/**
 Walks one directory tree, skipping dependency and build folders.

 @param directory - directory to read
 
 @param root - repository root
 
 @param found - repository-relative paths collected
 */
async function walkDirectory({
  directory,
  root,
  found,
}: {
  readonly directory: string;
  readonly root: string;
  readonly found: string[];
}): Promise<void> {
  /**
   The entries value.
   */
  const entries = await readdir(
    directory,
    { withFileTypes: true, },
  );
  /**
   The child directories value.
   */
  const childDirectories: string[] = [];
  for (const entry of entries) {
    if (entry.isDirectory()) {
      if (!SKIPPED_DIRECTORIES.has(entry.name,))
        childDirectories.push(join(
          directory,
          entry.name,
        ),);
    }
    else if (entry.isFile()) {
      found.push(relative(
        root,
        join(
          directory,
          entry.name,
        ),
      )
        .replaceAll(
        '\\',
        '/',
        ),);
    }
  }
  await Promise.all(childDirectories.map(function walkChild(path) {
    return walkDirectory({
      directory: path,
      root,
      found,
    },);
  },),);
}

/**
 Lists tracked repository files, falling back to a walk that skips dependency and build folders.

 @param root - repository root

 @returns repository-relative file paths

 @example
 ```ts
 await repositoryFiles({ root: '/repo' });
 ```
 */
export async function repositoryFiles({ root, }: { readonly root: string; },): Promise<readonly string[]> {
  try {
    /**
     The ended value.
     */
    const ended = await execFileAsync(
      'git',
      [
        'ls-files',
        '-z',
      ],
      {
        cwd: root,
        encoding: 'utf8',
        maxBuffer: FILE_LIST_BUFFER_MIB * KIBIBYTES_PER_MEBIBYTE
          * KIBIBYTES_PER_MEBIBYTE,
        timeout: GIT_LIST_TIMEOUT_MS,
      },
    );
    return ended.stdout
      .split('\u0000',)
      .filter(function present(path) { return path !== ''; },);
  }
  catch (error) {
    if (!Error.isError(error,))
      throw error;
  }
  /**
   The found value.
   */
  const found: string[] = [];
  await walkDirectory({
    directory: root,
    root,
    found,
  },);
  return found.toSorted();
}

/**
 Reads the line around one offset.

 @param text - file contents
 
 @param offset - offset inside the line

 @returns the line's text

 @example
 ```ts
 lineAt({ text: 'a\nb', offset: 2 }); // 'b'
 ```
 */
export function lineAt({
  text,
  offset,
}: {
  readonly text: string;
  readonly offset: number
},): string {
  /**
   The state value.
   */
  const state = {
    start: offset,
    end: offset,
  };
  while ((state.start > 0) && (text.charAt(state.start - 1,) !== '\n'))
    state.start -= 1;
  while ((state.end < text.length) && (text.charAt(state.end,) !== '\n'))
    state.end += 1;
  return text.slice(
    state.start,
    state.end,
  );
}

/**
 Context of a task name token on its line: a command, a table header, or plain text.

 @param line - line holding the token
 
 @param token - task reference text

 @returns whether a command prefix precedes it and whether it is a table header

 @example
 ```ts
 lineContext({ line: 'run: task-run build', token: 'build' }); // { command: true, header: false }
 ```
 */
export function lineContext({
  line,
  token,
}: {
  readonly line: string;
  readonly token: string;
}): {
  readonly command: boolean;
  readonly header: boolean
} {
  /**
   The at value.
   */
  const at = line.indexOf(token,);
  /**
   The before value.
   */
  const before = at === (-1) ? line : line.slice(
    0,
    at,
  );
  /**
   The command value.
   */
  const command = before.includes('mise run ',) || before.includes('task-run ',);
  /**
   The trimmed value.
   */
  const trimmed = line.trimStart();
  /**
   The header value.
   */
  const header = trimmed.startsWith('[',) && trimmed.includes(token,);
  return {
    command,
    header,
  };
}

/**
 Category of one file that holds a reference.

 @param file - repository-relative path

 @returns kind for the reference record

 @example
 ```ts
 kindOfFile({ file: '.github/workflows/ci.yml' }); // 'workflow'
 ```
 */
export function kindOfFile({ file, }: { readonly file: string; },): 'workflow' | 'code' | 'doc' | 'task-body' {
  if (file.startsWith('.github/',) || (file === CI_CATALOGUE_FILE))
    return 'workflow';
  if (file.endsWith('mise.toml',))
    return 'task-body';
  if (file.endsWith('.md',) || file.endsWith('.mdx',))
    return 'doc';
  return 'code';
}

/**
 Whether one character belongs to a task-name token.

 @param character - one character

 @returns whether the character can appear in a task name token

 @example
 ```ts
 isTokenCharacter({ character: ':' }); // true
 ```
 */
export function isTokenCharacter({ character, }: { readonly character: string; },): boolean {
  return TOKEN_CHARACTERS.includes(character,);
}

/**
 Trims trailing sentence punctuation off one token.

 @param token - parsed token

 @returns token without sentence punctuation at its end

 @example
 ```ts
 trimPunctuation({ token: '//:build.' }); // '//:build'
 ```
 */
export function trimPunctuation({ token, }: { readonly token: string; },): string {
  /**
   The state value.
   */
  const state = { end: token.length, };
  while (state.end > 0) {
    /**
     The character value.
     */
    const character = token.charAt(state.end - 1,);
    if (!':.,;'.includes(character,))
      break;
    state.end -= 1;
  }
  return token.slice(
    0,
    state.end,
  );
}

/**
 Strips surrounding quotes from one command word.

 @param word - raw word

 @returns word without a leading or trailing quote

 @example
 ```ts
 stripQuotes({ word: '"build"' }); // 'build'
 ```
 */
export function stripQuotes({ word, }: { readonly word: string; },): string {
  /**
   The state value.
   */
  const state = {
    start: word.startsWith('"',) || word.startsWith("'",) ? 1 : 0,
    end: word.length,
  };
  while ((state.end > state.start) && ((word.charAt(state.end - 1,) === '"') || (word.charAt(state.end - 1,) === "'")))
    state.end -= 1;
  return word.slice(
    state.start,
    state.end,
  );
}

/**
 Package path the file belongs to, for resolving relative command task names.

 @param file - repository-relative path

 @returns `package/<cat>/<name>`, or {@link NO_PACKAGE_PATH} for a root file

 @example
 ```ts
 packagePathOfFile({ file: 'package/demo/app/doc/x.md' }); // 'package/demo/app'
 ```
 */
export function packagePathOfFile({ file, }: { readonly file: string; },): string | typeof NO_PACKAGE_PATH {
  /**
   The segments value.
   */
  const segments = file.split('/',);
  if ((segments[0] !== 'package') || (segments.length < FILE_SEGMENTS_IN_PACKAGE))
    return NO_PACKAGE_PATH;
  return segments.slice(
    0,
    PACKAGE_PATH_SEGMENTS,
  )
    .join('/',);
}
