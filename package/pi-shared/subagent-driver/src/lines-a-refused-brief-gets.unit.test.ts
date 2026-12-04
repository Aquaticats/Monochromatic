/**
 The lines a brief of a file gets when one of its checks fails: one line naming the brief and the key or rule it failed.

 Every line here is built by the package's own writer from a stand-in of a test's own, and no claim about a real session's file rests
 on one.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  bodyProblemsOf,
  briefNamedInALine,
  keysLineOf,
  valueLineOf,
} from '../dist/final/node/index.mjs';

/**
 The file of briefs every line of this test names.
 */
const BRIEFS_FILE = 'briefs.json';

/**
 A body that carries every heading and sentence a brief's body carries, written as a stand-in of a test's own.
 */
const A_WHOLE_BODY = '## What this is\n\nA round of a plan.\n\n## Your task\n\nOne thing: read the file.\n';

await describe({
  name: '',
  children: [
    describe({
      name: briefNamedInALine.name,
      children: [
        it({
          name: 'names a brief by its place in the file and, when it carries one, its name',
          fn: async () => {
            expect(briefNamedInALine({ index: 0, },),).toBe('brief 1',);
            expect(briefNamedInALine({ index: 5, name: 'a-round', },),).toBe('brief 6 (a-round)',);
          },
        },),
      ],
    },),
    describe({
      name: keysLineOf.name,
      children: [
        it({
          name: 'names the keys a brief holds and must not, and the keys it lacks and must',
          fn: async () => {
            expect(keysLineOf({
              file: BRIEFS_FILE,
              named: 'brief 1',
              keys: ['sized_at',],
              held: true,
            },),).toContain('names a key this command does not read: sized_at.',);
            expect(keysLineOf({
              file: BRIEFS_FILE,
              named: 'brief 1',
              keys: ['report',],
              held: false,
            },),).toContain('holds none of report.',);
          },
        },),
      ],
    },),
    describe({
      name: valueLineOf.name,
      children: [
        it({
          name: 'names the key, the value as the brief wrote it and the texts the key reads',
          fn: async () => {
            expect(valueLineOf({
              file: BRIEFS_FILE,
              named: 'brief 1',
              key: 'kind',
              value: 'wide',
              read: ['driver-host',],
            },),).toBe(`${BRIEFS_FILE}: brief 1 has kind "wide", and kind is driver-host.`,);
          },
        },),
      ],
    },),
    describe({
      name: bodyProblemsOf.name,
      children: [
        it({
          name: 'names nothing of a body that begins at the heading and holds both sentences',
          fn: async () => {
            expect(bodyProblemsOf({
              file: BRIEFS_FILE,
              named: 'brief 1',
              body: A_WHOLE_BODY,
            },),).toEqual([],);
          },
        },),
        it({
          name: 'reads a body that begins with a blank line as one that begins at the heading',
          fn: async () => {
            expect(bodyProblemsOf({
              file: BRIEFS_FILE,
              named: 'brief 1',
              body: `\n\n${A_WHOLE_BODY}`,
            },),).toEqual([],);
          },
        },),
        it({
          name: 'names the three sentences a body lacks, each as the heading or words it wants',
          fn: async () => {
            /**
             What a body of one line gets.
             */
            const problems = bodyProblemsOf({
              file: BRIEFS_FILE,
              named: 'brief 1',
              body: '# A round\n\nRead the file.\n',
            },);
            expect(problems,).toHaveLength(3,);
            expect(problems.join('\n',),).toContain('has a body that does not begin "## What this is"',);
            expect(problems.join('\n',),).toContain('has a body that holds no "## Your task"',);
            expect(problems.join('\n',),).toContain('has a body that holds no "One thing:"',);
          },
        },),
      ],
    },),
  ],
},);
