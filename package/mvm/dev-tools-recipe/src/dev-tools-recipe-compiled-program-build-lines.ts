/**
 The recipe's own shell lines that install a system's packages, build Git and
 prove the installed program before its archive is made.

 @module
 */

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import type { DevToolsRecipePins, } from './dev-tools-recipe-pins.ts';
import { DEV_TOOLS_GIT_PREFIX, } from './dev-tools-recipe-paths.ts';
import {
  devToolsPackageInstallLinesOf,
  type DevToolsSystem,
} from './dev-tools-recipe-systems.ts';
import {
  gitBuildLinesOf,
} from './dev-tools-recipe-tool-lines.ts';
import { PACMAN_HOOKS_IN_A_CONTAINER_COMMAND, } from './pacman-hooks-in-a-container.ts';

//region Build steps

/**
 Shell lines that install the system's own recipe packages and build Git inside a
 container whose base is the target image's base.

 The recipe's own package list and Git build lines are the only source of these
 steps; the compiled archive is added by the caller.

 @param pins - recipe pins

 @param system - system whose package manager installs the packages

 @returns shell lines, ending with the program installed under `/opt/mvm-dev-tools`

 @example
 ```ts
 compiledProgramBuildLinesOf({ pins, system: 'ubuntu' });
 ```
 */
export function compiledProgramBuildLinesOf({
  pins,
  system,
}: {
  readonly pins: DevToolsRecipePins;
  readonly system: DevToolsSystem;
},): readonly string[] {
  /**
   Pinned Git release.
   */
  const { git, } = pins;
  /**
   Release word of Git the recipe pins.
   */
  const gitRelease = git.release;
  return [
    ...((system === 'cachyos') ? [PACMAN_HOOKS_IN_A_CONTAINER_COMMAND,] : []),
    ...devToolsPackageInstallLinesOf({ system, },),
    ...gitBuildLinesOf({ pins, },),
    `export PATH=${DEV_TOOLS_GIT_PREFIX}/bin:$PATH`,
    `${DEV_TOOLS_GIT_PREFIX}/bin/git --version | grep --fixed-strings --quiet ${shellQuote(`git version ${gitRelease}`,)}`,
    `test -x ${DEV_TOOLS_GIT_PREFIX}/libexec/git-core/git-remote-https`,
    ...libraryChecksLinesOf([
      `${DEV_TOOLS_GIT_PREFIX}/bin/git`,
      `${DEV_TOOLS_GIT_PREFIX}/libexec/git-core/git-remote-https`,
    ],),
  ];
}

/**
 Shell lines that fail the build when `ldd` cannot read one installed binary or
 names any library as `not found`.

 @param binaries - absolute paths of the installed binaries to check

 @returns shell lines ending the build with a sentence when a check fails

 @example
 ```ts
 libraryChecksLinesOf(['/opt/mvm-dev-tools/git/bin/git']);
 ```
 */
function libraryChecksLinesOf(binaries: readonly string[],): readonly string[] {
  return [
    `for compiled_program_binary in ${binaries.join(' ',)}; do`,
    '  if ! compiled_program_ldd=$(ldd "$compiled_program_binary" 2>&1); then',
    String.raw`    printf 'mvm: ldd failed for %s: %s\n' "$compiled_program_binary" "$compiled_program_ldd" >&2`,
    '    exit 1',
    '  fi',
    String.raw`  if printf '%s\n' "$compiled_program_ldd" | grep --fixed-strings 'not found' >/dev/null; then`,
    String.raw`    printf 'mvm: %s names a missing library: %s\n' "$compiled_program_binary" "$compiled_program_ldd" >&2`,
    '    exit 1',
    '  fi',
    'done',
  ];
}

//endregion Build steps
