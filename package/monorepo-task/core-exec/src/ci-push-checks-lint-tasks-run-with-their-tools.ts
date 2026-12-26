/**
 How lint tasks whose targets all run one repository tool are chosen for the job that holds that tool, and which cargo
 lint tasks of a crate are not covered by its Clippy.

 A task is chosen by what its own bodies run, never by a list of task names. A package's lint task is chosen for the
 package tests job when every body runs one of the tools that package's runner needs. A crate's task is chosen for the
 Rust lint job when every body runs the SLINT viewer, runs Cargo over a feature set its host Clippy does not compile,
 or runs the sidecar lock check.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import type { BuildTarget, } from './ci-push-checks-build-targets.ts';
import { givenByBlock, } from './package-test-kinds-tasks.ts';
import {
  bodiesOf,
  isLintOrInspectTaskName,
} from './ci-push-checks-test-tasks.ts';

//region Constants

/**
 The runnable of a target that runs Cargo.
 */
const CARGO_RUNNABLE = '//:cargo';

/**
 The repository tool that checks Slint files.
 */
export const SLINT_VIEWER_TOOL = 'slint-viewer';

/**
 The first word of the names of lint tasks.
 */
const LINT_FAMILY = 'lint';

/**
 The Cargo subcommand whose work Clippy covers only for the features it compiles.
 */
const CHECK_COMMAND = 'check';

/**
 The Cargo subcommand that runs a binary.
 */
const RUN_COMMAND = 'run';

/**
 The binary of the sidecar compile check, whose work the Clippy of every sidecar covers.
 */
const SIDECAR_COMPILES_BIN = 'check_sidecar_builds';

/**
 The argument that names a Cargo manifest.
 */
const MANIFEST_PATH_FLAG = '--manifest-path';

/**
 The argument that names a binary Cargo runs.
 */
const BIN_FLAG = '--bin';

/**
 The argument that asks Cargo for all features.
 */
const ALL_FEATURES_FLAG = '--all-features';

/**
 The argument that turns off a crate's default features.
 */
const NO_DEFAULT_FEATURES_FLAG = '--no-default-features';

/**
 The argument before a Cargo command's feature list.
 */
const FEATURES_FLAG = '--features';

/**
 The argument before the compiler target of a Cargo command.
 */
const TARGET_FLAG = '--target';

//endregion Constants

//region Reading what a body runs

/**
 The words one body runs, read from its argument vector and inline scripts.

 @param body - the target that does the work

 @returns its word groups and scripts

 @example
 ```ts
 wordsOfBody({ body });
 ```
 */
function wordsOfBody(body: BuildTarget,): {
  readonly groups: readonly (readonly string[])[];
  readonly scripts: readonly string[];
} {
  return givenByBlock({ block: body.text, },);
}

/**
 The last segment of one path word.

 @param word - a word of a command

 @returns its last segment

 @example
 ```ts
 programNameOf('/usr/bin/tofu'); // 'tofu'
 ```
 */
function programNameOf(word: string,): string {
  return word.slice(Math.max(
    0,
    word.lastIndexOf('/',) + 1,
  ),);
}

/**
 Whether one body runs a program directly or in an inline script.

 @param body - the target that does the work

 @param program - the program's name

 @returns whether it runs it

 @example
 ```ts
 bodyRunsProgram({ body, program: 'slint-viewer' });
 ```
 */
function bodyRunsProgram({
  body,
  program,
}: {
  readonly body: BuildTarget;
  readonly program: string;
},): boolean {
  if (body.runnable === `//:${program}`) return true;
  /**
   What the body is given.
   */
  const given = wordsOfBody(body,);
  return given.groups
    .some(function groupRuns(group: readonly string[],): boolean {
      return (group.length > 0)
        && (programNameOf(group[0] ?? '',) === program);
    },)
    || given.scripts
      .some(function scriptRuns(script: string,): boolean {
        return script.includes(`'${program}'`,)
          || script.includes(`"${program}"`,);
      },);
}

/**
 Whether one task's own work runs a program in every body.

 @param targets - the targets of a `BUILD` file

 @param name - the target name

 @param program - the program's name

 @returns whether every body runs it

 @example
 ```ts
 taskRunsProgram({ targets, name: 'lint.slint', program: 'slint-viewer' });
 ```
 */
