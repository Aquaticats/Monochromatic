/**
 Exercises the step programs a release build checks itself with: `check-runner-architecture.ts`,
 `check-tracked-files-unchanged.ts`, `check-program-version-line.ts` and `check-shared-libraries-and-glibc-floor.ts`,
 and the reading of `objdump` reports as built.

 The `objdump` lines are copied from `objdump --private-headers` and `objdump --dynamic-syms` of the executables of the
 release ide-v0.2.0 (GNU Binutils 2.47, read 2026-12-24); only the lines a test needs are kept. `git`, `file`,
 `objdump` and the program under `--version` are stand-ins; `sort` and `env` are the real ones.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { machine, } from 'node:os';
import { join, } from 'node:path';

import {
  glibcVersions,
  neededLibraries,
} from '../dist/final/node/testing-release-step-programs.mjs';
import { createStepFixture, } from './github-actions-step-fixture.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

//region Captured reports

/**
 The dynamic section's library lines of the x64 executable of ide-v0.2.0.
 */
const X64_PRIVATE_HEADERS = `Dynamic Section:
  NEEDED               libfontconfig.so.1
  NEEDED               libgcc_s.so.1
  NEEDED               libm.so.6
  NEEDED               libc.so.6
  NEEDED               ld-linux-x86-64.so.2
  FLAGS                0x0000000000000008
`;

/**
 The same lines of the arm64 executable of ide-v0.2.0.
 */
const ARM64_PRIVATE_HEADERS = `Dynamic Section:
  NEEDED               libfontconfig.so.1
  NEEDED               libgcc_s.so.1
  NEEDED               libm.so.6
  NEEDED               libc.so.6
  NEEDED               ld-linux-aarch64.so.1
  INIT                 0x0000000000178210
`;

/**
 Lines of the x64 executable's dynamic symbol table, with the newest version it names among them.
 */
const X64_DYNAMIC_SYMBOLS = `DYNAMIC SYMBOL TABLE:
0000000000000000      DF *UND*\t0000000000000000 (GLIBC_2.34) __libc_start_main
0000000000000000  w   D  *UND*\t0000000000000000              __gmon_start__
0000000000000000  w   DF *UND*\t0000000000000000 (GLIBC_2.2.5) __cxa_finalize
0000000000000000      DF *UND*\t0000000000000000 (GLIBC_2.14) memcpy
0000000000000000      DF *UND*\t0000000000000000 (GCC_3.0)    _Unwind_Resume
0000000000000000      DF *UND*\t0000000000000000 (GLIBC_2.3.4) sched_getaffinity
0000000000000000      DF *UND*\t0000000000000000 (GLIBC_2.39) pidfd_getpid
`;

/**
 What `EXPECTED_NEEDED` holds for x64, as the workflow's matrix spells it.
 */
const X64_NEEDED = 'ld-linux-x86-64.so.2 libc.so.6 libfontconfig.so.1 libgcc_s.so.1 libm.so.6';

//endregion Captured reports

/**
 Runs the library check over stand-in reports.

 @param options - What the reports say and what the workflow expects

 @returns What the step left

 @example
 ```ts
 const run = await runLibraryCheck({ floor: '2.39', },);
 ```
 */
async function runLibraryCheck(
  {
    headers = X64_PRIVATE_HEADERS,
    symbols = X64_DYNAMIC_SYMBOLS,
    needed = X64_NEEDED,
    floor = '2.39',
    objdumpStatus = 0,
  }: {
    readonly headers?: string;
    readonly symbols?: string;
    readonly needed?: string;
    readonly floor?: string;
    readonly objdumpStatus?: number;
  },
) {
  await using fixture = await createStepFixture();
  await writeRecorder({
    fixture,
    name: 'file',
  },);
  await writeRecorder({
    fixture,
    name: 'objdump',
    body: `process.stdout.write(args[0] === '--private-headers' ? ${JSON.stringify(headers,)} : ${JSON.stringify(symbols,)}); process.exitCode = ${String(objdumpStatus,)};`,
  },);
  return await runStepProgram({
    fixture,
    program: 'check-shared-libraries-and-glibc-floor.ts',
    env: {
      PROGRAM: 'dist/program',
      ARCH: 'x64',
      EXPECTED_NEEDED: needed,
      GLIBC_FLOOR: floor,
    },
  },);
}

