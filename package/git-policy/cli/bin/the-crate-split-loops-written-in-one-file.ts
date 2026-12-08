/**
 The paths and the item declarations one source file writes, read in one pass over its characters.

 A path is read in each form the crate writes it: `crate::`, `self::`, `super::` and the library crate's own name at the
 front; a `use` declaration's brace list, each entry a path of its own with the prefix it inherits; and a path anywhere
 else in the file, a macro body included (`$crate::` is the crate root inside a macro). The names a file declares are read
 in the same pass, because a use is followed to the file that defines the item only when a declaration of that name is
 found.

 Comments, string literals, raw strings and character literals are skipped, so a path written inside one is no use.

 The reading is one linear pass over the text (`AGENTS.md`, rule `RG2`): the index never moves backwards, and every
 length-bounded look ahead stands where the reader already is.
 */

/**
 One path as a file writes it, with the segments it names from its first one.

 A path that ends in `*` is a glob of every name the module before it holds: its segments name the module, and
 `glob` says the use reaches every one of them.
 */
export type PathWritten = {
  /**
   The path as the file writes it, its segments joined with `::`, with `*` at the end of a glob.
   */
  readonly written: string;
  /**
   The path's segments, the first one being `crate`, `self`, `super` or the library crate's own name.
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

//region Reading characters

/**
 The character code of a line feed, which ends a line comment.
 */
const LINE_FEED = 10;

/**
 The character code of a carriage return, which a file written on another system ends a line with.
 */
const CARRIAGE_RETURN = 13;

/**
 The character code of a solidus, which opens and closes a comment.
 */
const SOLIDUS = 47;

/**
 The character code of an asterisk.
 */
const ASTERISK = 42;

/**
 The character code of a double quote, which opens and closes a string.
 */
const DOUBLE_QUOTE = 34;

/**
 The character code of a single quote, which opens a character literal or a lifetime.
 */
const SINGLE_QUOTE = 39;

/**
 The character code of a reverse solidus, which escapes the character after it.
 */
const REVERSE_SOLIDUS = 92;

/**
 The character code of a number sign, which a raw string's delimiters count.
 */
const NUMBER_SIGN = 35;

/**
 The character code of a colon, which a path's separator pairs.
 */
const COLON = 58;

/**
 The character code of a lowercase r, which opens a raw string.
 */
const LOWERCASE_R = 114;

/**
 The character code of a lowercase b, which prefixes a byte string or a byte character.
 */
const LOWERCASE_B = 98;

/**
 The character code of an underscore.
 */
const UNDERSCORE = 95;

/**
 The character code of the last digit.
 */
const LAST_DIGIT = 57;

/**
 The character code of the first digit.
 */
const FIRST_DIGIT = 48;

/**
 The character code of a lowercase a.
 */
const FIRST_LOWERCASE = 97;

/**
 The character code of a lowercase z.
 */
const LAST_LOWERCASE = 122;

/**
 The character code of an uppercase A.
 */
const FIRST_UPPERCASE = 65;

/**
 The character code of an uppercase Z.
 */
const LAST_UPPERCASE = 90;

/**
 Whether a character code may stand in a Rust name.

 @param code - the character code to ask about

 @returns true when a name may hold it

 @example
 ```ts
 const part = isNameCode(95);
 ```
 */
function isNameCode(code: number,): boolean {
  if ((code === UNDERSCORE) || ((code >= FIRST_DIGIT) && (code <= LAST_DIGIT)))
    return true;
  if ((code >= FIRST_LOWERCASE) && (code <= LAST_LOWERCASE))
    return true;
  return (code >= FIRST_UPPERCASE) && (code <= LAST_UPPERCASE);
}

/**
 Whether a character code may begin a Rust name.

 @param code - the character code to ask about

 @returns true when a name may begin with it

 @example
 ```ts
 const starts = startsAName(99);
 ```
 */
function startsAName(code: number,): boolean {
  return ((code >= FIRST_LOWERCASE) && (code <= LAST_LOWERCASE))
    || ((code >= FIRST_UPPERCASE) && (code <= LAST_UPPERCASE))
    || (code === UNDERSCORE);
}

/**
 Whether a character code is a space, a tab or a line ending.

 @param code - the character code to ask about

 @returns true when the character is blank

 @example
 ```ts
 const blank = isBlank(32);
 ```
 */
function isBlank(code: number,): boolean {
  return (code === 32) || (code === 9) || (code === LINE_FEED) || (code === CARRIAGE_RETURN);
}

/**
 The place after one line comment.

 @param text - the text being read

 @param at - the place of the comment's first solidus

 @returns the place after the line's ending, or the text's length

 @example
 ```ts
 const after = afterLineComment({ text: '// note\nfn x() {}', at: 0 });
 ```
 */
function afterLineComment({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   Where the reader stands.
   */
  let index = at;
  while ((index < text.length) && (text.charCodeAt(index,) !== LINE_FEED)) index += 1;
  return index;
}

/**
 The place after one block comment, whose own comments nest in Rust.

 @param text - the text being read

 @param at - the place of the comment's first solidus

 @returns the place after its closing solidus and asterisk, or the text's length when it is never closed

 @example
 ```ts
 const after = afterBlockComment({ text: '/* a /* b *\/ c *\/ fn x() {}', at: 0 });
 ```
 */
function afterBlockComment({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   How deep inside block comments the reader stands.
   */
  let depth = 0;
  /**
   Where the reader stands.
   */
  let index = at;
  while (index < text.length) {
    if ((text.charCodeAt(index,) === SOLIDUS) && (text.charCodeAt(index + 1,) === ASTERISK)) {
      depth += 1;
      index += 2;
      continue;
    }
    if ((text.charCodeAt(index,) === ASTERISK) && (text.charCodeAt(index + 1,) === SOLIDUS)) {
      depth -= 1;
      index += 2;
      if (depth === 0)
        return index;
      continue;
    }
    index += 1;
  }
  return text.length;
}

/**
 The place after one quoted literal, whose quotes are escaped by a reverse solidus.

 @param text - the text being read

 @param at - the place of the opening quote

 @returns the place after the closing quote, or the text's length when it is never closed

 @example
 ```ts
 const after = afterQuoted({ text: 'let s = "a\\"b";', at: 8 });
 ```
 */
function afterQuoted({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   The code of the quote that opened the literal.
   */
  const quote = text.charCodeAt(at,);
  /**
   Where the reader stands.
   */
  let index = at + 1;
  while (index < text.length) {
    /**
     The code at this place.
     */
    const code = text.charCodeAt(index,);
    if (code === REVERSE_SOLIDUS) {
      index += 2;
      continue;
    }
    index += 1;
    if (code === quote)
      return index;
  }
  return text.length;
}

/**
 The place after one raw string, whose quotes are closed only by the same number of number signs.

 @param text - the text being read

 @param at - the place of the `r` that opens it

 @returns the place after its closing delimiter, the text's length when it is never closed, and nothing when the `r`
 starts no raw string

 @example
 ```ts
 const after = afterRawString({ text: 'let s = r#"a "b"#;', at: 8 });
 ```
 */
function afterRawString({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number | undefined {
  /**
   Where the reader stands, just after the `r`.
   */
  let index = at + 1;
  /**
   How many number signs the string's delimiters carry.
   */
  let hashes = 0;
  while (text.charCodeAt(index,) === NUMBER_SIGN) {
    hashes += 1;
    index += 1;
  }
  if (text.charCodeAt(index,) !== DOUBLE_QUOTE)
    return undefined;
  index += 1;
  while (index < text.length) {
    if (text.charCodeAt(index,) !== DOUBLE_QUOTE) {
      index += 1;
      continue;
    }
    /**
     Whether the number signs after this quote close the string.
     */
    let closing = true;
    for (let counted = 0; counted < hashes; counted += 1)
      if (text.charCodeAt((index + 1) + counted,) !== NUMBER_SIGN)
        closing = false;
    if (closing)
      return (index + 1) + hashes;
    index += 1;
  }
  return text.length;
}

/**
 The place after one character literal, or after a lifetime's quote.

 A quote followed by a reverse solidus opens a character literal, and a quote whose second character closes it opens one
 too; every other quote begins a lifetime, which is one character of the file and no literal.

 @param text - the text being read

 @param at - the place of the quote

 @returns the place after what the quote begins

 @example
 ```ts
 const after = afterQuote({ text: "let c = 'x'; let r: &'a str;", at: 8 });
 ```
 */
function afterQuote({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  if (text.charCodeAt(at + 1,) === REVERSE_SOLIDUS)
    return afterQuoted({
      text,
      at,
    },);
  if (text.charCodeAt(at + 2,) === SINGLE_QUOTE)
    return at + 3;
  return at + 1;
}

/**
 The place after a string, raw string or character literal that begins at one place.

 @param text - the text being read

 @param at - the place of the literal's first character

 @returns the place after the literal, and nothing when no literal begins there

 @example
 ```ts
 const after = afterLiteral({ text: 'let s = b"a";', at: 8 });
 ```
 */
function afterLiteral({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number | undefined {
  /**
   The code at this place.
   */
  const code = text.charCodeAt(at,);
  if ((code === DOUBLE_QUOTE) || (code === SINGLE_QUOTE))
    return code === DOUBLE_QUOTE
      ? afterQuoted({
        text,
        at,
      },)
      : afterQuote({
        text,
        at,
      },);
  if (code === LOWERCASE_R)
    return afterRawString({
      text,
      at,
    },);
  if (code !== LOWERCASE_B)
    return undefined;
  /**
   The code just after the `b`.
   */
  const next = text.charCodeAt(at + 1,);
  if (next === DOUBLE_QUOTE)
    return afterQuoted({
      text,
      at: at + 1,
    },);
  if (next === SINGLE_QUOTE)
    return afterQuote({
      text,
      at: at + 1,
    },);
  if (next === LOWERCASE_R)
    return afterRawString({
      text,
      at: at + 1,
    },);
  return undefined;
}

/**
 The place of the next character that is neither blank nor inside a comment.

 @param text - the text being read

 @param at - the place to start at

 @returns the place of that character, or the text's length

 @example
 ```ts
 const next = afterBlanks({ text: '  // note\n  x', at: 0 });
 ```
 */
function afterBlanks({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): number {
  /**
   Where the reader stands.
   */
  let index = at;
  while (index < text.length) {
    /**
     The code at this place.
     */
    const code = text.charCodeAt(index,);
    if (isBlank(code,)) {
      index += 1;
      continue;
    }
    if ((code === SOLIDUS) && (text.charCodeAt(index + 1,) === SOLIDUS)) {
      index = afterLineComment({
        text,
        at: index,
      },);
      continue;
    }
    if ((code === SOLIDUS) && (text.charCodeAt(index + 1,) === ASTERISK)) {
      index = afterBlockComment({
        text,
        at: index,
      },);
      continue;
    }
    return index;
  }
  return text.length;
}

/**
 The name that begins at one place.

 @param text - the text being read

 @param at - the place of the name's first character

 @returns the name and the place after it, and nothing when no name begins there

 @example
 ```ts
 const read = nameAt({ text: 'mod lock;', at: 4 });
 ```
 */
function nameAt({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): { readonly name: string; readonly after: number } | undefined {
  if (!startsAName(text.charCodeAt(at,),))
    return undefined;
  /**
   Where the name ends.
   */
  let index = at + 1;
  while ((index < text.length) && isNameCode(text.charCodeAt(index,))) index += 1;
  return {
    name: text.slice(
      at,
      index,
    ),
    after: index,
  };
}

/**
 Whether two colons stand at one place, which is what joins a path's segments.

 @param text - the text being read

 @param at - the place to ask about

 @returns true when `::` stands there

 @example
 ```ts
 const joined = startsASeparator({ text: 'crate::lock', at: 5 });
 ```
 */
function startsASeparator({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): boolean {
  return (text.charCodeAt(at,) === COLON) && (text.charCodeAt(at + 1,) === COLON);
}

//endregion Reading characters

//region Reading a path

/**
 A path's segments from one place, its first segment already read.

 @param text - the text being read

 @param at - the place just after the first segment

 @returns the segments and the place after the path

 @example
 ```ts
 const chain = chainAfter({ text: 'crate::foundation::locking', at: 5 });
 ```
 */
function chainAfter({
  text,
  at,
}: {
  readonly text: string;
  readonly at: number;
},): { readonly rest: readonly string[]; readonly after: number } {
  /**
   The segments read so far, after the prefix.
   */
  const rest: string[] = [];
  /**
   Where the reader stands.
   */
  let index = afterBlanks({
    text,
    at,
  },);
  while (startsASeparator({
    text,
    at: index,
  },)) {
    /**
     Where the next segment would begin.
     */
    const next = afterBlanks({
      text,
      at: index + 2,
    },);
    /**
     The name there, which a path's segment is.
     */
    const segment = nameAt({
      text,
      at: next,
    },);
    if (segment === undefined)
      break;
    rest.push(segment.name,);
    index = afterBlanks({
      text,
      at: segment.after,
    },);
  }
  return {
    rest,
    after: index,
  };
}

//endregion Reading a path

//region Reading a use declaration

/**
 One entry a `use` declaration writes: the path it names, the alias after `as`, and whether it ends in `*`.

 An entry ending in `*` keeps the module's segments and marks the glob, so the caller reads the module the glob reaches.
 */
export type UseEntry = {
  readonly segments: readonly string[];
  readonly alias?: string;
  readonly glob: boolean;
};

/**
 The entries of one brace group of a use tree, each with the prefix the group stands under.

 @param text - the text being read

 @param at - the place just after the group's `{`

 @param prefix - the segments written before the group

 @param depth - how deep inside brace groups the reader already stands

 @returns the entries and the place after the group's closing `}`

 @example
 ```ts
 const group = braceGroupAt({ text: 'b, c::d}', at: 0, prefix: ['crate', 'a'], depth: 1 });
 ```
 */
function braceGroupAt({
  text,
  at,
  prefix,
  depth,
}: {
  readonly text: string;
  readonly at: number;
  readonly prefix: readonly string[];
  readonly depth: number;
},): { readonly entries: readonly UseEntry[]; readonly after: number } {
  /**
   The entries read so far.
   */
  const entries: UseEntry[] = [];
  /**
   Where the reader stands.
   */
  let index = at;
  for (;;) {
    index = afterBlanks({
      text,
      at: index,
    },);
    if (index >= text.length)
      break;
    if (text.charCodeAt(index,) === 125) {
      index += 1;
      break;
    }
    /**
     The entry that begins here, and where the reader stands after it.
     */
    const entry = useTreeAt({
      text,
      at: index,
      prefix,
      depth: depth + 1,
    },);
    entries.push(...entry.entries,);
    index = afterBlanks({
      text,
      at: entry.after,
    },);
    if (text.charCodeAt(index,) === 44) {
      index += 1;
      continue;
    }
    if (text.charCodeAt(index,) === 125) {
      index += 1;
      break;
    }
    break;
  }
  return {
    entries,
    after: index,
  };
}

/**
 The entries of one use tree at one place: a path, a brace group whose entries inherit the path before it, or a `*`.

 @param text - the text being read

   @param at - the place the use tree begins

 @param prefix - the segments written before it, which a group's entries inherit

 @param depth - how deep inside brace groups the reader already stands

 @returns the entries and the place after the tree

 @example
 ```ts
 const tree = useTreeAt({ text: 'crate::a::{b, c}', at: 0, prefix: [], depth: 0 });
 ```
 */
function useTreeAt({
  text,
  at,
  prefix,
  depth,
}: {
  readonly text: string;
  readonly at: number;
  readonly prefix: readonly string[];
  readonly depth: number;
},): { readonly entries: readonly UseEntry[]; readonly after: number } {
  /**
   How deep inside brace groups this reading goes before it stops, which a Rust use tree never exceeds.
   */
  const DEEPEST = 8;
  if (depth > DEEPEST)
    return {
      entries: [],
      after: at,
    };
  /**
   The segments written from the prefix to here.
   */
  let segments: readonly string[] = prefix;
  /**
   Where the reader stands.
   */
  let index = afterBlanks({
    text,
    at,
  },);
  for (;;) {
    if (text.charCodeAt(index,) === 123) {
      /**
       The group's entries, which inherit the path written before it.
       */
      const group = braceGroupAt({
        text,
        at: index + 1,
        prefix: segments,
        depth,
      },);
      return {
        entries: group.entries,
        after: afterBlanks({
          text,
          at: group.after,
        },),
      };
    }
    if (text.charCodeAt(index,) === ASTERISK) {
      index += 1;
      /**
       Where an alias would stand after the glob, which a glob of this crate never carries.
       */
      const aliasAt = afterBlanks({
        text,
        at: index,
      },);
      /**
       The `as` after a glob, when one is written.
       */
      const after = nameAt({
        text,
        at: aliasAt,
      },);
      if ((after !== undefined) && (after.name === 'as')) {
        /**
         Where the alias's own name begins.
         */
        const nameAtPlace = afterBlanks({
          text,
          at: after.after,
        },);
        /**
         The alias itself.
         */
        const alias = nameAt({
          text,
          at: nameAtPlace,
        },);
        return {
          entries: [alias === undefined ? {
            segments,
            glob: true,
          } : {
            segments,
            alias: alias.name,
            glob: true,
          },],
          after: alias === undefined ? nameAtPlace : alias.after,
        };
      }
      return {
        entries: [{
          segments,
          glob: true,
        },],
        after: index,
      };
    }
    /**
     The next segment, when a path continues here.
     */
    const segment = nameAt({
      text,
      at: index,
    },);
    if (segment === undefined)
      break;
    segments = [
      ...segments,
      segment.name,
    ];
    index = afterBlanks({
      text,
      at: segment.after,
    },);
    if (startsASeparator({
      text,
      at: index,
    },)) {
      index = afterBlanks({
        text,
        at: index + 2,
      },);
      continue;
    }
    break;
  }
  /**
   Where an `as` would stand after the path.
   */
  const written = nameAt({
    text,
    at: index,
  },);
  if ((written === undefined) || (written.name !== 'as')) {
    return {
      entries: [{
        segments,
        glob: false,
      },],
      after: index,
    };
  }
  /**
   Where the alias's own name begins.
   */
  const aliasAt = afterBlanks({
    text,
    at: written.after,
  },);
  /**
   The alias itself.
   */
  const alias = nameAt({
    text,
    at: aliasAt,
  },);
  return {
    entries: [alias === undefined ? {
      segments,
      glob: false,
    } : {
      segments,
      alias: alias.name,
      glob: false,
    },],
    after: alias === undefined ? aliasAt : alias.after,
  };
}

//endregion Reading a use declaration

/**
 The character codes that may begin a string, a raw string or a character literal, which is what the literal reader is
 asked about.
 */
const MAY_OPEN_A_LITERAL: ReadonlySet<number> = new Set([
  DOUBLE_QUOTE,
  SINGLE_QUOTE,
  LOWERCASE_R,
  LOWERCASE_B,
]);

/**
 The keywords that declare a name, whose next name a use may reach.

 `macro_rules` is read apart, because its name follows a `!`.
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
 The characters that end the reach of a `pub` written before a `use`, so a `pub` of one declaration never publishes the
 next.
 */
const PUBLICATION_RESETS: ReadonlySet<number> = new Set([
  59,
  123,
  125,
]);

/**
 The keywords that reset a `pub` standing before them, because they open a declaration of their own.
 */
const PUBLICATION_RESET_WORDS: ReadonlySet<string> = new Set([
  ...[...DECLARING_KEYWORDS,],
  'impl',
  'let',
  'macro_rules',
]);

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
   Whether the attribute read last exports a macro at the crate root, which the next `macro_rules!` carries.
   */
  let exporting = false;
  /**
   Whether a `pub` was written before the place the reader stands, which publishes the next use.
   */
  let published = false;
  /**
   Where the reader stands.
   */
  let at = 0;
  while (at < text.length) {
    at = afterBlanks({
      text,
      at,
    },);
    if (at >= text.length)
      break;
    /**
     The code at this place.
     */
    const code = text.charCodeAt(at,);
    if (MAY_OPEN_A_LITERAL.has(code,)) {
      /**
       The literal that begins here, when one does.
       */
      const literal = afterLiteral({
        text,
        at,
      },);
      if (literal !== undefined) {
        at = literal;
        continue;
      }
    }
    if (PUBLICATION_RESETS.has(code,)) {
      published = false;
      exporting = false;
    }
    if (!startsAName(code,)) {
      at += 1;
      continue;
    }
    /**
     The name at this place.
     */
    const read = nameAt({
      text,
      at,
    },);
    if (read === undefined) {
      at += 1;
      continue;
    }
    at = read.after;
    if (read.name === 'pub') {
      published = true;
      continue;
    }
    if (read.name === 'macro_export') {
      exporting = true;
      continue;
    }
    if (read.name === 'use') {
      /**
       The entries this use declaration writes.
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
      for (const entry of written.entries) {
        /**
         The name this entry binds in the file.
         */
        const localName = entry.alias ?? (entry.glob ? '*' : (entry.segments.at(-1,) ?? ''));
        named.push({
          written: [...entry.segments, ...(entry.glob ? ['*',] : []),].join('::',),
          segments: entry.segments,
          glob: entry.glob,
          localName,
          exported: published,
        },);
      }
      published = false;
      at = afterBlanks({
        text,
        at: written.after,
      },);
      if (text.charCodeAt(at,) === 59)
        at += 1;
      continue;
    }
    if (PUBLICATION_RESET_WORDS.has(read.name,))
      published = false;
    if (read.name === 'macro_rules') {
      /**
       Where the macro's name would stand.
       */
      const namePlace = afterBlanks({
        text,
        at: text.charCodeAt(at,) === 33 ? at + 1 : at,
      },);
      /**
       The macro's name.
       */
      const macroName = nameAt({
        text,
        at: namePlace,
      },);
      if (macroName !== undefined) {
        definitions.add(macroName.name,);
        if (exporting)
          rootMacros.add(macroName.name,);
      }
      exporting = false;
      at = macroName === undefined ? namePlace : macroName.after;
      continue;
    }
    if (DECLARING_KEYWORDS.has(read.name,)) {
      /**
       Where the declared name would stand, past the words a declaration may write before its own name.
       */
      let namePlace = afterBlanks({
        text,
        at,
      },);
      for (;;) {
        /**
         The literal standing here, when one does: an `extern "C" fn` writes one before the name.
         */
        const literal = MAY_OPEN_A_LITERAL.has(text.charCodeAt(namePlace,),)
          ? afterLiteral({
            text,
            at: namePlace,
          },)
          : undefined;
        if (literal !== undefined) {
          namePlace = afterBlanks({
            text,
            at: literal,
          },);
          continue;
        }
        /**
         The name standing here, which is a word before the name or the name itself.
         */
        const next = nameAt({
          text,
          at: namePlace,
        },);
        if (next === undefined)
          break;
        namePlace = afterBlanks({
          text,
          at: next.after,
        },);
        if (WORDS_BEFORE_A_NAME.has(next.name,))
          continue;
        definitions.add(next.name,);
        break;
      }
      at = namePlace;
      continue;
    }
    if (crateNames.includes(read.name,) || (read.name === 'crate') || (read.name === 'self')
      || (read.name === 'super')) {
      /**
       The segments after this keyword.

       A keyword standing alone names no file: `pub(crate)` writes one, and so does a `self` whose field is read with a
       dot rather than a path separator.
       */
      const chain = chainAfter({
        text,
        at,
      },);
      if (chain.rest.length > 0) {
        paths.push({
          written: [
            read.name,
            ...chain.rest,
          ].join('::',),
          segments: [
            read.name,
            ...chain.rest,
          ],
          glob: false,
        },);
      }
      at = chain.after;
      continue;
    }
  }
  return {
    definitions,
    named,
    paths,
    rootMacros,
  };
}
