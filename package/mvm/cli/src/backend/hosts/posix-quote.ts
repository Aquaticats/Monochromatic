/**
 Quotes text as one single-quoted POSIX shell word, for the scripts that set up the user for jobs on a Mac.
 Everything else of mvm quotes with `@monochromatic-dev/shell-argument-core`. These scripts are copied to a Mac that has
 no checkout and no packages (`doc/planning/the-macos-user-for-jobs-and-how-it-is-made.md`), so they may import only
 files that lie beside them.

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
