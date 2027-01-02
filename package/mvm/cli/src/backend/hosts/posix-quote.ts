/**
 Quotes text as one single-quoted POSIX shell word.

 @module
 */

//region Shell quoting

/**
 Quotes text as one single-quoted POSIX shell word.

 @param text - text to quote

 @returns the quoted word

 @example
 ```ts
 posixQuote('a b'); // "'a b'"
 ```
 */
export function posixQuote(text: string,): string {
  return `'${text.replaceAll(
    "'",
    String.raw`'\''`,
  )}'`;
}

//endregion Shell quoting
