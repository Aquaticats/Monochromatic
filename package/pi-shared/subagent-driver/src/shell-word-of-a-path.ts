/**
 One path as one POSIX shell word, so a command the launcher prints names exactly the path it printed and nothing a shell would read
 into it.

 The paths a run's scratch folder holds carry the run's name, which may hold a space, a quote or a `$`: a person who copies the command
 a line gives must get the path the line named, and a path with a quote in it must not end the word early.

 The same function stands in `package/shell-argument/core/src/shell-quote.ts`, and this copy exists because a package may not import
 another workspace package it does not declare, and this round may not regenerate the lockfile a new declaration needs.

 @module
 */

/**
 The quote that makes a shell read every character of a word literally, and the one character no single-quoted word can hold.
 */
const SINGLE_QUOTE = '\'';

/**
 One single quote inside a single-quoted word: the word is closed, a quote is escaped outside it, and the word is opened again.
 */
const ESCAPED_SINGLE_QUOTE = String.raw`'\''`;

/**
 Reads one path as one shell word that expands to that path and no other.

 A path cannot hold the NUL byte a shell argument cannot hold, so nothing here is refused.

 @param word - the path to read as a shell word

 @returns the path in single quotes, with every quote in it escaped

 @example
 ```ts
 const quoted = shellWordOf({ word: "/home/a/temp/agent/a run's scratch" });
 ```
 */
export function shellWordOf({ word, }: { readonly word: string },): string {
  return `${SINGLE_QUOTE}${word.replaceAll(
    SINGLE_QUOTE,
    ESCAPED_SINGLE_QUOTE,
  )}${SINGLE_QUOTE}`;
}
