/**
 Recognizes the shell language a script file is written in.

 A script is recognized by its name or by what its first line asks for:
 this repository's scripts carry no single extension,
 and a file called `cleanup` with `#!/bin/bash` is read by a shell all the same.
 The language decides which guard reader judges the file's lines,
 because only Bash syntax is read by the shared Bash parser.

 @module
 */

import {
  fileExtensionOf,
  shellShebangProgramName,
} from './shell-script-file.ts';

//region Constants

/**
 Sentinel returned when no shell language reads the file.
 */
const NO_SHELL_SCRIPT_LANGUAGE: unique symbol = Symbol('file is no shell script',);

/**
 Extensions whose files Bash and the shells that share its syntax read as scripts.
 */
const BASH_SCRIPT_EXTENSIONS: ReadonlySet<string> = new Set([
  '.bash',
  '.bats',
  '.dash',
  '.ksh',
  '.sh',
  '.zsh',
]);

/**
 Extensions whose files fish reads as scripts.
 */
const FISH_SCRIPT_EXTENSIONS: ReadonlySet<string> = new Set([
  '.fish',
]);

/**
 Extensions whose files PowerShell reads as scripts or modules.
 */
const POWERSHELL_SCRIPT_EXTENSIONS: ReadonlySet<string> = new Set([
  '.ps1',
  '.psm1',
]);

/**
 Program names a shebang line can name for a Bash-syntax shell, after its folder is dropped.
 */
const BASH_SHEBANG_PROGRAM_NAMES: ReadonlySet<string> = new Set([
  'ash',
  'bash',
  'dash',
  'ksh',
  'mksh',
  'sh',
  'zsh',
]);

/**
 Program names a shebang line can name for fish, after its folder is dropped.
 */
const FISH_SHEBANG_PROGRAM_NAMES: ReadonlySet<string> = new Set([
  'fish',
]);

/**
 Program names a shebang line can name for PowerShell, after its folder is dropped.
 */
const POWERSHELL_SHEBANG_PROGRAM_NAMES: ReadonlySet<string> = new Set([
  'powershell',
  'pwsh',
]);

//endregion Constants

//region Types

/**
 The shell language that reads a script file.
 */
type ShellScriptLanguage =
  | 'bash'
    | 'fish'
    | 'powershell';

//endregion Types

//region Readers

/**
 Reads the shell language one file extension names.

 @param extension - lower-case extension including its dot

 @returns the language that reads files with that extension, or the sentinel when none does

 @example
 ```ts
 shellScriptLanguageOfExtension('.fish'); // 'fish'
 ```
 */
function shellScriptLanguageOfExtension(extension: string,): ShellScriptLanguage | typeof NO_SHELL_SCRIPT_LANGUAGE {
  if (BASH_SCRIPT_EXTENSIONS.has(extension,))
    return 'bash';
  if (FISH_SCRIPT_EXTENSIONS.has(extension,))
    return 'fish';
  if (POWERSHELL_SCRIPT_EXTENSIONS.has(extension,))
    return 'powershell';
  return NO_SHELL_SCRIPT_LANGUAGE;
}

/**
 Reads the shell language one file's shebang line names.

 @param text - file text whose first line carries the shebang

 @returns the language that reads the file, or the sentinel when the first line names no shell

 @example
 ```ts
 shellScriptLanguageOfShebang('#!/usr/bin/env fish\n');
 ```
 */
function shellScriptLanguageOfShebang(text: string,): ShellScriptLanguage | typeof NO_SHELL_SCRIPT_LANGUAGE {
  /**
   Program named by the first line, or the sentinel when it names none.
   */
  const program = shellShebangProgramName(text,);
  if ((typeof program) !== 'string')
    return NO_SHELL_SCRIPT_LANGUAGE;
  if (BASH_SHEBANG_PROGRAM_NAMES.has(program,))
    return 'bash';
  if (FISH_SHEBANG_PROGRAM_NAMES.has(program,))
    return 'fish';
  if (POWERSHELL_SHEBANG_PROGRAM_NAMES.has(program,))
    return 'powershell';
  return NO_SHELL_SCRIPT_LANGUAGE;
}

/**
 Reports the shell language that reads a file.

 The file's ending is read first, then its first line:
 a file named `.sh` stays Bash even when its first line names another program.

 @param path - file path

 @param text - the file's text, which carries its shebang when it has one

 @returns the language that reads this file, or the sentinel when no shell does

 @example
 ```ts
 shellScriptLanguageOf({ path: '/repo/clean.fish', text: 'rm -rf $d\n' }); // 'fish'
 shellScriptLanguageOf({ path: '/repo/cleanup', text: '#!/usr/bin/env pwsh\nRemove-Item $d\n' }); // 'powershell'
 ```
 */
function shellScriptLanguageOf({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): ShellScriptLanguage | typeof NO_SHELL_SCRIPT_LANGUAGE {
  /**
   Language named by the file's ending, when one names a shell.
   */
  const fromExtension = shellScriptLanguageOfExtension(fileExtensionOf(path,),);
  if (fromExtension !== NO_SHELL_SCRIPT_LANGUAGE)
    return fromExtension;
  return shellScriptLanguageOfShebang(text,);
}

//endregion Readers

//region Predicates

/**
 Reports whether a file is one a shell reads as a script.

 @param path - file path

 @param text - the file's text, which carries its shebang when it has one

 @returns whether the name or the first line makes this a shell script

 @example
 ```ts
 isShellScriptFile({ path: '/repo/clean.sh', text: 'echo hi\n' }); // true
 isShellScriptFile({ path: '/repo/cleanup', text: '#!/usr/bin/env fish\nrm -rf $d\n' }); // true
 ```
 */
function isShellScriptFile({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): boolean {
  return shellScriptLanguageOf({
    path,
    text,
  },) !== NO_SHELL_SCRIPT_LANGUAGE;
}

//endregion Predicates

export {
  isShellScriptFile,
  NO_SHELL_SCRIPT_LANGUAGE,
  shellScriptLanguageOf,
  shellScriptLanguageOfExtension,
  shellScriptLanguageOfShebang,
};
export type { ShellScriptLanguage, };