/**
 Runs the tracked-files check with a stand-in `git`.

 @param options - What `git diff` ends with and what `git status` prints

 @returns What the step left and the calls `git` saw

 @example
 ```ts
 const { run, } = await runTrackedCheck({ status: ' M Cargo.lock\n', },);
 ```
 */
async function runTrackedCheck(
  {
    diffStatus = 0,
    status = '',
    args = ['package/ide/app/Cargo.lock',],
  }: {
    readonly diffStatus?: number;
    readonly status?: string;
    readonly args?: readonly string[];
  },
) {
  await using fixture = await createStepFixture();
  await writeRecorder({
    fixture,
    name: 'git',
    body: `if (args[0] === 'diff') process.exitCode = ${String(diffStatus,)}; else process.stdout.write(${JSON.stringify(status,)});`,
  },);
  const run = await runStepProgram({
    fixture,
    program: 'check-tracked-files-unchanged.ts',
    args,
  },);
  return {
    run,
    calls: await callsOf({
      fixture,
      name: 'git',
    },),
  };
}

/**
 Runs the version check over a stand-in program that shows whether a variable of the step reached it.

 @param options - The stand-in's exit status and the line expected

 @returns What the step left

 @example
 ```ts
 const run = await runVersionCheck({ expected: 'program 1.2.3', },);
 ```
 */
async function runVersionCheck(
  {
    expected,
    status = 0,
  }: {
    readonly expected: string;
    readonly status?: number;
  },
) {
  await using fixture = await createStepFixture();
  // No recording stand-in here: the program runs with an empty environment, which names no record folder.
  await fixture.writeProgram({
    name: 'program',
    source: `console.log(process.env.FROM_THE_STEP === undefined ? 'program 1.2.3' : 'program saw the step environment'); process.exitCode = ${String(status,)};`,
  },);
  return await runStepProgram({
    fixture,
    program: 'check-program-version-line.ts',
    env: {
      // The stand-ins' folder, which the runner puts first on PATH, holds the program.
      PROGRAM: join(
        fixture.root,
        'programs',
        'program',
      ),
      EXPECTED_VERSION_LINE: expected,
      FROM_THE_STEP: 'yes',
    },
  },);
}

