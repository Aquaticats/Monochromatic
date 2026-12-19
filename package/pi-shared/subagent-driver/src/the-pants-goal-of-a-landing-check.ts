/**
 Reads one landing check's committed Pants target kind and answers the Pants goal that runs it: `run` for a
 `run_shell_command` target and `export-codegen` for an `adhoc_tool` target or a target the committed BUILD does not name.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';

//region Constants

/**
 The prefix every full Pants target address starts with.
 */
const ROOT_ADDRESS_PREFIX = '//';

/**
 The character that ends a Pants target address's package path.
 */
const ADDRESS_NAME_SEPARATOR = ':';

/**
 The committed file that declares a package's Pants targets.
 */
const BUILD_FILE_NAME = 'BUILD';

/**
 The first line of a runnable shell target block.
 */
const RUN_SHELL_COMMAND_OPEN = 'run_shell_command(';

/**
 The first line of an ad hoc tool target block.
 */
const ADHOC_TOOL_OPEN = 'adhoc_tool(';

/**
 The marker before a generated target's name.
 */
const TARGET_NAME_OPEN = '    name="';

/**
 The marker before a generated target's single-quoted name.
 */
const TARGET_NAME_SINGLE_QUOTED_OPEN = '    name=\'';

/**
 The Pants goal that runs a runnable shell target.
 */
const RUN_GOAL = 'run';

/**
 The Pants goal that runs every other target, and the answer when the BUILD file or target is absent.
 */
const EXPORT_CODEGEN_GOAL = 'export-codegen';

/**
 The code the operating system answers a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

//endregion Constants

//region The target's goal

/**
 The Pants goal a landing uses for one check target.
 */
export type PantsGoal = typeof RUN_GOAL | typeof EXPORT_CODEGEN_GOAL;

/**
 Reads a package's `BUILD` file, answering an absent text when the file is not there.

 @param path - the file's path

 @returns an object holding its text when the file is there

 @example
 ```ts
 const build = await buildTextOrEmpty('/repo/BUILD');
 ```
 */
async function buildTextOrEmpty(path: string,): Promise<{ readonly text?: string }> {
  try {
    return { text: await readFile(
      path,
      { encoding: 'utf8', },
    ), };
  }
  catch (error) {
    if (errorCodeOf(error,) === MISSING_PATH_CODE) {
      return {};
    }
    throw error;
  }
}

/**
 Says whether one line is a generated target's name line.

 @param line - one line of a BUILD file

 @param targetName - the target name to match

 @returns whether the line names that target

 @example
 ```ts
 const named = namesTarget({ line: '    name="test.unit",', targetName: 'test.unit', });
 ```
 */
function namesTarget({
  line,
  targetName,
}: {
  readonly line: string;
  readonly targetName: string;
},): boolean {
  return (line === `${TARGET_NAME_OPEN}${targetName}",`)
    || (line === `${TARGET_NAME_SINGLE_QUOTED_OPEN}${targetName}',`);
}

/**
 Answers the Pants goal that runs one committed landing check target.

 The target kind comes from the committed BUILD file in the checks worktree: the target block whose name line is found is
 followed upward to its opening line, where `run_shell_command(` chooses `run` and `adhoc_tool(` chooses `export-codegen`.
 A missing BUILD file, a missing target or an address the BUILD does not declare chooses `export-codegen`.

 @param checkoutFolder - the checks worktree the commands run in
 
 @param address - the Pants target address, such as `//:lint.skills` or `//package/example:test.unit`

 @returns the Pants goal for that target

 @example
 ```ts
 const goal = await pantsGoalOfLandingCheck({ checkoutFolder: '/repo', address: '//:lint.skills', });
 // 'run'
 ```
 */
export async function pantsGoalOfLandingCheck({
  checkoutFolder,
  address,
}: {
  readonly checkoutFolder: string;
  readonly address: string;
},): Promise<PantsGoal> {
  if (!address.startsWith(ROOT_ADDRESS_PREFIX,)) {
    return EXPORT_CODEGEN_GOAL;
  }
  /**
   The address after its leading slashes.
   */
  const withoutSlashPrefix = address.slice(ROOT_ADDRESS_PREFIX.length,);
  /**
   Where the package path ends and the target name begins.
   */
  const colonAt = withoutSlashPrefix.indexOf(ADDRESS_NAME_SEPARATOR,);
  if (colonAt === (-1)) {
    return EXPORT_CODEGEN_GOAL;
  }
  /**
   The package path before the address's colon.
   */
  const packagePath = withoutSlashPrefix.slice(
    0,
    colonAt,
  );
  /**
   The target name after the address's colon.
   */
  const targetName = withoutSlashPrefix.slice(colonAt + ADDRESS_NAME_SEPARATOR.length,);
  /**
   The BUILD file that declares the target.
   */
  const build = await buildTextOrEmpty(join(
    checkoutFolder,
    packagePath,
    BUILD_FILE_NAME,
  ),);
  if (build.text === undefined) {
    return EXPORT_CODEGEN_GOAL;
  }
  /**
   The BUILD file's text.
   */
  const buildText = build.text;
  /**
   The BUILD file's lines.
   */
  const lines = buildText.split('\n',);
  /**
   Where the target's name line stands.
   */
  const nameIndex = lines.findIndex(function isTargetLine(line,) {
    return namesTarget({
      line,
      targetName,
    },);
  },);
  if (nameIndex === (-1)) {
    return EXPORT_CODEGEN_GOAL;
  }
  for (let index = nameIndex; index >= 0; index -= 1) {
    /**
     The line at the current position.
     */
    const line = lines[index] ?? '';
    if (line.startsWith(RUN_SHELL_COMMAND_OPEN,)) {
      return RUN_GOAL;
    }
    if (line.startsWith(ADHOC_TOOL_OPEN,)) {
      return EXPORT_CODEGEN_GOAL;
    }
  }
  return EXPORT_CODEGEN_GOAL;
}

//endregion The target's goal
