/**
 The word splitting an unquoted shell variable does: runs of shell whitespace separate the words a shell passes as
 arguments.

 Pure functions without `node:` or workspace imports, each one linear pass, so a step program can import them on the
 runner's own Node before any workspace dependency is installed.

 @module
 */

/**
 The characters the shell word split treats as whitespace.
 */
const SHELL_WHITESPACE = ' \t\n\r\v\f';

/**
 Whether a character is whitespace for the shell word split.

 @param character - The character to test

 @returns True for space, tab, line feed, carriage return, vertical tab and form feed

 @example
 ```ts
 const space = isShellWhitespace(' ',); // true
 ```
 */
function isShellWhitespace(character: string,): boolean {
  return SHELL_WHITESPACE.includes(character,);
}

/**
 Splits text on runs of whitespace the way bash splits an unquoted variable.

 @param text - Text to split

 @returns The words in order, empty when the text holds no non-whitespace character

 @example
 ```ts
 const words = splitWhitespace('--pids-limit=1024  --memory=4g',);
 ```
 */
export function splitWhitespace(text: string,): readonly string[] {
  /**
   The words found so far.
   */
  const words: string[] = [];
  /**
   Where the current word starts, or -1 between words.
   */
  const state = { start: -1, };
  for (let index = 0; index < text.length; index += 1) {
    if (isShellWhitespace(text[index] ?? '',)) {
      if (state.start !== (-1)) {
        words.push(text.slice(
          state.start,
          index,
        ),);
        state.start = -1;
      }
      continue;
    }
    if (state.start === (-1))
      state.start = index;
  }
  if (state.start !== (-1))
    words.push(text.slice(state.start,),);
  return words;
}

/**
 Splits an unquoted shell variable's value into the words the shell would pass, on any run of whitespace.

 @param text - Variable text, such as `--pids-limit=1024`

 @returns The words, empty for an empty or whitespace-only value

 @example
 ```ts
 const words = wordsOf('--pids-limit=1024 --memory=4g',); // ['--pids-limit=1024', '--memory=4g']
 ```
 */
export function wordsOf(text: string,): readonly string[] {
  return splitWhitespace(text,);
}
