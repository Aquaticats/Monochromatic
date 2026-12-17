/**
 TOML reading for the Pants BUILD-file generator.

 The repository's own TOML parser is loaded from its source file so this generator adds no package dependency and
 reads task files through the same parser the rest of the workspace uses.

 @module
 */

import { access, } from 'node:fs/promises';
import {
  dirname,
  join,
  resolve,
} from 'node:path';
import { pathToFileURL, } from 'node:url';

import { isTomlTable, } from './pants-build-template.ts';
import type { TomlTable, } from './pants-build-types.ts';

/**
 Parser surface this module uses.
 */
type TomlReader = {
  /**
   Parse TOML source into an AST.
   */
  readonly parseTOML: (source: string) => unknown;
  /**
   Decode an AST into plain values.
   */
  readonly getStaticTOMLValue: (ast: unknown) => unknown;
};

/**
 Relative path of the TOML parser source in this repository.
 */
const TOML_EDIT_ENTRY = join(
  'package',
  'toml-edit',
  'core',
  'src',
  'index.ts',
);

/**
 Loaded parser promises by repository root.
 */
const loadedReaders = new Map<string, Promise<TomlReader>>();

/**
 Whether a loaded module exposes the TOML parser functions.

 @param value - imported module namespace

 @returns true when the module can be used as the parser

 @example
 ```ts
 isTomlReader({ parseTOML() {}, getStaticTOMLValue() {} }); // true
 ```
 */
function isTomlReader(value: unknown,): value is TomlReader {
  return ((typeof value) === 'object')
    && (value !== null)
    && ('parseTOML' in value)
    && ((typeof value.parseTOML) === 'function')
    && ('getStaticTOMLValue' in value)
    && ((typeof value.getStaticTOMLValue) === 'function');
}

/**
 Find the repository root above a directory by its TOML parser entry.

 @param start - directory to start the bounded upward walk from

 @returns absolute repository root

 @throws Error when no ancestor holds the parser entry

 @example
 ```ts
 const root = await findRepositoryRoot(import.meta.dirname);
 ```
 */
async function findRepositoryRoot(start: string,): Promise<string> {
  /**
   The directory being examined and whether its parent search has ended.
   */
  const state = {
    directory: resolve(start,),
    atTop: false,
  };
  while (!state.atTop) {
    try {
      /* oxlint-disable-next-line eslint/no-await-in-loop -- the root walk checks one ancestor at a time and stops at the first repository root. */
      await access(join(
        state.directory,
        TOML_EDIT_ENTRY,
      ),);
      return state.directory;
    }
    catch (error) {
      if (((typeof error) === 'object') && (error !== null)
        && ('code' in error)
        && (error.code === 'ENOENT')) {
        /**
         The parent of the directory just examined.
         */
        const parent = dirname(state.directory,);
        if (parent === state.directory) {
          state.atTop = true;
          continue;
        }
        state.directory = parent;
        continue;
      }
      throw error;
    }
  }
  throw new Error(`no repository root holding ${TOML_EDIT_ENTRY} above ${start}`,);
}

/**
 Load the repository TOML parser once for one repository root.

 @returns parser functions

 @example
 ```ts
 const reader = await tomlReader();
 ```
 */
async function tomlReader(): Promise<TomlReader> {
  /**
   The repository root holding the parser source.
   */
  const root = await findRepositoryRoot(import.meta.dirname,);
  /**
   The cached or newly started parser load for that root.
   */
  const existing = loadedReaders.get(root,);
  if (existing !== undefined) {
    return existing;
  }
  /**
   The parser load for that root.
   */
  const loading = (async function load(): Promise<TomlReader> {
    /**
     The parser module URL.
     */
    const moduleUrl = pathToFileURL(join(
      root,
      TOML_EDIT_ENTRY,
    ),)
      .href;
    /**
     The imported module namespace.
     */
    const imported: unknown = await import(moduleUrl,);
    if (!isTomlReader(imported,)) {
      throw new Error(`the TOML parser at ${moduleUrl} does not export parseTOML and getStaticTOMLValue`,);
    }
    return imported;
  })();
  loadedReaders.set(
    root,
    loading,
  );
  return loading;
}

/**
 Parse one TOML text into a plain table.

 @param source - TOML text

 @returns decoded top-level table

 @throws Error when the TOML parser rejects the text

 @example
 ```ts
 const config = await parseTomlText('[tasks.build]\nrun = "node build.ts"');
 ```
 */
export async function parseTomlText(source: string,): Promise<TomlTable> {
  /**
   The repository TOML parser.
   */
  const reader = await tomlReader();
  /**
   The parsed TOML syntax tree.
   */
  const ast = reader.parseTOML(source,);
  /**
   The decoded plain value.
   */
  const value = reader.getStaticTOMLValue(ast,);
  if (!isTomlTable(value,)) {
    throw new Error('TOML parser did not answer a table',);
  }
  return value;
}
