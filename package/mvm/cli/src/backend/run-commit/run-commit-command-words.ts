/**
 Splits a `run-commit` command line into word tokens and the package folders
 it names.

 @module
 */

//region Constants

/**
 The package-task marker in a command line.
 */
const PACKAGE_MARKER = '//package/';

//endregion Constants

//region Reading

/**
 Whether one character is kept in a command word.

 @param character - single character

 @returns whether it is part of a word

 @example
 ```ts
 isTokenCharacter('a'); // true
 ```
 */
function isTokenCharacter(character: string,): boolean {
  return ((character >= 'a') && (character <= 'z'))
    || ((character >= 'A') && (character <= 'Z'))
    || ((character >= '0') && (character <= '9'))
    || (character === '_')
    || (character === '-')
    || (character === '.')
    || (character === '/')
    || (character === ':');
}

/**
 Whether one character can stand inside a package path.

 @param character - single character

 @returns whether it is part of a package path

 @example
 ```ts
 isPackagePathCharacter('-'); // true
 ```
 */
function isPackagePathCharacter(character: string,): boolean {
  return isTokenCharacter(character,)
    || (character === '@');
}

/**
 Splits a command line into word tokens, dropping punctuation around them.

 @param text - command line joined with spaces

 @returns the word tokens

 @example
 ```ts
 wordTokensOf('pants --no-pantsd export-codegen //package/logger/core:build');
 ```
 */
export function wordTokensOf(text: string,): readonly string[] {
  /**
   Segments split on whitespace.
   */
  const segments = text
    .split(' ',)
    .flatMap(function splitTab(segment: string,): string[] {
      return segment.split('\t',);
    },)
    .flatMap(function splitNewline(segment: string,): string[] {
      return segment.split('\n',);
    },);
  /**
   Kept words.
   */
  const words: string[] = [];
  for (const segment of segments) {
    /**
     The segment without surrounding punctuation.
     */
    const word = Array.from(segment,)
      .filter(isTokenCharacter,)
      .join('',);
    if (word.length > 0)
      words.push(word,);
  }
  return words;
}

/**
 Extracts the package folder paths a command line names.

 @param text - the command line joined with spaces

 @returns repository-relative package paths, in the order named

 @example
 ```ts
 packagePathsOf('pants --no-pantsd export-codegen //package/logger/core:build'); // ['package/logger/core']
 ```
 */
export function packagePathsOf(text: string,): readonly string[] {
  /**
   Package paths found so far.
   */
  const paths: string[] = [];
  /**
   Command-line segments after each package marker.
   */
  const segments = text.split(PACKAGE_MARKER,);
  for (const segment of segments.slice(1,)) {
    /**
     Index of the first character outside a package path, or -1.
     */
    const end = Array.from(segment,)
      .findIndex(function stopsPath(character: string,): boolean {
        return !isPackagePathCharacter(character,);
      },);
    /**
     The package path before any task suffix or trailing punctuation.
     */
    const raw = (end === (-1)) ? segment : segment.slice(
      0,
      end,
    );
    /**
     Path below `package/` before the task suffix.
     */
    const [rest,] = raw.split(':',);
    if ((rest !== undefined) && (rest.length > 0)) {
      /**
       Repository-relative package path.
       */
      const path = `package/${rest}`;
      if (!paths.includes(path,))
        paths.push(path,);
    }
  }
  return paths;
}

//endregion Reading
