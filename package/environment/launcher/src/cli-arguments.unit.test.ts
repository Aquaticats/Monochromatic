/**
 Tests parsing the launcher command line.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  LauncherUsageError,
  parseLauncherArguments,
} from '../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    describe({
      name: parseLauncherArguments.name,
      children: [
        it({
          name: 'parses exec with a program and arguments',
          fn: async () => {
            expect(
              parseLauncherArguments({
                argv: ['exec', '--', 'node', '--version',],
              },),
            ).toEqual({
              kind: 'exec',
              program: 'node',
              args: ['--version',],
            },);
          },
        },),
        it({
          name: 'parses shell with both option spellings',
          fn: async () => {
            expect(
              parseLauncherArguments({ argv: ['shell', '--shell', 'bash',], },),
            ).toEqual({ kind: 'shell', shell: 'bash', },);
            expect(
              parseLauncherArguments({ argv: ['shell', '--shell=fish',], },),
            ).toEqual({ kind: 'shell', shell: 'fish', },);
          },
        },),
        it({
          name: 'parses help spellings',
          fn: async () => {
            expect(parseLauncherArguments({ argv: ['--help',], },),).toEqual({ kind: 'help', },);
            expect(parseLauncherArguments({ argv: ['-h',], },),).toEqual({ kind: 'help', },);
          },
        },),
        it({
          name: 'refuses a missing command, unknown command and help with extra words',
          fn: async () => {
            const cases: readonly (readonly string[])[] = [
              [],
              ['nope',],
              ['--help', 'more',],
            ];
            for (const argv of cases) {
              let caught: unknown;
              try {
                parseLauncherArguments({ argv, },);
              }
              catch (error) {
                caught = error;
              }
              expect(caught,).toBeInstanceOf(LauncherUsageError,);
            }
          },
        },),
        it({
          name: 'refuses exec without the delimiter or without a program',
          fn: async () => {
            for (const argv of [['exec',], ['exec', 'node',], ['exec', '--',],]) {
              let caught: unknown;
              try {
                parseLauncherArguments({ argv, },);
              }
              catch (error) {
                caught = error;
              }
              expect(caught,).toBeInstanceOf(LauncherUsageError,);
            }
          },
        },),
        it({
          name: 'refuses malformed and unsupported shell options',
          fn: async () => {
            const cases: readonly (readonly string[])[] = [
              ['shell',],
              ['shell', '--shell',],
              ['shell', '--shell=zsh',],
              ['shell', '--shell', 'zsh',],
              ['shell', '--other', 'bash',],
              ['shell', '--shell', 'bash', 'extra',],
            ];
            for (const argv of cases) {
              let caught: unknown;
              try {
                parseLauncherArguments({ argv, },);
              }
              catch (error) {
                caught = error;
              }
              expect(caught,).toBeInstanceOf(LauncherUsageError,);
            }
          },
        },),
      ],
    },),
  ],
},);
