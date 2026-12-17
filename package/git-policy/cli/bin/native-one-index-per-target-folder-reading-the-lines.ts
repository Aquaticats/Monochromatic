/**
 What one line of an old index says: whether it is a `mod` line or a `use` item, the module it names, and the file its
 `#[path]` attribute declares.

 Every reading here is a scan over one line or one item's own lines, with no regular expression and no backtracking, so a
 line of any length costs one pass over it (`AGENTS.md` rule `RG2`). The shapes a line must take are Rust's own, written
 as the linter's rule reads them (`package/linter/monochromatic-lint/README.md`, section "Index files hold only the
 index").
 */
import {
  FENCE_OPENING,
  FENCE_OPENING_TYPOGRAPHIC,
} from './native-one-index-per-target-folder-parts.ts';
import {
  type UseLine,
  type UseItem,
  DOC_PREFIX,
  SPACE,
  TAB,
  MOD_KEYWORD,
  USE_KEYWORD,
  COMMENT_MARK,
  QUOTE,
  BACKTICK,
  PATH_ATTRIBUTE,
  OPENING_BRACE,
  CLOSING_BRACE,
  STATEMENT_END,
  NOT_FOUND,
  identifierAt,
  skipSpaces,
  visibilityEnd,
} from './native-one-index-per-target-folder-reading-the-lines-identifiers-and-spaces.ts';

export {
  type Identifier,
  type UseLine,
  type UseItem,
  identifierAt,
  skipSpaces,
  visibilityEnd,
} from './native-one-index-per-target-folder-reading-the-lines-identifiers-and-spaces.ts';

//endregion

//region Reading one top-doc line

/**
 Whether one line is a blank `//!` doc line, which is what ends a paragraph.

 @param line - one line of the old index

 @returns whether the line is `//!` and nothing else

 @example
 ```ts
 isBlankDocLine({ line: '//!' }); // true
 ```
 */
export function isBlankDocLine({ line, }: {
  readonly line: string;
},): boolean {
  return line.trimEnd() === DOC_PREFIX;
}

/**
 Whether one line opens a `//!` top-doc line.

 @param line - one line of the old index

 @returns whether the line starts with `//!`

 @example
 ```ts
 isDocLine({ line: '//! Files in this folder,' }); // true
 ```
 */
export function isDocLine({ line, }: {
  readonly line: string;
},): boolean {
  return line.startsWith(DOC_PREFIX,);
}

/**
 The words of one doc line, without its `//!` and with its outer spaces cut.

 @param line - one `//!` line

 @returns the words the line writes

 @example
 ```ts
 docWords({ line: '//! Files in this folder,' }); // 'Files in this folder,'
 ```
 */
export function docWords({ line, }: {
  readonly line: string;
},): string {
  return line
    .slice(DOC_PREFIX.length,)
    .trim();
}

/**
 The words of one paragraph, joined with single spaces as the linter joins them.

 @param lines - the paragraph's lines

 @returns the paragraph's words, one space between any two

 @example
 ```ts
 paragraphWords({ lines: ['//! Files in this folder,', '//! each using only files listed before it:'] });
 ```
 */
export function paragraphWords({ lines, }: {
  readonly lines: readonly string[];
},): string {
  return lines
    .map(function wordsOf(line): string {
      return docWords({ line, },);
    },)
    .join(SPACE,);
}

/**
 Whether one line opens the pseudocode fence an index's top doc ends with.

 @param line - one `//!` line

 @returns whether the line is the fence's opening words, with either apostrophe this crate writes

 @example
 ```ts
 isFenceOpening({ line: '//! In TS you\'d write (pseudocode):' }); // true
 ```
 */
export function isFenceOpening({ line, }: {
  readonly line: string;
},): boolean {
  /**
   The words the line writes, without its `//!`.
   */
  const words = docWords({ line, },);
  return (words === FENCE_OPENING) || (words === FENCE_OPENING_TYPOGRAPHIC);
}

/**
 Whether one line starts a list entry.

 @param line - one `//!` line

 @returns whether the line begins `//! - `

 @example
 ```ts
 isEntryLine({ line: '//! - `index_lock.rs`:' }); // true
 ```
 */