function taskRunsProgram({
  targets,
  name,
  program,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
  readonly program: string;
},): boolean {
  /**
   What does the task's own work.
   */
  const bodies = bodiesOf({
    targets,
    name,
  },);
  return (bodies.length > 0)
    && bodies.every(function runs(body: BuildTarget,): boolean {
      return bodyRunsProgram({
        body,
        program,
      },);
    },);
}

//endregion Reading what a body runs

//region Choosing lint tasks for jobs with their tools

/**
 The names of the lint tasks one `BUILD` file declares whose every body runs one program.

 @param targets - the targets of the file

 @param program - the program's name

 @returns each lint task name, ordered

 @example
 ```ts
 lintTaskNamesRunningProgram({ targets, program: 'slint-viewer' });
 ```
 */
export function lintTaskNamesRunningProgram({
  targets,
  program,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly program: string;
},): readonly string[] {
  return [...targets.keys(),]
    .filter(function isLintName(name: string,): boolean {
      return isLintOrInspectTaskName(name,)
        && ((name.split('.',)[0] ?? '') === LINT_FAMILY);
    },)
    .filter(function runsProgram(name: string,): boolean {
      return taskRunsProgram({
        targets,
        name,
        program,
      },);
    },)
    .toSorted();
}

/**
 The names of the lint tasks one `BUILD` file declares whose every body runs one of the given repository tools.

 @param targets - the targets of the file

 @param tools - the repository tool names

 @returns each lint task name, ordered

 @example
 ```ts
 lintTaskNamesRunningTools({ targets, tools: ['tofu'] }); // ['lint.tofu']
 ```
 */
export function lintTaskNamesRunningTools({
  targets,
  tools,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly tools: readonly string[];
},): readonly string[] {
  return [...targets.keys(),]
    .filter(function isLintName(name: string,): boolean {
      return isLintOrInspectTaskName(name,)
        && ((name.split('.',)[0] ?? '') === LINT_FAMILY);
    },)
    .filter(function runsOneTool(name: string,): boolean {
      return tools.some(function runsTool(tool: string,): boolean {
        return taskRunsProgram({
          targets,
          name,
          program: tool,
        },);
      },);
    },)
    .toSorted();
}

//endregion Choosing lint tasks for jobs with their tools

//region Cargo lint tasks Clippy does not cover

/**
 A Cargo command's feature request.
 */
type FeatureRequest = {
  /**
   Whether all features were asked for.
   */
  readonly allFeatures: boolean;
  /**
   Whether default features were turned off.
   */
  readonly noDefaultFeatures: boolean;
  /**
   The feature names asked for.
   */
  readonly features: ReadonlySet<string>;
};

/**
 The feature request one Cargo argument list states.

 @param args - the Cargo arguments

 @returns its feature request

 @example
 ```ts
 featureRequestOf(['check', '--features', 'fuzzing']).features.has('fuzzing'); // true
 ```
 */
function featureRequestOf(args: readonly string[],): FeatureRequest {
  /**
   The feature names asked for.
   */
  const features = new Set<string>();
  /**
   Whether all features were asked for and whether default features were turned off.
   */
  const state = {
    allFeatures: false,
    noDefaultFeatures: false,
  };
  for (const [at, arg,] of args.entries()) {
    if (arg === ALL_FEATURES_FLAG) state.allFeatures = true;
    if (arg === NO_DEFAULT_FEATURES_FLAG) state.noDefaultFeatures = true;
    /**
     The feature list this argument carries.
     */
    const value = arg === FEATURES_FLAG
      ? (args[at + 1] ?? '')
      : (arg.startsWith(`${FEATURES_FLAG}=`,)
        ? arg.slice(FEATURES_FLAG.length + 1,)
        : '');
    for (const part of value.split(' ',)) {
      for (const name of part.split(',',)) {
        if (name !== '') features.add(name,);
      }
    }
  }
  return {
    allFeatures: state.allFeatures,
    noDefaultFeatures: state.noDefaultFeatures,
    features,
  };
}

