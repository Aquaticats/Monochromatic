// Building the local recipe as the ordinary user that owns it, with a tiny `uname` shim that makes the
// recipe's own `uname -r` line name the new headers tree instead of the running kernel.

import {
  chmod,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import type {
  CommandResult,
  RunCommand,
} from './command.ts';
import {
  found,
  type Found,
} from './found.ts';
import {
  BSDTAR,
  ENV,
  MAKEPKG,
  MAKEPKG_BUILD_ARGS,
  MAKEPKG_PACKAGELIST_ARGS,
  RUNUSER,
  SH,
  SHIM_DIRECTORY_MODE,
  SHIM_FILE_MODE,
  STANDARD_PATH,
  TEMPORARY_DIRECTORY_PREFIX,
  TEMPORARY_ROOT,
  UNAME,
  UNAME_SHIM_NAME,
} from './limit.ts';

/**
 The contents of the `uname` shim that answers `-r` with the new release and delegates every other call.

 @param release - the kernel release the build must name

 @returns the shim's shell text

 @example
 ```ts
 unameShimText();
 ```
 */
export function unameShimText({
  release,
}: Readonly<{
  release: string;
}>): string {
  return [
    `#!${SH}`,
    'if [ "$1" = "-r" ]; then',
    `  printf '%s\\n' '${release}'`,
    'else',
    `  exec ${UNAME} "$@"`,
    'fi',
    '',
  ].join('\n',);
}

/**
 Creates a short-lived directory holding the `uname` shim, readable and executable by the build user.

 @param release - the kernel release the shim answers with

 @param temporaryRoot - where to make the directory

 @returns the shim directory's path

 @example
 ```ts
 createUnameShim();
 ```
 */
export async function createUnameShim({
  release,
  temporaryRoot = TEMPORARY_ROOT,
}: Readonly<{
  release: string;
  temporaryRoot?: string;
}>): Promise<string> {
  /**
   The short-lived directory holding the `uname` shim.
   */
  const directory = await mkdtemp(join(
    temporaryRoot,
    TEMPORARY_DIRECTORY_PREFIX,
  ),);
  await chmod(
    directory,
    SHIM_DIRECTORY_MODE,
  );
  /**
   The path of the `uname` shim inside that directory.
   */
  const shimPath = join(
    directory,
    UNAME_SHIM_NAME,
  );
  await writeFile(
    shimPath,
    unameShimText({
      release,
    },),
    {
      encoding: 'utf8',
      mode: SHIM_FILE_MODE,
    },
  );
  await chmod(
    shimPath,
    SHIM_FILE_MODE,
  );
  return directory;
}

/**
 Removes a short-lived directory this program made, ignoring a cleanup failure so it cannot hide the real
 result.

 @param directory - its path

 @example
 ```ts
 removeTemporaryDirectory();
 ```
 */
export async function removeTemporaryDirectory({
  directory,
}: Readonly<{
  directory: string;
}>): Promise<void> {
  try {
    await rm(
      directory,
      {
        recursive: true,
        force: true,
      },
    );
  }
  catch (_error) {
    // A cleanup failure cannot change the result already reached.
  }
}

/**
 Runs one `makepkg` invocation as the ordinary build user, with the new tree and the shim in its environment.

 @param buildUser - the account that owns the recipe

 @param home - that account's home folder

 @param recipeDir - the recipe folder, and the command's working folder

 @param treeDir - the headers tree the recipe must build against

 @param shimDir - the folder holding the `uname` shim

 @param args - the words passed to `makepkg`

 @param run - the command seam

 @returns what `makepkg` answered

 @example
 ```ts
 runMakepkgAsUser();
 ```
 */
export async function runMakepkgAsUser({
  buildUser,
  home,
  recipeDir,
  treeDir,
  shimDir,
  args,
  run,
}: Readonly<{
  buildUser: string;
  home: string;
  recipeDir: string;
  treeDir: string;
  shimDir: string;
  args: readonly string[];
  run: RunCommand;
}>): Promise<CommandResult> {
  return await run({
    program: RUNUSER,
    args: [
      '--user',
      buildUser,
      '--',
      ENV,
      `HOME=${home}`,
      `USER=${buildUser}`,
      `LOGNAME=${buildUser}`,
      `PATH=${shimDir}:${STANDARD_PATH}`,
      'LC_ALL=C',
      `KERNEL_DIR=${treeDir}`,
      `KERNEL_HEADERS=${treeDir}`,
      MAKEPKG,
      ...args,
    ],
    cwd: recipeDir,
    env: {
      PATH: STANDARD_PATH,
      LC_ALL: 'C',
    },
  },);
}

/**
 Extracts a built package file into a staging directory as root.

 @param packageFile - the package archive `makepkg` wrote

 @param stageDir - the empty directory to extract it into

 @param run - the command seam

 @returns what `bsdtar` answered

 @example
 ```ts
 extractPackage();
 ```
 */
export async function extractPackage({
  packageFile,
  stageDir,
  run,
}: Readonly<{
  packageFile: string;
  stageDir: string;
  run: RunCommand;
}>): Promise<CommandResult> {
  return await run({
    program: BSDTAR,
    args: [
      '--extract',
      '--file',
      packageFile,
      '--directory',
      stageDir,
    ],
    env: {
      PATH: STANDARD_PATH,
      LC_ALL: 'C',
    },
  },);
}

/**
 The package file path from `makepkg --packagelist`, resolving a relative answer against the recipe folder.

 @param output - what `makepkg --packagelist` printed

 @param recipeDir - the recipe folder

 @returns the path, or the absence when no line names a package archive

 @example
 ```ts
 packageFileFromListing();
 ```
 */
export function packageFileFromListing({
  output,
  recipeDir,
}: Readonly<{
  output: string;
  recipeDir: string;
}>): Found<string> {
  for (const rawLine of output.split('\n',)) {
    /**
     The trimmed package-file path from the listing.
     */
    const line = rawLine.trim();
    if (line === '') continue;
    return found(line.startsWith('/',) ? line : join(
      recipeDir,
      line,
    ),);
  }
  return {
    found: false,
  };
}

/**
 The words of the build command, exported so a test can assert the same flags the program runs.

 @returns the build arguments

 @example
 ```ts
 buildArguments();
 ```
 */
export function buildArguments(): readonly string[] {
  return MAKEPKG_BUILD_ARGS;
}

/**
 The words of the package-list command.

 @returns the package-list arguments

 @example
 ```ts
 packageListArguments();
 ```
 */
export function packageListArguments(): readonly string[] {
  return MAKEPKG_PACKAGELIST_ARGS;
}
