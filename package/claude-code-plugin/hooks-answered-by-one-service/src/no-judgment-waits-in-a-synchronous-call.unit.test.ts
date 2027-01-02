/**
 Tests that the service's program makes no synchronous file call.

 A worker that waits in a synchronous file call cannot be ended: on 2027-01-02 none of twenty-four such workers ended,
 while nearly every worker waiting in asynchronous calls did, and the few left were bounded by the file threads. Each
 worker that stays keeps a thread, and a service without a free thread cannot start another worker.
 @module
 */

import childProcess from 'node:child_process';
import fileSystem from 'node:fs';
import { readFile, } from 'node:fs/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Names a text holds of Node's functions that make their thread wait.

 @param text - program to look through

 @returns names found, as Node itself lists them

 @example
 ```ts
 synchronousCallsIn('const text = readFileSync(path);'); // ['readFileSync']
 ```
 */
function synchronousCallsIn(text: string,): readonly string[] {
  return [
    ...Object.keys(fileSystem,),
    ...Object.keys(childProcess,),
  ]
    .filter(function isSynchronousAndUsed(name,): boolean {
      return name.endsWith('Sync',) && text.includes(name,);
    },);
}

await describe({
  name: 'the program of the service',
  children: [
    it({
      name: 'makes no synchronous file call, so a worker that waits for the disk can be ended',
      fn: async () => {
        const program = await readFile(
          new URL('../bundle/node/index.mjs', import.meta.url,),
          'utf8',
        );
        expect(program,).toContain('node:fs/promises',);
        expect(synchronousCallsIn(program,),).toStrictEqual([],);
      },
    },),
    it({
      name: 'would notice one of each kind',
      fn: async () => {
        expect(synchronousCallsIn('readFileSync(path); spawnSync(program);',),)
          .toStrictEqual(['readFileSync', 'spawnSync',],);
      },
    },),
  ],
},);
