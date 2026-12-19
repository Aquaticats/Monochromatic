/**
 The Windows program lookup the workflow step support uses to start a program.

 Node's `child_process.spawn` without `shell` starts only a Portable Executable (`.exe` or `.com`) on Windows. A `.cmd`
 or `.bat` shim such as the launcher `.github/actions/task-cli-setup` writes on `PATH` is not found, and the start ends
 `spawn <program> ENOENT`, as hosted run 50276460644's `semantic-bridge-windows` step logged. This module
 resolves the program along `PATH` and `PATHEXT`, starts a native executable directly, and starts a batch shim through
 the shell with the quoting `github-actions-step-support-windows-quoting.ts` holds.

 Imports only `node:` modules, because a step runs on the runner's own Node before any workspace dependency is installed.

 @module
 */

import { stat, } from 'node:fs/promises';
import { resolve, } from 'node:path';

import {
  escapeWindowsBatchArgument,
  escapeWindowsBatchFile,
} from './github-actions-step-support-windows-quoting.ts';

//region Constants

/**
 Extensions Windows starts as an executable image without a shell.
 */
const WINDOWS_NATIVE_EXTENSIONS: readonly string[] = [
  '.exe',
  '.com',
];

/**
 Extensions `cmd.exe` interprets as a batch script.
 */
const WINDOWS_BATCH_EXTENSIONS: readonly string[] = [
  '.bat',
  '.cmd',
];

/**
 Windows extensions tried in order when `PATHEXT` is absent, as `cmd.exe` declares them.
 */
const DEFAULT_WINDOWS_PATH_EXTENSIONS: readonly string[] = [
  '.COM',
  '.EXE',
  '.BAT',
  '.CMD',
];

/**
 Separator between `PATH` folders on Windows.
 */
const WINDOWS_PATH_DELIMITER = ';';

/**
 Lowercase environment name whose value holds the folders searched for a bare program name.
 */
const PATH_VARIABLE = 'path';

/**
 Lowercase environment name whose value holds the executable extensions tried in order.
 */
const PATH_EXTENSIONS_VARIABLE = 'pathext';

/**
 Separator between the words of a `cmd.exe` command line.
 */
const COMMAND_LINE_SEPARATOR = ' ';

/**
 Shortest quoted `PATH` folder, which is the pair of surrounding quotes.
 */
const QUOTED_FOLDER_MIN_LENGTH = 2;

/**
 Shortest name that can carry a drive and its colon.
 */
const DRIVE_PREFIX_LENGTH = 2;

/**
 Marks a program lookup that found no candidate file, because this package models absence without a nullish union.
 */
const NO_PROGRAM_FOUND: unique symbol = Symbol('no Windows program found along PATH and PATHEXT',);

/**
 What a file lookup answers: the existing file, or the absence sentinel.
 */
type FoundFile = string | typeof NO_PROGRAM_FOUND;

/**
 Index `Array#indexOf` answers when it finds nothing.
 */
const NOT_FOUND_INDEX = -1;

//endregion Constants

//region Environment values

/**
 Reads an environment value by lowercase name, since Windows names variables case-insensitively and its `PATH` is
 usually spelled `Path`.

 @param environment - environment the program starts with

 @param name - lowercase variable name

 @returns its last value in the environment, or an empty string when none is set

 @example
 ```ts
 const pathValue = environmentValueOf({ environment: { Path: 'C:\\bin' }, name: 'path' });
 ```
 */
function environmentValueOf({
  environment,
  name,
}: {
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly name: string;
},): string {
  /**
   The last matching value, so an explicit override spelled with another case wins.
   */
  let value = '';
  for (const [key, entry,] of Object.entries(environment,)) {
    if (key.toLowerCase() !== name)
      continue;
    if (entry === undefined)
      continue;
    value = entry;
  }
  return value;
}

/**
 Reads the executable extensions Windows tries for a bare program name, from `PATHEXT` or the conventional defaults.

 @param environment - environment the program starts with

 @returns extensions with a leading dot, in the declared lookup order

 @example
 ```ts
 const extensions = windowsPathExtensionsOf({ PATHEXT: '.CMD;.EXE' });
 // ['.CMD', '.EXE']
 ```
 */