export function isEntryLine({ line, }: {
  readonly line: string;
},): boolean {
  return line.startsWith('//! - ',);
}

/**
 Whether one line continues the list entry above it.

 @param line - one `//!` line

 @returns whether the line is indented under an entry, which a blank doc line is not

 @example
 ```ts
 isContinuationLine({ line: '//!   the lock file\'s own facts.' }); // true
 ```
 */
export function isContinuationLine({ line, }: {
  readonly line: string;
},): boolean {
  return line.startsWith('//!  ',) && (line.trim() !== DOC_PREFIX);
}

/**
 The file name one list entry writes between its backticks.

 @param text - a list entry's text after `- `

 @returns the name between the first pair of backticks, or an empty string when it writes none

 @example
 ```ts
 backtickedName({ text: '`index_lock.rs`: the lock file\'s own facts.' }); // 'index_lock.rs'
 ```
 */
export function backtickedName({ text, }: {
  readonly text: string;
},): string {
  /**
   The position of the backtick that opens the name.
   */
  const opening = text.indexOf(BACKTICK,);
  if (opening === NOT_FOUND) return '';
  /**
   The position of the backtick that closes it.
   */
  const closing = text.indexOf(
    BACKTICK,
    opening + 1,
  );
  if (closing === NOT_FOUND) return '';
  return text.slice(
    opening + 1,
    closing,
  );
}

//endregion

//region Reading one body line

/**
 The module one `mod` line declares, or an empty string when the line declares none.

 @param line - one line of the old index's body

 @returns the declared module name, and empty when this is no `mod` declaration

 @example
 ```ts
 modDeclarationOf({ line: 'pub(crate) mod index_lock;' }); // 'index_lock'
 ```
 */
export function modDeclarationOf({ line, }: {
  readonly line: string;
},): string {
  /**
   The line's own text, without the spaces around it.
   */
  const text = line.trim();
  /**
   The position after the visibility the declaration may carry.
   */
  const afterVisibility = visibilityEnd({
    text,
    from: 0,
  },);
  if (!text.startsWith(
    MOD_KEYWORD,
    afterVisibility,
  )) return '';
  /**
   The position right after the `mod` keyword, where a space must stand.
   */
  const keywordEnd = afterVisibility + MOD_KEYWORD.length;
  /**
   The position the module name would start at.
   */
  const nameAt = skipSpaces({
    text,
    from: keywordEnd,
  },);
  if (nameAt === keywordEnd) return '';
  /**
   The module name the declaration gives.
   */
  const identifier = identifierAt({
    text,
    from: nameAt,
  },);
  if (identifier.name === '') return '';
  /**
   The position after the name, where the statement must end.
   */
  const afterName = skipSpaces({
    text,
    from: identifier.end,
  },);
  if (text.charAt(afterName,) !== STATEMENT_END) return '';
  /**
   What stands after the statement's end, which may only be a comment.
   */
  const rest = text
    .slice(afterName + 1,)
    .trim();
  /**
   Whether the statement ends the line.
   */
  const isBare = rest === '';
  /**
   Whether a comment follows the statement.
   */
  const isComment = rest.startsWith(COMMENT_MARK,);
  if ((!isBare) && (!isComment)) return '';
  return identifier.name;
}

/**
 What one body line says about being a `use` item.

 @param line - one line of the old index's body

 @returns whether it opens a `use` item, whether that item is public, and the module it names first

 @example
 ```ts
 useLineOf({ line: 'pub use bookmark_rule::{' }); // { isUse: true, isPublic: true, module: 'bookmark_rule' }
 ```
 */