/**
 Whether a host Clippy command compiles every feature one `cargo check` asks for.

 @param check - what the check asks for

 @param clippy - what Clippy asks for

 @returns whether Clippy covers the check's feature set

 @example
 ```ts
 clippyCoversFeatures({ check: featureRequestOf(['check']), clippy: featureRequestOf(['clippy']) }); // true
 ```
 */
function clippyCoversFeatures({
  check,
  clippy,
}: {
  readonly check: FeatureRequest;
  readonly clippy: FeatureRequest;
},): boolean {
  if (check.allFeatures) return clippy.allFeatures;
  if ((check.features
    .size)
    === 0) {
    if (!check.noDefaultFeatures) return true;
    return clippy.noDefaultFeatures || clippy.allFeatures;
  }
  if (clippy.allFeatures) return true;
  if ((check.noDefaultFeatures) && (!clippy.noDefaultFeatures)) return false;
  return [...check.features,]
    .every(function isIncluded(name: string,): boolean {
      return clippy.features
        .has(name,);
    },);
}

/**
 Whether Clippy of the same crate covers a `cargo check` command.

 @param checkArgs - the check's Cargo arguments

 @param clippyCommands - every Clippy command the crate's Clippy targets run

 @returns whether a host Clippy command covers its feature set

 @example
 ```ts
 cargoCheckCoveredByClippy({ checkArgs: ['check'], clippyCommands: [['clippy', '--all-targets']] }); // true
 ```
 */
export function cargoCheckCoveredByClippy({
  checkArgs,
  clippyCommands,
}: {
  readonly checkArgs: readonly string[];
  readonly clippyCommands: readonly (readonly string[])[];
},): boolean {
  /**
   What the check asks for.
   */
  const check = featureRequestOf(checkArgs,);
  /**
   Whether it asks for no features and keeps defaults.
   */
  const plain = (!check.allFeatures)
    && (!check.noDefaultFeatures)
    && ((check.features
      .size)
    === 0);
  if (plain) return true;
  return clippyCommands
    .filter(function isHostCommand(command: readonly string[],): boolean {
      return !command.includes(TARGET_FLAG,);
    },)
    .some(function covers(command: readonly string[],): boolean {
      return clippyCoversFeatures({
        check,
        clippy: featureRequestOf(command,),
      },);
    },);
}

/**
 Whether one body is the sidecar compile check, which Clippy of every sidecar covers.

 @param body - the target that does the work

 @returns whether it is that check

 @example
 ```ts
 isSidecarBuildsCheckBody({ body });
 ```
 */
export function isSidecarBuildsCheckBody(body: BuildTarget,): boolean {
  if (body.runnable !== CARGO_RUNNABLE) return false;
  if (body.args[0] !== RUN_COMMAND) return false;
  /**
   Where the binary flag stands.
   */
  const at = body.args
    .indexOf(BIN_FLAG,);
  return (at !== (-1)) && (body.args[at + 1] === SIDECAR_COMPILES_BIN);
}

/**
 Whether the sidecar compile check's work is covered by the Clippy of every direct sibling crate.

 @param body - the target that does the work

 @param folder - the subject crate folder

 @param cargoFolders - every folder that holds a Cargo manifest

 @param hasClippyRun - whether a job runs Clippy of a folder's crate

 @returns whether every sidecar has a Clippy run

 @example
 ```ts
 sidecarCompilesCovered({ body, folder: 'package/a/cli', cargoFolders, hasClippyRun });
 ```
 */
export function sidecarCompilesCovered({
  body,
  folder,
  cargoFolders,
  hasClippyRun,
}: {
  readonly body: BuildTarget;
  readonly folder: string;
  readonly cargoFolders: ReadonlySet<string>;
  readonly hasClippyRun: (folder: string,) => boolean;
},): boolean {
  if (!isSidecarBuildsCheckBody(body,)) return false;
  /**
   The direct sibling crate folders.
   */
  const siblings = sidecarSiblingFoldersOf({
    folder,
    cargoFolders,
  },);
  return (siblings.length > 0)
    && siblings.every(hasClippyRun,);
}

