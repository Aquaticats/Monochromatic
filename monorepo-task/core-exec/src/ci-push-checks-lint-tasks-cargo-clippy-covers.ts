/**
 Which cargo lint tasks of a crate its own Clippy does not cover, and which extra manifests their runs must fetch first.

 `cargo check` compiles what host Clippy compiles when both ask for the same features, so a check that asks for another
 feature set is not covered. The sidecar compile check compiles every direct sibling crate, which the Clippy of each
 sibling does, so it is covered when every sibling has a Clippy run.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import { posix, } from 'node:path';

import type { BuildTarget, } from './ci-push-checks-build-targets.ts';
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

//region Cargo feature requests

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
  /**
   Whether the check asks for no named features.
   */
  const asksNoFeatures = check.features
    .size
    === 0;
  if (asksNoFeatures) {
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
   Whether the check asks for no named features.
   */
  const asksNoFeatures = check.features
    .size
    === 0;
  /**
   Whether it asks for no features and keeps defaults.
   */
  const plain = (!check.allFeatures)
    && (!check.noDefaultFeatures)
    && asksNoFeatures;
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

//endregion Cargo feature requests

//region Sidecar compile check and extra Cargo tasks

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
      return isLintTaskName(name,);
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
 Whether a target name is a lint task's name.

 @param name - the target name

 @returns whether it is a lint task

 @example
 ```ts
 isLintTaskName('lint.fuzzing'); // true
 ```
 */
function isLintTaskName(name: string,): boolean {
  return isLintOrInspectTaskName(name,)
    && ((name.split('.',)[0] ?? '') === LINT_FAMILY);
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
      .replaceAll(
      ':',
      '.',
      );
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

//endregion Sidecar compile check and extra Cargo tasks
