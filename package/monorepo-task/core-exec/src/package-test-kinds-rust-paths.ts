/**
 The Rust paths a source puts together from literals, and the literals it passes to a file-reading call or macro.

 A path is assembled from consecutive `.join("...")` calls or `concat!` literals as far as it can be read without running
 anything. A path held in a variable, returned by a function, built by `format!` with a value, or read through a child
 process stays unseen.

 @module
 */

import {
  rustTokensOf,
  type RustToken,
} from './package-test-kinds-rust-tokens.ts';

//region Shapes

/**
 One path built from literal pieces, with the token range it spans.
 */
export type RustJoinedPath = {
  /**
   The assembled path.
   */
  readonly value: string;
  /**
   Where its first token stands in the file's tokens.
   */
  readonly start: number;
  /**
   Where its last token stands in the file's tokens.
   */
  readonly end: number;
};

//endregion Shapes

//region Paths written into macros and attributes

/**
 The macros whose string argument names a file beside the source.
 */
const INCLUDE_MACROS: ReadonlySet<string> = new Set([
  'include',
  'include_bytes',
  'include_str',
]);

/**
 The functions that open or list a file or folder.
 */
const READING_CALLS: ReadonlySet<string> = new Set([
  'canonicalize',
  'exists',
  'include',
  'include_bytes',
  'include_str',
  'is_dir',
  'is_file',
  'metadata',
  'open',
  'read',
  'read_dir',
  'read_link',
  'read_to_string',
  'symlink_metadata',
  'try_exists',
]);

/**
 The functions whose first argument a chain may start with before its `.join` calls.
 */
const PATH_BUILDERS: ReadonlySet<string> = new Set([
  'from',
  'new',
]);

/**
 The type names a static path starts from.
 */
const PATH_TYPES: ReadonlySet<string> = new Set([
  'Path',
  'PathBuf',
]);

/**
 The token offset from a macro's name to its first string argument.
 */
const MACRO_ARGUMENT_OFFSET = 3;

/**
 How many tokens a `join(...)` call takes: the name, the parenthesis and the literal.
 */
const JOIN_CALL_TOKENS = 4;

/**
 How many tokens stand before a `.join` when a `Path::new` or `PathBuf::from` literal starts the chain.
 */
const PATH_BUILDER_PREFIX = 8;

/**
 The literal in a `Path::new("...")`, `PathBuf::from("...")`, or `Path::new("...").join(...)` prefix before a `.join`.

 @param tokens - the file's tokens

 @param joinAt - where the `join` identifier stands

 @returns the literal, or an empty text

 @example
 ```ts
 pathBuilderLiteralBefore({ tokens, joinAt: 8 });
 ```
 */
function pathBuilderLiteralBefore({
  tokens,
  joinAt,
}: {
  readonly tokens: readonly RustToken[];
  readonly joinAt: number;
},): string {
  /**
   The tokens before the `.join` call.
   */
  const prefix = tokens.slice(
    joinAt - PATH_BUILDER_PREFIX,
    joinAt,
  );
  if (prefix.length !== PATH_BUILDER_PREFIX) return '';
  /**
   The prefix' parts in order: type, `::`, builder, `(`, literal, `)`, `.`.
   */
  const [type, colonOne, colonTwo, builder, open, literal, close, dot,] = prefix;
  if (type?.kind !== 'identifier') return '';
  if (!PATH_TYPES.has(type.text,)) return '';
  if (colonOne?.text !== ':') return '';
  if (colonTwo?.text !== ':') return '';
  if (builder?.kind !== 'identifier') return '';
  if (!PATH_BUILDERS.has(builder.text,)) return '';
  if (open?.text !== '(') return '';
  if (literal?.kind !== 'string') return '';
  if (close?.text !== ')') return '';
  if (dot?.text !== '.') return '';
  return literal.text;
}

//endregion Paths written into macros and attributes

//region Reading the tokens

