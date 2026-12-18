/**
 The `cmd.exe` quoting the workflow step support uses to start a Windows batch shim.

 The quoting follows Rust's `std::process::Command` batch argument handling (`append_bat_arg`, the CVE-2024-24576 fix)
 that nano-spawn 3.0.0 carries in its `source/windows.js`. It imports no module, so a step can load it before any
 workspace dependency is installed.

 @module
 */

//region Quoting constants

/**
 ASCII code of the last C0 control character.
 */
const ASCII_CONTROL_LAST = 0x1F;

/**
 ASCII code of delete, the other ASCII control character.
 */
const ASCII_DELETE = 0x7F;

/**
 ASCII code of the first character outside ASCII, where U+0080 to U+009F are controls.
 */
const NON_ASCII_FIRST = 0x80;

/**
 ASCII code of the last C1 control character.
 */
const C1_CONTROL_LAST = 0x9F;

/**
 ASCII code of the first character no control category covers.
 */
const NON_CONTROL_FIRST = 0xA0;

/**
 ASCII code of digit zero.
 */
const ASCII_ZERO = 0x30;

/**
 ASCII code of digit nine.
 */
const ASCII_NINE = 0x39;

/**
 ASCII code of uppercase A.
 */
const ASCII_UPPERCASE_FIRST = 0x41;

/**
 ASCII code of uppercase Z.
 */
const ASCII_UPPERCASE_LAST = 0x5A;

/**
 ASCII code of lowercase a.
 */
const ASCII_LOWERCASE_FIRST = 0x61;

/**
 ASCII code of lowercase z.
 */
const ASCII_LOWERCASE_LAST = 0x7A;

/**
 ASCII code of one backslash character.
 */
const BACKSLASH_CODE_POINT = 0x5C;

/**
 One backslash character, built from its code point so no string literal needs an escape.
 */
const BACKSLASH_CHARACTER = String.fromCodePoint(BACKSLASH_CODE_POINT,);

/**
 ASCII characters that need no quoting on a `cmd.exe` command line, apart from letters, digits and underscore.
 */
const WINDOWS_BATCH_UNQUOTED_PUNCTUATION = `#$*+-./:?@${BACKSLASH_CHARACTER}_`;

/**
 Characters `cmd.exe` reads as syntax even inside a program path, each escaped with a caret.
 */
const WINDOWS_BATCH_FILE_SPECIAL_CHARS = ' !"%&()*,;<>?[]^`|';

//endregion Quoting constants

//region Quoting

/**
 Whether a code point needs no quoting on a `cmd.exe` command line, following Rust's `append_bat_arg` character rule.

 @param codePoint - Unicode code point of the character

 @returns true for ASCII letters, digits, the allowed punctuation, and non-control characters outside ASCII

 @example
 ```ts
 const allowed = isWindowsBatchArgumentCodePointAllowed(0x41); // true, 'A'
 ```
 */
function isWindowsBatchArgumentCodePointAllowed(codePoint: number,): boolean {
  if ((codePoint >= NON_ASCII_FIRST) && (codePoint <= C1_CONTROL_LAST))
    return false;
  if (codePoint >= NON_CONTROL_FIRST)
    return true;
  if ((codePoint <= ASCII_CONTROL_LAST) || (codePoint === ASCII_DELETE))
    return false;
  if ((codePoint >= ASCII_ZERO) && (codePoint <= ASCII_NINE))
    return true;
  if ((codePoint >= ASCII_UPPERCASE_FIRST) && (codePoint <= ASCII_UPPERCASE_LAST))
    return true;
  if ((codePoint >= ASCII_LOWERCASE_FIRST) && (codePoint <= ASCII_LOWERCASE_LAST))
    return true;
  return WINDOWS_BATCH_UNQUOTED_PUNCTUATION.includes(String.fromCodePoint(codePoint,),);
}

/**
 Whether an argument needs quotes on a `cmd.exe` command line.

 @param argument - argument as the program expects to read it

 @returns true for an empty argument, one ending in a backslash, or one holding a character `cmd.exe` could read

 @example
 ```ts
 const quoted = argumentNeedsWindowsBatchQuoting('a b'); // true
 ```
 */
function argumentNeedsWindowsBatchQuoting(argument: string,): boolean {
  if (argument === '')
    return true;
  if (argument.endsWith(BACKSLASH_CHARACTER,))
    return true;
  for (const character of argument) {
    /**
     The code point of this character.
     */
    const codePoint = character.codePointAt(0,);
    if (codePoint === undefined)
      continue;
    if (!isWindowsBatchArgumentCodePointAllowed(codePoint,))
      return true;
  }
  return false;
}

/**
 Quotes an argument for a batch file the way Rust's `std::process::Command` does, so an argument cannot become
 `cmd.exe` syntax.

 @param argument - argument as the program expects to read it

 @returns the argument, quoted when it holds a character `cmd.exe` could interpret

 @example
 ```ts
 const quoted = escapeWindowsBatchArgument('a b'); // '"a b"'
 ```
 */
export function escapeWindowsBatchArgument(argument: string,): string {
  if (!argumentNeedsWindowsBatchQuoting(argument,))
    return argument;
  /**
   Pieces of the escaped argument, kept in order.
   */
  const pieces: string[] = [];
  for (let index = 0; index < argument.length;) {
    /**
     The character at this position.
     */
    const character = argument.charAt(index,);
    if (character === BACKSLASH_CHARACTER) {
      /**
       One past the last backslash of the run starting here.
       */
      let end = index + 1;
      while ((end < argument.length) && (argument.charAt(end,) === BACKSLASH_CHARACTER))
        end += 1;
      /**
       The backslash run whose length a following quote decides.
       */
      const run = argument.slice(
        index,
        end,
      );
      /**
       The character just after the run, or the empty string at the end of the argument.
       */
      const next = argument.charAt(end,);
      pieces.push(((next === '"') || (next === '')) ? `${run}${run}` : run,);
      index = end;
      continue;
    }
    if (character === '"') {
      pieces.push('""',);
      index += 1;
      continue;
    }
    if (character === '%') {
      pieces.push('%%cd:~,%',);
      index += 1;
      continue;
    }
    pieces.push(character,);
    index += 1;
  }
  return `"${pieces.join('',)}"`;
}

/**
 Escapes a batch file's path so `cmd.exe` reads every special character as part of the path.

 @param file - path of the batch file to start

 @returns the path with each `cmd.exe` special character preceded by a caret

 @example
 ```ts
 const escaped = escapeWindowsBatchFile('C:\\Program Files\\task-run.cmd');
 // 'C:\\Program^ Files\\task-run.cmd'
 ```
 */
export function escapeWindowsBatchFile(file: string,): string {
  /**
   Pieces of the escaped path, kept in order.
   */
  const pieces: string[] = [];
  for (const character of file) {
    pieces.push(WINDOWS_BATCH_FILE_SPECIAL_CHARS.includes(character,) ? `^${character}` : character,);
  }
  return pieces.join('',);
}

//endregion Quoting
