/**
 What one TypeScript or JavaScript source says to the package test kinds check, read from its tokens.

 Comments are skipped by the tokenizer, so nothing here can be satisfied by a comment.

 @module
 */

import { tokenizeSource, } from './import-specifier-tokenizer.ts';
import { importedSpecifiers, } from './import-specifiers-in-source.ts';

/**
 The functions that compare a value with a string, whose string argument no program is started with.
 */
const COMPARING_FUNCTIONS: ReadonlySet<string> = new Set([
  'endsWith',
  'includes',
  'startsWith',
  'toBe',
  'toContain',
  'toEqual',
  'toMatch',
  'toStrictEqual',
],);

/**
 What one source holds.
 */
export type TypeScriptFacts = {
  /**
   Every module specifier it imports or re-exports.
   */
  readonly imports: readonly string[];
  /**
   Every other string literal a comparison is not given, and each run of literals separated by commas alone joined with
   slashes, as the arguments of a path join are.
   */
  readonly literals: readonly string[];
  /**
   Every identifier.
   */
  readonly identifiers: ReadonlySet<string>;
  /**
   Whether a template literal builds a script's file name from a value, as `\`\${name}.mjs\`` does, so the test names the
   file by its stem.
   */
  readonly buildsFileNames: boolean;
  /**
   How long the source is, so the shortest test can be named as one to copy.
   */
  readonly length: number;
};

/**
 Reads the facts of one source.

 @param sourceText - the source

 @returns the imports, the other literals and the identifiers

 @example
 ```ts
 typeScriptFactsOf({ sourceText: "join(here, 'dist', 'a.mjs')" }).literals; // ['dist', 'a.mjs', 'dist/a.mjs']
 ```
 */
export function typeScriptFactsOf({ sourceText, }: { readonly sourceText: string; },): TypeScriptFacts {
  /**
   What the walk has read, and the run of literals it is inside.
   */
  const state = {
    literals: [] as string[],
    identifiers: new Set<string>(),
    buildsFileNames: false,
    run: [] as string[],
    last: '',
    beforeLast: '',
  };
  /**
   Ends the run of literals, keeping it joined when it holds several.
   */
  function endRun(): void {
    if (state.run
      .length
      > 1) state.literals
        .push(state.run
          .join('/',),);
    state.run = [];
  }
  for (const token of tokenizeSource({ sourceText, },)) {
    if (token.kind === 'string') {
      if (!((state.last === 'from')
        || (state.last === 'import')
        || ((state.last === '(') && ((state.beforeLast === 'import') || (state.beforeLast === 'require')
          || COMPARING_FUNCTIONS.has(state.beforeLast,))))) {
        state.literals
          .push(token.text,);
        state.run
          .push(token.text,);
      }
    }
    else if (!((token.kind === 'punctuation') && (token.text === ','))) endRun();
    if (token.kind === 'identifier') state.identifiers
      .add(token.text,);
    if ((token.kind === 'template') && (token.text
      .endsWith('}.mjs',)
      || token.text
        .endsWith('}.ts',))) state.buildsFileNames = true;
    state.beforeLast = state.last;
    state.last = token.kind === 'string' ? '<string>' : token.text;
  }
  endRun();
  return {
    imports: importedSpecifiers({ sourceText, },)
      .map(function specifierOf(found,): string {
        return found.specifier;
      },),
    literals: state.literals,
    identifiers: state.identifiers,
    buildsFileNames: state.buildsFileNames,
    length: sourceText.length,
  };
}
