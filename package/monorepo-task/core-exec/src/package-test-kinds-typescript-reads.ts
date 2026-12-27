/**
 The string literals a TypeScript source passes directly to a file-reading operation, read from its tokens.

 A test excused from the foreign-read guard because it hands made-up changes to a selection can still gain a real read
 later. This finds the literals written inside a call of a file-reading operation, such as `readFile(...)` or
 `readFileSync(join(root, '...'))`. It cannot see a path held in a variable, built by a template, returned by a helper
 that reads the file, or opened by a child process.

 @module
 */

import { tokenizeSource, } from './import-specifier-tokenizer.ts';

/**
 The sentinel a parenthesis that is no call holds in the open-call stack.
 */
const NOT_A_CALL: unique symbol = Symbol('a parenthesis that names no call');

/**
 The calls that open or list a file or folder.
 */
const READING_CALLS: ReadonlySet<string> = new Set([
  'access',
  'accessSync',
  'createReadStream',
  'glob',
  'globSync',
  'lstat',
  'lstatSync',
  'open',
  'openSync',
  'opendir',
  'opendirSync',
  'readFile',
  'readFileSync',
  'readdir',
  'readdirSync',
  'readlink',
  'readlinkSync',
  'realpath',
  'realpathSync',
  'stat',
  'statSync',
],);

/**
 The string literals a source passes directly to a file-reading call.

 @param sourceText - the source

 @returns each such literal

 @example
 ```ts
 readPathLiteralsOf({ sourceText: "readFile('package/a/x')" }); // Set { 'package/a/x' }
 ```
 */
export function readPathLiteralsOf({ sourceText, }: { readonly sourceText: string; },): ReadonlySet<string> {
  /**
   The literals inside a file-reading call read so far.
   */
  const found = new Set<string>();
  /**
   The tokens of the source.
   */
  const tokens = tokenizeSource({ sourceText, },);
  /**
   The names of the calls whose parentheses are open, innermost last, and the sentinel for a parenthesis that is no call.
   */
  const calls: (string | typeof NOT_A_CALL)[] = [];
  for (const [index, token,] of tokens.entries()) {
    if ((token.kind === 'punctuation') && (token.text === '(')) {
      /**
       The token directly before the parenthesis.
       */
      const before = tokens[index - 1];
      calls.push(before?.kind === 'identifier' ? before.text : NOT_A_CALL,);
      continue;
    }
    if ((token.kind === 'punctuation') && (token.text === ')')) {
      calls.pop();
      continue;
    }
    if ((token.kind === 'string') && calls.some(function isReading(name: string | typeof NOT_A_CALL,): boolean {
      if (typeof name !== 'string') return false;
      return READING_CALLS.has(name,);
    },)) found.add(token.text,);
  }
  return found;
}
