/**
 The `mod` declarations one Rust source file writes: each declaration's name, the `#[path = "..."]` attribute that
 redirects it to another file, and whether a `cfg` attribute compiles it only when testing.

 The compiler decides a file's module from the declarations that reach it, so this reading follows declarations rather than
 guessing a file from a module name. The rules are the crate's own: `checking_the_source_tree_against_the_rules/source_scan_declaration_tests.rs` reads
 the same lines for the source guard.

 @module
 */

import {
  codeAt,
  isNameCode,
} from './the-crate-split-loops-source-characters.ts';

/**
 The code point of a number sign, which opens an attribute.
 */
const NUMBER_SIGN = 35;

/**
 The code point of an opening square bracket.
 */
const OPENING_BRACKET = 91;

/**
 The code point of a closing square bracket.
 */
const CLOSING_BRACKET = 93;

/**
 The code point of an opening parenthesis.
 */
const OPENING_PARENTHESIS = 40;

/**
 The code point of a closing parenthesis.
 */
const CLOSING_PARENTHESIS = 41;

/**
 The code point of a comma.
 */
const COMMA = 44;

/**
 The code point of a double quote.
 */
const DOUBLE_QUOTE = 34;

/**
 The code point of a semicolon, which ends a file-module declaration.
 */
const SEMICOLON = 59;

/**
 The code point of a space.
 */
const SPACE = 32;

/**
 The code point of a reverse solidus, which escapes the character after it inside a string.
 */
const REVERSE_SOLIDUS = 92;

/**
 One `mod` declaration of a file: its name, the `#[path]` attribute that redirects it, and its test gate.
 */
export type Declaration = {
  /**
   The module's name, which is the name a path reaches it by.
   */
  readonly name: string;
  /**
   The file the `#[path = "..."]` attribute names, when the declaration writes one.
   */
  readonly pathAttribute?: string;
  /**
   Whether a `cfg` attribute on the declaration compiles the module only when testing.
   */
  readonly testOnly: boolean;
};

/**
 Whether a `cfg` predicate compiles only when testing: exactly `test`, or an `all(...)` listing `test`.

 A condition such as `any(test, unix)` or `not(test)` is compiled in release, and reading it as release is the safe
 direction: the scan then reads the module rather than stepping over it.

 @param predicate - the text inside one `cfg(...)` attribute

 @returns true when the module it gates is absent from the release build

 @example
 ```ts
 const gated = isTestGate({ predicate: 'all(test, unix)' });
 ```
 */
export function isTestGate({ predicate, }: {
  readonly predicate: string;
},): boolean {
  /**
   The predicate without the spaces around it.
   */
  const trimmed = predicate.trim();
  if (trimmed === 'test')
    return true;
  if (!(trimmed.startsWith('all(',) && trimmed.endsWith(')',)))
    return false;
  return splitTopLevel({ text: trimmed.slice(
    'all('.length,
    -1,
  ), },)
    .some(function gated(condition) {
      return isTestGate({ predicate: condition, },);
    },);
}

/**
 The pieces of a `cfg` predicate's list, cut at the commas that stand outside parentheses.

 @param text - the text inside the outermost parentheses

 @returns one piece per condition, each trimmed

 @example
 ```ts
 const pieces = splitTopLevel({ text: 'test, any(unix, windows)' });
 ```
 */
function splitTopLevel({ text, }: {
  readonly text: string;
},): readonly string[] {
  return (function cut(): readonly string[] {
    /**
     The pieces cut so far.
     */
    const pieces: string[] = [];
    /**
     Where the piece being read began, and how deep inside parentheses the reader stands.
     */
    const cursor = {
      start: 0,
      depth: 0,
    };
    for (let index = 0; index < text.length; index += 1) {
      /**
       The code point at this place.
       */
      const code = codeAt({
        text,
        at: index,
      },);
      if (code === OPENING_PARENTHESIS)
        cursor.depth += 1;
      else if (code === CLOSING_PARENTHESIS)
        cursor.depth = Math.max(
          0,
          cursor.depth - 1,
        );
      else if ((code === COMMA) && (cursor.depth === 0)) {
        pieces.push(text.slice(
          cursor.start,
          index,
        )
          .trim(),);
        cursor.start = index + 1;
      }
    }
    pieces.push(text.slice(cursor.start,)
      .trim(),);
    return pieces;
  })();
}

/**
 The attributes a line starts with and the declaration written after them on that line.

 An attribute's closing bracket is found with the square brackets counted and the string literals skipped, so
 `#[cfg(all(not(test), unix))]` and an attribute holding a bracket end where the attribute ends.

 @param line - one trimmed line of a source file

 @returns each attribute as written, and what stands after the last of them

 @example
 ```ts
 const written = leadingAttributes({ line: '#[cfg(test)] mod support;' });
 ```
 */
