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
function declaresTask(source: string, name: string,): boolean {
  return new RegExp(`(?:'${name}'|"${name}"|${name})\\s*:\\s*\\{`,).test(source,);
}

await describe({
  name: 'task.ts declarations',
  children: [
    it({
      name: 'declares the buildAndTest task the package mise.toml defines',
      fn: async () => {
        /**
         Task file the mise-free task CLI loads for this package.
         */
        const taskFile = await readFile(new URL('../task.ts', import.meta.url,), 'utf8',);
        expect(declaresTask(taskFile, 'buildAndTest',),).toBe(true,);
      },
    },),
  ],
},);
