/**
 Build-target detection for the buildless-package exemption.
 
 A package defining no build target ships no artifact, so requiring its tests to
 import one would be vacuous rather than merely inconvenient. Keying the
 exemption on the target rather than on file layout makes it self-healing:
 adding a build target re-arms the rule with no change here.
 
 @module
 */

import { readFileSync, } from 'node:fs';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger for build-target probing.
 */
const l = tagged({ tag: 'build-task', },);

/**
 Pants target file every package declares its targets in.
 */
const TASK_FILE = 'BUILD';

/**
 Prefix of a `name="..."` target-name line in a Pants BUILD file.
 */
const TARGET_NAME_PREFIX = 'name="';

/**
 Task name that produces the package's artifact.
 */
const BUILD_TASK = 'build';

/**
 Prefix of narrower build target names such as `build.js.node`.
 */
const BUILD_TASK_PREFIX = 'build.';

/**
 Extracts the target name from one `name="..."` line.
 
 @param line - already-trimmed line from the task file
 
 @returns target name, or an empty string when the line names no target
 
 @example
 ```ts
 targetNameOfLine({ line: 'name="build.js",' });
 ```
 
 @internal
 */
export function targetNameOfLine({ line, }: {
  /**
   Already-trimmed line from the target file.
   */
  readonly line: string;
},): string {
  if (!line.startsWith(TARGET_NAME_PREFIX,))
    return '';
  /**
   Text after the opening quote marker.
   */
  const afterPrefix = line.slice(TARGET_NAME_PREFIX.length,);
  if (afterPrefix.endsWith('",',))
    return afterPrefix.slice(
      0,
      -2,
    );
  if (afterPrefix.endsWith('"',))
    return afterPrefix.slice(
      0,
      -1,
    );
  return '';
}

/**
 Tests whether a target name produces build output.
 
 @param name - target name from a `name="..."` line
 
 @returns true for `build` and for any `build.` scoped target
 
 @example
 ```ts
 isBuildTaskName({ name: 'build.js.node' });
 ```
 
 @internal
 */
export function isBuildTaskName({ name, }: {
  /**
   Target name from a target line.
   */
  readonly name: string;
},): boolean {
  return (name === BUILD_TASK) || name.startsWith(BUILD_TASK_PREFIX,);
}

/**
 Reads one package's target file, treating an unreadable file as empty.
 
 A package without a target file declares no targets at all, which is exactly
 the buildless case the exemption targets, so absence needs no separate signal.
 
 @param taskFile - absolute path of the target file to read
 
 @returns file contents, or an empty string when the file cannot be read
 
 @example
 ```ts
 readTaskFile({ taskFile: '/repo/package/module/x/BUILD' });
 ```
 */
function readTaskFile({ taskFile, }: {
  /**
   Absolute path of the target file to read.
   */
  readonly taskFile: string;
},): string {
  try {
    /* oxlint-disable no-restricted-syntax/no-sync -- Oxlint rule visitors run synchronously and expose no async hook to await a read from. */
    return readFileSync(
      taskFile,
      'utf8',
    );
    /* oxlint-enable no-restricted-syntax/no-sync */
  }
  catch (error: unknown) {
    l.debug(`no task file at ${taskFile}: ${String(error,)}`,);
    return '';
  }
}

/**
 Reads a package's target file and reports whether it declares any build target.
 
 @param packageRoot - absolute package root to probe
 
 @returns true when the target file declares `build` or any `build.` target
 
 @example
 ```ts
 declaresBuildTask({ packageRoot: '/repo/package/module/x' });
 ```
 
 @internal
 */
export function declaresBuildTask({ packageRoot, }: {
  /**
   Absolute package root to probe.
   */
  readonly packageRoot: string;
},): boolean {
  /**
   Target file contents for this package, empty when the package declares no targets.
   */
  const text = readTaskFile({
    taskFile: join(
      packageRoot,
      TASK_FILE,
    ),
  },);

  return text.split('\n',)
    .some(function declaresBuild(rawLine,): boolean {
      return isBuildTaskName({
        name: targetNameOfLine({ line: rawLine.trim(), },),
      },);
    },);
}
