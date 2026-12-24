/**
 Tests for taking apart a trace line. The lines have the shape of the ones in `trace.unit.test.ts`.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  callEnd,
  callName,
  NOT_THAT_FORM,
  traceLine,
} from './strace-line.ts';

await describe({
  name: '',
  children: [
    describe({
      name: traceLine.name,
      children: [
        it({
          name: 'gives the thread, the time of day and the rest',
          fn: async ({ expect, }) => {
            expect(traceLine('12<audio>  10:01:02.500000 read(3</mnt/d/a>, ""..., 60) = 60 <0.5>',),).toEqual({
              id: '12',
              thread: 'audio',
              hours: '10',
              minutes: '01',
              seconds: '02.500000',
              rest: 'read(3</mnt/d/a>, ""..., 60) = 60 <0.5>',
            },);
          },
        },),
        ...[
          '',
          '<main> 10:00:00.000000 x',
          '7main 10:00:00.000000 x',
          '7<main 10:00:00.000000 x',
          '7<main>10:00:00.000000 x',
          '7<main> 1:00:00.000000 x',
          '7<main> 10:00:00 x',
          '7<main> 10:00:00.000000',
        ].map(function refused(line,) {
          return it({
            name: `refuses ${JSON.stringify(line,)}`,
            fn: async ({ expect, }) => {
              expect(traceLine(line,),).toBe(NOT_THAT_FORM,);
            },
          },);
        },),
      ],
    },),
    describe({
      name: callName.name,
      children: [
        it({
          name: 'gives the name that begins or resumes a line, else nothing',
          fn: async ({ expect, }) => {
            expect([
              callName('openat(AT_FDCWD</>, "/a") = 3',),
              callName('<... pread64 resumed>) = 60',),
              callName('+++ exited with 0 +++',),
            ],).toEqual(['openat', 'pread64', '',],);
          },
        },),
      ],
    },),
    describe({
      name: callEnd.name,
      children: [
        it({
          name: 'gives the first number after an equals sign and the time in the closing brackets',
          fn: async ({ expect, }) => {
            expect(callEnd('statx(AT_FDCWD</>, "= x", 0) = -1 ENOENT (No such file) <0.000100>',),).toEqual({
              result: '-1',
              duration: '0.000100',
            },);
          },
        },),
        ...[
          'fsync(3</a> <unfinished ...>',
          'fsync(3</a>) = 0',
          'fsync(3</a>) = ? <0.001>',
          'fsync(3</a>) <0.001>',
          'fsync(3</a>) = 0 <1>',
          'fsync(3</a>) = 0 <1.>',
        ].map(function refused(whole,) {
          return it({
            name: `refuses ${JSON.stringify(whole,)}`,
            fn: async ({ expect, }) => {
              expect(callEnd(whole,),).toBe(NOT_THAT_FORM,);
            },
          },);
        },),
      ],
    },),
  ],
},);
