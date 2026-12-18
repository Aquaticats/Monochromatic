/**
 Exercises the Windows program lookup and `cmd.exe` escaping the workflow step support uses to start a program.

 The lookup is driven with `platform: 'win32'` and disposable folders on this POSIX host, because a `.cmd` shim on
 `PATH` is what Node's Windows spawn cannot start without the shell. The quoting cases are the hostile words a
 `cmd.exe` command line must not read as syntax.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { mkdir, writeFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  escapeWindowsBatchArgument,
  escapeWindowsBatchFile,
  windowsProgramLaunch,
} from '../dist/final/node/testing-step-support.mjs';

//region The fixture's words

/**
 Platform the Windows rules apply on.
 */
const WINDOWS_PLATFORM = 'win32';

/**
 Platform that keeps the POSIX direct spawn.
 */
const LINUX_PLATFORM = 'linux';

/**
 Conventional Windows `PATHEXT`, in `cmd.exe` lookup order.
 */
const DEFAULT_PATH_EXTENSIONS = '.COM;.EXE;.BAT;.CMD';

/**
 One task line the workflow hands `task-run`.
 */
const TASK_WORD = '//package/oxlint-plugin/prefer-readonly-parameter-type:build:js:node';

/**
 One backslash character, built from its code point so no string literal needs an escape.
 */
const BACKSLASH = String.fromCodePoint(0x5C,);

/**
 Argument words and the `cmd.exe` command line word each becomes.
 */
const ARGUMENT_QUOTING_CASES = [
  ['plain', 'plain',],
  ['//package/logger/core:build', '//package/logger/core:build',],
  ['--budget', '--budget',],
  ['a b', '"a b"',],
  ['50%', '"50%%cd:~,%"',],
  ['a%PATH%b', '"a%%cd:~,%PATH%%cd:~,%b"',],
  ['say "hi"', '"say ""hi"""',],
  [`end${BACKSLASH}`, `"end${BACKSLASH}${BACKSLASH}"`,],
  [`a${BACKSLASH}"b`, `"a${BACKSLASH}${BACKSLASH}""b"`,],
  ['a&b|c', '"a&b|c"',],
  ['', '""',],
  ['tab\tinside', '"tab\tinside"',],
  ['café', 'café',],
] as const satisfies readonly (readonly [string, string])[];

/**
 File paths and the escaped path `cmd.exe` reads for each.
 */
const FILE_ESCAPING_CASES = [
  [String.raw`C:\tools\task-run.cmd`, String.raw`C:\tools\task-run.cmd`,],
  [String.raw`C:\Program Files\task-run.cmd`, String.raw`C:\Program^ Files\task-run.cmd`,],
  ['/a&b/task-run.cmd', '/a^&b/task-run.cmd',],
  ['/a(b)/task-run.cmd', '/a^(b^)/task-run.cmd',],
  ['a^b', 'a^^b',],
  ['a%b', 'a^%b',],
  ['a!b', 'a^!b',],
  ['a"b', 'a^"b',],
  ['a`b', 'a^`b',],
  ['a|b', 'a^|b',],
] as const satisfies readonly (readonly [string, string])[];

//endregion The fixture's words

//region Writing stand-in programs

/**
 Writes an empty file the lookup can find.

 @param path - file to create

 @param content - text to write, empty when left out

 @example
 ```ts
 await touchFile(join(baseDirectory, 'fixture', 'task-run.CMD'));
 ```
 */
async function touchFile(path: string, content = '',): Promise<void> {
  await writeFile(
    path,
    content,
    'utf8',
  );
}

//endregion Writing stand-in programs

