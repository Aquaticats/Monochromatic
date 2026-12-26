/**
 Which lint tasks of a crate no job has to run by name, because Clippy of the same crate does all they do.

 `cargo check` compiles what `cargo clippy` compiles before it looks at it, so a crate's `lint.types` finds nothing its
 `lint.clippy` does not find. A task that only starts tasks a job runs is covered as well.

 Imports only `node:` modules and sibling files that do, because the jobs run it with the runner's own Node.

 @module
 */

import {
  addressOf,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import {
  cargoCheckCoveredByClippy,
  sidecarCompilesCovered,
} from './ci-push-checks-lint-tasks-run-with-their-tools.ts';
import { bodiesOf, } from './ci-push-checks-test-tasks.ts';

//region Constants

/**
 The runnable that starts Cargo.
 */
const CARGO_RUNNABLE = '//:cargo';

/**
 The commands of Cargo whose work Clippy does.
 */
const COMMANDS_CLIPPY_COVERS: ReadonlySet<string> = new Set([
  'check',
  'clippy',
]);

/**
 The first word of the names of lint tasks.
 */
const LINT_FAMILY = 'lint';

//endregion Constants

//region The covered tasks

/**
 Whether one body of a lint task does nothing a job does not do already.

 @param body - the target that does the work

 @param folder - the crate's folder

 @param isRun - whether a job runs an address, or an earlier look found it covered

 @returns whether it is covered

 @example
 ```ts
 isCoveredBody({ body, folder: 'package/a/core-rust', isRun: () => false });
 ```
 */
function isCoveredBody({
  body,
  folder,
  isRun,
  clippyCommands,
  cargoFolders,
  hasClippyRun,
}: {
  readonly body: BuildTarget;
  readonly folder: string;
  readonly isRun: (address: string,) => boolean;
  readonly clippyCommands: readonly (readonly string[])[];
  readonly cargoFolders: ReadonlySet<string>;
  readonly hasClippyRun: (folder: string,) => boolean;
},): boolean {
  if (body.runnable === CARGO_RUNNABLE) {
    if (body.args[0] === 'check') {
      return cargoCheckCoveredByClippy({
        checkArgs: body.args,
        clippyCommands,
      },);
    }
    if (sidecarCompilesCovered({
      body,
      folder,
      cargoFolders,
      hasClippyRun,
    },)) return true;
    return COMMANDS_CLIPPY_COVERS.has(body.args[0] ?? '',);
  }
  /**
   The tasks the body starts.
   */
  const { invokes, } = body;
  if (invokes.length === 0) return false;
  return invokes.every(function isRunAlready(address: string,): boolean {
    /**
     The started task as a folder and a name.
     */
    const started = addressOf({
      from: folder,
      address,
    },);
    return isRun(`//${started.folder}:${started.name}`,);
  },);
}

/**
 The lint tasks of the crates whose Clippy a job runs that Clippy covers.

 @param crates - the folder of each crate whose Clippy a job runs

 @param targetsOf - the targets of one folder's `BUILD` file

 @param run - every address the jobs run

 @returns each covered task's address

 @example
 ```ts
 lintTasksClippyCovers({ crates: ['package/a/core-rust'], targetsOf, run });
 ```
 */
export function lintTasksClippyCovers({
  crates,
  targetsOf,
  run,
  cargoFolders = new Set<string>(),
}: {
  readonly crates: readonly string[];
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
  readonly run: ReadonlySet<string>;
  readonly cargoFolders?: ReadonlySet<string>;
},): ReadonlySet<string> {
  /**
   The covered addresses found so far.
   */
  const covered = new Set<string>();
  /**
   Whether a job runs an address or it is covered.

   @param address - the address

   @returns whether it is

   @example
   ```ts
   isRun('//package/a/core-rust:lint.clippy');
   ```
   */
  function isRun(address: string,): boolean {
    return run.has(address,) || covered.has(address,);
  }
  /**
   Whether a job runs a Clippy target of a crate, read from the crate's targets.

   @param folder - the crate folder

   @returns whether a Clippy target of it is in the run set

   @example
   ```ts
   hasClippyRun('package/a/core');
   ```
   */
  function hasClippyRun(folder: string,): boolean {
    /**
     The crate's targets.
     */
    const targets = targetsOf(folder,);
    for (const [name, target,] of targets) {
      if (!name.startsWith('lint',)) continue;
      if (!run.has(`//${folder}:${name}`,)) continue;
      if (bodiesOf({
        targets,
        name,
      },)
        .some(function runsClippy(body: BuildTarget,): boolean {
          return (body.runnable === CARGO_RUNNABLE) && (body.args[0] === 'clippy');
        },)) return true;
    }
    return false;
  }
  for (const folder of crates) {
    /**
     The crate's targets.
     */
    const targets = targetsOf(folder,);
    /**
     The Clippy commands of the crate's targets.
     */
    const clippyCommands = [...targets.keys(),].flatMap(function commandsOf(name: string,): readonly (readonly string[])[] {
      if (!name.startsWith('lint',)) return [];
      return bodiesOf({
        targets,
        name,
      },)
        .filter(function isCargoClippy(body: BuildTarget,): boolean {
          return (body.runnable === CARGO_RUNNABLE) && (body.args[0] === 'clippy');
        },)
        .map(function argsOf(body: BuildTarget,): readonly string[] {
          return body.args;
        },);
    },);
    /**
     The crate's lint tasks. A task can start another one that is covered itself, so each look can cover more, and there are
     no more looks than tasks.
     */
    const lintNames = [...targets.keys(),].filter(function isLintTask(name: string,): boolean {
      return name.split('.',)[0] === LINT_FAMILY;
    },);
    for (const _look of lintNames) {
      for (const name of lintNames) {
        /**
         What does the task's own work.
         */
        const bodies = bodiesOf({
          targets,
          name,
        },);
        /**
         Whether each of them is covered.
         */
        const areCovered = bodies.every(function isCovered(body: BuildTarget,): boolean {
          return isCoveredBody({
            body,
            folder,
            isRun,
            clippyCommands,
            cargoFolders,
            hasClippyRun,
          },);
        },);
        if ((bodies.length > 0) && areCovered) covered.add(`//${folder}:${name}`,);
      }
    }
  }
  return covered;
}

//endregion The covered tasks
