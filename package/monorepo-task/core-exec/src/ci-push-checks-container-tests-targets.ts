/**
 Which test tasks the nightly container tests check runs, read from the packages' `BUILD` files.

 A task is one of them when it tests or checks by its name and it needs Podman: its target, or a step of its own, declares
 `//:podman` among the programs it needs, or its name has the word `container`. Mutation, fuzz and smoke runs are left
 out by their name, the suites other jobs run by theirs, the tasks another check runs because that check names them, and a
 task that needs more than Podman by an exemption that says what.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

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
import {
  CONTAINER_TEST_EXTRA_TASKS,
  type ContainerTestExtraTask,
} from './ci-push-checks-container-tests-extra-tasks.data.ts';
import { pantsTargetAddressOf, } from './pants-task-invocation.ts';

//region Constants

/**
 The words of a task's name that say it tests or checks. A name's words are what its dots separate.
 */
const TEST_WORDS: ReadonlySet<string> = new Set([
  'test',
  'check',
  'verify',
  'smoke',
  'fuzz',
  'mutation',
  'conformance',
  'e2e',
]);

/**
 The first words of the families of tasks that are no tests, whatever their later words say (`lint.types.check`).
 */
const OTHER_FAMILIES: ReadonlySet<string> = new Set([
  'lint',
  'format',
  'build',
  'buildAndLint',
  'buildAndTest',
  'watch',
  'inspect',
  'bench',
  'audit',
]);

/**
 The words of the runs that each have a time budget of their own, which this check is not for.
 */
const BUDGETED_WORDS: ReadonlySet<string> = new Set([
  'smoke',
  'fuzz',
  'mutation',
]);

/**
 The names of the suites other jobs run: a crate's or a package's own tests, and the tests in a Wayland compositor.
 */
const OTHER_JOBS_SUITES: ReadonlySet<string> = new Set([
  'test',
  'test.unit',
  'test.wayland',
]);

/**
 The word in a task's name that says it runs in a container.
 */
const CONTAINER_WORD = 'container';

/**
 The program a task declares when it runs containers.
 */
const PODMAN_PROGRAM = '//:podman';

/**
 The mark that starts the name of a step of a composite task, which is no task of its own.
 */
const STEP_MARK = ':_';

//endregion Constants

//region What one task is

/**
 One task the container tests check runs.
 */