/**
 Every path assembled from `.join` calls or `concat!` literals, with its token range.

 @param tokens - the file's tokens

 @returns each assembled path

 @example
 ```ts
 joinedRustPathsOf({ tokens: rustTokensOf({ sourceText: 'root.join("package").join("a")' }) });
 ```
 */
export function joinedRustPathsOf({ tokens, }: { readonly tokens: readonly RustToken[]; },): readonly RustJoinedPath[] {
  /**
   The paths found so far.
   */
  const found: RustJoinedPath[] = [];
  for (let at = 0; at < tokens.length; at += 1) {
    /**
     The call's name.
     */
    const callee = tokens[at];
    /**
     The opening parenthesis of the call.
     */
    const open = tokens[at + 1];
    /**
     The string argument of the call.
     */
    const literal = tokens[at + 2];
    /**
     The closing parenthesis of the call.
     */
    const close = tokens[at + MACRO_ARGUMENT_OFFSET];
    if ((callee?.kind === 'identifier')
      && (callee.text === 'join')
      && (open?.text === '(')
      && (literal?.kind === 'string')
      && (close?.text === ')')) {
      /**
       The literal a `Path::new` or `PathBuf::from` prefix gives, when it has one.
       */
      const prefix = pathBuilderLiteralBefore({
        tokens,
        joinAt: at,
      },);
      /**
       The chain's parts.
       */
      const parts: string[] = prefix === '' ? [] : [prefix,];
      /**
       The chain's cursor.
       */
      const state = { cursor: at, };
      while (state.cursor < tokens.length) {
        /**
         The next `join` call's name.
         */
        const stepCallee = tokens[state.cursor];
        /**
         The next call's opening parenthesis.
         */
        const stepOpen = tokens[state.cursor + 1];
        /**
         The next call's string argument.
         */
        const stepLiteral = tokens[state.cursor + 2];
        /**
         The next call's closing parenthesis.
         */
        const stepClose = tokens[state.cursor + MACRO_ARGUMENT_OFFSET];
        if (stepCallee?.kind !== 'identifier') break;
        if (stepCallee.text !== 'join') break;
        if (stepOpen?.text !== '(') break;
        if (stepLiteral?.kind !== 'string') break;
        if (stepClose?.text !== ')') break;
        parts.push(stepLiteral.text,);
        state.cursor += JOIN_CALL_TOKENS;
        /**
         The dot that continues the chain.
         */
        const dot = tokens[state.cursor];
        /**
         The next call's name.
         */
        const nextCallee = tokens[state.cursor + 1];
        if (dot?.text !== '.') break;
        if (nextCallee?.kind !== 'identifier') break;
        if (nextCallee.text !== 'join') break;
        state.cursor += 1;
      }
      found.push({
        value: parts.join('/',),
        start: at,
        end: state.cursor,
      },);
    }
    else if ((callee?.kind === 'identifier')
      && (callee.text === 'concat')
      && (open?.text === '!')
      && (tokens[at + 2]?.text === '(')) {
      /**
       The literal pieces.
       */
      const parts: string[] = [];
      /**
       The cursor inside `concat!`.
       */
      const state = { cursor: at + MACRO_ARGUMENT_OFFSET, };
      while (state.cursor < tokens.length) {
        /**
         The next literal piece.
         */
        const piece = tokens[state.cursor];
        if (piece?.kind !== 'string') break;
        parts.push(piece.text,);
        state.cursor += 1;
        /**
         The comma between pieces, when there is one.
         */
        const comma = tokens[state.cursor];
        if (comma?.text !== ',') break;
        state.cursor += 1;
      }
      /**
       The closing parenthesis.
       */
      const closer = tokens[state.cursor];
      if ((closer?.text === ')') && (parts.length > 1)) {
        found.push({
          value: parts.join('',),
          start: at,
          end: state.cursor,
        },);
      }
    }
  }
  return found;
}

