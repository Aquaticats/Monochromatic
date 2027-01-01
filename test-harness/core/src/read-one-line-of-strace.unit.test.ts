/**
 Reading `strace`'s lines: the names it escapes, the arguments it nests, and the lines that record no call.

 The lines are ones `strace` wrote for a file whose name holds a quote, angle brackets, a letter of two bytes,
 a backslash and a line break, with the folder shortened.

 @module
 */

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core';

import {
  NOT_A_CALL,
  NO_PATH,
  pathOfDescriptor,
  textOfEscaped,
  textOfQuoted,
  tracedCallOfLine,
  UnreadableTraceLineError,
} from '../dist/final/node/count-disk-work-of-a-run.mjs';

/**
 The name the lines are about, as the file system holds it.
 */
const ODD = '/work/a "quoted" <angle> é \\ name\n.txt';

/**
 That name as `strace` writes it between the quotes of an argument.
 */
const AS_ARGUMENT = String.raw`/work/a \"quoted\" <angle> \303\251 \\ name\n.txt`;

/**
 That name as `strace` writes it between the angle brackets after a descriptor.
 */
const AFTER_DESCRIPTOR = String.raw`/work/a \"quoted\" \74angle\76 \303\251 \\ name\n.txt`;

await describe({
  name: tracedCallOfLine.name,
  children: [
    it({
      name: 'splits an open into its arguments and keeps the descriptor it answered',
      fn: async () => {
        expect(tracedCallOfLine(
          `openat(AT_FDCWD</work>, "${AS_ARGUMENT}", O_RDWR|O_CLOEXEC) = 20<${AFTER_DESCRIPTOR}>`,
        ),)
          .toEqual({
            name: 'openat',
            args: [
              'AT_FDCWD</work>',
              `"${AS_ARGUMENT}"`,
              'O_RDWR|O_CLOEXEC',
            ],
            result: `20<${AFTER_DESCRIPTOR}>`,
          },);
      },
    },),
    it({
      name: 'keeps commas inside braces and brackets with their argument, and the text of a failure as the result',
      fn: async () => {
        expect(tracedCallOfLine(
          'execve("/nonexistent/program", ["a", "b, c"], 0x55d8997c2110 /* 2 vars */) = -1 ENOENT (No such file or directory)',
        ),)
          .toEqual({
            name: 'execve',
            args: [
              '"/nonexistent/program"',
              '["a", "b, c"]',
              '0x55d8997c2110 /* 2 vars */',
            ],
            result: '-1 ENOENT (No such file or directory)',
          },);
        expect(tracedCallOfLine(
          'fstat(3</work/a>, {st_mode=S_IFREG|0644, st_size=5, ...}) = 0',
        ),)
          .toEqual({
            name: 'fstat',
            args: [
              '3</work/a>',
              '{st_mode=S_IFREG|0644, st_size=5, ...}',
            ],
            result: '0',
          },);
      },
    },),
    it({
      name: 'reads a call with no argument',
      fn: async () => {
        expect(tracedCallOfLine('sync() = 0',),).toEqual({
          name: 'sync',
          args: [],
          result: '0',
        },);
      },
    },),
    it({
      name: 'calls no line about a signal or an exit a call',
      fn: async () => {
        for (const line of [
          '',
          '+++ exited with 0 +++',
          '--- SIGCHLD {si_signo=SIGCHLD, si_code=CLD_EXITED} ---',
        ])
          expect(tracedCallOfLine(line,),).toBe(NOT_A_CALL,);
      },
    },),
    it({
      name: 'refuses a line it cannot read to its result, rather than leave it out of the count',
      fn: async () => {
        for (const line of [
          'openat(AT_FDCWD</work>, "a',
          'read(3</work/a>, ""..., 8) 8',
          'no bracket here',
        ]) {
          expect(() => {
            tracedCallOfLine(line,);
          },)
            .toThrow(UnreadableTraceLineError,);
        }
      },
    },),
  ],
},);

await describe({
  name: textOfEscaped.name,
  children: [
    it({
      name: 'gives back the name from either way of writing it',
      fn: async () => {
        expect(textOfEscaped(AS_ARGUMENT,),).toBe(ODD,);
        expect(textOfEscaped(AFTER_DESCRIPTOR,),).toBe(ODD,);
      },
    },),
    it({
      name: 'reads a hexadecimal escape and a short octal one',
      fn: async () => {
        expect(textOfEscaped(String.raw`\x41\1\t`,),).toBe('A\u0001\t',);
      },
    },),
  ],
},);

await describe({
  name: pathOfDescriptor.name,
  children: [
    it({
      name: 'gives the path of a file descriptor and of the folder a relative path is read from',
      fn: async () => {
        expect(pathOfDescriptor(`20<${AFTER_DESCRIPTOR}>`,),).toBe(ODD,);
        expect(pathOfDescriptor('AT_FDCWD</work>',),).toBe('/work',);
        expect(pathOfDescriptor('3</work/gone>(deleted)',),).toBe('/work/gone',);
      },
    },),
    it({
      name: 'gives no path for a pipe, a bare number or an unclosed note',
      fn: async () => {
        for (const text of [
          '0<pipe:[1234]>',
          '-1',
          '3</work',
          'NULL',
        ])
          expect(pathOfDescriptor(text,),).toBe(NO_PATH,);
      },
    },),
  ],
},);

await describe({
  name: textOfQuoted.name,
  children: [
    it({
      name: 'gives the text of a quoted argument and no path for any other',
      fn: async () => {
        expect(textOfQuoted(`"${AS_ARGUMENT}"`,),).toBe(ODD,);
        expect(textOfQuoted('NULL',),).toBe(NO_PATH,);
        expect(textOfQuoted('"unclosed',),).toBe(NO_PATH,);
      },
    },),
  ],
},);
