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
 Whether a token is the word given.

 @param token - the token, when there is one

 @param word - the word

 @returns whether it is that identifier

 @example
 ```ts
 isWord({ kind: 'identifier', text: 'join', at: 0 }, 'join'); // true
 ```
 */
function isWord(token: RustToken | undefined, word: string,): boolean {
  return (token?.kind === 'identifier') && (token.text === word);
}

/**
 Whether a token is the punctuation given.

 @param token - the token, when there is one

 @param mark - the punctuation

 @returns whether it is that punctuation

 @example
 ```ts
 isMark({ kind: 'punctuation', text: '(', at: 0 }, '('); // true
 ```
 */
function isMark(token: RustToken | undefined, mark: string,): boolean {
  return (token?.kind === 'punctuation') && (token.text === mark);
}

/**
 The string token at a position, when there is one.

 @param token - the token, when there is one

 @returns the string's value, or an empty text

 @example
 ```ts
 stringAt({ kind: 'string', text: 'a', at: 0 }); // 'a'
 ```
 */
function stringAt(token: RustToken | undefined,): string {
  return token?.kind === 'string' ? token.text : '';
}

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
  if (!isMark(tokens[joinAt - 1], '.',)) return '';
  if (!isMark(tokens[joinAt - 2], ')',)) return '';
  /**
   The literal inside the builder's parentheses.
   */
  const literal = stringAt(tokens[joinAt - 3],);
  if ((literal === '') || (!isMark(tokens[joinAt - 4], '(',))) return '';
  if (!PATH_BUILDERS.has(tokens[joinAt - 5]?.text ?? '',)) return '';
  if (!(isMark(tokens[joinAt - 6], ':',) && isMark(tokens[joinAt - 7], ':',))) return '';
  return PATH_TYPES.has(tokens[joinAt - 8]?.text ?? '',) ? literal : '';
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
    if (isWord(tokens[at], 'join',)
      && isMark(tokens[at + 1], '(',)
      && (stringAt(tokens[at + 2],) !== '')
      && isMark(tokens[at + 3], ')',)) {
      /**
       The first builder literal when the chain starts from `Path::new` or `PathBuf::from`.
       */
      const prefix = pathBuilderLiteralBefore({
        tokens,
        joinAt: at,
      },);
      /**
       The parts of the chain and the cursor that walks it.
       */
      const state = {
        parts: prefix === '' ? [] : [prefix,],
        cursor: at,
      };
      while (isWord(tokens[state.cursor], 'join',)
        && isMark(tokens[state.cursor + 1], '(',)
        && (stringAt(tokens[state.cursor + 2],) !== '')
        && isMark(tokens[state.cursor + 3], ')',)) {
        state.parts.push(stringAt(tokens[state.cursor + 2],),);
        state.cursor += 4;
        if (!(isMark(tokens[state.cursor], '.',) && isWord(tokens[state.cursor + 1], 'join',))) break;
        state.cursor += 1;
      }
      found.push({
        value: state.parts.join('/',),
        start: at,
        end: state.cursor,
      },);
    }
    else if (isWord(tokens[at], 'concat',) && isMark(tokens[at + 1], '!',) && isMark(tokens[at + 2], '(',)) {
      /**
       The literal pieces and the cursor inside `concat!`.
       */
      const state = {
        parts: [] as string[],
        cursor: at + 3,
      };
      while (state.cursor < tokens.length) {
        /**
         The literal piece, when the next token is one.
         */
        const piece = stringAt(tokens[state.cursor],);
        if (piece === '') break;
        state.parts.push(piece,);
        state.cursor += 1;
        if (isMark(tokens[state.cursor], ',',)) state.cursor += 1;
        else break;
      }
      if (isMark(tokens[state.cursor], ')',) && (state.parts.length > 1)) found.push({
        value: state.parts.join('',),
        start: at,
        end: state.cursor,
      },);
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
    if (INCLUDE_MACROS.has(token.text,)
      && isMark(tokens[at + 1], '!',)
      && isMark(tokens[at + 2], '(',)
      && (stringAt(tokens[at + 3],) !== '')) {
      found.push(stringAt(tokens[at + 3],),);
    }
    if (isWord(token, 'path',)
      && isMark(tokens[at - 1], '[',)
      && isMark(tokens[at + 1], '=',)
      && (stringAt(tokens[at + 2],) !== '')) {
      found.push(stringAt(tokens[at + 2],),);
    }
  }
  return found;
}

/**
 Whether each token stands inside the parentheses of a file-reading call or macro.

 @param tokens - the file's tokens

 @returns one flag per token, and the paths assembled inside such a call

 @example
 ```ts
 readingCallRangesOf({ tokens: rustTokensOf({ sourceText: 'fs::read_to_string("a")' }) });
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
    if (isMark(token, '(',)) {
      /**
       The name of the call before the opening parenthesis.
       */
      const before = tokens[at - 1];
      /**
       The name of the macro before `!(`.
       */
      const callee = isMark(before, '!',) ? tokens[at - 2] : before;
      open.push(READING_CALLS.has(callee?.kind === 'identifier' ? callee.text : '',),);
    }
    else if (isMark(token, ')',)) open.pop();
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
    if ((token.kind === 'string') && marks[at]) found.add(token.text,);
  }
  for (const path of joinedRustPathsOf({ tokens, },)) {
    if (marks[path.start]) found.add(path.value,);
  }
  return [...found,];
}
