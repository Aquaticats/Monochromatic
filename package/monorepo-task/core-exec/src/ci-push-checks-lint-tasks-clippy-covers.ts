/**
 Which lint tasks of a crate no job has to run by name, because Clippy of the same crate or another task a job runs does
 all they do.

 `cargo check` compiles what `cargo clippy` compiles before it looks at it, so a crate's `lint.types` finds nothing its
 `lint.clippy` does not find. A task that only starts tasks a job runs is covered as well, and so is one whose bodies do
 the same work as a lint task a job runs or whose inline Node script only runs Cargo `check` or `clippy` through
 `runCargo`.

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
} from './ci-push-checks-lint-tasks-cargo-clippy-covers.ts';
import { bodiesOf, } from './ci-push-checks-test-tasks.ts';
import { givenByBlock, } from './package-test-kinds-tasks.ts';

//region Constants

/**
 The runnable that starts Cargo.
 */
const CARGO_RUNNABLE = '//:cargo';

/**
 The runnable of a target that runs Node.
 */
const NODE_RUNNABLE = '//:node';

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
 One body's work, as its kind, runnable and words, so two bodies that run the same program are one signature.

 @param body - the target that does the work

 @returns the signature

 @example
 ```ts
 signatureOf({ body });
 ```
 */
function signatureOf(body: BuildTarget,): string {
  /**
   What the body is given, including its inline scripts.
   */
  const given = givenByBlock({ block: body.text, },);
  return [
    body.kind,
    body.runnable,
    JSON.stringify(given.groups,),
    JSON.stringify(given.scripts,),
  ].join('\0',);
}

/**
 The Cargo subcommands an inline Node script calls through the cargo helpers `givenByBlock` reads, or none when it calls
 none.

 @param body - the target that does the work

 @returns each subcommand, none when the script calls no cargo helper

 @example
 ```ts
 cargoCommandsOf({ body });
 ```
 */
function cargoCommandsOf(body: BuildTarget,): readonly string[] {
  if ((body.kind !== 'adhoc_tool') || (body.runnable !== NODE_RUNNABLE)) return [];
  /**
   What the target is given, including its inline scripts.
   */
  const given = givenByBlock({ block: body.text, },);
  /**
   The commands found.
   */
  const commands: string[] = [];
  /**
   The host Cargo call, which builds or runs the check on the host instead of in a container of its own.
   */
  const call = 'runCargo([';
  for (const script of given.scripts) {
    /**
     Where this call stands in the script.
     */
    let at = script.indexOf(call,);
    while (at !== (-1)) {
      /**
       Where the subcommand argument begins after the call.
       */
      let start = at + call.length;
      while ((script[start] === ' ') || (script[start] === '\n')) start += 1;
      /**
       The quote that opens the subcommand.
       */
      const quote = script[start];
      if ((quote === '\'') || (quote === '"')) {
        /**
         Where the literal ends.
         */
        const end = script.indexOf(
          quote,
          start + 1,
        );
        if ((end !== (-1)) && (script.slice(
          start + 1,
          end,
        ) !== '')) {
          commands.push(script.slice(
            start + 1,
            end,
          ),);
        }
      }
      at = script.indexOf(
        call,
        at + call.length,
      );
    }
  }
  return commands;
}

/**
 Whether one body of a lint task does nothing a job does not do already.

 @param body - the target that does the work

 @param folder - the crate's folder

 @param isRun - whether a job runs an address, or an earlier look found it covered

 @param runSignatures - the signatures of every body a job runs

 @returns whether it is covered

 @example
 ```ts
 isCoveredBody({ body, folder: 'package/a/core-rust', isRun: () => false, runSignatures: new Set() });
 ```
 */
function isCoveredBody({
  body,
  folder,
  isRun,
  clippyCommands,
  cargoFolders,
  hasClippyRun,
  runSignatures,
}: {
  readonly body: BuildTarget;
  readonly folder: string;
  readonly isRun: (address: string,) => boolean;
  readonly clippyCommands: readonly (readonly string[])[];
  readonly cargoFolders: ReadonlySet<string>;
  readonly hasClippyRun: (folder: string,) => boolean;
  readonly runSignatures: ReadonlySet<string>;
},): boolean {
  if (runSignatures.has(signatureOf(body,),)) return true;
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
   The Cargo subcommands an inline script calls.
   */
  const cargoCommands = cargoCommandsOf(body,);
  if (
    (cargoCommands.length > 0)
      && cargoCommands.every(function isCoveredCommand(command: string,): boolean {
        return COMMANDS_CLIPPY_COVERS.has(command,);
      },)
  ) return true;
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
   The signatures of every body a job runs, so a task that does the same work as one is covered.
   */
  const runSignatures = new Set<string>();
  for (const address of run) {
    /**
     The address as a folder and a name.
     */
    const at = addressOf({
      from: '',
      address,
    },);
    /**
     The name the address gives.
     */
    const targetName = at.name;
    if ((targetName !== LINT_FAMILY) && (!targetName.startsWith(`${LINT_FAMILY}.`,))) continue;
    /**
     The folder's targets.
     */
    const targets = targetsOf(at.folder,);
    if (!targets.has(targetName,)) continue;
    for (const body of bodiesOf({
      targets,
      name: targetName,
    },)) runSignatures.add(signatureOf(body,),);
  }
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
            runSignatures,
          },);
        },);
        if ((bodies.length > 0) && areCovered) covered.add(`//${folder}:${name}`,);
      }
    }
  }
  return covered;
}

//endregion The covered tasks
