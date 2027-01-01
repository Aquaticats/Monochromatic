/**
 Reading one line of the YAML block files a hold reads and rewrites: its indentation, key and value columns.

 @module
 */

import { indentOf, } from './daily-update-peer-conflict.ts';

//region Reading a line of YAML

/**
 What separates a key from its value on one line of YAML.
 */
const KEY_SEPARATOR = ':';

/**
 The two quote characters a YAML scalar may be wrapped in.
 */
const QUOTES = [
  '\'',
  '"',
] as const;

/**
 One line of a block file, split into what a catalog entry and a lock record need: its indentation, its key, and the
 columns its value occupies.
 */
export type SplitLine = {
  /**
   How many spaces the line is indented by.
   */
  readonly indent: number;
  /**
   The key the line names, without quotes, or the empty string for a line that names none.
   */
  readonly key: string;
  /**
   Column where the value starts, or `-1` for a line with no value of its own.
   */
  readonly valueStart: number;
  /**
   Column just past the value, or `-1` for a line with no value of its own.
   */
  readonly valueEnd: number;
};

/**
 Splits one line into indentation, key and the columns of its value.

 @param line - one line, without its trailing newline

 @returns the split line

 @example
 ```ts
 splitLine("  '@luma.gl/engine': '>=9.4.2'"); // { indent: 2, key: '@luma.gl/engine', valueStart: 21, valueEnd: 30 }
 ```
 */
export function splitLine(line: string,): SplitLine {
  /**
   Position of the first character that is not whitespace.
   */
  const indent = indentOf(line,);
  if ((indent === (-1))
    || (line.trim()
      .startsWith('#',))) {
    return {
      indent: line.length,
      key: '',
      valueStart: -1,
      valueEnd: -1,
    };
  }
  /**
   Position of the separator that ends the key.
   */
  const separator = line.indexOf(
    KEY_SEPARATOR,
    indent,
  );
  if (separator === (-1)) {
    return {
      indent,
      key: '',
      valueStart: -1,
      valueEnd: -1,
    };
  }
  /**
   The key as written, with a matching pair of quotes removed.
   */
  const written = line.slice(
    indent,
    separator,
  )
    .trimEnd();
  return {
    indent,
    key: unwrap({ text: written, },),
    ...valueColumns({
      line,
      after: separator + KEY_SEPARATOR.length,
    },),
  };
}

/**
 Removes one matching pair of quotes from a scalar.

 @param text - the scalar as written

 @returns the scalar without its quotes

 @example
 ```ts
 unwrap({ text: "'a b'", }); // 'a b'
 ```
 */
function unwrap({ text, }: { readonly text: string; },): string {
  /**
   The first character, which decides whether a pair is present.
   */
  const first = text.charAt(0,);
  /**
   The same list, typed so that any text can be looked up in it.
   */
  const quotes: readonly string[] = QUOTES;
  if (quotes.includes(first,) && (text.length >= 2)
    && text.endsWith(first,))
    return text.slice(
      1,
      -1,
    );
  return text;
}

/**
 Finds the columns a line's value occupies, which the run needs to replace it in place.

 @param line - the line

 @param after - column just past the separator that ends the key

 @returns the value's start and end columns, or `-1` for a line with no value

 @example
 ```ts
 valueColumns({ line: "  a: 'b'", after: 4, }); // { valueStart: 6, valueEnd: 7 }
 ```
 */
function valueColumns({
  line,
  after,
}: {
  readonly line: string;
  readonly after: number;
},): {
  readonly valueStart: number;
  readonly valueEnd: number
} {
  /**
   The value's first character.
   */
  const start = after + (line.slice(after,)
    .length
    - line.slice(after,)
      .trimStart()
      .length);
  if (start >= line.length)
    return {
      valueStart: -1,
      valueEnd: -1,
    };
  /**
   The quote the value opens with, when it opens with one.
   */
  const quote = QUOTES.find(function opensWith(candidate,) {
    return candidate === line.charAt(start,);
  },);
  if (quote === undefined) {
    return {
      valueStart: start,
      valueEnd: line.trimEnd()
        .length,
    };
  }
  /**
   Column of the quote that closes the scalar, searched from the end so a value holding one quote stays whole.
   */
  const close = line.lastIndexOf(quote,);
  return (close <= start)
    ? {
      valueStart: -1,
      valueEnd: -1,
    }
    : {
      valueStart: start + 1,
      valueEnd: close,
    };
}

//endregion Reading a line of YAML
