/**
 Every name one `use` item re-exports, with the alias an item renames a name to.

 One index line's `pub use` item is what a caller rewrites a path by, so the answer names every name the item makes
 available: the name a path uses is the alias where the item writes one, and `self` where the item re-exports its module
 itself.

 The reading is a scan over the item's own text, with no regular expression and no backtracking (`AGENTS.md` rule
 `RG2`).
 */
import {
  identifierAt,
  skipSpaces,
} from './native-one-index-per-target-folder-reading-the-lines.ts';

//region The words one `use` item is walked by

/**
 The keyword a `use` item re-exports with.
 */
const USE_KEYWORD = 'use';

/**
 The two characters a path's segments are separated by.
 */
const PATH_SEPARATOR = '::';

/**
 The alias keyword one `use` item renames a name with.
 */
const ALIAS_KEYWORD = ' as ';

/**
 The name a `use` item writes in place of the module it names.
 */
const SELF_KEYWORD = 'self';

/**
 The one character that opens a brace group, and the one that closes it.
 */
const OPENING_BRACE = '{';

/**
 The one character that closes a brace group.
 */
const CLOSING_BRACE = '}';

/**
 The one character that separates the leaves of a brace group.
 */
const LEAF_SEPARATOR = ',';

/**
 The one character that ends a `use` item's statement.
 */
const STATEMENT_END = ';';

/**
 The position no character stands at, which every scan that found nothing answers.
 */
const NOT_FOUND = -1;

//endregion

//region Reading the names

/**
 Every name one `use` item re-exports, an alias where the item renames the name.

 @param lines - the item's lines

 @param module - the module the item names first

 @returns the names the item makes available, in the order it writes them

 @example
 ```ts
 reexportedNamesOf({ lines: ['pub use m::{A, B as C};'], module: 'm' }); // ['A', 'C']
 ```
 */
export function reexportedNamesOf({
  lines,
  module,
}: {
  readonly lines: readonly string[];
  readonly module: string;
},): readonly string[] {
  /**
   The item's whole text, over one line.
   */
  const text = lines
    .join(' ',)
    .trim();
  /**
   The position of the `use` keyword in the item's text.
   */
  const keywordAt = text.indexOf(USE_KEYWORD,);
  /**
   The identifier the item names first.
   */
  const named = identifierAt({
    text,
    from: skipSpaces({
      text,
      from: (keywordAt + USE_KEYWORD.length),
    },),
  },);
  /**
   The position after the module name, where the item's path starts.
   */
  const afterModule = skipSpaces({
    text,
    from: named.end,
  },);
  /**
   The position after the separator between the module and the names it re-exports.
   */
  const pathStart = text.startsWith(
    PATH_SEPARATOR,
    afterModule,
  )
    ? (afterModule + PATH_SEPARATOR.length)
    : afterModule;
  /**
   The item's path, with its outer spaces cut.
   */
  const written = text
    .slice(pathStart,)
    .trim();
  /**
   The path, without the statement mark that closes the item.
   */
  const path = written.endsWith(STATEMENT_END,)
    ? written.slice(
      0,
      -1,
    )
    : written;
  /**
   The position of the item's first brace group, or -1 when it re-exports one name without braces.
   */
  const braceAt = path.indexOf(OPENING_BRACE,);
  /**
   The text the item's names stand in, which is its brace group's content where it writes one.
   */
  const inner = path.slice(
    braceAt + 1,
    path.lastIndexOf(CLOSING_BRACE,),
  );
  /**
   The text the item's names are read from: its brace group's content, or its whole path when it writes no braces.
   */
  const listed = braceAt === NOT_FOUND ? path : inner;
  /**
   Every leaf the item re-exports.
   */
  const leaves = listed.split(LEAF_SEPARATOR,);
  /**
   The names the leaves make available.
   */
  const names: string[] = [];
  for (const leaf of leaves) {
    /**
     The name this leaf makes available, and empty when the leaf writes none.
     */
    const name = leafName({
      leaf,
      module,
    },);
    if (name !== '') names.push(name,);
  }
  return names;
}

/**
 The one name a leaf of a `use` item's brace group makes available.

 @param leaf - the leaf as the item writes it

 @param module - the module the item names first

 @returns the name the leaf makes available, which is its alias where it renames one

 @example
 ```ts
 leafName({ leaf: ' B as C', module: 'm' }); // 'C'
 ```
 */
function leafName({
  leaf,
  module,
}: {
  readonly leaf: string;
  readonly module: string;
},): string {
  /**
   The leaf's own text, without the spaces around it.
   */
  const trimmed = leaf.trim();
  if (trimmed === '') return '';
  /**
   The position of the alias keyword, or -1 when the leaf renames nothing.
   */
  const aliasAt = trimmed.lastIndexOf(ALIAS_KEYWORD,);
  if (aliasAt === NOT_FOUND) {
    return boundName({
      text: trimmed,
      module,
    },);
  }
  /**
   The text the leaf would bind, which is what its alias renames.
   */
  const bound = trimmed
    .slice((aliasAt + ALIAS_KEYWORD.length),)
    .trim();
  return boundName({
    text: bound,
    module,
  },);
}

/**
 The name one piece of a leaf binds, which is its last identifier.

 @param text - the piece to read

 @param module - the module the item names first

 @returns the name a path uses, which is the module itself where the piece is `self`

 @example
 ```ts
 boundName({ text: 'PlanFolder', module: 'm' }); // 'PlanFolder'
 ```
 */
function boundName({
  text,
  module,
}: {
  readonly text: string;
  readonly module: string;
},): string {
  /**
   The identifier the piece ends with.
   */
  const written = lastIdentifierIn({ text, },);
  return written === SELF_KEYWORD ? module : written;
}

/**
 The last identifier of one text.

 @param text - the text to read backwards

 @returns the identifier the text ends with, or an empty string when it ends with something else

 @example
 ```ts
 lastIdentifierIn({ text: 'plan_record::PlanFolder' }); // 'PlanFolder'
 ```
 */
function lastIdentifierIn({ text, }: {
  readonly text: string;
},): string {
  for (let at = text.length - 1; at >= 0; at -= 1) {
    /**
     The character this position holds.
     */
    const character = text.charAt(at,);
    if (!isIdentifierCharacter({ character, },)) return text.slice((at + 1),);
  }
  return text;
}

/**
 Whether one character may stand inside an identifier.

 @param character - one character of a text

 @returns whether the character is a letter, a digit or an underscore

 @example
 ```ts
 isIdentifierCharacter({ character: '7' }); // true
 ```
 */
function isIdentifierCharacter({ character, }: {
  readonly character: string;
},): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_');
}

//endregion
