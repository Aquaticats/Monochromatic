/**
 Which fuzz and smoke tasks the nightly fuzz check runs, read from the packages' `BUILD` files.

 A task is one of them when it sits in a `.fuzz` package folder and its name is `fuzz` or starts with `fuzz.`, starts
 with `smoke`, or is `test.planted`. A task another check runs because that check names it, and a task that cannot run on
 a hosted runner by an exemption that says what, are left out.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import {
  addressOf,
  closureInputsOf,
  targetsIn,
  type BuildTarget,
} from './ci-push-checks-build-targets.ts';
import {
  inputsBeyondSharedBlockOf,
  rootDeclarationsOf,
} from './ci-push-checks-package-tests-declared-inputs.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

//region Constants

/**
 The suffix of a package folder that holds fuzz targets and their smoke or planted-control tasks.
 */
const FUZZ_FOLDER_SUFFIX = '.fuzz';

/**
 The first words of a task's name that say it is a fuzz or smoke run.
 */
const FUZZ_NAME_PREFIXES: readonly string[] = [
  'fuzz',
  'smoke',
];

/**
 The name of the planted-controls task in a fuzz package.
 */
const PLANTED_CONTROLS_NAME = 'test.planted';

/**
 The mark that starts the name of a step of a composite task, which is no task of its own.
 */
const STEP_MARK = ':_';

//endregion Constants

//region What one task is

/**
 One task the fuzz check runs.
 */
export type FuzzTask = {
  /**
   The package folder whose `BUILD` file declares it.
   */
  readonly folder: string;
  /**
   Its Pants address, which names it in the plan, the log and the record.
   */
  readonly address: string;
  /**
   The path patterns outside the package's folder that the task, or a task it runs after, declares it reads.
   */
  readonly outsideReads: readonly string[];
  /**
   The other package folders whose tasks it runs after, so a change to them changes what it reads.
   */
  readonly taskDependencyFolders: readonly string[];
};

/**
 One task that cannot run on a hosted runner, so no run of this check can run it.
 */
export type FuzzTaskExemption = {
  /**
   The task's Pants address.
   */
  readonly address: string;
  /**
   What keeps a hosted runner from running it.
   */
  readonly reason: string;
};

/**
 What the fuzz check can run.
 */
export type TestableFuzzTasks = {
  /**
   Each task, by its Pants address.
   */
  readonly tested: ReadonlyMap<string, FuzzTask>;
};

/**
 Whether a task's name says it is a fuzz, smoke or planted-controls task of a fuzz package.

 @param name - the target's name, as `fuzz.coverage` or `smoke.embedding.container`

 @returns whether it is one of the names this check takes

 @example
 ```ts
 isFuzzTaskCandidateName('smoke.embedding.container'); // true
 ```
 */
export function isFuzzTaskCandidateName(name: string,): boolean {
  if (name.startsWith('_',)) return false;
  return (name === PLANTED_CONTROLS_NAME)
    || FUZZ_NAME_PREFIXES.some(function startsWithPrefix(prefix: string,): boolean {
      return (name === prefix) || name.startsWith(`${prefix}.`,);
    },);
}

/**
 Whether a target does no work of its own: it runs Node on an empty script, only so that what it runs after runs.

 @param target - the target

 @returns whether its body is empty

 @example
 ```ts
 isEmptyBody(target);
 ```
 */
function isEmptyBody(target: BuildTarget,): boolean {
  /**
   The words the runnable is given.
   */
  const [flag, script, ...rest] = target.args;
  return (target.runnable === '//:node')
    && (flag === '-e')
    && (script === '')
    && (rest.length === 0);
}

/**
 The targets that do one task's own work: the task's target and the steps of its own file it runs after, each only when
 its body is not empty. A task that has none is a wrapper of other tasks.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @returns those targets

 @example
 ```ts
 ownBodiesOf({ targets: targetsIn(buildText), name: 'smoke' });
 ```
 */
