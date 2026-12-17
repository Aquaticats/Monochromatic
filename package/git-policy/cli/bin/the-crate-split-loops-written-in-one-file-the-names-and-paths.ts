/**
 The names and paths one source file declares, and their scanning helpers.
 */

import {
  afterBlanks,
  codeAt,
  DOUBLE_QUOTE,
  LOWERCASE_B,
  LOWERCASE_R,
  nameAt,
  SINGLE_QUOTE,
} from './the-crate-split-loops-source-characters.ts';
import { afterLiteral, } from './the-crate-split-loops-source-literals.ts';
import { useTreeAt, } from './the-crate-split-loops-use-declaration.ts';

/**
 The code point of a semicolon, which ends a `use` declaration and many other statements.
 */
const SEMICOLON = 59;

/**
 The code point of an opening brace.
 */
const OPENING_BRACE = 123;

/**
 The code point of a closing brace.
 */
const CLOSING_BRACE = 125;

/**
 The code points that end the reach of a `pub` written before a `use`, so a `pub` of one declaration never publishes the
 next.
 */
export const PUBLICATION_RESETS: ReadonlySet<number> = new Set([
  SEMICOLON,
  OPENING_BRACE,
  CLOSING_BRACE,
]);

/**
 The code points that may begin a string, a raw string or a character literal, which is when the literal reader is asked.
 */
export const MAY_OPEN_A_LITERAL: ReadonlySet<number> = new Set([
  DOUBLE_QUOTE,
  SINGLE_QUOTE,
  LOWERCASE_R,
  LOWERCASE_B,
]);

/**
 The code point of an exclamation mark, which stands between `macro_rules` and the macro's own name.
 */
export const EXCLAMATION = 33;

/**
 The keywords that declare a name, whose next name a use may reach.

 `macro_rules` is read apart, because its name follows an exclamation mark.
 */
export const DECLARING_KEYWORDS: ReadonlySet<string> = new Set([
  'const',
  'enum',
  'fn',
  'mod',
  'static',
  'struct',
  'trait',
  'type',
  'union',
]);

/**
 The words a declaration may write between its keyword and its own name: `const fn row`, `static mut TABLE`,
 `extern "C" fn start` and `async unsafe fn read`.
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
 The keywords that reset a `pub` standing before them, because they open a declaration of their own.
 */
export const PUBLICATION_RESET_WORDS: ReadonlySet<string> = new Set([
  ...DECLARING_KEYWORDS,
  'impl',
  'let',
  'macro_rules',
]);

/**
 One path as a file writes it, with the segments it names from its first one.
 */
export type PathWritten = {
  /**
   The path as the file writes it, its segments joined with the separator, with `*` at the end of a glob.
   */
  readonly written: string;
  /**
   The path's segments, the first one being `crate`, `self`, `super` or a crate's own name.
   */
  readonly segments: readonly string[];
  /**
   Whether the path ends in `*`.
   */
  readonly glob: boolean;
};

/**
 One path a `use` declaration writes, with the name it binds in the file that writes it.
 */
export type NamedPath = PathWritten & {
  /**
   The name this use binds: the path's last segment, the alias after `as`, or `*` for a glob.
   */
  readonly localName: string;
  /**
   Whether the declaration is `pub use` in any of its visibilities, which is what makes it a re-export.
   */
  readonly exported: boolean;
};

/**
 What one source file's text holds: the names it declares, the paths its `use` declarations write, and every other path
 in its body.
 */
export type OneFileScan = {
  /**
   Every name a declaration of this file defines.
   */
  readonly definitions: ReadonlySet<string>;
  /**
   Each path a `use` declaration writes, in source order.
   */
  readonly named: readonly NamedPath[];
  /**
   Every path written outside a `use` declaration, in source order.
   */
  readonly paths: readonly PathWritten[];
  /**
   The macro names this file exports at the crate root with `#[macro_export]`, which a `crate::name` path reaches
   whatever module the file stands in.
   */
  readonly rootMacros: ReadonlySet<string>;
};

/**
 The place the pass stands at, and the three facts a statement carries from one place to the next.
 */
export type Reading = {
  /**
   Where the reader stands.
   */
  at: number;
  /**
   Whether a `pub` was written before this place, which publishes the `use` that follows it.
   */
  published: boolean;
  /**
   Whether the attribute read last exports a macro at the crate root, which the next `macro_rules` carries.
   */
  exporting: boolean;
};

/**
 Read one `use` declaration at one place, with the name it binds for each of its entries.

 @param text - the text being read

 @param at - the place just after the keyword `use`

 @param published - whether a `pub` stands before the declaration

 @returns the entries it writes and the place after the statement

 @example
 ```ts
 const written = readUse({ text: 'use crate::a::{b, c};\n', at: 4, published: false });
 ```
 */
export function readUse({
  text,
  at,
  published,
}: {
  readonly text: string;
  readonly at: number;
  readonly published: boolean;
},): {
  readonly named: readonly NamedPath[];
  readonly after: number
} {
  /**
   The entries the declaration writes.
   */
  const written = useTreeAt({
    text,
    at: afterBlanks({
      text,
      at,
    },),
    prefix: [],
    depth: 0,
  },);
  /**
   The place after the statement's semicolon.
   */
  const after = afterBlanks({
    text,
    at: written.after,
  },);
  return {
    named: written.entries
      .map(function named(entry) {
      /**
       The name this entry binds in the file.
       */
        const localName = entry.alias ?? (entry.glob ? '*' : (entry.segments
          .at(-1,)
          ?? ''));
        return {
          written: [
            ...entry.segments,
            ...(entry.glob ? ['*',] : []),
          ].join('::',),
          segments: entry.segments,
          glob: entry.glob,
          localName,
          exported: published,
        };
      },),
    after: codeAt({
      text,
      at: after,
    },) === SEMICOLON
      ? after + 1
      : after,
  };
}

/**
 Read the name a declaration writes after its keyword, past the words and literals a declaration may write first.

 @param text - the text being read

 @param at - the place just after the keyword

 @returns the declared name and the place after it, and the place alone when no name is written

 @example
 ```ts
 const declared = declaredNameAt({ text: 'const fn row(', at: 5 });
 ```
 */
export function declaredNameAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): {
  readonly name?: string;
  readonly after: number
} {
  return (function pastTheWords(): {
    readonly name?: string;
    readonly after: number
  } {
    /**
     The place the next word stands at.
     */
    const cursor = { at: afterBlanks({
      text,
      at,
    },), };
    for (;;) {
      /**
       The literal standing here, when one does: an `extern "C" fn` writes one before the name.
       */
      const literal = MAY_OPEN_A_LITERAL.has(codeAt({
        text,
        at: cursor.at,
      },),)
        ? afterLiteral({
          text,
          at: cursor.at,
        },)
        : {};
      if (literal.after !== undefined) {
        cursor.at = afterBlanks({
          text,
          at: literal.after,
        },);
        continue;
      }
      /**
       The word standing here, which is a word before the name or the name itself.
       */
      const word = nameAt({
        text,
        at: cursor.at,
      },);
      if (word.name === undefined)
        return { after: cursor.at, };
      cursor.at = afterBlanks({
        text,
        at: word.after,
      },);
      if (WORDS_BEFORE_A_NAME.has(word.name,))
        continue;
      return {
        name: word.name,
        after: cursor.at,
      };
    }
  })();
}
