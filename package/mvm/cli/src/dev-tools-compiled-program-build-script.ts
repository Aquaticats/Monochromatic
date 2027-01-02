/**
 The shell script text and paths a compiled dev-tools program build runs:
 archive path, target base image reference, recipe script and its failing
 wrapper.

 @module
 */

import {
  dirname,
  join,
} from 'node:path';

import {
  COMPILED_PROGRAMS,
  type DevToolsCompiledProgramInput,
} from './dev-tools-compiled-program-key.ts';
import { DEV_TOOLS_ROOT, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-paths.ts';

//region Constants

/**
 Path of the build output log inside the build container.
 */
export const COMPILED_PROGRAM_BUILD_LOG_PATH = '/root/mvm-compiled-build.log';

//endregion Constants

//region Build steps

/**
 The archive path inside the build container for one program.

 @param program - program being built

 @returns absolute guest path of the finished archive

 @example
 ```ts
 compiledProgramArchivePathOf('git'); // '/root/mvm-compiled-git.tar.gz'
 ```
 */
export function compiledProgramArchivePathOf(
  program: DevToolsCompiledProgramInput['name'],
): string {
  /**
   Paths recorded for the program.
   */
  const paths = COMPILED_PROGRAMS[program];
  return paths.archivePath;
}

/**
 The container image reference of the base one compiled program's archive must
 fit: the target image's own base, including the CachyOS x86-64 processor
 level when the target is CachyOS.

 @param base - base word bound into the cache key

 @returns full container image reference

 @example
 ```ts
 compiledProgramBuildImageOf('cachyos-v4'); // 'docker.io/cachyos/cachyos-v4:latest'
 ```
 */
export function compiledProgramBuildImageOf(base: string,): string {
  if (base.startsWith('cachyos-v4',)) return 'docker.io/cachyos/cachyos-v4:latest';
  if (base.startsWith('cachyos-v3',)) return 'docker.io/cachyos/cachyos-v3:latest';
  if (base.startsWith('cachyos',)) return 'docker.io/cachyos/cachyos:latest';
  return 'docker.io/library/ubuntu:26.04';
}

/**
 Script file with the recipe's lines and the archive step, run by {@link remoteBuildScriptOf}
 as a process of its own with `set -eu` in force.

 @param program - source and recipe build lines of the program

 @param archivePath - guest path of the finished archive

 @param devToolsRoot - root folder the recipe installs the program under

 @param home - home folder of the build process

 @returns a POSIX shell script

 @example
 ```ts
 compiledProgramRecipeScriptOf({ program });
 ```
 */
export function compiledProgramRecipeScriptOf({
  archivePath,
  devToolsRoot,
  home,
  program,
}: {
  readonly archivePath?: string;
  readonly devToolsRoot?: string;
  readonly home?: string;
  readonly program: DevToolsCompiledProgramInput;
},): string {
  /**
   Guest path of the finished archive.
   */
  const chosenArchivePath = archivePath ?? compiledProgramArchivePathOf(program.name,);
  /**
   Folder the recipe installs the program under.
   */
  const chosenDevToolsRoot = devToolsRoot ?? DEV_TOOLS_ROOT;
  /**
   Home folder of the build process.
   */
  const chosenHome = home ?? '/root';
  /**
   Folder the recipe installs the program under.
   */
  const folder = program.name;
  return [
    'set -eu',
    `export HOME=${chosenHome}`,
    `mkdir --parents ${chosenDevToolsRoot}`,
    ...program.buildLines,
    `mkdir --parents ${dirname(chosenArchivePath,)}`,
    `tar --create --gzip --file ${chosenArchivePath} --directory ${chosenDevToolsRoot} ${folder}`,
    '',
  ].join('\n',);
}

/**
 Shell script that writes the recipe's lines into a script file of their own
 and runs that file as a process of its own with `set -eu` in force, keeping
 its output in a log file and tailing that log when it fails.

 @param program - source and recipe build lines of the program

 @param archivePath - guest path of the finished archive

 @param devToolsRoot - root folder the recipe installs the program under

 @param home - home folder of the build process

 @returns a POSIX shell script

 @example
 ```ts
 remoteBuildScriptOf({ program });
 ```
 */
export function remoteBuildScriptOf({
  archivePath,
  devToolsRoot,
  home,
  program,
}: {
  readonly archivePath?: string;
  readonly devToolsRoot?: string;
  readonly home?: string;
  readonly program: DevToolsCompiledProgramInput;
},): string {
  /**
   Home folder of the build process.
   */
  const chosenHome = home ?? '/root';
  /**
   Path of the recipe's own script file inside the build environment.
   */
  const recipePath = join(
    chosenHome,
    'mvm-compiled-recipe.sh',
  );
  /**
   Path of the build output log inside the build environment.
   */
  const logPath = join(
    chosenHome,
    'mvm-compiled-build.log',
  );
  /**
   The recipe script encoded so no line of it is read by the outer shell.
   */
  const recipeBytes = Buffer.from(
    compiledProgramRecipeScriptOf({
      ...((archivePath === undefined) ? {} : { archivePath, }),
      ...((devToolsRoot === undefined) ? {} : { devToolsRoot, }),
      ...((home === undefined) ? {} : { home, }),
      program,
    },),
    'utf8',
  );
  /**
   The recipe script as base64 text.
   */
  const encoded = recipeBytes.toString('base64',);
  return [
    'set -eu',
    `printf '%s' '${encoded}' | base64 --decode > ${recipePath}`,
    `build_log=${logPath}`,
    `sh ${recipePath} > "$build_log" 2>&1 || { tail --lines=200 "$build_log" >&2; exit 1; }`,
    '',
  ].join('\n',);
}

//endregion Build steps
