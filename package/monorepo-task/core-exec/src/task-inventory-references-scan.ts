/**
 Scans one repository file's text for task specs, command words, backticks and local names.

 @module
 */

import {
  isTokenCharacter,
  kindOfFile,
  lineAt,
  lineContext,
  NO_PACKAGE_PATH,
  packagePathOfFile,
  stripQuotes,
  trimPunctuation,
} from './task-inventory-references-files.ts';
import type { TaskReference, } from './task-inventory-references-types.ts';

/**
 Separator that introduces a forwarded task after `try`.
 */
const CROWDED_SEPARATOR = '-- ';

/**
 Reads one command word after a command prefix.

 @param text - file text
 
 @param start - offset just after the prefix

 @returns the word and offset after it
 */
function commandWordAt({
  text,
  start,
}: {
  readonly text: string;
  readonly start: number;
}): {
  readonly word: string;
  readonly next: number
} {
  /**
   The state value.
   */
  const state = { cursor: start, };
  while ((text.charAt(state.cursor,) === ' ') || (text.charAt(state.cursor,) === '\t'))
    state.cursor += 1;
  if (text.startsWith(
    CROWDED_SEPARATOR,
    state.cursor,
  )) {
    state.cursor += CROWDED_SEPARATOR.length;
    while ((text.charAt(state.cursor,) === ' ') || (text.charAt(state.cursor,) === '\t'))
      state.cursor += 1;
  }
  /**
   The begin value.
   */
  const begin = state.cursor;
  while ((state.cursor < text.length) && (!(' \t\r\n\'"`;|&>'.includes(text.charAt(state.cursor,),))))
    state.cursor += 1;
  return {
    word: text.slice(
      begin,
      state.cursor,
    ),
    next: state.cursor,
  };
}

/**
 Finds explicit `//package/...:task` and `//:task` specs in one file's text.

 @param text - file text
 
 @param names - known full task names
 
 @param file - repository-relative path

 @returns each recognized spec with its context

 @example
 ```ts
 scanTaskSpecs({ text: '//:build', names, file: 'doc/x.md' }).length; // 1
 ```
 */
export function scanTaskSpecs({
  text,
  names,
  file,
}: {
  readonly text: string;
  readonly names: ReadonlySet<string>;
  readonly file: string;
}): readonly TaskReference[] {
  /**
   The found value.
   */
  const found: TaskReference[] = [];
  for (let index = 0; index < text.length;) {
    /**
     The package at value.
     */
    const packageAt = text.indexOf(
      '//package/',
      index,
    );
    /**
     The root at value.
     */
    const rootAt = text.indexOf(
      '//:',
      index,
    );
    /**
     The at value.
     */
    const at = packageAt === (-1) ? rootAt : rootAt === (-1) ? packageAt : Math.min(
      packageAt,
      rootAt,
    );
    if (at === (-1))
      break;
    /**
     The end value.
     */
    let end = at;
    while ((end < text.length) && isTokenCharacter({ character: text.charAt(end,), },))
      end += 1;
    /**
     The token value.
     */
    const token = trimPunctuation({ token: text.slice(
      at,
      end,
    ), },);
    if (names.has(token,)) {
      /**
       The line value.
       */
      const line = lineAt({
        text,
        offset: at,
      },);
      /**
       The context value.
       */
      const context = lineContext({
        line,
        token,
      },);
      if (!context.header) {
        found.push({
          file,
          kind: kindOfFile({ file, },),
          command: context.command,
          mention: token,
        },);
      }
    }
    index = Math.max(
      end,
      at + 2,
    );
  }
  return found;
}

/**
 Finds task words after `mise run` or `task-run` commands in one file's text.

 @param text - file text
 
 @param names - known full task names
 
 @param rootByName - root local names to full names
 
 @param aliases - task aliases to full names
 
 @param file - repository-relative path

 @returns references for tasks named directly by a command

 @example
 ```ts
 scanCommandWords({ text: 'task-run build', names, rootByName, aliases, file }).length; // 1
 ```
 */