export function useLineOf({ line, }: {
  readonly line: string;
},): UseLine {
  /**
   The line's own text, without the spaces around it.
   */
  const text = line.trim();
  /**
   The position after the visibility the item may carry.
   */
  const afterVisibility = visibilityEnd({
    text,
    from: 0,
  },);
  /**
   Whether the line names the `use` keyword right after its visibility.
   */
  const opensKeyword = text.startsWith(
    USE_KEYWORD,
    afterVisibility,
  );
  if (!opensKeyword) {
    return {
      isUse: false,
      isPublic: false,
      module: '',
    };
  }
  /**
   The position right after the keyword, where a space or the line's end must stand.
   */
  const afterKeyword = afterVisibility + USE_KEYWORD.length;
  /**
   The character that follows the keyword, which an empty string stands for at the line's end.
   */
  const following = text.charAt(afterKeyword,);
  if ((following !== '')
    && (following !== SPACE)
    && (following !== TAB)) {
    return {
      isUse: false,
      isPublic: false,
      module: '',
    };
  }
  /**
   The module the item names first.
   */
  const named = identifierAt({
    text,
    from: skipSpaces({
      text,
      from: afterKeyword,
    },),
  },);
  return {
    isUse: true,
    isPublic: afterVisibility > 0,
    module: named.name,
  };
}

/**
 How many brace groups one line opens, which is negative where it closes one.

 @param line - one line of a `use` item

 @returns the count of `{` less the count of `}`

 @example
 ```ts
 braceChange({ line: '    A,' }); // 0
 ```
 */
function braceChange({ line, }: {
  readonly line: string;
},): number {
  /**
   The count so far.
   */
  const change = {
    count: 0,
  };
  for (const character of line) {
    if (character === OPENING_BRACE) change.count += 1;
    else if (character === CLOSING_BRACE) change.count -= 1;
  }
  return change.count;
}

/**
 One whole `use` item, from the line that opens it to the line that closes its braces and ends it with `;`.

 @param lines - the old index's lines

 @param from - the item's first line

 @returns the item's lines and the position after them, or the word that says it never closes

 @example
 ```ts
 readUseItem({ lines, from: 890 });
 ```
 */
export function readUseItem({
  lines,
  from,
}: {
  readonly lines: readonly string[];
  readonly from: number;
},): UseItem {
  /**
   The item's lines read so far.
   */
  const read: string[] = [];
  /**
   How many brace groups stand open.
   */
  const braces = {
    open: 0,
  };
  for (let position = from; position < lines.length; position += 1) {
    /**
     The line this position holds.
     */
    const line = lines[position] ?? '';
    read.push(line,);
    braces.open += braceChange({ line, },);
    /**
     Whether the item's braces stand closed at this line.
     */
    const closed = braces.open === 0;
    /**
     Whether this line ends the item's statement.
     */
    const endsStatement = line
      .trimEnd()
      .endsWith(STATEMENT_END,);
    if (closed && endsStatement) {
      return {
        kind: 'closed',
        lines: read,
        end: position + 1,
      };
    }
  }
  return {
    kind: 'unclosed',
    lines: read,
  };
}

/**
 The module one `use` item names first, over as many lines as the item takes.

 @param lines - every line of the item

 @returns the module name, and empty when the item names none

 @example
 ```ts
 useModuleOf({ lines: ['pub use bookmark_rule::{', '    Explanations,', '};'] }); // 'bookmark_rule'
 ```
 */
export function useModuleOf({ lines, }: {
  readonly lines: readonly string[];
},): string {
  /**
   The item's first line, which is where its module name stands.
   */
  const line = useLineOf({ line: lines.join(SPACE,), },);
  return line.module;
}

/**
 The value one line's `#[path]` attribute names.

 @param line - one line, which may hold the attribute

 @returns the value between the attribute's quotes, or an empty string when the line carries no attribute

 @example
 ```ts
 pathValueIn({ line: '#[path = "odd_guest_tests.rs"]' }); // 'odd_guest_tests.rs'
 ```
 */
export function pathValueIn({ line, }: {
  readonly line: string;
},): string {
  /**
   The position the attribute starts at.
   */
  const attributeAt = line.indexOf(PATH_ATTRIBUTE,);
  if (attributeAt === NOT_FOUND) return '';
  /**
   The position of the quote that opens the value.
   */
  const opening = line.indexOf(
    QUOTE,
    attributeAt,
  );
  if (opening === NOT_FOUND) return '';
  /**
   The position of the quote that closes it.
   */
  const closing = line.indexOf(
    QUOTE,
    opening + 1,
  );
  if (closing === NOT_FOUND) return '';
  return line.slice(
    opening + 1,
    closing,
  );
}

//endregion