/**
 The direct sibling crate folders beside one package.

 @param folder - the package folder

 @param cargoFolders - every folder that holds a Cargo manifest

 @returns each sibling folder, ordered

 @example
 ```ts
 sidecarSiblingFoldersOf({ folder: 'package/a/cli', cargoFolders }); // ['package/a/cli.fuzz']
 ```
 */
export function sidecarSiblingFoldersOf({
  folder,
  cargoFolders,
}: {
  readonly folder: string;
  readonly cargoFolders: ReadonlySet<string>;
},): readonly string[] {
  return [...cargoFolders,]
    .filter(function isDirectSibling(candidate: string,): boolean {
      if (!candidate.startsWith(`${folder}.`,)) return false;
      return !candidate.slice(folder.length + 1,)
        .includes('/',);
    },)
    .toSorted();
}

/**
 The names of the cargo lint tasks one crate declares that its own Clippy does not cover, but the Rust lint job can run.

 @param targets - the targets of the crate's `BUILD` file

 @param clippyCommands - every Clippy command the crate's Clippy targets run

 @returns each Cargo lint task name, ordered

 @example
 ```ts
 extraCargoLintTaskNamesOf({ targets, clippyCommands: [['clippy']] }); // ['lint.fuzzing']
 ```
 */
export function extraCargoLintTaskNamesOf({
  targets,
  clippyCommands,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly clippyCommands: readonly (readonly string[])[];
},): readonly string[] {
  return [...targets.keys(),]
    .filter(function isLintName(name: string,): boolean {
      return isLintOrInspectTaskName(name,)
        && ((name.split('.',)[0] ?? '') === LINT_FAMILY);
    },)
    .filter(function isExtraCargoTask(name: string,): boolean {
      /**
       What does the task's own work.
       */
      const bodies = bodiesOf({
        targets,
        name,
      },);
      if (bodies.length === 0) return false;
      return bodies.every(function isCargoBody(body: BuildTarget,): boolean {
        if (body.runnable !== CARGO_RUNNABLE) return false;
        if (body.args[0] === CHECK_COMMAND) {
          return !cargoCheckCoveredByClippy({
            checkArgs: body.args,
            clippyCommands,
          },);
        }
        if (body.args[0] === RUN_COMMAND) return !isSidecarBuildsCheckBody(body,);
        return false;
      },);
    },)
    .toSorted();
}

/**
 The extra manifest folders whose locked dependencies must be fetched before one crate's extra lint tasks run.

 @param folder - the crate folder

 @param targets - the targets of its `BUILD` file

 @param taskReferences - the extra tasks, as task references

 @returns each other manifest folder, ordered

 @example
 ```ts
 extraLintManifestFoldersOf({ folder: 'package/a/cli', targets, taskReferences: [] });
 ```
 */
export function extraLintManifestFoldersOf({
  folder,
  targets,
  taskReferences,
}: {
  readonly folder: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly taskReferences: readonly string[];
},): readonly string[] {
  /**
   The manifest folders found.
   */
  const folders = new Set<string>();
  /**
   The prefix every task reference of this crate starts with.
   */
  const prefix = `//${folder}:`;
  for (const reference of taskReferences) {
    if (!reference.startsWith(prefix,)) continue;
    /**
     The target name the reference names.
     */
    const name = reference
      .slice(
        prefix.length,
      )
      .replaceAll(':', '.',);
    /**
     The target of that name.
     */
    const target = targets.get(name,);
    if (target === undefined) continue;
    for (const body of bodiesOf({
      targets,
      name,
    },)) {
      /**
       Where the manifest flag stands.
       */
      const at = body.args
        .indexOf(MANIFEST_PATH_FLAG,);
      if (at === (-1)) continue;
      /**
       The manifest path the arguments name.
       */
      const manifest = body.args[at + 1];
      if (manifest === undefined) continue;
      /**
       The manifest path from the repository root.
       */
      const resolved = posix.normalize(posix.join(
        folder,
        manifest,
      ),);
      /**
       The folder that holds the manifest.
       */
      const manifestFolder = posix.dirname(resolved,);
      if (manifestFolder !== folder) folders.add(manifestFolder,);
    }
  }
  return [...folders,].toSorted();
}

//endregion Cargo lint tasks Clippy does not cover