/**
 The paths the compiler reads while building the file: `include!`, `include_str!`, `include_bytes!` and `#[path = "..."]`.

 @param tokens - the file's tokens

 @returns each literal path relative to the source file

 @example
 ```ts
 compileTimeRustPathsOf({ tokens: rustTokensOf({ sourceText: 'include_str!("../a.txt")' }) });
 ```
 */
export function compileTimeRustPathsOf({ tokens, }: { readonly tokens: readonly RustToken[]; },): readonly string[] {
  /**
   The paths found so far.
   */
  const found: string[] = [];
  for (const [at, token,] of tokens.entries()) {
    if (INCLUDE_MACROS.has(token.text,)) {
      /**
       The bang of the macro call.
       */
      const bang = tokens[at + 1];
      /**
       The opening parenthesis of the macro call.
       */
      const open = tokens[at + 2];
      /**
       The string argument of the macro call.
       */
      const argument = tokens[at + MACRO_ARGUMENT_OFFSET];
      if ((bang?.text === '!')
        && (open?.text === '(')
        && (argument?.kind === 'string')) {
        found.push(argument.text,);
      }
    }
    if ((token.kind === 'identifier') && (token.text === 'path')) {
      /**
       The bracket before a `path` attribute word.
       */
      const before = tokens[at - 1];
      /**
       The equals sign after a `path` attribute word.
       */
      const equals = tokens[at + 1];
      /**
       The value after the equals sign.
       */
      const value = tokens[at + 2];
      if ((before?.text === '[')
        && (equals?.text === '=')
        && (value?.kind === 'string')) {
        found.push(value.text,);
      }
    }
  }
  return found;
}

/**
 Whether each token stands inside the parentheses of a file-reading call or macro.

 @param tokens - the file's tokens

 @returns one flag per token

 @example
 ```ts
 readingCallMarksOf({ tokens: rustTokensOf({ sourceText: 'fs::read_to_string("a")' }) });
 ```
 */
function readingCallMarksOf({ tokens, }: { readonly tokens: readonly RustToken[]; },): readonly boolean[] {
  /**
   The stack of open parentheses, each true when its call reads a file.
   */
  const open: boolean[] = [];
  /**
   How many reading calls are open around each token.
   */
  const marks: boolean[] = [];
  for (const [at, token,] of tokens.entries()) {
    if (token.text === '(') {
      /**
       The name before the opening parenthesis.
       */
      const before = tokens[at - 1];
      /**
       The name before `!(`.
       */
      const callee = before?.text === '!' ? tokens[at - 2] : before;
      /**
       The called name, empty when none stands there.
       */
      const name = callee?.kind === 'identifier' ? callee.text : '';
      open.push(READING_CALLS.has(name,),);
    }
    else if (token.text === ')') open.pop();
    marks.push(open.includes(true,),);
  }
  return marks;
}

/**
 The string literals inside file-reading calls or macros, and the paths assembled there.

 @param sourceText - the source

 @returns each literal or assembled path

 @example
 ```ts
 rustReadPathLiteralsOf({ sourceText: 'fs::read_to_string(root.join("package/c/d/x"));' });
 ```
 */
export function rustReadPathLiteralsOf({ sourceText, }: { readonly sourceText: string; },): readonly string[] {
  /**
   The file's tokens.
   */
  const tokens = rustTokensOf({ sourceText, },);
  /**
   Which tokens stand inside a file-reading call.
   */
  const marks = readingCallMarksOf({ tokens, },);
  /**
   The values found so far.
   */
  const found = new Set<string>();
  for (const [at, token,] of tokens.entries()) {
    /**
     Whether this token stands inside a reading call.
     */
    const marked = marks[at] ?? false;
    if ((token.kind === 'string') && marked) found.add(token.text,);
  }
  for (const path of joinedRustPathsOf({ tokens, },)) {
    /**
     Whether this assembled path starts inside a reading call.
     */
    const marked = marks[path.start] ?? false;
    if (marked) found.add(path.value,);
  }
  return [...found,];
}
