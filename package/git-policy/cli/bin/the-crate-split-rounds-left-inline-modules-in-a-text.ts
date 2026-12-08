/**
 The inline module bodies one text of the crate writes, every name a body declares, and the body each line and each
 declaration stands in.

 The walk that answers whether one re-export's path stays inside those bodies stands in
 `the-crate-split-rounds-left-whether-a-path-stays-inside-a-body.ts`.

 A `mod name { … }` body is a module Rust resolves a path from, and a `mod name;` is a file of the same folder, so the two
 declarations of one name send a path to two different places. Every reading here answers that from the code of one file:
 comments and literals blanked first, brackets paired, and the body each declaration and each line stands in.

 The bracket reader and the path reader are the crate's own: `afterBlanks` and `nameAt` of
 `the-crate-split-loops-source-characters.ts`.

 @module
 */
import {
  afterBlanks,
  codeAt,
  DOUBLE_QUOTE,
  nameAt,
  startsAName,
} from './the-crate-split-loops-source-characters.ts';
import { afterLiteral, } from './the-crate-split-loops-source-literals.ts';

/**
 The code point of an opening brace, which opens a module's body and every other block a file writes.
 */
const OPENING_BRACE = 123;

/**
 The code point of a closing brace, which closes one.
 */
const CLOSING_BRACE = 125;

/**
 The code point of an opening parenthesis, which opens a `macro_rules!` body written with one.
 */
const OPENING_PARENTHESIS = 40;

/**
 The code point of a closing parenthesis, which closes one.
 */
const CLOSING_PARENTHESIS = 41;

/**
 The code point of an opening square bracket, which opens a `macro_rules!` body written with one.
 */
const OPENING_BRACKET = 91;

/**
 The code point of a closing square bracket, which closes one.
 */
const CLOSING_BRACKET = 93;

/**
 The code point of a semicolon, which ends a `mod` declaration that names another file and every other statement.
 */
const SEMICOLON = 59;

/**
 The keywords that declare a name by an item written in a body, which is what a re-export of that name reaches inside the
 file.

 `mod` is read apart, because a declaration of it with no body names another file.
 */
const ITEM_KEYWORDS: ReadonlySet<string> = new Set([
  'const',
  'enum',
  'fn',
  'static',
  'struct',
  'trait',
  'type',
  'union',
]);

/**
 The words a declaration may write between its keyword and its own name: `const fn`, `static mut TABLE`,
 `extern "C" fn` and `async unsafe fn`.
 */
const WORDS_BEFORE_A_NAME: ReadonlySet<string> = new Set([
  'async',
  'const',
  'extern',
  'fn',
  'mut',
  'unsafe',
]);

/**
 The words a function writes after a leading `const`: the function's own keyword and what may stand before it.
 After any of them the name is recorded where `fn` stands, so the `const` before them records nothing.
 */
const WORDS_OF_A_FUNCTION_AFTER_CONST: ReadonlySet<string> = new Set([
  'async',
  'extern',
  'fn',
  'unsafe',
]);

/**
 The name an item keyword declares, past the words a declaration may write before it and past a literal an
 `extern "C"` writes.

 @param text - the code being read

 @param at - the place just after the keyword

 @returns the declared name and the place after it, and nothing when no name is written

 @example
 ```ts
 const declared = declaredNameAt({ text: 'const fn row(', at: 5 });
 ```
 */
function declaredNameAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): { readonly name?: string } {
  /**
   The place the next word stands at.
   */
  const cursor = { at: afterBlanks({
    text,
    at,
  },), };
  for (;;) {
    /**
     The word standing here, which is a word before the name or the name itself.
     */
    const word = nameAt({
      text,
      at: cursor.at,
    },);
    if (word.name === undefined)
      return {};
    if (!WORDS_BEFORE_A_NAME.has(word.name,))
      return { name: word.name, };
    cursor.at = afterBlanks({
      text,
      at: word.after,
    },);
    /**
     A literal standing here, which an `extern "C" fn` writes before the name.
     */
    if (codeAt({
      text,
      at: cursor.at,
    },) === DOUBLE_QUOTE) {
      /**
       The piece the literal reader takes from this place, which is the literal or the text's own end.
       */
      const literal = afterLiteral({
        text,
        at: cursor.at,
      },);
      cursor.at = afterBlanks({
        text,
        at: literal.after ?? cursor.at,
      },);
    }
  }
}

/**
 The code point of a line feed, which ends a line of the text and starts the next one in the bracket it stands in.
 */
const LINE_FEED = 10;

/**
 The bracket a delimiter opens, with the code point that closes it.
 */
const DELIMITERS_OF: ReadonlyMap<number, number> = new Map([
  [
    OPENING_BRACE,
    CLOSING_BRACE,
  ],
  [
    OPENING_PARENTHESIS,
    CLOSING_PARENTHESIS,
  ],
  [
    OPENING_BRACKET,
    CLOSING_BRACKET,
  ],
]);