export type ContainerTestTask = {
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
 One task that needs more than Podman, so no run of this check can run it.
 */
export type ContainerTestExemption = {
  /**
   The task's Pants address.
   */
  readonly address: string;
  /**
   What it needs that a hosted runner with Podman does not give.
   */
  readonly reason: string;
};

/**
 What the check can run.
 */
export type TestableContainerTasks = {
  /**
   Each task, by its Pants address.
   */
  readonly tested: ReadonlyMap<string, ContainerTestTask>;
};

/**
 Whether a task's name says it is a test or a check that this check takes by its name alone.

 @param name - the target's name, as `test.container`

 @returns whether it tests or checks, is no other family and no budgeted run, and is no suite another job runs

 @example
 ```ts
 isContainerTestCandidateName('test.wrap'); // true
 ```
 */
export function isContainerTestCandidateName(name: string,): boolean {
  if (name.startsWith('_',) || OTHER_JOBS_SUITES.has(name,)) return false;
  /**
   The name's words.
   */
  const words = name.split('.',);
  return (!OTHER_FAMILIES.has(words[0] ?? '',))
    && words.some(function saysItTests(word: string,): boolean {
      return TEST_WORDS.has(word,);
    },)
    && (!words.some(function saysItIsBudgeted(word: string,): boolean {
      return BUDGETED_WORDS.has(word,);
    },));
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
 ownBodiesOf({ targets: targetsIn(buildText), name: 'test.container' });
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
 Whether one task needs Podman, as its `BUILD` file declares it.

 @param targets - the targets of the task's `BUILD` file

 @param name - the task's target name

 @returns whether a body of it declares Podman, or its name says it runs in a container

 @example
 ```ts
 needsPodman({ targets: targetsIn(buildText), name: 'test.wrap' });
 ```
 */
function needsPodman({
  targets,
  name,
}: {
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly name: string;
},): boolean {
  return name.split('.',)
    .includes(CONTAINER_WORD,)
    || ownBodiesOf({
      targets,
      name,
    },)
      .some(function declaresPodman(body: BuildTarget,): boolean {
        return body.programs
          .includes(PODMAN_PROGRAM,);
      },);
}

/**
 The other package folders whose targets one task runs after, directly or through other targets.

 @param folder - the task's package folder

 @param name - the task's target name

 @param targetsOf - reads the targets of one folder's `BUILD` file

 @returns each other package folder, once

 @example
 ```ts
 taskDependencyFoldersOf({ folder: 'package/a/core', name: 'test.container', targetsOf });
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
 isContainerTaskAddress('//package/a/core:test.container'); // true
 ```
 */
export function isContainerTaskAddress(text: string,): boolean {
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
 The package folder of one task.

 @param address - the task's address

 @returns the folder

 @example
 ```ts
 folderOfTask('//package/a/core:test.container'); // 'package/a/core'
 ```
 */
export function folderOfTask(address: string,): string {
  return addressOf({
    from: '',
    address,
  },)
    .folder;
}

//endregion Naming a task

//region Every task

/**
 The names of one package's tasks the container tests check runs, read from the package's targets.

 @param folder - the package folder

 @param targets - the targets of its `BUILD` file

 @param otherChecksTasks - the tasks other checks run, as task references or addresses

 @param exemptions - the tasks that need more than Podman

 @returns each target name, ordered

 @example
 ```ts
 containerTestTaskNamesOf({ folder: 'package/a/app', targets: targetsIn(buildText), otherChecksTasks: [], exemptions: [] });
 ```
 */
export function containerTestTaskNamesOf({
  folder,
  targets,
  otherChecksTasks,
  exemptions,
}: {
  readonly folder: string;
  readonly targets: ReadonlyMap<string, BuildTarget>;
  readonly otherChecksTasks: readonly string[];
  readonly exemptions: readonly ContainerTestExemption[];
},): readonly string[] {
  /**
   The addresses that are not this check's to run.
   */
  const notThisChecks = new Set([
    ...otherChecksTasks.map(function addressOfTask(task: string,): string {
      return pantsTargetAddressOf({ task, },);
    },),
    ...exemptions.map(function addressOfExemption(exemption: ContainerTestExemption,): string {
      return exemption.address;
    },),
  ],);
  return [...targets.keys(),]
    .filter(function isThisChecksTask(name: string,): boolean {
      /**
       The task's address.
       */
      const address = `//${folder}:${name}`;
      if ((!isContainerTestCandidateName(name,)) || notThisChecks.has(address,)) return false;
      /**
       The targets that do the task's own work, none for a wrapper of other tasks.
       */
      const bodies = ownBodiesOf({
        targets,
        name,
      },);
      if (bodies.length === 0) return false;
      return needsPodman({
        targets,
        name,
      },);
    },)
    .toSorted(function byName(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

/**
 Every task the container tests check runs.

 @param buildFiles - the text of each package's `BUILD` file, by its folder

 @param rootBuildText - the root `BUILD` file's text

 @param otherChecksTasks - the tasks other checks run, as task references or addresses

 @param exemptions - the tasks that need more than Podman

 @param extraTasks - the tasks this check runs although their names or `BUILD` entries do not name them

 @returns each task by its address

 @throws When a task runs after a target that no `BUILD` file declares

 @example
 ```ts
 testableContainerTasksOf({ buildFiles, rootBuildText, otherChecksTasks: [], exemptions: [] });
 ```
 */
export function testableContainerTasksOf({
  buildFiles,
  rootBuildText,
  otherChecksTasks,
  exemptions,
  extraTasks = CONTAINER_TEST_EXTRA_TASKS,
}: {
  readonly buildFiles: ReadonlyMap<string, string>;
  readonly rootBuildText: string;
  readonly otherChecksTasks: readonly string[];
  readonly exemptions: readonly ContainerTestExemption[];
  readonly extraTasks?: readonly ContainerTestExtraTask[];
},): TestableContainerTasks {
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
   targetsOf('package/a/core');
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
  const tested = new Map<string, ContainerTestTask>();
  /**
   Whether one address is another check's or an exemption's, which this check leaves alone.

   @param address - the task's address

   @returns whether some other check or an exemption names it

   @example
   ```ts
   isNotThisChecks('//package/a/core:test.container');
   ```
   */
  function isNotThisChecks(address: string,): boolean {
    return otherChecksTasks.some(function namesIt(task: string,): boolean {
      return pantsTargetAddressOf({ task, },) === address;
    },) || exemptions.some(function namesIt(exemption: ContainerTestExemption,): boolean {
      return exemption.address === address;
    },);
  }
  /**
   Records one task of a package, with what it reads outside and the packages it runs after.

   @param folder - the task's package folder

   @param name - the task's target name

   @example
   ```ts
   recordTaskOf({ folder: 'package/a/core', name: 'test.container' });
   ```
   */
  function recordTaskOf({
    folder,
    name,
  }: {
    readonly folder: string;
    readonly name: string;
  },): void {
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
  for (const folder of [...buildFiles.keys(),].filter(function isOfPackage(named: string,): boolean {
    return isPackageFolder(named,);
  },)) {
    /**
     The package's own targets.
     */
    const targets = targetsOf(folder,);
    for (const name of containerTestTaskNamesOf({
      folder,
      targets,
      otherChecksTasks,
      exemptions,
    },)) {
      recordTaskOf({
        folder,
        name,
      },);
    }
  }
  for (const extra of extraTasks) {
    if ((tested.has(extra.address,)) || isNotThisChecks(extra.address,)) continue;
    /**
     The task's package folder and target name.
     */
    const at = addressOf({
      from: '',
      address: extra.address,
    },);
    if (!isPackageFolder(at.folder,)) continue;
    /**
     The package's targets.
     */
    const targets = targetsOf(at.folder,);
    if (targets.get(at.name,) === undefined) continue;
    if (ownBodiesOf({
      targets,
      name: at.name,
    },).length === 0) continue;
    recordTaskOf({
      folder: at.folder,
      name: at.name,
    },);
  }
  return { tested, };
}

//endregion Every task
