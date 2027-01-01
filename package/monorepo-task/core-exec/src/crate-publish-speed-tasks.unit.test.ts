/**
 Exercises how the publish workflow finds a crate's speed tasks in its `BUILD` file, from the built bundle.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { speedTasksIn, } from '../dist/final/node/testing-crate-release.mjs';

/**
 One target of a made-up `BUILD` file.

 @param name - the target's name

 @param args - the words the target runs cargo with

 @returns the target's `BUILD` block

 @example
 ```ts
 targetOf({ name: 'test.speed', args: ['nextest', 'run', '--release'] });
 ```
 */
function targetOf({
  name,
  args,
}: {
  readonly name: string;
  readonly args: readonly string[];
}): string {
  return `adhoc_tool(\n    name="${name}",\n    runnable="//:cargo",\n    args=[${args.map(function quoted(word) {
    return JSON.stringify(word,);
  },)
    .join(', ',)}],\n)\n`;
}

await describe({
  name: '',
  children: [
    describe({
      name: speedTasksIn.name,
      children: [
        it({
          name: 'finds every task whose name has a speed word, and marks which run nextest',
          fn: async () => {
            /**
             The text of the made-up `BUILD` file.
             */
            const buildText = [
              targetOf({
                name: 'test',
                args: ['nextest', 'run'],
              },),
              targetOf({
                name: 'test.speed',
                args: ['nextest', 'run', '--release'],
              },),
              targetOf({
                name: 'bench',
                args: ['run', '--release'],
              },),
              targetOf({
                name: 'test.limits',
                args: ['nextest', 'run', '--release'],
              },),
              targetOf({
                name: 'timing-report',
                args: ['nextest', 'run'],
              },),
              targetOf({
                name: 'lint',
                args: ['clippy'],
              },),
            ].join('',);
            expect(speedTasksIn({
              folder: 'package/a/cli',
              buildText,
            },),).toEqual([
              {
                task: '//package/a/cli:test.speed',
                nextest: true,
              },
              {
                task: '//package/a/cli:bench',
                nextest: false,
              },
              {
                task: '//package/a/cli:test.limits',
                nextest: true,
              },
              {
                task: '//package/a/cli:timing-report',
                nextest: true,
              },
            ],);
          },
        },),
        it({
          name: 'treats every task of a speed-named package folder as a speed task',
          fn: async () => {
            /**
             The text of the sidecar's `BUILD` file.
             */
            const buildText = [
              targetOf({
                name: 'build',
                args: ['build', '--release'],
              },),
              targetOf({
                name: 'test',
                args: ['nextest', 'run'],
              },),
              targetOf({
                name: 'run',
                args: ['run', '--release'],
              },),
            ].join('',);
            expect(speedTasksIn({
              folder: 'package/a/core.bench',
              buildText,
            },),).toEqual([
              {
                task: '//package/a/core.bench:build',
                nextest: false,
              },
              {
                task: '//package/a/core.bench:test',
                nextest: true,
              },
              {
                task: '//package/a/core.bench:run',
                nextest: false,
              },
            ],);
          },
        },),
      ],
    },),
  ],
},);
