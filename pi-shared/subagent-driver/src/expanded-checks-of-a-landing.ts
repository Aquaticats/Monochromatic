/**
 Which checks a landing runs: each task the settings name, the build a package needs before its first check when its `BUILD` file
 declares a `build` target and its Pants target does not already run that build, and the root `check:files` task, in the order the
 scratch script built them.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { errorCodeOf, } from './error-code-of.ts';

/**
 The code the operating system gives a path that is not there.
 */
const MISSING_PATH_CODE = 'ENOENT';

/**
 Reads a package's `BUILD` file, answering an empty object when it is not there.

 @param path - the file's path

 @returns an object holding its text when the file is there

 @example
 ```ts
 const manifest = await manifestOrEmpty('/repo/package/x/BUILD',);
 ```
 */
async function manifestOrEmpty(path: string,): Promise<{ readonly text?: string }> {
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
 Says whether a package check reads what its package built and needs that build first.

 @param packageName - the package check, all settings checks and the manifest's text
 
 @param checks - one of the fields the request names.

 @returns whether the settings already name a build or native task for this package

 @example
 ```ts
 const hasBuild = settingsNameBuildOrNative({ packageName: 'pkg', checks: ['pkg:test:unit',], });
 ```
 */
function settingsNameBuildOrNative({
  packageName,
  checks,
}: {
  readonly packageName: string;
  readonly checks: readonly string[];
},): boolean {
  return checks.some(function namesABuild(candidate,) {
    return candidate.startsWith(`${packageName}:build`,) || candidate.startsWith(`${packageName}:native`,);
  },);
}

/**
 The marker before a generated Pants target's name.
 */
const TARGET_NAME_OPEN = 'name="';

/**
 The marker before a generated Pants target's execution dependencies.
 */
const EXECUTION_DEPENDENCIES_OPEN = 'execution_dependencies=[';

/**
 The name of a Pants build target, or the prefix of one.
 */
const BUILD_TARGET_NAME = 'build';

/**
 The character that separates a Pants target name from its qualifier.
 */
const TARGET_NAME_QUALIFIER = '.';

/**
 The character that starts a task name's colon list.
 */
const COLON = ':';

/**
 The character that separates local Pants target addresses.
 */
const LOCAL_TARGET_MARKER = ':';

/**
 The answer of a dependency address that names no local target of this package.
 */
const NOT_A_LOCAL_TARGET: unique symbol = Symbol('dependency address names no local target',);

/**
 Reads every top-level target call's block, from its opening parenthesis through its closing one, keyed by its target name.

 @param buildText - the package's `BUILD` file text

 @returns the block of each target, keyed by its target name

 @example
 ```ts
 const blocks = targetBlocksOf('run_shell_command(\n    name="build",\n)',);
 ```
 */
function targetBlocksOf(buildText: string,): ReadonlyMap<string, string> {
  /**
   The target blocks read so far.
   */
  const blocks = new Map<string, string>();
  /**
   How many call parentheses are open at this point.
   */
  let depth = 0;
  /**
   Where the current top-level call's opening parenthesis stands.
   */
  let blockStart = -1;
  /**
   The quote character the scan is inside, or empty when outside a string.
   */
  let quote = '';
  /**
   Whether the next character of a string is escaped.
   */
  let escaped = false;
  /**
   Whether the scan is inside a line comment.
   */
  let inComment = false;
  for (let index = 0; index < buildText.length; index += 1) {
    /**
     The character at this position.
     */
    const character = buildText.charAt(index,);
    if (inComment) {
      if (character === '\n') {
        inComment = false;
      }
      continue;
    }
    if (quote !== '') {
      if (escaped) {
        escaped = false;
      }
      else if (character === '\\') {
        escaped = true;
      }
      else if (character === quote) {
        quote = '';
      }
      continue;
    }
    if (character === '#') {
      inComment = true;
      continue;
    }
    if ((character === '"') || (character === '\'')) {
      quote = character;
      continue;
    }
    if (character === '(') {
      if (depth === 0) {
        blockStart = index;
      }
      depth += 1;
      continue;
    }
    if (character !== ')') {
      continue;
    }
    if (depth === 0) {
      continue;
    }
    depth -= 1;
    if ((depth !== 0) || (blockStart === (-1))) {
      continue;
    }
    /**
     This target's block.
     */
    const block = buildText.slice(
      blockStart,
      index + 1,
    );
    blockStart = -1;
    /**
     Where the target's name begins.
     */
    const nameAt = block.indexOf(TARGET_NAME_OPEN,);
    if (nameAt === (-1)) {
      continue;
    }
    /**
     Where the name's text begins.
     */
    const valueStart = nameAt + TARGET_NAME_OPEN.length;
    /**
     Where the name's text ends.
     */
    const valueEnd = block.indexOf(
      '"',
      valueStart,
    );
    if (valueEnd === (-1)) {
      continue;
    }
    blocks.set(
      block.slice(
        valueStart,
        valueEnd,
      ),
      block,
    );
  }
  return blocks;
}

/**
 Reads the execution dependency addresses of one generated target block.

 @param block - one target's block

 @returns the dependency addresses, unquoted

 @example
 ```ts
 const dependencies = executionDependenciesOf('    execution_dependencies=[":sources", ":build"],\n)',);
 ```
 */
function executionDependenciesOf(block: string,): readonly string[] {
  /**
   Where the dependency list begins.
   */
  const at = block.indexOf(EXECUTION_DEPENDENCIES_OPEN,);
  if (at === (-1)) {
    return [];
  }
  /**
   Where the dependency list's text begins.
   */
  const start = at + EXECUTION_DEPENDENCIES_OPEN.length;
  /**
   Where the dependency list ends.
   */
  const end = block.indexOf(
    ']',
    start,
  );
  if (end === (-1)) {
    return [];
  }
  return block.slice(
    start,
    end,
  )
    .split(',',)
    .map(function unquoted(part,) {
      /**
       The part without surrounding space.
       */
      const trimmed = part.trim();
      /**
       The part without its opening quote.
       */
      const opened = trimmed.startsWith('"',) ? trimmed.slice(1,) : trimmed;
      return opened.endsWith('"',)
        ? opened.slice(
          0,
          (-1),
        )
        : opened;
    },)
    .filter(function nonempty(address,) {
      return address !== '';
    },);
}

/**
 Reads the local target name a dependency address names, when it names one of this package's targets.

 @param address - one dependency address

 @param packageName - the package path

 @returns the local target name, or {@link NOT_A_LOCAL_TARGET} when the dependency is elsewhere

 @example
 ```ts
 const name = localTargetNameOf({ address: ':build', packageName: 'logger/core', });
 ```
 */
function localTargetNameOf({
  address,
  packageName,
}: {
  readonly address: string;
  readonly packageName: string;
},): string | typeof NOT_A_LOCAL_TARGET {
  if (address.startsWith(LOCAL_TARGET_MARKER,)) {
    return address.slice(LOCAL_TARGET_MARKER.length,);
  }
  /**
   The full address prefix of this package's targets.
   */
  const ownPrefix = `//package/${packageName}${COLON}`;
  return address.startsWith(ownPrefix,)
    ? address.slice(ownPrefix.length,)
    : NOT_A_LOCAL_TARGET;
}

/**
 Says whether one generated target depends on a build target of its own package.

 @param blocks - the package's generated target blocks
 
 @param packageName - the package path
 
 @param targetName - the target whose dependencies are followed
 
 @param seen - the targets already followed in this walk

 @returns whether the target or a target it depends on is a build target

 @example
 ```ts
 const builds = targetRunsBuild({ blocks, packageName: 'logger/core', targetName: 'test.unit', seen: new Set(), });
 ```
 */
function targetRunsBuild({
  blocks,
  packageName,
  targetName,
  seen,
}: {
  readonly blocks: ReadonlyMap<string, string>;
  readonly packageName: string;
  readonly targetName: string;
  readonly seen: Set<string>;
},): boolean {
  if (seen.has(targetName,)) {
    return false;
  }
  seen.add(targetName,);
  /**
   This target's block, when it is there.
   */
  const block = blocks.get(targetName,);
  if (block === undefined) {
    return false;
  }
  for (const address of executionDependenciesOf(block,)) {
    /**
     The local target name this dependency names.
     */
    const dependencyName = localTargetNameOf({
      address,
      packageName,
    },);
    if (dependencyName === NOT_A_LOCAL_TARGET) {
      continue;
    }
    if ((dependencyName === BUILD_TARGET_NAME)
      || dependencyName.startsWith(`${BUILD_TARGET_NAME}${TARGET_NAME_QUALIFIER}`,)) {
      return true;
    }
    if (targetRunsBuild({
      blocks,
      packageName,
      targetName: dependencyName,
      seen,
    },)) {
      return true;
    }
  }
  return false;
}

/**
 Says whether one package check needs its package's build inserted before it: its `BUILD` file declares a `build` target
 and the check's own Pants target does not already depend on it.

 @param what - the settings' check text

 @param packageName - the package path

 @param checkoutFolder - the worktree the checks run in

 @returns whether a build target is declared and the check target does not run it

 @example
 ```ts
 const needed = await pantsPackageNeedsBuild({ what: 'logger/core:test:unit', packageName: 'logger/core', checkoutFolder: '/repo', });
 ```
 */
async function pantsPackageNeedsBuild({
  what,
  packageName,
  checkoutFolder,
}: {
  readonly what: string;
  readonly packageName: string;
  readonly checkoutFolder: string;
},): Promise<boolean> {
  /**
   The package's `BUILD` file, when it could be read.
   */
  const build = await manifestOrEmpty(join(
    checkoutFolder,
    'package',
    packageName,
    'BUILD',
  ),);
  if (build.text === undefined) {
    return false;
  }
  /**
   Every top-level target block of the package.
   */
  const blocks = targetBlocksOf(build.text,);
  if (!blocks.has(BUILD_TARGET_NAME,)) {
    return false;
  }
  /**
   The task part of the check, before any forwarded words.
   */
  const taskPart = (what.split(' -- ',)[0] ?? what).trim();
  /**
   The task name without its package prefix.
   */
  const taskName = taskPart.startsWith(`${packageName}${COLON}`,)
    ? taskPart.slice(packageName.length + COLON.length,)
    : taskPart;
  /**
   The Pants target name with each task-name colon written as a dot.
   */
  const targetName = taskName.split(COLON,)
    .join(TARGET_NAME_QUALIFIER,);
  return !targetRunsBuild({
    blocks,
    packageName,
    targetName,
    seen: new Set(),
  },);
}

/**
 Adds the build a package's first check needs, and the root `check:files` task, in the order the scratch script built them.

 A package check reads what its package built, and a merge does not rebuild it; so a package whose Pants `BUILD` file declares a
 `build` target gets its build before its first check unless the settings already name a build or native task, or its check target
 already depends on it.

 @param checks - the settings' check texts and the main checkout the packages lie in
 
 @param checkoutFolder - one of the fields the request names.

 @returns the checks to run, in order

 @example
 ```ts
 const checks = await expandedChecksOf({ checks: ['pkg:test:unit',], checkoutFolder: '/repo', },);
 ```
 */
export async function expandedChecksOf({
  checks,
  checkoutFolder,
}: {
  readonly checks: readonly string[];
  readonly checkoutFolder: string;
},): Promise<readonly string[]> {
  /**
   The tasks to run, built in check order.
   */
  const first: string[] = [];
  /**
   The package names whose first check was already seen.
   */
  const seen = new Set<string>();
  /* oxlint-disable eslint/no-await-in-loop -- the checks are read in the settings' order so a build is inserted before its
     package's first check, and reading one package's manifest waits only on that small file. See doc/lint/sequential-awaits.md. */
  for (const what of checks) {
    /**
     The package name a check starts with, before its first colon.
     */
    const packageName = what.split(':',)[0] ?? '';
    if (!seen.has(packageName,)) {
      /**
       Whether this package has a BUILD file and its check target does not already build it.
       */
      const needsBuild = (packageName !== '')
        && (!what.startsWith('//',))
        && (!settingsNameBuildOrNative({
          packageName,
          checks,
        },))
        && (await pantsPackageNeedsBuild({
          what,
          packageName,
          checkoutFolder,
        },));
      if (needsBuild) {
        first.push(`${packageName}:build`,);
      }
    }
    seen.add(packageName,);
    first.push(what,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (!first.includes('//:check:files',)) {
    first.push('//:check:files',);
  }
  return first;
}