function leadingAttributes({ line, }: {
  readonly line: string;
},): {
  readonly attributes: readonly string[];
  readonly rest: string
} {
  return (function readAttributes(): {
    readonly attributes: readonly string[];
    readonly rest: string
  } {
    /**
     The attributes found so far.
     */
    const attributes: string[] = [];
    /**
     Where the declaration after them begins.
     */
    const cursor = { at: 0, };
    while ((codeAt({
      text: line,
      at: cursor.at,
    },) === NUMBER_SIGN) && (codeAt({
      text: line,
      at: cursor.at + 1,
    },) === OPENING_BRACKET)) {
      /**
       How deep inside the attribute's brackets the reader stands.
       */
      const depth = { open: 1, };
      /**
       Where the reader stands inside the attribute.
       */
      const inside = { at: cursor.at + 2, };
      /**
       Whether the reader stands inside a string literal.
       */
      const quoted = { open: false, };
      while ((inside.at < line.length) && (depth.open > 0)) {
        /**
         The code point at this place.
         */
        const code = codeAt({
          text: line,
          at: inside.at,
        },);
        if (quoted.open) {
          if ((code === REVERSE_SOLIDUS) && ((inside.at + 1) < line.length))
            inside.at += 1;
          else if (code === DOUBLE_QUOTE)
            quoted.open = false;
        }
        else if (code === DOUBLE_QUOTE)
          quoted.open = true;
        else if (code === OPENING_BRACKET)
          depth.open += 1;
        else if (code === CLOSING_BRACKET)
          depth.open -= 1;
        inside.at += 1;
      }
      if (depth.open > 0) {
        attributes.push(line.trimEnd(),);
        return {
          attributes,
          rest: '',
        };
      }
      attributes.push(line.slice(
        cursor.at,
        inside.at,
      ),);
      cursor.at = inside.at;
      while (codeAt({
        text: line,
        at: cursor.at,
      },) === SPACE)
        cursor.at += 1;
    }
    return {
      attributes,
      rest: line.slice(cursor.at,),
    };
  })();
}

/**
 The name a module declaration line declares.

 An inline `mod name {` declares no file of its own and answers nothing, and neither does a line this reading cannot
 place: the caller reads a file this returns nothing for as no declaration at all.

 @param declaration - one declaration line, trimmed

 @returns the module's name, and nothing when the line is no file-module declaration

 @example
 ```ts
 const name = moduleNameOf({ declaration: 'pub(crate) mod lock;' });
 ```
 */
export function moduleNameOf({ declaration, }: {
  readonly declaration: string;
},): { readonly name?: string } {
  /**
   The declaration with its visibility taken off.
   */
  const rest = declaration.startsWith('pub(',)
    ? declaration.slice(declaration.indexOf(')',) + 1,)
      .trimStart()
    : (declaration.startsWith('pub ',) ? declaration.slice('pub '.length,) : declaration);
  if (!rest.startsWith('mod ',))
    return {};
  /**
   What stands after the keyword, which is a name and the statement's semicolon for a file module.
   */
  const after = rest.slice('mod '.length,)
    .trim();
  if (!after.endsWith(';',))
    return {};
  /**
   The name between the keyword and the semicolon.
   */
  const name = after.slice(
    0,
    -1,
  )
    .trim();
  if ((name === '') || (!Array.from(name,)
    .every(function named(character) {
      return isNameCode(character.codePointAt(0,) ?? 0,);
    },)))
    return {};
  return { name, };
}

/**
 Read the file-module declarations of one source text, each with the attributes written above it and on its line.

 A declaration indented inside an inline module or a fixture's own text is skipped, and so is a line this reading cannot
 place: the files such a declaration names are reported as unreached rather than guessed.

 @param text - one source file's text

 @returns the declarations in source order

 @example
 ```ts
 const declared = declarationsOf({ text: '#[path = "x.rs"]\nmod x;\n' });
 ```
 */
export function declarationsOf({ text, }: {
  readonly text: string;
},): readonly Declaration[] {
  return (function readDeclarations(): readonly Declaration[] {
    /**
     The declarations found so far.
     */
    const found: Declaration[] = [];
    /**
     The attributes written above the next declaration, which an item between them and it detaches.
     */
    const above: string[] = [];
    for (const line of text.split('\n',)) {
      /**
       This line without the spaces around it.
       */
      const trimmed = line.trim();
      if ((trimmed === '') || trimmed.startsWith('//',))
        continue;
      /**
       The attributes this line starts with, and the declaration written after them on it.
       */
      const leading = trimmed.startsWith('#[',)
        ? leadingAttributes({ line: trimmed, },)
        : {
          attributes: [],
          rest: trimmed,
        };
      above.push(...leading.attributes,);
      /**
       The declaration itself, when this line writes one.
       */
      const declaration = leading.rest
        .trim();
      if (declaration === '')
        continue;
      /**
       The module this line declares, when it declares one at the file's first column.
       */
      const named = moduleNameOf({ declaration, },);
      if ((named.name === undefined) || (line !== trimmed)) {
        above.length = 0;
        continue;
      }
      found.push(readOne({
        name: named.name,
        attributes: above,
      },),);
      above.length = 0;
    }
    return found;
  })();
}

/**
 One declaration, with the `#[path]` attribute and the test gate its own attributes give it.

 @param name - the module's name

 @param attributes - the attributes written above it and on its line

 @returns the declaration the module tree places

 @example
 ```ts
 const one = readOne({ name: 'x', attributes: ['#[path = "x.rs"]'] });
 ```
 */
function readOne({
  name,
  attributes,
}: {
  readonly name: string;
  readonly attributes: readonly string[];
},): Declaration {
  return (function readAttributes(): Declaration {
    /**
     The `#[path]` attribute written above the declaration, when one is.
     */
    const pathAttribute = { written: '', };
    /**
     Whether a `cfg` attribute compiles this module only when testing.
     */
    const testOnly = { gated: false, };
    for (const attribute of attributes) {
      if (attribute.startsWith('#[path = "',) && attribute.endsWith('"]',)) {
        pathAttribute.written = attribute.slice(
          '#[path = "'.length,
          -'"]'.length,
        );
        continue;
      }
      if (attribute.startsWith('#[cfg(',) && attribute.endsWith(')]',)
        && isTestGate({
          predicate: attribute.slice(
            '#[cfg('.length,
            -')]'.length,
          ),
        },))
        testOnly.gated = true;
    }
    return pathAttribute.written === '' ? {
      name,
      testOnly: testOnly.gated,
    } : {
      name,
      testOnly: testOnly.gated,
      pathAttribute: pathAttribute.written,
    };
  })();
}