function ownBodiesOf({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): readonly BuildTarget[] {
  /**
   The bodies found so far.
   */
  const bodies: BuildTarget[] = [];
  /**
   The names already followed.
   */
  const followed = new Set<string>();
  /**
   The names still to follow.
   */
  const pending = [name,];
  while (pending.length > 0) {
    /**
     The next name.
     */
    const next = pending.pop() ?? '';
    if (followed.has(next,)) continue;
    followed.add(next,);
    /**
     The target the name names.
     */
    const target = targets.get(next,);
    if (target === undefined) continue;
    if (!isEmptyBody(target,)) bodies.push(target,);
    for (const dependency of target.dependencies) {
      // A step of the task is named `:_…`, in the task's own file.
      if (dependency.startsWith(STEP_MARK,)) pending.push(dependency.slice(1,),);
    }
  }
  return bodies;
}

/**
 The other package folders whose targets one task runs after, directly or through other targets.

 @param folder - the task's package folder

 @param name - the task's target name

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @returns each other package folder, once

 @example
 ```ts
 taskDependencyFoldersOf({ folder: 'package/a/core.fuzz', name: 'smoke', targetsOf });
 ```
 */
function taskDependencyFoldersOf({
  folder,
  name,
  targetsOf,
}: {
  readonly folder: string;
  readonly name: string;
  readonly targetsOf: (folder: string,) => ReadonlyMap<string, BuildTarget>;
},): readonly string[] {
  /**
   The package folders reached.
   */
  const folders = new Set<string>();
  /**
   The targets already followed.
   */
  const followed = new Set<string>();
  /**
   The targets still to follow.
   */
  const pending = [{
    folder,
    name,
  },];
  while (pending.length > 0) {
    /**
     The next target.
     */
    const next = pending.pop();
    if (next === undefined) break;
    /**
     The target's full name, which is how it is remembered as followed.
     */
    const key = `${next.folder}:${next.name}`;
    if (followed.has(key,)) continue;
    followed.add(key,);
    if ((next.folder !== folder) && isPackageFolder(next.folder,)) folders.add(next.folder,);
    for (const dependency of targetsOf(next.folder,)
      .get(next.name,)
      ?.dependencies
      ?? []) {
      pending.push(addressOf({
        from: next.folder,
        address: dependency,
      },),);
    }
  }
  return [...folders,].toSorted(function byPath(
    left: string,
    right: string,
  ): number {
    return left.localeCompare(right,);
  },);
}

//endregion What one task is

//region Naming a task

/**
 Whether one text is the address of a package's task, as the record names a red one.

 @param text - the text

 @returns whether it is `//package/<category>/<name>:<target>`

 @example
 ```ts
 isFuzzTaskAddress('//package/a/core.fuzz:fuzz'); // true
 ```
 */
export function isFuzzTaskAddress(text: string,): boolean {
  /**
   Where the folder ends.
   */
  const colonAt = text.indexOf(':',);
  return text.startsWith('//',)
    && (colonAt !== (-1))
    && (text.length > (colonAt + 1))
    && isPackageFolder(text.slice(
      '//'.length,
      colonAt,
    ),);
}

/**
 The package folder of one fuzz task.

 @param address - the task's address

 @returns the folder

 @example
 ```ts
 folderOfFuzzTask('//package/a/core.fuzz:fuzz'); // 'package/a/core.fuzz'
 ```
 */
export function folderOfFuzzTask(address: string,): string {
  return addressOf({
    from: '',
    address,
  },)
    .folder;
}

//endregion Naming a task

//region Every task

/**
 The names of one fuzz package's tasks the fuzz check runs, read from the package's targets.

 @param folder - the fuzz package folder

 @param targets - the targets of its `BUILD` file

 @param otherChecksTasks - the tasks other checks run, as task references or addresses

 @param exemptions - the tasks a hosted runner cannot run

 @returns each target name, ordered

 @example
 ```ts
 fuzzTaskNamesOf({ folder: 'package/a/core.fuzz', targets: targetsIn(buildText), otherChecksTasks: [], exemptions: [] });
 ```
 */
export function fuzzTaskNamesOf({
  folder,
  targets,
  otherChecksTasks,
  exemptions,
}: {
  readonly folder: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly otherChecksTasks: readonly string[];
  readonly exemptions: readonly FuzzTaskExemption[];
},): readonly string[] {
  if (!folder.endsWith(FUZZ_FOLDER_SUFFIX,)) return [];
  /**
   The addresses that are not this check's to run.
   */
  const notThisChecks = new Set([
    ...otherChecksTasks.map(function addressOfTask(task: string,): string {
      return pantsTargetAddressOf({ task, },);
    },),
    ...exemptions.map(function addressOfExemption(exemption: FuzzTaskExemption,): string {
      return exemption.address;
    },),
  ],);
  return [...targets.keys(),]
    .filter(function isThisChecksTask(name: string,): boolean {
      /**
       The task's address.
       */
      const address = `//${folder}:${name}`;
      if ((!isFuzzTaskCandidateName(name,)) || notThisChecks.has(address,)) return false;
      /**
       The targets that do the task's own work, none for a wrapper of other tasks.
       */
      const bodies = ownBodiesOf({
        targets,
        name,
      },);
      return bodies.length > 0;
    },)
    .toSorted(function byName(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

/**
 Every task the fuzz check runs.

 @param buildFiles - the text of each package's `BUILD` file, by its folder

 @param rootBuildText - the root `BUILD` file's text

 @param otherChecksTasks - the tasks other checks run, as task references or addresses

 @param exemptions - the tasks a hosted runner cannot run

 @returns each task by its address

 @throws When a task runs after a target that no `BUILD` file declares

 @example
 ```ts
 testableFuzzTasksOf({ buildFiles, rootBuildText, otherChecksTasks: [], exemptions: [] });
 ```
 */
export function testableFuzzTasksOf({
  buildFiles,
  rootBuildText,
  otherChecksTasks,
  exemptions,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
  readonly otherChecksTasks: readonly string[];
  readonly exemptions: readonly FuzzTaskExemption[];
},): TestableFuzzTasks {
  /**
   What the root `BUILD` declares tests read outside their packages.
   */
  const declared = rootDeclarationsOf({ rootBuildText, },);
  /**
   Each `BUILD` file's targets, read once.
   */
  const parsed = new Map<string, ReadonlyMap<string, BuildTarget>>();
  /**
   The targets of one folder's `BUILD` file, none for a folder without one.

   @param folder - the folder, empty for the root

   @returns its targets

   @example
   ```ts
   targetsOf('package/a/core.fuzz');
   ```
   */
  function targetsOf(folder: string,): ReadonlyMap<string, BuildTarget> {
    /**
     The targets an earlier read gave.
     */
    const held = parsed.get(folder,);
    if (held !== undefined) return held;
    /**
     This folder's targets.
     */
    const targets = targetsIn(folder === '' ? rootBuildText : buildFiles.get(folder,) ?? '',);
    parsed.set(
      folder,
      targets,
    );
    return targets;
  }
  /**
   The tasks found so far.
   */
  const tested = new Map<string, FuzzTask>();
  for (const folder of [...buildFiles.keys(),].filter(function isFuzzPackage(named: string,): boolean {
    return isPackageFolder(named,) && named.endsWith(FUZZ_FOLDER_SUFFIX,);
  },)) {
    /**
     The package's own targets.
     */
    const targets = targetsOf(folder,);
    for (const name of fuzzTaskNamesOf({
      folder,
      targets,
      otherChecksTasks,
      exemptions,
    },)) {
      /**
       The task's address.
       */
      const address = `//${folder}:${name}`;
      tested.set(
        address,
        {
          folder,
          address,
          outsideReads: inputsBeyondSharedBlockOf({
            folder,
            invalidationSources: closureInputsOf({
              starts: [{
                folder,
                name,
              },],
              targetsOf,
            },),
            declared,
          },),
          taskDependencyFolders: taskDependencyFoldersOf({
            folder,
            name,
            targetsOf,
          },),
        },
      );
    }
  }
  return { tested, };
}

//endregion Every task