await describe({
  name: '',
  children: [
    describe({
      name: windowsProgramLaunch.name,
      children: [
        it({
          name: 'starts a Windows batch shim through the shell, the shape that fails as spawn task-run ENOENT',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'windows-program-', },);
            /**
             Path of the batch shim the task CLI setup writes on Windows.
             */
            const shim = join(
              directory.path,
              'task-run.CMD',
            );
            await touchFile(shim,);
            /**
             What the lookup asks spawn to start.
             */
            const launch = await windowsProgramLaunch({
              file: 'task-run',
              args: [TASK_WORD,],
              cwd: directory.path,
              environment: { PATH: directory.path, PATHEXT: DEFAULT_PATH_EXTENSIONS, },
              platform: WINDOWS_PLATFORM,
            },);
            expect(launch,).toStrictEqual({
              file: `${shim} ${TASK_WORD}`,
              args: [],
              shell: true,
            },);
          },
        },),
        it({
          name: 'starts a Windows executable image directly when PATH holds its .EXE',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'windows-program-', },);
            /**
             Path of the native program the lookup reaches.
             */
            const nodePath = join(
              directory.path,
              'node.EXE',
            );
            await touchFile(nodePath,);
            /**
             What the lookup asks spawn to start.
             */
            const launch = await windowsProgramLaunch({
              file: 'node',
              args: ['--version',],
              cwd: directory.path,
              environment: { PATH: directory.path, PATHEXT: DEFAULT_PATH_EXTENSIONS, },
              platform: WINDOWS_PLATFORM,
            },);
            expect(launch,).toStrictEqual({
              file: nodePath,
              args: ['--version',],
              shell: false,
            },);
          },
        },),
        it({
          name: 'follows PATHEXT order when one folder holds both a batch shim and an executable image',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'windows-program-', },);
            /**
             The batch shim, which the default order reaches after the executable image.
             */
            const batch = join(
              directory.path,
              'tool.CMD',
            );
            /**
             The executable image, which the default order reaches first.
             */
            const image = join(
              directory.path,
              'tool.EXE',
            );
            await Promise.all([
              touchFile(batch,),
              touchFile(image,),
            ],);
            /**
             The lookup under the conventional order.
             */
            const conventional = await windowsProgramLaunch({
              file: 'tool',
              args: [],
              cwd: directory.path,
              environment: { PATH: directory.path, PATHEXT: DEFAULT_PATH_EXTENSIONS, },
              platform: WINDOWS_PLATFORM,
            },);
            expect(conventional,).toStrictEqual({
              file: image,
              args: [],
              shell: false,
            },);
            /**
             The lookup when PATHEXT names the batch extension first.
             */
            const batchFirst = await windowsProgramLaunch({
              file: 'tool',
              args: [],
              cwd: directory.path,
              environment: { PATH: directory.path, PATHEXT: '.CMD;.EXE', },
              platform: WINDOWS_PLATFORM,
            },);
            expect(batchFirst,).toStrictEqual({
              file: batch,
              args: [],
              shell: true,
            },);
          },
        },),
        it({
          name: 'leaves a missing program to the direct spawn so the step reports status 127',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'windows-program-', },);
            /**
             What the lookup asks spawn to start when PATH holds no candidate.
             */
            const launch = await windowsProgramLaunch({
              file: 'task-run',
              args: [TASK_WORD,],
              cwd: directory.path,
              environment: { PATH: directory.path, PATHEXT: DEFAULT_PATH_EXTENSIONS, },
              platform: WINDOWS_PLATFORM,
            },);
            expect(launch,).toStrictEqual({
              file: 'task-run',
              args: [TASK_WORD,],
              shell: false,
            },);
          },
        },),
        it({
          name: 'finds a quoted PATH folder and escapes a batch shim path holding cmd.exe syntax',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'windows-program-', },);
            /**
             Folder whose name holds a space, which `cmd.exe` reads as a word boundary unless escaped.
             */
            const spaced = join(
              directory.path,
              'task runner',
            );
            await mkdir(spaced,);
            /**
             Path of the batch shim inside the spaced folder.
             */
            const shim = join(
              spaced,
              'task-run.CMD',
            );
            await touchFile(shim,);
            /**
             What the lookup asks spawn to start from a quoted PATH folder.
             */
            const launch = await windowsProgramLaunch({
              file: 'task-run',
              args: [TASK_WORD,],
              cwd: directory.path,
              environment: { PATH: `"${spaced}"`, PATHEXT: DEFAULT_PATH_EXTENSIONS, },
              platform: WINDOWS_PLATFORM,
            },);
            expect(launch,).toStrictEqual({
              file: `${escapeWindowsBatchFile(shim,)} ${TASK_WORD}`,
              args: [],
              shell: true,
            },);
            expect(launch.file,).toContain('task^ runner',);
          },
        },),
        it({
          name: 'resolves a path-qualified batch shim and executable image by its own path',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'windows-program-', },);
            /**
             The path-qualified batch shim.
             */
            const batch = join(
              directory.path,
              'task-run.CMD',
            );
            /**
             The path-qualified executable image.
             */
            const image = join(
              directory.path,
              'tool.EXE',
            );
            await Promise.all([
              touchFile(batch,),
              touchFile(image,),
            ],);
            expect(await windowsProgramLaunch({
              file: batch,
              args: ['a b',],
              cwd: directory.path,
              environment: {},
              platform: WINDOWS_PLATFORM,
            },),).toStrictEqual({
              file: `${batch} "a b"`,
              args: [],
              shell: true,
            },);
            expect(await windowsProgramLaunch({
              file: image,
              args: ['--version',],
              cwd: directory.path,
              environment: {},
              platform: WINDOWS_PLATFORM,
            },),).toStrictEqual({
              file: image,
              args: ['--version',],
              shell: false,
            },);
          },
        },),
        it({
          name: 'keeps POSIX programs unchanged even when a batch shim of that name sits on PATH',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'windows-program-', },);
            await touchFile(join(
              directory.path,
              'task-run',
            ),);
            await touchFile(join(
              directory.path,
              'task-run.CMD',
            ),);
            expect(await windowsProgramLaunch({
              file: 'task-run',
              args: [TASK_WORD,],
              cwd: directory.path,
              environment: { PATH: directory.path, },
              platform: LINUX_PLATFORM,
            },),).toStrictEqual({
              file: 'task-run',
              args: [TASK_WORD,],
              shell: false,
            },);
          },
        },),
      ],
    },),
    describe({
      name: escapeWindowsBatchArgument.name,
      children: ARGUMENT_QUOTING_CASES.map(function tableCase([argument, expected,]: readonly [string, string],) {
        return it({
          name: `quotes ${JSON.stringify(argument,)} as ${JSON.stringify(expected,)}`,
          fn: async function quotes(): Promise<void> {
            expect(escapeWindowsBatchArgument(argument,),).toBe(expected,);
          },
        },);
      },),
    },),
    describe({
      name: escapeWindowsBatchFile.name,
      children: FILE_ESCAPING_CASES.map(function tableCase([file, expected,]: readonly [string, string],) {
        return it({
          name: `escapes ${JSON.stringify(file,)} as ${JSON.stringify(expected,)}`,
          fn: async function escapes(): Promise<void> {
            expect(escapeWindowsBatchFile(file,),).toBe(expected,);
          },
        },);
      },),
    },),
    describe({
      name: 'a batch shim with hostile argument words',
      children: [
        it({
          name: 'escapes every argument word on the cmd.exe command line',
          fn: async () => {
            await using directory = await usingTempDirectory({ prefix: 'windows-program-', },);
            /**
             Path of the batch shim.
             */
            const shim = join(
              directory.path,
              'task-run.CMD',
            );
            await touchFile(shim,);
            expect(await windowsProgramLaunch({
              file: 'task-run',
              args: ['a b', '50%', 'say "hi"', 'a&b|c',],
              cwd: directory.path,
              environment: { PATH: directory.path, PATHEXT: DEFAULT_PATH_EXTENSIONS, },
              platform: WINDOWS_PLATFORM,
            },),).toStrictEqual({
              file: `${shim} "a b" "50%%cd:~,%" "say ""hi""" "a&b|c"`,
              args: [],
              shell: true,
            },);
          },
        },),
      ],
    },),
  ],
},);