function windowsPathExtensionsOf(environment: Readonly<NodeJS.ProcessEnv>,): readonly string[] {
  /**
   `PATHEXT` as the environment declares it.
   */
  const declared = environmentValueOf({
    environment,
    name: PATH_EXTENSIONS_VARIABLE,
  },);
  /**
   `PATHEXT` split into its words.
   */
  const words = declared.split(WINDOWS_PATH_DELIMITER,);
  /**
   The words without surrounding whitespace.
   */
  const trimmed = words.map(function trim(extension: string,): string {
    return extension.trim();
  },);
  /**
   The declared entries that name an extension.
   */
  const extensions = trimmed.filter(function nonempty(extension: string,): boolean {
    return extension !== '';
  },);
  /**
   Entries with the leading dot Windows programs expect.
   */
  const chosen = extensions.length === 0 ? [...DEFAULT_WINDOWS_PATH_EXTENSIONS,] : extensions;
  return chosen.map(function withDot(extension: string,): string {
    return extension.startsWith('.',) ? extension : `.${extension}`;
  },);
}

/**
 Whether a name ends with one of the given extensions, ignoring case as Windows does.

 @param name - program name or path

 @param extensions - extensions with a leading dot

 @returns true when one extension matches the end of the name

 @example
 ```ts
 const native = hasExtension({ name: 'NODE.EXE', extensions: ['.exe'] }); // true
 ```
 */
function hasExtension({
  name,
  extensions,
}: {
  readonly name: string;
  readonly extensions: readonly string[];
},): boolean {
  /**
   Lowercase name compared with each lowercase extension.
   */
  const lower = name.toLowerCase();
  return extensions.some(function matches(extension: string,): boolean {
    return lower.endsWith(extension.toLowerCase(),);
  },);
}

//endregion Environment values

//region Finding the program

/**
 Whether a caught lookup failure only means the candidate is absent or unreachable.

 @param error - value a lookup threw

 @returns true for the filesystem answers a shell file test also treats as false

 @example
 ```ts
 const absent = isAbsentPathError(Object.assign(new Error('gone'), { code: 'ENOENT' }));
 ```
 */
function isAbsentPathError(error: unknown,): boolean {
  if ((typeof error) !== 'object')
    return false;
  if (error === null)
    return false;
  if (!('code' in error))
    return false;
  /**
   The error's own code, which Node sets on filesystem errors.
   */
  const { code, } = error;
  if ((code === 'ENOENT') || (code === 'ENOTDIR'))
    return true;
  return (code === 'EACCES') || (code === 'ELOOP');
}

/**
 Whether a path is a regular file, answering false for an absent or unreachable candidate.

 @param path - candidate path to look at

 @returns true when the path names a regular file

 @throws The lookup's error when it is not an absent-path answer

 @example
 ```ts
 const present = await isRegularFile('/usr/bin/node');
 ```
 */
async function isRegularFile(path: string,): Promise<boolean> {
  try {
    /**
     Metadata of the candidate path.
     */
    const metadata = await stat(path,);
    return metadata.isFile();
  }
  catch (error) {
    if (isAbsentPathError(error,))
      return false;
    throw error;
  }
}

/**
 Finds the first candidate path that names a regular file, in candidate order.

 @param candidates - path candidates in lookup order

 @returns the first existing file, or the absence sentinel when none exists

 @example
 ```ts
 const found = await firstExistingFile(['/bin/a', '/bin/b']);
 ```
 */
async function firstExistingFile(candidates: readonly string[],): Promise<FoundFile> {
  /**
   Whether each candidate is a regular file, in the same order.
   */
  const present = await Promise.all(candidates.map(function check(candidate: string,): Promise<boolean> {
    return isRegularFile(candidate,);
  },),);
  /**
   Position of the first existing candidate, or the not-found index.
   */
  const index = present.indexOf(true,);
  if (index === NOT_FOUND_INDEX)
    return NO_PROGRAM_FOUND;
  /**
   First existing candidate, which the not-found branch has ruled out being absent.
   */
  const found = candidates[index];
  if (found === undefined)
    return NO_PROGRAM_FOUND;
  return found;
}

