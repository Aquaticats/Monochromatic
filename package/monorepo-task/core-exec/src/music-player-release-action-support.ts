/**
 Helpers the Music Player release composite actions' step programs share: the Rust version pin check the two toolchain
 steps share, the version `Cargo.toml` declares, the cargo-binstall URL check, and the ordered step runner. The host
 line `rustc -Vv` prints lives in `rustc-host.ts`, the two-program pipeline lives in `two-program-pipeline.ts`, and the
 word splitting an unquoted shell variable does lives in `shell-word-splitting.ts`, which those programs import
 directly; this module keeps re-exporting the word splitting for callers that already took it from here.

 Imports only `node:` modules and sibling files that do, because a step runs on the runner's own Node before any
 workspace dependency is installed.

 @module
 */

import { splitWhitespace, } from './shell-word-splitting.ts';

export { wordsOf, } from './shell-word-splitting.ts';

//region Shell word splitting

/**
 Runs an ordered list of steps one after another, stopping at the first failure.

 @param steps - Zero-argument async steps in the order the shell ran them

 @throws The first step's error, after no later step runs

 @example
 ```ts
 await runInOrder([async function first() {}, async function second() {},],);
 ```
 */
export async function runInOrder(steps: readonly (() => Promise<void>)[],): Promise<void> {
  await steps.reduce(
    async function next(
      previous: Promise<void>,
      step: () => Promise<void>,
    ): Promise<void> {
      await previous;
      await step();
    },
    Promise.resolve(),
  );
}

//endregion Shell word splitting

//region Reading versions and host lines

/**
 Whether a character is an ASCII digit.

 @param character - The character to test

 @returns True for one of `0` to `9`

 @example
 ```ts
 const digit = isAsciiDigit('7',); // true
 ```
 */
function isAsciiDigit(character: string,): boolean {
  return ('0' <= character) && (character <= '9');
}

/**
 The length of the `nightly-YYYY-MM-DD` shell pattern.
 */
const NIGHTLY_PIN_LENGTH = 18;

/**
 Index of the first dash after the nightly date's year.
 */
const NIGHTLY_YEAR_SEPARATOR = 12;

/**
 Index of the second dash after the nightly date's month.
 */
const NIGHTLY_MONTH_SEPARATOR = 15;

/**
 Whether `chromapm.lock.json`'s Rust version is the dated nightly or a numbered release the toolchain steps accept.

 The shell `case` patterns are `nightly-????-??-??` and `[0-9]*.[0-9]*.[0-9]*`, where every `?` is one character and
 every `*` is any text.

 @param toolchain - The value read from `.tools.rust.version`

 @returns True when the value matches one of the two shell patterns

 @example
 ```ts
 validRustVersionPin('nightly-2026-12-17',); // true
 ```
 */
export function validRustVersionPin(toolchain: string,): boolean {
  /**
   The nightly pattern is one fixed date shape.
   */
  const nightly = (toolchain.length === NIGHTLY_PIN_LENGTH)
    && toolchain.startsWith('nightly-',)
    && (toolchain[NIGHTLY_YEAR_SEPARATOR] === '-')
    && (toolchain[NIGHTLY_MONTH_SEPARATOR] === '-');
  if (nightly)
    return true;
  if (!isAsciiDigit(toolchain[0] ?? '',))
    return false;
  /**
   Where the first literal dot sits.
   */
  const first = toolchain.indexOf('.',);
  if ((first === (-1)) || (!isAsciiDigit(toolchain[first + 1] ?? '',)))
    return false;
  /**
   Where the second literal dot sits after the first.
   */
  const second = toolchain.indexOf(
    '.',
    first + 1,
  );
  return (second !== (-1)) && isAsciiDigit(toolchain[second + 1] ?? '',);
}

/**
 Whether the cargo-binstall archive URL is a GitHub release under the repository the lock is meant to name.

 @param url - The value read from `.tools."cargo-binstall".artifacts."linux-x64".url`

 @returns True when the URL starts with the cargo-binstall release prefix

 @example
 ```ts
 validCargoBinstallUrl('https://github.com/cargo-bins/cargo-binstall/releases/download/v1.25.3/x.tgz',); // true
 ```
 */
export function validCargoBinstallUrl(url: string,): boolean {
  return url.startsWith('https://github.com/cargo-bins/cargo-binstall/releases/download/v',);
}

/**
 Reads the first version `Cargo.toml` declares, the way
 `sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head --lines=1 | tr --delete '\r'` does.

 @param manifest - Whole text of `Cargo.toml`

 @returns The first captured version, or an empty string when no line matches

 @example
 ```ts
 const version = cargoManifestVersion('version = "1.2.3"\n',); // '1.2.3'
 ```
 */
export function cargoManifestVersion(manifest: string,): string {
  /**
   The literal a matching line starts with.
   */
  const prefix = 'version = "';
  /**
   The shortest matching line is `version = ""`.
   */
  const shortest = prefix.length + 1;
  /**
   The manifest text with carriage returns removed, as `tr --delete '\r'` removes them.
   */
  const withoutCarriageReturns = manifest.replaceAll(
    '\r',
    '',
  );
  /**
   The manifest lines.
   */
  const lines = withoutCarriageReturns.split(
    '\n',
  );
  for (const line of lines) {
    if (line.startsWith(prefix,) && line.endsWith('"',)
      && (line.length >= shortest))
      return line.slice(
        prefix.length,
        -1,
      );
  }
  return '';
}

/**
 The first field of the first line of a file, lowercased the way
 `head -n 1 FILE | awk '{ print tolower($1) }'` does.

 @param text - Whole file text

 @returns The lowercased first whitespace-delimited field, or an empty string

 @example
 ```ts
 const first = firstLowercaseWord('LINK.EXE /OUT:x\n',); // 'link.exe'
 ```
 */
export function firstLowercaseWord(text: string,): string {
  /**
   The first line, up to the first newline.
   */
  const line = text.split('\n',)[0] ?? '';
  return (splitWhitespace(line,)[0] ?? '')
    .toLowerCase();
}

//endregion Reading versions and host lines

//region Splitting Python's lines

/**
 Splits Python's `str.splitlines` boundaries without a regex: every line ending is one character except CRLF pairs.

 @param text - Text to split

 @returns The lines without their endings

 @example
 ```ts
 const lines = pythonSplitLines('a\r\nb\n',); // ['a', 'b']
 ```
 */
export function pythonSplitLines(text: string,): readonly string[] {
  /**
   The lines found so far.
   */
  const lines: string[] = [];
  /**
   Where the line being read starts.
   */
  const state = { start: 0, };
  for (let index = 0; index < text.length; index += 1) {
    /**
     The current character.
     */
    const character = text[index];
    /**
     Whether Python treats this character as a line boundary.
     */
    const boundary = (character === '\n') || (character === '\r')
      || (character === '\v')
      || (character === '\f')
      || (character === '\u001C')
      || (character === '\u001D')
      || (character === '\u001E')
      || (character === '\u0085')
      || (character === '\u2028')
      || (character === '\u2029');
    if (!boundary)
      continue;
    /**
     Where this line ends before any CRLF pair is consumed.
     */
    const end = index;
    if ((character === '\r') && (text[index + 1] === '\n'))
      index += 1;
    lines.push(text.slice(
      state.start,
      end,
    ),);
    state.start = index + 1;
  }
  if (state.start < text.length)
    lines.push(text.slice(state.start,),);
  return lines;
}

//endregion Splitting Python's lines
