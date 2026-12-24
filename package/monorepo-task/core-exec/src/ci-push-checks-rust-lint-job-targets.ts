/**
 Which lint targets one crate declares, read from its `BUILD` file: the Clippy targets and the rustfmt check the Rust
 lint job runs, and the compiler targets the Clippy commands name.

 A crate is found by its own targets, so a crate added later is linted without anyone naming it. Its Clippy target is
 `lint.clippy`, or `lint.types` where that is the target that runs Clippy, plus `lint.clippy.windows` where a crate
 lints its Windows code apart. Its format check is `format.rust.check`.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  listOf,
  targetLinesOf,
  targetNameLineOf,
} from './pants-build-target-reading.ts';

//region Constants

/**
 The runnable of a target that runs cargo.
 */
const CARGO_RUNNABLE = '    runnable="//:cargo",';

/**
 The line prefix of a target's arguments.
 */
const ARGS_PREFIX = '    args=[';

/**
 The line prefix of a target's execution dependencies.
 */
const DEPENDENCIES_PREFIX = '    execution_dependencies=[';

/**
 The Clippy target a crate declares.
 */
const CLIPPY_TARGET = 'lint.clippy';

/**
 The target that runs Clippy where a crate has no `lint.clippy`.
 */
const TYPES_TARGET = 'lint.types';

/**
 The Clippy target of a crate's Windows code.
 */
const WINDOWS_CLIPPY_TARGET = 'lint.clippy.windows';

/**
 The rustfmt check of a crate.
 */
const FORMAT_CHECK_TARGET = 'format.rust.check';

/**
 The argument after which a Cargo command names the compiler target it builds for.
 */
const TARGET_FLAG = '--target';

//endregion Constants

//region Reading a target and the steps it runs first

/**
 The lines of one named target, or no lines when the file declares no such target.

 @param lines - the `BUILD` file's lines

 @param name - the target name

 @returns the target's lines after its name

 @example
 ```ts
 linesOfTarget({ lines, name: 'lint.clippy' });
 ```
 */
function linesOfTarget({
  lines,
  name,
}: {
  readonly lines: readonly string[];
  readonly name: string;
},): readonly string[] {
  /**
   Where the target names itself.
   */
  const nameAt = lines.indexOf(targetNameLineOf({ name, },),);
  return nameAt === (-1)
    ? []
    : targetLinesOf({
      lines,
      nameAt,
    },);
}

/**
 The argument lists of the cargo commands one target runs, its own and those of the targets of the same file it runs
 first.

 @param lines - the `BUILD` file's lines

 @param name - the target name

 @returns each cargo command's arguments

 @example
 ```ts
 cargoCommandsOf({ lines, name: 'lint.types' }); // [['check'], ['clippy', '--all-targets']]
 ```
 */
function cargoCommandsOf({
  lines,
  name,
}: {
  readonly lines: readonly string[];
  readonly name: string;
},): readonly (readonly string[])[] {
  /**
   The commands found so far.
   */
  const commands: (readonly string[])[] = [];
  /**
   The targets already read, so a shared step is read once.
   */
  const seen = new Set<string>();
  /**
   The targets still to read.
   */
  const stack = [name,];
  while (stack.length > 0) {
    /**
     The target read now.
     */
    const current = stack.pop() ?? '';
    if (seen.has(current,)) continue;
    seen.add(current,);
    /**
     Its lines.
     */
    const target = linesOfTarget({
      lines,
      name: current,
    },);
    if (target.includes(CARGO_RUNNABLE,)) commands.push(listOf({
      lines: target,
      prefix: ARGS_PREFIX,
    },),);
    for (const dependency of listOf({
      lines: target,
      prefix: DEPENDENCIES_PREFIX,
    },)) {
      if (dependency.startsWith(':',)) stack.push(dependency.slice(1,),);
    }
  }
  return commands;
}

/**
 Whether one cargo command runs Clippy.

 @param command - the command's arguments

 @returns whether its subcommand is `clippy`

 @example
 ```ts
 isClippyCommand(['clippy', '--all-targets']); // true
 ```
 */
function isClippyCommand(command: readonly string[],): boolean {
  return command[0] === 'clippy';
}

/**
 The compiler targets one cargo command names after `--target`.

 @param command - the command's arguments

 @returns the named targets

 @example
 ```ts
 namedCompilerTargetsOf(['clippy', '--target', 'x86_64-pc-windows-gnu']); // ['x86_64-pc-windows-gnu']
 ```
 */