/**
 The code points that close a bracket, each of which pops the bracket the reading stands in.
 */
const CLOSING_DELIMITERS: ReadonlySet<number> = new Set([
  CLOSING_BRACE,
  CLOSING_PARENTHESIS,
  CLOSING_BRACKET,
]);

/**
 One `mod` declaration a text writes: its name, the body it stands in, and whether it names another file.
 */
export type ModuleDeclaration = {
  /**
   The module's name, which is the first segment a path reaching it writes.
   */
  readonly name: string;
  /**
   Whether the declaration is `mod name;` and so names another file, rather than `mod name { … }` and so holds a body.
   */
  readonly namesAFile: boolean;
  /**
   The bracket whose body the declaration's name and its own body or semicolon stand in, or -1 at the file's top
   level.

   The enclosing body is what a path is resolved from, and it is not a depth: two sibling modules' bodies stand at one
   depth and are two bodies, and a name declared in a `fn` body declares no module wherever it stands.
   */
  readonly enclosing: number;
  /**
   The bracket the declaration's own body opens with `{`, which is the body a path goes on inside, or -1 for a
   declaration that names a file.
   */
  readonly body: number;
};

/**
 What the `mod` declarations of one text say: each of them, and the bracket each line of the text starts inside.

 A line's bracket is the one its first character stands in, so a `pub use` read from one line is resolved from the body
 that line stands in rather than from the body of what follows it.

 A `mod` declaration is read where the code writes the keyword `mod` and then a name and then either a body's `{` or a
 `;`, whatever attribute or visibility stands before the keyword, so the reading does not depend on how the line is laid
 out.

 A `mod` declaration written inside the body of a `macro_rules!`, whatever delimiter that body is written with, declares
 no module: Rust compiles it only where the macro is invoked, and it stands in a block no module owns.
 */
export type ModuleShape = {
  readonly declarations: readonly ModuleDeclaration[];
  readonly enclosingOfLine: readonly number[];
  readonly offsetOfLine: readonly number[];
  /**
   The bracket each `macro_rules!` body stands in.

   A macro's text declares no module here, and what a macro expands to is no module of this file's source at all, so a
   body that holds one is a body whose names this reading cannot know in full: a statement resolved through it is never
   certain.
   */
  readonly macroHeldBy: readonly number[];
  /**
   Every name a body declares by an item keyword written in it, which is what a re-export of that name reaches inside the
   file rather than another file's name.
   */
  readonly items: readonly ItemDeclaration[];
  /**
   The bracket of every body that holds a `use` carrying a visibility of its own, which is a name that body publishes.
   */
  readonly publishedImportsHeldBy: readonly number[];
};

/**
 One name a body declares by an item keyword: the name, and the bracket of the body it is written in.
 */
export type ItemDeclaration = {
  readonly name: string;
  readonly enclosing: number;
};

/**
 The place of the next bracket the text opens after one place.

 @param text - the code being read

 @param at - the place to search from

 @returns that place, and -1 when the text opens no bracket after it

 @example
 ```ts
 const place = placeOfTheNextBracket({ text: 'macro_rules! make ( () => () );', at: 18 });
 ```
 */