await describe({
  name: 'release build check programs',
  children: [
    describe({
      name: 'check-runner-architecture',
      children: [
        [
          'passes on the machine the matrix names',
          machine(),
          0,
        ] as const,
        [
          'fails on another machine and names both',
          'a-machine-no-runner-is',
          1,
        ] as const,
      ].map(function architectureCase([title, expected, status,],) {
        return it({
          name: title,
          fn: async function runsCheck() {
            await using fixture = await createStepFixture();
            const run = await runStepProgram({
              fixture,
              program: 'check-runner-architecture.ts',
              env: {
                MACHINE: expected,
                ARCH: 'x64',
              },
            },);
            expect(run.status,).toBe(status,);
            expect(run.stdout,).toContain(`runner machine: ${machine()}, expected: ${expected}\n`,);
            expect(run.stdout.includes(`::error::The runner is ${machine()}, the matrix entry x64 expects ${expected}.`,),).toBe(status !== 0,);
          },
        },);
      },),
    },),
    describe({
      name: 'check-tracked-files-unchanged',
      children: [
        it({
          name: 'passes when neither the named files nor any tracked file changed',
          fn: async function unchanged() {
            const { run, calls, } = await runTrackedCheck({},);
            expect(run.status,).toBe(0,);
            expect(calls,).toEqual([
              [
                'diff',
                '--exit-code',
                '--',
                'package/ide/app/Cargo.lock',
              ],
              [
                'status',
                '--porcelain',
                '--untracked-files=no',
              ],
            ],);
          },
        },),
        it({
          name: 'ends with the status of git diff when a named file changed, before asking further',
          fn: async function lockChanged() {
            const { run, calls, } = await runTrackedCheck({ diffStatus: 1, },);
            expect(run.status,).toBe(1,);
            expect(calls.length,).toBe(1,);
          },
        },),
        it({
          name: 'fails and lists any other tracked file the build changed',
          fn: async function otherChanged() {
            const { run, } = await runTrackedCheck({ status: ' M package/ide/app/about.toml\n', },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain('::error::The build changed tracked files:\n M package/ide/app/about.toml\n',);
          },
        },),
        it({
          name: 'refuses to run without a named file',
          fn: async function noArgument() {
            const { run, calls, } = await runTrackedCheck({ args: [], },);
            expect(run.status,).toBe(1,);
            expect(calls,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'check-program-version-line',
      children: [
        it({
          name: 'passes the exact line, printed without any variable of the step',
          fn: async function exactLine() {
            const run = await runVersionCheck({ expected: 'program 1.2.3', },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toBe('program 1.2.3\n',);
          },
        },),
        it({
          name: 'fails another line and shows both',
          fn: async function otherLine() {
            const run = await runVersionCheck({ expected: 'program 1.2.4', },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain("::error::Expected 'program 1.2.4' from --version, got 'program 1.2.3'.",);
          },
        },),
        it({
          name: 'ends with the status of a program that fails',
          fn: async function failingProgram() {
            const run = await runVersionCheck({
              expected: 'program 1.2.3',
              status: 3,
            },);
            expect(run.status,).toBe(3,);
          },
        },),
      ],
    },),
    describe({
      name: neededLibraries.name,
      children: [
        it({
          name: 'sorts the libraries of both architectures as LC_ALL=C sort does',
          fn: async function bothArchitectures() {
            expect(neededLibraries(X64_PRIVATE_HEADERS,).join(' ',),).toBe(X64_NEEDED,);
            expect(neededLibraries(ARM64_PRIVATE_HEADERS,).join(' ',),)
              .toBe('ld-linux-aarch64.so.1 libc.so.6 libfontconfig.so.1 libgcc_s.so.1 libm.so.6',);
          },
        },),
      ],
    },),
    describe({
      name: glibcVersions.name,
      children: [
        it({
          name: 'reads each glibc version once and passes over other names',
          fn: async function versions() {
            expect(glibcVersions(X64_DYNAMIC_SYMBOLS,),).toEqual([
              '2.34',
              '2.2.5',
              '2.14',
              '2.3.4',
              '2.39',
            ],);
            // Made-up boundary inputs: a name without a digit, and a prefix at the end of the text.
            expect(glibcVersions('(GLIBC_PRIVATE) x (GLIBC_2.4) y (GLIBC_2.4) GLIBC_',),).toEqual(['2.4',],);
          },
        },),
      ],
    },),
    describe({
      name: 'check-shared-libraries-and-glibc-floor',
      children: [
        it({
          name: 'passes the promised libraries and a floor equal to the newest version',
          fn: async function passes() {
            const run = await runLibraryCheck({},);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain(`needed: ${X64_NEEDED} \n`,);
            expect(run.stdout,).toContain('newest glibc symbol version: 2.39\n',);
          },
        },),
        it({
          name: 'fails a library the install notes do not name',
          fn: async function newLibrary() {
            const run = await runLibraryCheck({
              headers: `${X64_PRIVATE_HEADERS}  NEEDED               libz.so.1\n`,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain(`::error::The x64 executable needs '${X64_NEEDED} libz.so.1 ', INSTALL.txt names '${X64_NEEDED} '.`,);
          },
        },),
        it({
          name: 'fails a glibc newer than the floor, comparing 2.4 as older than 2.39',
          fn: async function newerGlibc() {
            const run = await runLibraryCheck({ floor: '2.4', },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain('::error::The x64 executable needs glibc 2.39, INSTALL.txt names 2.4.',);
          },
        },),
        it({
          name: 'fails a report that names no glibc version',
          fn: async function noVersion() {
            const run = await runLibraryCheck({ symbols: 'DYNAMIC SYMBOL TABLE:\n', },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain('::error::objdump names no glibc symbol version',);
          },
        },),
        it({
          name: 'ends with the status of an objdump that fails',
          fn: async function failingObjdump() {
            const run = await runLibraryCheck({ objdumpStatus: 2, },);
            expect(run.status,).toBe(2,);
          },
        },),
      ],
    },),
  ],
},);