function namedCompilerTargetsOf(command: readonly string[],): readonly string[] {
  return command.filter(function followsTheFlag(
    _word: string,
    at: number,
  ): boolean {
    return command[at - 1] === TARGET_FLAG;
  },);
}

//endregion Reading a target and the steps it runs first

//region A crate's lint targets

/**
 Whether a `BUILD` file declares one target.

 @param lines - the file's lines

 @param name - the target name

 @returns whether a target names itself so

 @example
 ```ts
 declaresTarget({ lines: ['    name="lint.clippy",'], name: 'lint.clippy' }); // true
 ```
 */
function declaresTarget({
  lines,
  name,
}: {
  readonly lines: readonly string[];
  readonly name: string;
},): boolean {
  return lines.includes(targetNameLineOf({ name, },),);
}

/**
 The targets that run a crate's Clippy: `lint.clippy`, else a `lint.types` that runs it, and the Windows one beside
 either.

 @param lines - the `BUILD` file's lines

 @returns the target names

 @example
 ```ts
 clippyTargetsOf({ lines: ['    name="lint.clippy",'] }); // ['lint.clippy']
 ```
 */
function clippyTargetsOf({ lines, }: { readonly lines: readonly string[]; },): readonly string[] {
  /**
   The targets found, the host's first.
   */
  const targets: string[] = [];
  if (declaresTarget({
    lines,
    name: CLIPPY_TARGET,
  },)) targets.push(CLIPPY_TARGET,);
  else {
    /**
     The cargo commands `lint.types` runs.
     */
    const typesCommands = cargoCommandsOf({
      lines,
      name: TYPES_TARGET,
    },);
    if (typesCommands.some(isClippyCommand,)) targets.push(TYPES_TARGET,);
  }
  if (declaresTarget({
    lines,
    name: WINDOWS_CLIPPY_TARGET,
  },)) targets.push(WINDOWS_CLIPPY_TARGET,);
  return targets;
}

/**
 The lint targets of one crate.
 */
export type CrateLintTargets = {
  /**
   The Clippy tasks, as `//package/a/b:lint:clippy`; none when the crate declares no target that runs Clippy.
   */
  readonly clippyTasks: readonly string[];
  /**
   The rustfmt check's task, or an empty string when the crate declares none.
   */
  readonly formatTask: string;
  /**
   The compiler targets the Clippy commands name, which the toolchain must hold.
   */
  readonly compilerTargets: readonly string[];
};

/**
 The task reference of one target of a crate.

 @param folder - the crate folder

 @param name - the target name, dots between its words

 @returns the task reference

 @example
 ```ts
 taskOfTarget({ folder: 'package/a/b', name: 'lint.clippy' }); // '//package/a/b:lint:clippy'
 ```
 */
function taskOfTarget({
  folder,
  name,
}: {
  readonly folder: string;
  readonly name: string;
},): string {
  return `//${folder}:${name.replaceAll(
    '.',
    ':',
  )}`;
}

/**
 The lint targets one crate's `BUILD` file declares.

 @param folder - the crate folder

 @param buildText - the text of its `BUILD` file, or an empty string when it has none

 @returns its Clippy tasks, its format check and the compiler targets they need

 @example
 ```ts
 crateLintTargetsOf({ folder: 'package/a/b', buildText });
 ```
 */
export function crateLintTargetsOf({
  folder,
  buildText,
}: {
  readonly folder: string;
  readonly buildText: string;
},): CrateLintTargets {
  /**
   The file's lines.
   */
  const lines = buildText.split('\n',);
  /**
   Every Clippy target of the crate.
   */
  const clippyTargets = clippyTargetsOf({ lines, },);
  return {
    clippyTasks: clippyTargets.map(function taskOfName(name: string,): string {
      return taskOfTarget({
        folder,
        name,
      },);
    },),
    formatTask: declaresTarget({
      lines,
      name: FORMAT_CHECK_TARGET,
    },)
      ? taskOfTarget({
        folder,
        name: FORMAT_CHECK_TARGET,
      },)
      : '',
    compilerTargets: [
      ...new Set(clippyTargets.flatMap(function targetsOfName(name: string,): readonly string[] {
        return cargoCommandsOf({
          lines,
          name,
        },)
          .flatMap(namedCompilerTargetsOf,);
      },),),
    ],
  };
}

//endregion A crate's lint targets
