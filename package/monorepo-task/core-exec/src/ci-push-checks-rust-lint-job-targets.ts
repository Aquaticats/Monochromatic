/**
 Which lint targets one crate declares, read from its `BUILD` file: the Clippy targets and the rustfmt check the Rust
 lint job runs, and the compiler targets the Clippy commands name.

 A crate is found by its own targets, so a crate added later is linted without anyone naming it. Its Clippy target is
 `lint.clippy`, or `lint.types` where that is the target that runs Clippy, plus `lint.clippy.windows` where a crate
 lints its Windows code apart. Its format check is `format.rust.check`.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import { extraCargoLintTaskNamesOf, } from './ci-push-checks-lint-tasks-cargo-clippy-covers.ts';
import {
  SLINT_VIEWER_TOOL,
  lintTaskNamesRunningProgram,
} from './ci-push-checks-lint-tasks-run-with-their-tools.ts';

//region Constants

/**
 The runnable of a target that runs cargo.
 */
const CARGO_RUNNABLE = '//:cargo';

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

//region Reading a crate's task file

/**
 Whether a failed read found no file.

 @param error - what the read threw

 @returns whether the file is absent

 @example
 ```ts
 isMissingFile({ code: 'ENOENT' }); // true
 ```
 */
function isMissingFile(error: unknown,): boolean {
  return ((typeof error) === 'object')
    && (error !== null)
    && ('code' in error)
    && (error.code === 'ENOENT');
}

/**
 One crate's `BUILD` file, or an empty string when the folder holds none.

 @param folder - the crate folder

 @param cwd - the checkout root

 @returns the file's text

 @example
 ```ts
 await crateBuildText({ folder: 'package/a/b', cwd: process.cwd() });
 ```
 */
export async function crateBuildText({
  folder,
  cwd,
}: {
  readonly folder: string;
  readonly cwd: string;
},): Promise<string> {
  try {
    return await readFile(
      join(
        cwd,
        folder,
        'BUILD',
      ),
      'utf8',
    );
  }
  catch (error) {
    // A crate with no BUILD file declares no target, which the run reports as its problem.
    if (isMissingFile(error,)) return '';
    throw error;
  }
}

//endregion Reading a crate's task file

//region Reading a target and the steps it runs first

/**
 The argument lists of the cargo commands one target runs, its own and those of the targets of the same file it runs
 first.

 @param targets - the targets of the `BUILD` file

 @param name - the target name

 @returns each cargo command's arguments

 @example
 ```ts
 cargoCommandsOf({ targets, name: 'lint.types' }); // [['check'], ['clippy', '--all-targets']]
 ```
 */
function cargoCommandsOf({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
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
     The name read now.
     */
    const current = stack.pop() ?? '';
    if (seen.has(current,)) continue;
    seen.add(current,);
    /**
     The target of that name, when the file declares one.
     */
    const target = targets.get(current,);
    if (target === undefined) continue;
    if (target.runnable === CARGO_RUNNABLE) commands.push(target.args,);
    for (const dependency of target.dependencies) {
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

/**
 The targets that run a crate's Clippy: `lint.clippy`, else a `lint.types` that runs it, and the Windows one beside
 either.

 @param targets - the targets of the `BUILD` file

 @returns the target names

 @example
 ```ts
 clippyTargetsOf({ targets: targetsIn('adhoc_tool(\n    name="lint.clippy",\n)\n') }); // ['lint.clippy']
 ```
 */
function clippyTargetsOf({ targets, }: { readonly targets: ReadonlyMap<string, BuildTarget>; },): readonly string[] {
  /**
   The targets found, the host's first.
   */
  const names: string[] = [];
  if (targets.has(CLIPPY_TARGET,)) names.push(CLIPPY_TARGET,);
  else {
    /**
     The cargo commands `lint.types` runs.
     */
    const typesCommands = cargoCommandsOf({
      targets,
      name: TYPES_TARGET,
    },);
    if (typesCommands.some(isClippyCommand,)) names.push(TYPES_TARGET,);
  }
  if (targets.has(WINDOWS_CLIPPY_TARGET,)) names.push(WINDOWS_CLIPPY_TARGET,);
  return names;
}

//endregion Reading a target and the steps it runs first

//region A crate's lint targets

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
  /**
   The cargo arguments of the Clippy commands, which a run for another system is made from.
   */
  readonly clippyCommands: readonly (readonly string[])[];
  /**
   The lint tasks beside Clippy and rustfmt that no other job runs, chosen by what their targets run.
   */
  readonly extraLintTasks: readonly string[];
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
   The targets the file declares.
   */
  const targets = targetsIn(buildText,);
  /**
   Every Clippy target of the crate.
   */
  const clippyTargets = clippyTargetsOf({ targets, },);
  /**
   The Clippy commands those targets run.
   */
  const clippyCommands = clippyTargets.flatMap(function commandsOfName(name: string,): readonly (readonly string[])[] {
    return cargoCommandsOf({
      targets,
      name,
    },)
      .filter(isClippyCommand,);
  },);
  /**
   The extra lint tasks of the crate, as target names.
   */
  const extraNames = [
    ...lintTaskNamesRunningProgram({
      targets,
      program: SLINT_VIEWER_TOOL,
    },),
    ...extraCargoLintTaskNamesOf({
      targets,
      clippyCommands,
    },),
  ];
  return {
    clippyCommands,
    clippyTasks: clippyTargets.map(function taskOfName(name: string,): string {
      return taskOfTarget({
        folder,
        name,
      },);
    },),
    extraLintTasks: [...new Set(extraNames,),]
      .toSorted()
      .map(function taskOfName(name: string,): string {
        return taskOfTarget({
          folder,
          name,
        },);
      },),
    formatTask: targets.has(FORMAT_CHECK_TARGET,)
      ? taskOfTarget({
        folder,
        name: FORMAT_CHECK_TARGET,
      },)
      : '',
    compilerTargets: [...new Set(clippyCommands.flatMap(namedCompilerTargetsOf,),),],
  };
}

//endregion A crate's lint targets
