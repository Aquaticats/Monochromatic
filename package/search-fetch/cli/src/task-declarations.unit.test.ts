/**
 Holds this package's `task.ts` to the task list its `mise.toml` declares.

 The task file is the surface the mise-free task CLI loads, so a task the package's `mise.toml` defines and the task
 file omits is lost to CI and to every `task-run` caller without an error naming the omission until they ask for it.
 `mise.toml` stays the source of truth, so the derived list may neither drop a task nor add one it does not declare.
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Top-level task names declared by one task file, in sorted order.

 @param taskFile - contents of the package task file

 @returns each top-level task key
 */
function taskNames(taskFile: string,): readonly string[] {
  return [...taskFile.matchAll(/^  (?:'([^']+)'|"([^"]+)"): \{/gm)]
    .map((match,) => match[1] ?? match[2] ?? '',)
    .toSorted();
}

/**
 Task names declared by one mise configuration, in sorted order.

 @param miseFile - contents of the package mise.toml

 @returns each declared task name
 */
function miseTaskNames(miseFile: string,): readonly string[] {
  return [...miseFile.matchAll(/^\[tasks\.(?:"([^"]+)"|([A-Za-z0-9:_-]+))\]/gm)]
    .map((match,) => match[1] ?? match[2] ?? '',)
    .toSorted();
}

await describe({
  name: 'task.ts declarations',
  children: [
    it({
      name: 'names every task the package mise.toml declares and nothing else',
      fn: async () => {
        /**
         Task file the mise-free task CLI loads for this package and the mise source of truth beside it.
         */
        const [taskFile, miseFile,] = await Promise.all([
          readFile(new URL('../task.ts', import.meta.url,), 'utf8',),
          readFile(new URL('../mise.toml', import.meta.url,), 'utf8',),
        ],);
        expect(taskNames(taskFile,),).toEqual(miseTaskNames(miseFile,),);
      },
    },),
  ],
},);
