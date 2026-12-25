/**
 What one container task needs before it runs: the steps the job takes first, in order, and the tools its runner is given.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  TASK_NEED,
  type ContainerTestNeed,
} from './ci-push-checks-container-tests.data.ts';
import { folderOfTask, } from './ci-push-checks-container-tests-targets.ts';

//region Constants

/**
 The mark of a need that names a repository tool, which the runner's setup installs.
 */
const TOOL_NEED = 'tool:';

/**
 The mark of a need that names another crate whose locked dependencies are fetched first.
 */
export const CRATES_NEED = 'crates:';

/**
 The need of the pull of the CachyOS image the runner's processor supports.
 */
export const CACHYOS_IMAGE_NEED = 'cachyos-image';

//endregion Constants

//region Reading a need

/**
 Whether a need is a step the job takes right before the task, rather than a tool its setup installs.

 @param word - the need

 @returns whether it is a task, a crate fetch or the image pull

 @example
 ```ts
 isStepWord('tool:zig'); // false
 ```
 */
function isStepWord(word: string,): boolean {
  return word.startsWith(TASK_NEED,)
    || word.startsWith(CRATES_NEED,)
    || (word === CACHYOS_IMAGE_NEED);
}

/**
 Holds no crate, for a walk that only asks which tasks another task needs.

 @returns false

 @example
 ```ts
 noCrate(); // false
 ```
 */
function noCrate(): boolean {
  return false;
}

//endregion Reading a need

//region What a task needs first

/**
 The needs of one task and of the tasks it needs, in the order they are met: the needed tasks' own needs before them.

 @param address - the task

 @param needs - the needs data

 @param hasCrate - whether a folder holds a crate, whose locked dependencies are fetched first

 @returns each need once, a task as `task:<address>` and a crate as `crates:<folder>`

 @example
 ```ts
 stepsBeforeTask({ address: '//package/a/core:test.container', needs: [], hasCrate: () => false }); // []
 ```
 */
export function stepsBeforeTask({
  address,
  needs,
  hasCrate,
}: {
  readonly address: string;
  readonly needs: readonly ContainerTestNeed[];
  readonly hasCrate: (folder: string,) => boolean;
},): readonly {
  readonly word: string;
  readonly folder: string;
}[] {
  /**
   The steps found, in the order they are met.
   */
  const steps: {
    readonly word: string;
    readonly folder: string;
  }[] = [];
  /**
   The words already listed.
   */
  const listed = new Set<string>();
  /**
   The tasks already asked for their needs.
   */
  const asked = new Set<string>();
  /**
   What is still to do: ask a task for its needs, or list a step once everything it needs is listed.
   */
  const pending: {
    readonly ask: string;
    readonly word: string;
    readonly folder: string;
  }[] = [{
    ask: address,
    word: '',
    folder: folderOfTask(address,),
  },];
  while (pending.length > 0) {
    /**
     The next thing to do.
     */
    const next = pending.pop();
    if (next === undefined) break;
    if (next.ask === '') {
      if (!listed.has(next.word,)) {
        listed.add(next.word,);
        steps.push({
          word: next.word,
          folder: next.folder,
        },);
      }
      continue;
    }
    if (asked.has(next.ask,)) continue;
    asked.add(next.ask,);
    /**
     The package of the task asked.
     */
    const folder = folderOfTask(next.ask,);
    /**
     Its needs: the fetch of its crate, its package's and its own, leaving out the tools the runner's setup meets.
     */
    const words = [
      ...(hasCrate(folder,) ? [`${CRATES_NEED}${folder}`,] : []),
      ...needs.filter(function isForTask(need: ContainerTestNeed,): boolean {
        return (need.of === folder) || (need.of === next.ask);
      },)
        .flatMap(function wordsOf(need: ContainerTestNeed,): readonly string[] {
          return need.needs;
        },)
        .filter(function isStep(word: string,): boolean {
          return isStepWord(word,);
        },),
    ];
    // Pushed last first, so the stack gives them back in order; a needed task's own needs go on top of it.
    for (const word of words.toReversed()) {
      pending.push({
        ask: '',
        word,
        folder,
      },);
      if (word.startsWith(TASK_NEED,)) pending.push({
        ask: word.slice(TASK_NEED.length,),
        word: '',
        folder,
      },);
    }
  }
  return steps;
}

/**
 The repository tools the tasks of one job need, those of the tasks they need among them.

 @param addresses - the job's tasks

 @param needs - the needs data

 @returns each tool's name once, ordered

 @example
 ```ts
 toolsOfTasks({ addresses: ['//package/terminal/app:test.container'], needs: CONTAINER_TEST_NEEDS }); // ['zig']
 ```
 */
export function toolsOfTasks({
  addresses,
  needs,
}: {
  readonly addresses: readonly string[];
  readonly needs: readonly ContainerTestNeed[];
},): readonly string[] {
  /**
   Every task the job runs: its own and the ones they need.
   */
  const tasks = addresses.flatMap(function tasksOfAddress(address: string,): readonly string[] {
    return [
      address,
      ...stepsBeforeTask({
        address,
        needs,
        hasCrate: noCrate,
      },)
        .filter(function isTask(step,): boolean {
          return step.word
            .startsWith(TASK_NEED,);
        },)
        .map(function addressOfStep(step,): string {
          return step.word
            .slice(TASK_NEED.length,);
        },),
    ];
  },);
  /**
   What names each of them: its address and its package.
   */
  const named = new Set(tasks.flatMap(function namesOfTask(task: string,): readonly string[] {
    return [
      task,
      folderOfTask(task,),
    ];
  },),);
  return [...new Set(needs.filter(function isNamed(need: ContainerTestNeed,): boolean {
    return named.has(need.of,);
  },)
    .flatMap(function wordsOf(need: ContainerTestNeed,): readonly string[] {
      return need.needs;
    },)
    .filter(function isTool(word: string,): boolean {
      return word.startsWith(TOOL_NEED,);
    },)
    .map(function nameOfTool(word: string,): string {
      return word.slice(TOOL_NEED.length,);
    },),),].toSorted(function byName(
      left: string,
      right: string,
    ): number {
      return left.localeCompare(right,);
    },);
}

//endregion What a task needs first
