/**
 Holds this package's `task.ts` to the `buildAndTest` flow its `mise.toml` declares.

 The task file is the surface the mise-free task CLI loads, so a task the package's `mise.toml` defines and the task
 file omits is lost to CI and to every `task-run` caller without an error naming the omission until they ask for it.
 */

import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Whether one task name is declared as an own key in the task file text.

 @param source - contents of the package task file

 @param name - task name to look for

 @returns true when the file declares the task among its exported keys

 @example
 ```ts
 declaresTask("export default { 'build': {}, };", 'build'); // true
 ```
 */
function taskNames(taskFile: string,): readonly string[] {
  return [...taskFile.matchAll(/^  (?:'([^']+)'|"([^"]+)"): \{/gm)]
    .map((match,) => match[1] ?? match[2] ?? '',)
    .toSorted();
}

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
