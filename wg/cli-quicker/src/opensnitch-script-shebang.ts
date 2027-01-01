/**
 Reading the shebang line of a program file without running it.

 @module
 */

import { open, } from 'node:fs/promises';

/**
 First bytes read to recognize a script and its interpreter line,
 sized to Linux's `BINPRM_BUF_SIZE` of 256 bytes since kernel 5.1.
 */
const SCRIPT_PREFIX_BYTES = 256;

/**
 Two bytes every script starts with.
 */
const SCRIPT_MAGIC = Buffer.from(
  '#!',
  'utf8',
);

/**
 Byte of a line feed ending the interpreter line.
 */
const LINE_FEED = 0x0A;

/**
 Whitespace separating words of a command line or shebang line.
 */
const WHITESPACE = new Set([
  ' ',
  '\t',
  '\n',
  '\r',
],);

/**
 Read outcome of a file's first bytes.
 */
type ScriptPrefix =
  | { readonly bytes: Buffer; }
    | { readonly failure: string; };

/**
 Result of reading a file's first line as a shebang.
 */
export type ShebangLine =
  | {
    /**
     File does not start with `#!`.
     */
    readonly kind: 'not script';
  }
    | {
    /**
     File starts with `#!` and names an interpreter.
     */
      readonly kind: 'script';

    /**
     Interpreter path as written on the line.
     */
      readonly interpreter: string;

    /**
     Optional single argument after the interpreter path.
     */
      readonly argument: string;
    };

/**
 Reads the first bytes of one file without reading the whole program.

 @param path - File path to read.

 @returns Prefix bytes, or why the file could not be read.

 @example
 ```ts
 await readScriptPrefix({ path: '/usr/bin/true' });
 ```
 */
export async function readScriptPrefix({ path, }: { readonly path: string; },): Promise<ScriptPrefix> {
  try {
    /**
     Open handle to the file whose first bytes are read.
     */
    await using handle = await open(
      path,
      'r',
    );
    /**
     Buffer receiving the file's first bytes.
     */
    const buffer = Buffer.alloc(SCRIPT_PREFIX_BYTES,);
    /**
     Number of bytes the read filled.
     */
    const { bytesRead, } = await handle.read(
      buffer,
      0,
      buffer.length,
      0,
    );
    return { bytes: buffer.subarray(
      0,
      bytesRead,
    ), };
  }
  catch (error) {
    return { failure: `could not read ${path}: ${String(error,)}`, };
  }
}

/**
 Reports whether bytes hold only characters a shebang line treats as whitespace.

 @param character - One character.

 @returns Whether it separates words or ends the line.

 @example
 ```ts
 isWhitespace({ character: ' ' }); // true
 ```
 */
export function isWhitespace({ character, }: { readonly character: string; },): boolean {
  return WHITESPACE.has(character,);
}

/**
 Splits a shebang line into the interpreter's path and its optional single argument.

 @param bytes - First bytes of a file.

 @returns Shebang parts, or absence when the file is not a script.

 @example
 ```ts
 parseShebang({ bytes: Buffer.from('#!/usr/bin/python\n') }); // { interpreter: '/usr/bin/python', argument: '' }
 ```
 */
export function parseShebang(
  { bytes, }: { readonly bytes: Buffer; },
): ShebangLine {
  if (bytes.length < SCRIPT_MAGIC.length)
    return { kind: 'not script', };
  if (!bytes.subarray(
    0,
    SCRIPT_MAGIC.length,
  )
    .equals(SCRIPT_MAGIC,))
    return { kind: 'not script', };
  /**
   End of the interpreter line or end of the captured bytes.
   */
  const lineEnd = bytes.indexOf(LINE_FEED,);
  /**
   Characters of the interpreter line without its line feed.
   */
  const characters = Array.from(
    bytes
      .subarray(
      SCRIPT_MAGIC.length,
      lineEnd === (-1) ? bytes.length : lineEnd,
      )
      .toString('utf8',),
  );
  /**
   Index where the interpreter path starts,
   after leading whitespace.
   */
  const start = characters.findIndex(function notLeadingWhitespace(character,): boolean {
    return !isWhitespace({ character, },);
  },);
  if (start === (-1))
    return {
      kind: 'script',
      interpreter: '',
      argument: '',
    };
  /**
   Index of the first whitespace after the interpreter path,
   or the line length.
   */
  const separator = characters.findIndex(function isSeparator(
    character,
    index,
  ): boolean {
    return (index >= start) && isWhitespace({ character, },);
  },);
  /**
   Interpreter path text.
   */
  const interpreter = separator === (-1)
    ? characters
      .slice(start,)
      .join('',)
    : characters
      .slice(
      start,
      separator,
      )
      .join('',);
  if (separator === (-1)) {
    return {
      kind: 'script',
      interpreter,
      argument: '',
    };
  }
  /**
   Argument text after the interpreter, with trailing whitespace removed.
   */
  const rest = characters
    .slice(separator + 1,)
    .join('',)
    .trimEnd();
  return {
    kind: 'script',
    interpreter,
    argument: rest,
  };
}