/**
 Whether a character is an ASCII letter.

 @param character - single character to test

 @returns true for A to Z and a to z

 @example
 ```ts
 const letter = isAsciiLetter('C'); // true
 ```
 */
function isAsciiLetter(character: string,): boolean {
  /**
   Lowercase spelling of the character, so both letter cases need one range check.
   */
  const lower = character.toLowerCase();
  return (lower >= 'a') && (lower <= 'z');
}

/**
 Whether a name carries a folder or drive, so Windows searches only that path instead of `PATH`.

 @param name - program name or path

 @returns true when the name includes a folder or drive prefix

 @example
 ```ts
 const qualified = hasPathPart('C:\\tools\\pants.cmd'); // true
 ```
 */
function hasPathPart(name: string,): boolean {
  if (name.includes('/'))
    return true;
  if (name.includes('\\',))
    return true;
  if (name.length < DRIVE_PREFIX_LENGTH)
    return false;
  if (name.charAt(1) !== ':')
    return false;
  return isAsciiLetter(name.charAt(0),);
}

/**
 Removes the surrounding double quotes a `PATH` folder can carry on Windows.

 @param folder - one `PATH` word as the environment writes it

 @returns the folder without its surrounding quotes, otherwise the word unchanged

 @example
 ```ts
 const unquoted = unquotedFolder('"C:\\Program Files"'); // 'C:\\Program Files'
 ```
 */
function unquotedFolder(folder: string,): string {
  if (folder.length < QUOTED_FOLDER_MIN_LENGTH)
    return folder;
  if (!folder.startsWith('"',))
    return folder;
  if (!folder.endsWith('"',))
    return folder;
  return folder.slice(
    1,
    -1,
  );
}

/**
 Resolves the program Windows would start for a name, along `PATH` and `PATHEXT`.

 @param file - program name or path as the caller wrote it

 @param cwd - directory the program starts in, where relative entries resolve

 @param environment - environment the program starts with

 @param extensions - executable extensions in lookup order

 @returns the resolved existing file, or the absence sentinel when no candidate exists

 @example
 ```ts
 const found = await windowsProgramPathOf({
   file: 'pants',
   cwd: '/work',
   environment: process.env,
   extensions: ['.COM', '.EXE', '.BAT', '.CMD'],
 });
 ```
 */
async function windowsProgramPathOf({
  file,
  cwd,
  environment,
  extensions,
}: {
  readonly file: string;
  readonly cwd: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly extensions: readonly string[];
},): Promise<FoundFile> {
  /**
   Whether the caller already gave an executable extension, so no `PATHEXT` suffix is added.
   */
  const hasDeclaredExtension = hasExtension({
    name: file,
    extensions,
  },);
  if (hasPathPart(file,)) {
    /**
     The path as an absolute path, before any extension is tried.
     */
    const base = resolve(
      cwd,
      file,
    );
    if (hasDeclaredExtension)
      return (await isRegularFile(base,)) ? base : NO_PROGRAM_FOUND;
    /**
     The path with each `PATHEXT` extension, then the path as written; the extensions come first so a file beside a
     batch shim keeps the meaning `cmd.exe` gives it.
     */
    const suffixed = extensions.map(function withExtension(extension: string,): string {
      return `${base}${extension}`;
    },);
    /**
     Every candidate for the path-qualified name.
     */
    const candidates = [
      ...suffixed,
      base,
    ];
    return firstExistingFile(candidates,);
  }
  /**
   `PATH` as the environment declares it.
   */
  const pathValue = environmentValueOf({
    environment,
    name: PATH_VARIABLE,
  },);
  /**
   `PATH` split into its folder words.
   */
  const folderWords = pathValue.split(WINDOWS_PATH_DELIMITER,);
  /**
   Folder words without their Windows double quotes.
   */
  const unquotedWords = folderWords.map(function unquote(folder: string,): string {
    return unquotedFolder(folder,);
  },);
  /**
   `PATH` folders with an empty entry skipped, as `cmd.exe` does for an unset folder word.
   */
  const namedFolders = unquotedWords.filter(function nonempty(folder: string,): boolean {
    return folder !== '';
  },);
  /**
   Folders searched in order: the working directory first, then `PATH`.
   */
  const folders = [
    cwd,
    ...namedFolders,
  ];
  /**
   Names tried in each folder: the name as written when it already carries an extension, otherwise each `PATHEXT`
   suffix in declared order.
   */
  const suffixedNames = extensions.map(function withExtension(extension: string,): string {
    return `${file}${extension}`;
  },);
  /**
   Candidate names in lookup order.
   */
  const names = hasDeclaredExtension ? [file,] : suffixedNames;
  /**
   Every candidate path in `PATH` and `PATHEXT` lookup order.
   */
  const candidates = folders.flatMap(function inFolder(folder: string,): readonly string[] {
    return names.map(function inName(name: string,): string {
      return resolve(
        cwd,
        folder,
        name,
      );
    },);
  },);
  return firstExistingFile(candidates,);
}

