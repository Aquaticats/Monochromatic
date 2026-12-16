/**
 The names one source file declares and the paths it writes, read in one pass over its characters.

 A path is read in each form the crate writes it: `crate::`, `self::`, `super::` and the library crate's own name at the
 front, a `use` declaration's brace list with each entry a path of its own, and a path anywhere else in the file, a macro
 body included. The names a file declares are read in the same pass, because a use is followed to the file that defines
 the item only when a declaration of that name is found.

 Comments, string literals, raw strings and character literals are skipped, so a path written inside one is no use.

 The reading is one linear pass over the text (`AGENTS.md`, rule `RG2`): the place it stands at never moves backwards, and
 every look ahead stands where the reader already is.

 @module
 */

import {
  afterBlanks,
  chainAfter,
  codeAt,
  DOUBLE_QUOTE,
  LOWERCASE_B,
  LOWERCASE_R,
  nameAt,
  SINGLE_QUOTE,
  startsAName,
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
const PUBLICATION_RESETS: ReadonlySet<number> = new Set([
  SEMICOLON,
  OPENING_BRACE,
  CLOSING_BRACE,
]);

/**
 The code points that may begin a string, a raw string or a character literal, which is when the literal reader is asked.
 */
const MAY_OPEN_A_LITERAL: ReadonlySet<number> = new Set([
  DOUBLE_QUOTE,
  SINGLE_QUOTE,
  LOWERCASE_R,
  LOWERCASE_B,
]);

/**
 The code point of an exclamation mark, which stands between `macro_rules` and the macro's own name.
 */
const EXCLAMATION = 33;

/**
 The keywords that declare a name, whose next name a use may reach.

 `macro_rules` is read apart, because its name follows an exclamation mark.
 */
const DECLARING_KEYWORDS: ReadonlySet<string> = new Set([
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
const PUBLICATION_RESET_WORDS: ReadonlySet<string> = new Set([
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
type Reading = {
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
function readUse({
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
function declaredNameAt({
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

/**
 Read one source file's declarations and paths.

 @param text - the file's text

 @param crateNames - the names the crate's own root is written with, besides `crate`, `self` and `super`

 @returns the names the file declares, the paths its use declarations write, and every other path it writes

 @example
 ```ts
 const scan = scanOf({ text: 'use crate::lock;\n', crateNames: ['git_policy_cli'] });
 ```
 */
export function scanOf({
  text,
  crateNames,
}: {
  readonly text: string;
  readonly crateNames: readonly string[];
},): OneFileScan {
  return (function readFile(): OneFileScan {
    /**
     Every name a declaration of this file defines.
     */
    const definitions = new Set<string>();
    /**
     The paths this file's use declarations write.
     */
    const named: NamedPath[] = [];
    /**
     Every other path this file writes.
     */
    const paths: PathWritten[] = [];
    /**
     The macro names this file exports at the crate root.
     */
    const rootMacros = new Set<string>();
    /**
     Where the pass stands, and what the last statement published.
     */
    const reading: Reading = {
      at: 0,
      published: false,
      exporting: false,
    };
    while (reading.at < text.length) {
      reading.at = afterBlanks({
        text,
        at: reading.at,
      },);
      if (reading.at >= text.length)
        break;
      /**
       The code point at this place.
       */
      const code = codeAt({
        text,
        at: reading.at,
      },);
      if (MAY_OPEN_A_LITERAL.has(code,)) {
        /**
         The literal that begins here, when one does.
         */
        const literal = afterLiteral({
          text,
          at: reading.at,
        },);
        if (literal.after !== undefined) {
          reading.at = literal.after;
          continue;
        }
      }
      if (PUBLICATION_RESETS.has(code,)) {
        reading.published = false;
        reading.exporting = false;
      }
      if (!startsAName(code,)) {
        reading.at += 1;
        continue;
      }
      /**
       The word at this place, which is a keyword, a name, or neither.
       */
      const word = nameAt({
        text,
        at: reading.at,
      },);
      if (word.name === undefined) {
        reading.at += 1;
        continue;
      }
      reading.at = word.after;
      if (word.name === 'pub') {
        reading.published = true;
        continue;
      }
      if (word.name === 'macro_export') {
        reading.exporting = true;
        continue;
      }
      if (word.name === 'use') {
        /**
         The entries this declaration writes.
         */
        const written = readUse({
          text,
          at: reading.at,
          published: reading.published,
        },);
        named.push(...written.named,);
        reading.published = false;
        reading.at = written.after;
        continue;
      }
      if (PUBLICATION_RESET_WORDS.has(word.name,))
        reading.published = false;
      if (word.name === 'macro_rules') {
        /**
         Where the macro's name stands, past the exclamation mark a macro declaration writes.
         */
        const namePlace = codeAt({
          text,
          at: reading.at,
        },) === EXCLAMATION
          ? reading.at + 1
          : reading.at;
        /**
         The macro's name.
         */
        const macroName = nameAt({
          text,
          at: afterBlanks({
            text,
            at: namePlace,
          },),
        },);
        if (macroName.name !== undefined) {
          definitions.add(macroName.name,);
          if (reading.exporting)
            rootMacros.add(macroName.name,);
        }
        reading.exporting = false;
        reading.at = macroName.name === undefined ? namePlace : macroName.after;
        continue;
      }
      if (DECLARING_KEYWORDS.has(word.name,)) {
        /**
         The name this declaration writes.
         */
        const declared = declaredNameAt({
          text,
          at: reading.at,
        },);
        if (declared.name !== undefined)
          definitions.add(declared.name,);
        reading.at = declared.after;
        continue;
      }
      if (crateNames.includes(word.name,) || (word.name === 'crate')
        || (word.name === 'self')
        || (word.name === 'super')) {
        /**
         The segments after this keyword.

         A keyword standing alone names no file: `pub(crate)` writes one, and so does a `self` whose field is read with a
         dot rather than a path separator.
         */
        const chain = chainAfter({
          text,
          at: reading.at,
        },);
        if (chain.rest
          .length
          > 0) {
          paths.push({
            written: [
              word.name,
              ...chain.rest,
            ].join('::',),
            segments: [
              word.name,
              ...chain.rest,
            ],
            glob: false,
          },);
        }
        reading.at = chain.after;
      }
    }
    return {
      definitions,
      named,
      paths,
      rootMacros,
    };
  })();
}
