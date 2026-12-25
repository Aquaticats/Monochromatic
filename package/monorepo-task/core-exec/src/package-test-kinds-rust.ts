/**
 What a Rust source declares, and which files a crate compiles, for the package test kinds check.

 A test file that no crate root reaches through `mod`, `#[path]` or `include!` is never compiled, so no task runs it.
 Modules a macro declares are not seen.

 @module
 */

import { posix, } from 'node:path';

import {
  rustTokensOf,
  type RustToken,
} from './package-test-kinds-rust-tokens.ts';

//region Facts of one file

/**
 One `mod` declaration that names another file.
 */
export type RustModule = {
  /**
   The module's name.
   */
  readonly name: string;
  /**
   The `#[path]` it gives, empty when it gives none.
   */
  readonly path: string;
  /**
   The inline modules it stands inside.
   */
  readonly within: readonly string[];
};

/**
 What one Rust source holds.
 */
export type RustFacts = {
  /**
   The modules it declares from other files.
   */
  readonly modules: readonly RustModule[];
  /**
   The paths it includes.
   */
  readonly includes: readonly string[];
  /**
   Every string literal.
   */
  readonly strings: readonly string[];
  /**
   Every identifier the code names, attributes included.
   */
  readonly identifiers: ReadonlySet<string>;
  /**
   Whether it declares a test.
   */
  readonly holdsTests: boolean;
  /**
   Whether it generates inputs with a property testing or fuzzing library.
   */
  readonly generatesInputs: boolean;
  /**
   The binaries it names to `cargo_bin`, the call or the macro of the `assert_cmd` crate.
   */
  readonly cargoBinaries: readonly string[];
  /**
   Whether it names `Command`, which starts a program.
   */
  readonly startsCommands: boolean;
  /**
   How long the source is, so the shortest test can be named as one to copy.
   */
  readonly length: number;
};

/**
 The last words of the attributes that make a function a test.
 */
const TEST_ATTRIBUTES: ReadonlySet<string> = new Set([
  'test',
  'rstest',
  'test_case',
  'proptest',
  'quickcheck',
  'wasm_bindgen_test',
],);

/**
 The macros that generate a test's inputs.
 */
const GENERATING_MACROS: ReadonlySet<string> = new Set([
  'proptest',
  'quickcheck',
  'fuzz_target',
],);

/**
 The tokens from a macro's name to its first argument: the name, `!` and the opening bracket.
 */
const MACRO_ARGUMENT_OFFSET = 3;

/**
 Reads an attribute, which starts at its `#`.

 @param tokens - the file's tokens

 @param at - where the `#` is

 @returns where the attribute ends, the path it gives and whether it marks a test

 @example
 ```ts
 attributeAt({ tokens: rustTokensOf({ sourceText: '#[test]' }), at: 0 });
 ```
 */
function attributeAt({
  tokens,
  at,
}: {
  readonly tokens: readonly RustToken[];
  readonly at: number;
},): {
  readonly end: number;
  readonly path: string;
  readonly isTest: boolean;
} {
  /**
   Where the bracket opens, past the `!` of an inner attribute.
   */
  const openAt = tokens[at + 1]
    ?.text
    === '!' ? at + 2 : at + 1;
  if (tokens[openAt]
    ?.text
    !== '[') return {
      end: at + 1,
      path: '',
      isTest: false,
    };
  /**
   The bracket depth, the cursor, the path given and the words of the attribute's own name.
   */
  const state = {
    depth: 0,
    at: openAt,
    path: '',
    name: [] as string[],
    named: false,
  };
  while (state.at < tokens.length) {
    /**
     Token under the cursor.
     */
    const token = tokens[state.at];
    if (token?.text === '[') state.depth += 1;
    else if (token?.text === ']') {
      state.depth -= 1;
      if (state.depth === 0) break;
    }
    else if ((token?.kind === 'identifier') && (!state.named)) state.name
      .push(token.text,);
    else if (token?.text !== ':') state.named = state.name
      .length
      > 0;
    if ((token?.text === 'path') && (tokens[state.at + 1]
      ?.text
      === '=')
      && (tokens[state.at + 2]
        ?.kind
        === 'string'))
      state.path = tokens[state.at + 2]
        ?.text
        ?? '';
    state.at += 1;
  }
  return {
    end: state.at + 1,
    path: state.path,
    isTest: TEST_ATTRIBUTES.has(state.name
      .at(-1,)
      ?? '',),
  };
}

/**
 The facts of one Rust source.

 @param sourceText - the source

 @returns its module declarations, includes, strings and test markers

 @example
 ```ts
 rustFactsOf({ sourceText: 'mod a_tests;' });
 ```
 */