function placeOfTheNextBracket({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  for (let place = at; place < text.length; place += 1) {
    if (DELIMITERS_OF.has(codeAt({
      text,
      at: place,
    },),))
      return place;
  }
  return -1;
}

/**
 Read the `mod` declarations of one text and the bracket each of its lines starts inside.

 The text handed here is the code of a file, its comments and literals blanked
 (`textOutsideItsCommentsAndLiterals`), so a declaration written inside a comment or a string is no declaration and a
 brace written inside one opens no bracket.

 @param text - the code of one file, its comments and literals blanked

 @returns the declarations in the order the text writes them, and the bracket of each line

 @example
 ```ts
 const shape = moduleShapeOf({ text: 'mod other {\n    mod inner;\n}\nmod a_file;\n' });
 ```
 */
export function moduleShapeOf({ text, }: {
  readonly text: string;
},): ModuleShape {
  /**
   The declarations found so far.
   */
  const declarations: ModuleDeclaration[] = [];
  /**
   The bracket each line starts inside, the first line standing at the file's top level.
   */
  const enclosingOfLine: number[] = [-1,];
  /**
   The place each line starts at, the first line at the text's own start.
   */
  const offsetOfLine: number[] = [0,];
  /**
   The bracket that holds each bracket, by the index the reading gives it.
   */
  const enclosing: number[] = [];
  /**
   The brackets standing open, innermost last.
   */
  const stack: number[] = [];
  /**
   The brackets a `macro_rules!` body opened, whose contents declare no module.
   */
  const macroBodies = new Set<number>();
  /**
   The bracket each of those bodies stands in, which is the body whose names a macro could declare.
   */
  const macroHeldBy: number[] = [];
  /**
   The names declared by an item keyword.
   */
  const items: ItemDeclaration[] = [];
  /**
   The bodies that import a name under a visibility of their own.
   */
  const publishedImportsHeldBy: number[] = [];
  /**
   Whether a visibility stands before the keyword at this place, which a `use` after it publishes the names it brings in.
   */
  const publication = { stands: false, };
  /**
   Where the reading stands, and the place of a `macro_rules!` body's bracket it has still to open.
   */
  const walk = {
    at: 0,
    macroBracketAt: -1,
  };
  while (walk.at < text.length) {
    /**
     The code point at this place.
     */
    const code = codeAt({
      text,
      at: walk.at,
    },);
    if (code === LINE_FEED) {
      enclosingOfLine.push(stack.at(-1,) ?? (-1),);
      offsetOfLine.push(walk.at + 1,);
      walk.at += 1;
      continue;
    }
    if (DELIMITERS_OF.has(code,)) {
      if (code === OPENING_BRACE)
        publication.stands = false;
      /**
       The index this bracket is given.
       */
      const index = enclosing.length;
      enclosing.push(stack.at(-1,) ?? (-1),);
      stack.push(index,);
      if (walk.at === walk.macroBracketAt) {
        macroBodies.add(index,);
        macroHeldBy.push(enclosing[index] ?? (-1),);
        walk.macroBracketAt = -1;
      }
      walk.at += 1;
      continue;
    }
    if (CLOSING_DELIMITERS.has(code,)) {
      if (code === CLOSING_BRACE)
        publication.stands = false;
      stack.pop();
      walk.at += 1;
      continue;
    }
    if (code === SEMICOLON)
      publication.stands = false;
    if (!startsAName(code,)) {
      walk.at += 1;
      continue;
    }
    /**
     The word that begins here, which is the keyword `mod` or something else.
     */
    const word = nameAt({
      text,
      at: walk.at,
    },);
    if (word.name === undefined) {
      walk.at += 1;
      continue;
    }
    walk.at = word.after;
    if (word.name === 'macro_rules') {
      /**
       The place of the bracket the macro's body or its matcher opens, which the reading steps to.
       */
      const bracketAt = placeOfTheNextBracket({
        text,
        at: walk.at,
      },);
      if (bracketAt !== (-1)) {
        walk.macroBracketAt = bracketAt;
        walk.at = bracketAt;
      }
      continue;
    }
    if (word.name === 'pub') {
      publication.stands = true;
      continue;
    }
    if (word.name === 'use') {
      if (!publication.stands)
        continue;
      publishedImportsHeldBy.push(stack.at(-1,) ?? (-1),);
      publication.stands = false;
      continue;
    }
    if (ITEM_KEYWORDS.has(word.name,)) {
      if (stack.some(function inAMacroBody(index) {
        return macroBodies.has(index,);
      },))
        continue;
      /**
       The word after the keyword, which is another word of the same declaration when the keyword is the `const` of a
       `const fn`.
       */
      const following = nameAt({
        text,
        at: afterBlanks({
          text,
          at: walk.at,
        },),
      },);
      /**
       Whether this keyword is the `const` a function writes before its own keyword. Its `fn` records the name, and
       recording it here too would write one declaration twice.
       */
      const isTheConstOfAFunction = (word.name === 'const')
        && (following.name !== undefined)
        && WORDS_OF_A_FUNCTION_AFTER_CONST.has(following.name,);
      if (isTheConstOfAFunction)
        continue;
      /**
       The name the keyword declares, past the words a declaration may write before it.
       */
      const declared = declaredNameAt({
        text,
        at: walk.at,
      },);
      /**
       The name that declaration writes, when it writes one.
       */
      const declaredName = declared.name;
      if (declaredName !== undefined) {
        items.push({
          name: declaredName,
          enclosing: stack.at(-1,) ?? (-1),
        },);
      }
      continue;
    }
    if (word.name !== 'mod')
      continue;
    if (stack.some(function inAMacroBody(index) {
      return macroBodies.has(index,);
    },))
      continue;
    /**
     The name the keyword declares, past the blanks between them.
     */
    const named = nameAt({
      text,
      at: afterBlanks({
        text,
        at: walk.at,
      },),
    },);
    if (named.name === undefined)
      continue;
    /**
     The place of what ends the declaration, which a body's `{` or the semicolon of one that names another file.
     */
    const terminatorAt = afterBlanks({
      text,
      at: named.after,
    },);
    /**
     That code point.
     */
    const terminator = codeAt({
      text,
      at: terminatorAt,
    },);
    if ((terminator !== OPENING_BRACE) && (terminator !== SEMICOLON))
      continue;
    declarations.push({
      name: named.name,
      namesAFile: terminator === SEMICOLON,
      enclosing: stack.at(-1,) ?? (-1),
      body: terminator === OPENING_BRACE
        ? enclosing.length
        : -1,
    },);
  }
  return {
    declarations,
    enclosingOfLine,
    offsetOfLine,
    macroHeldBy,
    items,
    publishedImportsHeldBy,
  };
}
