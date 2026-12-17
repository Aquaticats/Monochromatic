/**
 Helpers shared by the Music Player release composite actions' step programs: the word splitting an unquoted shell
 variable does, the Rust version pin check the two toolchain steps share, the host line `rustc -Vv` prints, the version
 `Cargo.toml` declares, and the two-program pipeline `tar | gzip` the package steps run.

 Imports only `node:` modules, because a step runs on the runner's own Node before any workspace dependency is installed.

 @module
 */

import { spawn, } from 'node:child_process';
import { once, } from 'node:events';
import { open, } from 'node:fs/promises';

import {
  COMMAND_NOT_FOUND_STATUS,
  StepExitError,
} from './github-actions-step-support-program.ts';

//region Shell word splitting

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
function splitWhitespace(text: string,): readonly string[] {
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
 Reads the `host:` field from `rustc -Vv` output the way
 `awk '/^host: / { print $2 }'` does: one value per matching line, joined by newlines.

 @param verbose - Whole standard output of `rustc -Vv`

 @returns The host field, empty when no line starts with `host: `

 @example
 ```ts
 const host = rustcHost('rustc 1.0\nhost: x86_64-unknown-linux-gnu\n',); // 'x86_64-unknown-linux-gnu'
 ```
 */
export function rustcHost(verbose: string,): string {
  return verbose.split('\n',)
    .filter(function isHostLine(line: string,): boolean {
      return line.startsWith('host: ',);
    },)
    .map(function secondField(line: string,): string {
      return splitWhitespace(line,)[1] ?? '';
    },)
    .join('\n',);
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

//region Running a two-program pipeline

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

/**
 Runs `first | second > outputFile` with no shell and returns the status `bash`'s `pipefail` gives: the rightmost
 non-zero status, or zero. A program that cannot start counts as status 127.

 @param first - The program whose standard output feeds the second

 @param second - The program whose standard output is written to the file

 @param outputFile - File truncated for the second program's standard output

 @param cwd - Folder both programs run in

 @returns The pipeline status, zero when both succeeded

 @example
 ```ts
 const status = await runTwoProgramPipelineToFile({
   first: { file: 'tar', args: ['--create', '--file', '-', 'dir',], },
   second: { file: 'gzip', args: ['--no-name', '--best',], },
   outputFile: 'dir.tar.gz',
   cwd: process.cwd(),
 },);
 ```
 */
export async function runTwoProgramPipelineToFile(
  {
    first,
    second,
    outputFile,
    cwd,
  }: {
    readonly first: {
      readonly file: string;
      readonly args: readonly string[]
    };
    readonly second: {
      readonly file: string;
      readonly args: readonly string[]
    };
    readonly outputFile: string;
    readonly cwd: string;
  },
): Promise<number> {
  /**
   The open output file the second program writes to.
   */
  await using outputHandle = await open(
    outputFile,
    'w',
  );
  /**
   The program that writes the pipe.
   */
  const producer = spawn(
    first.file,
    [...first.args,],
    {
      cwd,
      stdio: [
        'ignore',
        'pipe',
        'inherit',
      ],
    },
  );
  /**
   The program that reads the pipe and writes the file.
   */
  const consumer = spawn(
    second.file,
    [...second.args,],
    {
      cwd,
      stdio: [
        'pipe',
        outputHandle.fd,
        'inherit',
      ],
    },
  );
  if ((producer.stdout === null) || (consumer.stdin === null))
    throw new Error('The pipeline programs did not open their pipe streams.',);
  producer.stdout
    .pipe(consumer.stdin,);
  /**
   The two programs' close answers.
   */
  const [producerResult, consumerResult,] = await Promise.allSettled([
    once(
      producer,
      'close',
    ),
    once(
      consumer,
      'close',
    ),
  ],);
  /**
   The first program's status.
   */
  const firstStatus = producerResult.status === 'fulfilled'
    ? (producer.exitCode ?? 1)
    : COMMAND_NOT_FOUND_STATUS;
  /**
   The second program's status.
   */
  const secondStatus = consumerResult.status === 'fulfilled'
    ? (consumer.exitCode ?? 1)
    : COMMAND_NOT_FOUND_STATUS;
  if (secondStatus !== 0)
    return secondStatus;
  if (firstStatus !== 0)
    return firstStatus;
  return 0;
}

/**
 Runs a pipeline and ends the step with its status when it is not zero.

 @param request - What {@link runTwoProgramPipelineToFile} takes

 @throws {@link StepExitError} With the pipeline's own status when it is not zero

 @example
 ```ts
 await runTwoProgramPipelineOrEnd(request,);
 ```
 */
export async function runTwoProgramPipelineOrEnd(
  request: {
    readonly first: {
      readonly file: string;
      readonly args: readonly string[]
    };
    readonly second: {
      readonly file: string;
      readonly args: readonly string[]
    };
    readonly outputFile: string;
    readonly cwd: string;
  },
): Promise<void> {
  /**
   Status the pipeline ended with.
   */
  const status = await runTwoProgramPipelineToFile(request,);
  if (status !== 0)
    throw new StepExitError(status,);
}

//endregion Running a two-program pipeline