export function scanCommandWords({
  text,
  names,
  rootByName,
  aliases,
  file,
}: {
  readonly text: string;
  readonly names: ReadonlySet<string>;
  readonly rootByName: ReadonlyMap<string, string>;
  readonly aliases: ReadonlyMap<string, string>;
  readonly file: string;
}): readonly TaskReference[] {
  /**
   The found value.
   */
  const found: TaskReference[] = [];
  /**
   The package context value.
   */
  const packageContext = packagePathOfFile({ file, },);
  for (const prefix of [
    'mise run ',
    'task-run ',
  ]) {
    for (let from = 0; from < text.length;) {
      /**
       The at value.
       */
      const at = text.indexOf(
        prefix,
        from,
      );
      if (at === (-1))
        break;
      /**
       The parsed value.
       */
      const parsed = commandWordAt({
        text,
        start: at + prefix.length,
      },);
      from = parsed.next;
      /**
       The word value.
       */
      const word = stripQuotes({ word: parsed.word, },);
      /**
       The package task value.
       */
      const packageTask = packageContext === NO_PACKAGE_PATH ? undefined : `//${packageContext}:${word}`;
      /**
       The full value.
       */
      const full = names.has(word,)
        ? word
        : ((packageTask !== undefined) && names.has(packageTask,))
          ? packageTask
          : aliases.get(word,) ?? rootByName.get(word,);
      if (full === undefined)
        continue;
      /**
       The line value.
       */
      const line = lineAt({
        text,
        offset: at,
      },);
      if (line.trimStart()
        .startsWith('[',))
        continue;
      found.push({
        file,
        kind: kindOfFile({ file, },),
        command: true,
        mention: full,
      },);
    }
  }
  return found;
}

/**
 Finds backticked task names in one Markdown page.

 @param text - page text
 
 @param names - local-name map
 
 @param file - repository-relative path

 @returns references that are page mentions of tasks

 @example
 ```ts
 scanBackticks({ text: '`build`', names, file }).length; // 1
 ```
 */
export function scanBackticks({
  text,
  names,
  file,
}: {
  readonly text: string;
  readonly names: ReadonlyMap<string, readonly string[]>;
  readonly file: string;
}): readonly TaskReference[] {
  /**
   The found value.
   */
  const found: TaskReference[] = [];
  for (let index = 0; index < text.length;) {
    /**
     The open value.
     */
    const open = text.indexOf(
      '`',
      index,
    );
    if (open === (-1))
      break;
    /**
     The close value.
     */
    const close = text.indexOf(
      '`',
      open + 1,
    );
    if (close === (-1))
      break;
    /**
     The word value.
     */
    const word = text.slice(
      open + 1,
      close,
    )
      .trim();
    for (const full of names.get(word,) ?? []) {
      found.push({
        file,
        kind: 'doc',
        command: false,
        mention: full,
      },);
    }
    index = close + 1;
  }
  return found;
}

/**
 Finds local task names containing a colon or hyphen in one Markdown page.

 @param text - page text
 
 @param names - local-name map
 
 @param file - repository-relative path

 @returns references that are page mentions of tasks

 @example
 ```ts
 scanLocalNames({ text: 'lint:types', names, file }).length; // 1
 ```
 */
export function scanLocalNames({
  text,
  names,
  file,
}: {
  readonly text: string;
  readonly names: ReadonlyMap<string, readonly string[]>;
  readonly file: string;
}): readonly TaskReference[] {
  /**
   The found value.
   */
  const found: TaskReference[] = [];
  /**
   The token characters value.
   */
  const tokenCharacters = 'abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_.:-';
  /**
   The seen value.
   */
  const seen = new Set<string>();
  for (let index = 0; index < text.length;) {
    if (!tokenCharacters.includes(text.charAt(index,),)) {
      index += 1;
      continue;
    }
    /**
     The begin value.
     */
    const begin = index;
    while ((index < text.length) && tokenCharacters.includes(text.charAt(index,),))
      index += 1;
    /**
     The token value.
     */
    const token = text.slice(
      begin,
      index,
    );
    for (const full of names.get(token,) ?? []) {
      /**
       The key value.
       */
      const key = `${file}\u0000${full}`;
      if (seen.has(key,))
        continue;
      seen.add(key,);
      found.push({
        file,
        kind: 'doc',
        command: false,
        mention: full,
      },);
    }
  }
  return found;
}