export function rustFactsOf({ sourceText, }: { readonly sourceText: string; },): RustFacts {
  /**
   The file's tokens.
   */
  const tokens = rustTokensOf({ sourceText, },);
  /**
   What the walk has read: the braces open, each named when it is a module's, and the path a pending attribute gives.
   */
  const state = {
    modules: [] as RustModule[],
    includes: [] as string[],
    strings: [] as string[],
    identifiers: new Set<string>(),
    braces: [] as string[],
    path: '',
    holdsTests: false,
    generatesInputs: false,
    cargoBinaries: [] as string[],
    startsCommands: false,
    at: 0,
  };
  while (state.at < tokens.length) {
    /**
     Token under the cursor.
     */
    const token = tokens[state.at] ?? {
      kind: 'punctuation',
      text: '',
      at: sourceText.length,
    };
    /**
     The two tokens after it.
     */
    const next = tokens[state.at + 1];
    /**
     The one after those.
     */
    const after = tokens[state.at + 2];
    if (token.kind === 'identifier') state.identifiers
      .add(token.text,);
    if (token.text === '#') {
      /**
       The attribute here.
       */
      const attribute = attributeAt({
        tokens,
        at: state.at,
      },);
      if (attribute.path !== '') state.path = attribute.path;
      if (attribute.isTest) state.holdsTests = true;
      for (const inside of tokens.slice(
        state.at,
        attribute.end,
      )) {
        if (inside.kind === 'string') state.strings
          .push(inside.text,);
        if (inside.kind === 'identifier') state.identifiers
          .add(inside.text,);
      }
      state.at = attribute.end;
      continue;
    }
    if (token.text === 'Command') state.startsCommands = true;
    if (token.kind === 'string') state.strings
      .push(token.text,);
    else if ((token.text === 'mod') && (next?.kind === 'identifier')
      && (after?.text === ';')) {
      state.modules
        .push({
          name: next.text,
          path: state.path,
          within: state.braces
            .filter(function isModule(name,): boolean {
              return name !== '';
            },),
        },);
      state.path = '';
      state.at += 3;
      continue;
    }
    else if ((token.text === 'mod') && (next?.kind === 'identifier')
      && (after?.text === '{')) {
      state.braces
        .push(next.text,);
      state.path = '';
      state.at += 3;
      continue;
    }
    else if (token.text === '{') state.braces
      .push('',);
    else if (token.text === '}') state.braces
      .pop();
    else if (next?.text === '!') {
      /**
       The first argument when it is a string.
       */
      const argument = tokens[state.at + MACRO_ARGUMENT_OFFSET];
      if ((argument?.kind === 'string') && (token.text === 'include')) state.includes
        .push(argument.text,);
      if ((argument?.kind === 'string') && (token.text === 'cargo_bin')) state.cargoBinaries
        .push(argument.text,);
      if (GENERATING_MACROS.has(token.text,)) {
        state.generatesInputs = true;
        // A fuzz target is run by a fuzz campaign, never by `cargo test`, so it is no test file.
        if (token.text !== 'fuzz_target') state.holdsTests = true;
      }
    }
    else if ((token.text === 'arbitrary') || (token.text === 'proptest')
      || (token.text === 'quickcheck'))
      state.generatesInputs = true;
    else if ((token.text === 'cargo_bin') && (next?.text === '(')
      && (after?.kind === 'string')) state.cargoBinaries
        .push(after.text,);
    if ((token.text === ';') || (token.text === '{')
      || (token.text === '}')) state.path = '';
    state.at += 1;
  }
  return {
    modules: state.modules,
    includes: state.includes,
    strings: state.strings,
    identifiers: state.identifiers,
    holdsTests: state.holdsTests,
    generatesInputs: state.generatesInputs,
    cargoBinaries: state.cargoBinaries,
    startsCommands: state.startsCommands,
    length: sourceText.length,
  };
}

//endregion Facts of one file

//region The files a crate compiles

/**
 Every file the crate roots reach.

 @param roots - the crate roots compiled

 @param factsOf - the facts of each Rust file of the tree, by path; a path it does not hold is no file

 @returns the roots and every file they reach

 @example
 ```ts
 compiledRustFiles({ roots: ['package/a/b/src/lib.rs'], factsOf });
 ```
 */
export function compiledRustFiles({
  roots,
  factsOf,
}: {
  readonly roots: readonly string[];
  readonly factsOf: ReadonlyMap<string, RustFacts>;
},): ReadonlySet<string> {
  /**
   The files reached, and those still to read, each with whether its children stand beside it.
   */
  const state = {
    reached: new Set<string>(),
    queue: roots.map(function asRoot(path,): {
      readonly path: string;
      readonly childrenBeside: boolean;
    } {
      return {
        path,
        childrenBeside: true,
      };
    },),
  };
  while (state.queue
    .length
    > 0) {
    /**
     The next file.
     */
    const next = state.queue
      .pop();
    if (next === undefined) break;
    /**
     Its facts, when it is a file of the tree.
     */
    const facts = factsOf.get(next.path,);
    if ((facts === undefined)
      || state.reached
        .has(next.path,)) continue;
    state.reached
      .add(next.path,);
    /**
     The folder of the file.
     */
    const folder = posix.dirname(next.path,);
    /**
     The folder its child modules stand in.
     */
    const childFolder = next.childrenBeside
      ? folder
      : posix.join(
        folder,
        posix.basename(
          next.path,
          '.rs',
        ),
      );
    for (const module of facts.modules) {
      /**
       The folder the declaration's inline modules lead to.
       */
      const base = posix.join(
        childFolder,
        ...module.within,
      );
      if (module.path !== '') {
        state.queue
          .push({
            path: posix.join(
              module.within
                .length
                === 0
                ? folder
                : base,
              module.path,
            ),
            childrenBeside: true,
          },);
      }
      else {
        state.queue
          .push(
          {
            path: posix.join(
              base,
              `${module.name}.rs`,
            ),
            childrenBeside: false,
          },
          {
            path: posix.join(
              base,
              module.name,
              'mod.rs',
            ),
            childrenBeside: true,
          },
          );
      }
    }
    state.queue
      .push(...facts.includes
        .map(function included(path,): {
          readonly path: string;
          readonly childrenBeside: boolean;
        } {
          return {
            path: posix.join(
              folder,
              path,
            ),
            childrenBeside: false,
          };
        },),);
  }
  return state.reached;
}

//endregion The files a crate compiles