//endregion Finding the program

//region Starting a program

/**
 What to start for one program request.

 The caller passes `file` and `args` to `spawn`, and sets `shell: true` when `shell` is true; `args` is then empty
 because Node concatenates the words of a shell command itself and warns when given an array with `shell: true`.
 */
export type ProgramLaunch = {
  /**
   Program path, or the whole escaped command line when the shell starts a batch file.
   */
  readonly file: string;
  /**
   Arguments passed to `spawn`, empty when the shell starts a batch file.
   */
  readonly args: readonly string[];
  /**
   Whether `spawn` starts the program through the shell, which Windows requires for a batch file.
   */
  readonly shell: boolean;
};

/**
 Decides how to start a program, passing POSIX programs and Windows executable images straight to `spawn` and
 starting a Windows batch shim through the shell with its arguments escaped.

 @param file - program name or path as the caller wrote it

 @param args - arguments passed as they are

 @param cwd - directory the program starts in, where relative entries resolve

 @param environment - environment the program starts with, whose `PATH` and `PATHEXT` are searched

 @param platform - runtime platform, injectable so a POSIX host exercises the Windows rules

 @returns the file, args and shell flag to hand to `spawn`

 @example
 ```ts
 const launch = await windowsProgramLaunch({
   file: 'pants',
   args: ['--no-pantsd', 'export-codegen', '//package/logger/core:build'],
   cwd: process.cwd(),
   environment: process.env,
 });
 ```
 */
export async function windowsProgramLaunch({
  file,
  args,
  cwd,
  environment,
  platform = process.platform,
}: {
  readonly file: string;
  readonly args: readonly string[];
  readonly cwd: string;
  readonly environment: Readonly<NodeJS.ProcessEnv>;
  readonly platform?: NodeJS.Platform;
},): Promise<ProgramLaunch> {
  if (platform !== 'win32')
    return {
      file,
      args: [...args,],
      shell: false,
    };
  /**
   Extensions Windows tries for a name without an executable suffix.
   */
  const extensions = windowsPathExtensionsOf(environment,);
  if (hasExtension({
    name: file,
    extensions: WINDOWS_NATIVE_EXTENSIONS,
  },))
    return {
      file,
      args: [...args,],
      shell: false,
    };
  /**
   The existing file Windows lookup reaches, when there is one.
   */
  const found = await windowsProgramPathOf({
    file,
    cwd,
    environment,
    extensions,
  },);
  if (found === NO_PROGRAM_FOUND)
    return {
      file,
      args: [...args,],
      shell: false,
    };
  if (!hasExtension({
    name: found,
    extensions: WINDOWS_BATCH_EXTENSIONS,
  },))
    return {
      file: found,
      args: [...args,],
      shell: false,
    };
  /**
   The escaped command line `cmd.exe` reads: the batch file's path and each argument, separated by spaces.
   */
  const commandLine = [
    escapeWindowsBatchFile(found,),
    ...args.map(function quoteArgument(argument: string,): string {
      return escapeWindowsBatchArgument(argument,);
    },),
  ].join(COMMAND_LINE_SEPARATOR,);
  return {
    file: commandLine,
    args: [],
    shell: true,
  };
}

//endregion Starting a program
