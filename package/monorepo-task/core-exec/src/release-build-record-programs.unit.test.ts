/**
 Exercises the step programs of a release build that change or record the runner: `free-runner-disk-space.ts`,
 `record-rust-toolchain-of-container-image.ts` and `write-license-notices-of-program.ts`.

 `sudo`, `df`, `podman` and the released program are stand-ins that record their arguments; nothing is deleted and no
 container starts. The folders the disk step removes are made under the fixture root, so even a real `rm` would
 remove only fixture folders. The compiler report is `rustc --version --verbose`
 of rustc 1.102.0-nightly on x86_64 (read 2026-12-24, its commit and LLVM lines left out), and the notices' first line has
 the form of the file of the release ide-v0.2.0.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { createStepFixture, } from './github-actions-step-fixture.ts';
import {
  callsOf,
  runStepProgram,
  writeRecorder,
} from './recording-stand-in-programs-fixture.ts';

/**
 Names of folders under the fixture root that the disk step is given.
 */
const FOLDERS: readonly string[] = [
  'android',
  'dotnet',
];

/**
 The lines of the compiler's long version report that the step reads and writes.
 */
const RUSTC_REPORT = `rustc 1.102.0-nightly (2be539647 2026-11-29)
binary: rustc
host: x86_64-unknown-linux-gnu
release: 1.102.0-nightly
`;

/**
 The bounds the workflow gives each probe container.
 */
const BOUNDS: Readonly<Record<string, string>> = {
  CONTAINER_MEMORY: '12g',
  CONTAINER_CPUS: '4',
  CONTAINER_EXTRA_OPTIONS: '--pids-limit=1024  --security-opt=no-new-privileges',
};

/**
 Runs the disk step with stand-in `sudo` and `df`.

 @param options - The folders named and the status of `sudo`

 @returns What the step left and the calls of both

 @example
 ```ts
 const { run, sudo, } = await runDiskStep({ folders: ['/nonexistent/a',], },);
 ```
 */
async function runDiskStep(
  {
    folders,
    present = folders,
    sudoStatus = 0,
  }: {
    readonly folders: readonly string[];
    readonly present?: readonly string[];
    readonly sudoStatus?: number;
  },
) {
  await using fixture = await createStepFixture();
  /**
   The folders as the step sees them on this machine.
   */
  const paths: string[] = [];
  /**
   The folders made under the fixture root, which are the ones this machine has.
   */
  const presentPaths: string[] = [];
  for (const folder of folders) {
    /**
     The folder's path under the fixture root.
     */
    const path = join(
      fixture.root,
      folder,
    );
    paths.push(path,);
    if (present.includes(folder,)) presentPaths.push(path,);
  }
  await Promise.all(presentPaths.map(function makeFolder(path: string,) {
    return mkdir(
      path,
      { recursive: true, },
    );
  },),);
  await writeRecorder({
    fixture,
    name: 'sudo',
    body: `process.exitCode = ${String(sudoStatus,)};`,
  },);
  await writeRecorder({
    fixture,
    name: 'df',
  },);
  const run = await runStepProgram({
    fixture,
    program: 'free-runner-disk-space.ts',
    args: paths,
  },);
  return {
    run,
    paths,
    presentPaths,
    sudo: await callsOf({
      fixture,
      name: 'sudo',
    },),
    df: await callsOf({
      fixture,
      name: 'df',
    },),
  };
}

/**
 Runs the toolchain step with a stand-in `podman`.

 @param options - What the compiler reports and the status of a run

 @returns What the step left, the calls of `podman` and the file it wrote

 @example
 ```ts
 const { run, written, } = await runToolchainStep({ machine: 'x86_64', },);
 ```
 */
async function runToolchainStep(
  {
    machine = 'x86_64',
    runStatus = 0,
  }: {
    readonly machine?: string;
    readonly runStatus?: number;
  },
) {
  await using fixture = await createStepFixture();
  await writeRecorder({
    fixture,
    name: 'podman',
    body: `if (args[0] === 'run') { process.stdout.write(${JSON.stringify(RUSTC_REPORT,)}); process.exitCode = ${String(runStatus,)}; }`,
  },);
  await writeRecorder({
    fixture,
    name: 'df',
  },);
  /**
   Where the workflow has the line written.
   */
  const file = join(
    fixture.runnerTemp,
    'ide-meta',
    'rustc-x64.txt',
  );
  const run = await runStepProgram({
    fixture,
    program: 'record-rust-toolchain-of-container-image.ts',
    args: ['localhost/sample/release',],
    env: {
      ...BOUNDS,
      MACHINE: machine,
      TOOLCHAIN_FILE: file,
    },
  },);
  return {
    run,
    calls: await callsOf({
      fixture,
      name: 'podman',
    },),
    written: run.status === 0 ? await readFile(
      file,
      'utf8',
    ) : '',
  };
}

/**
 Runs the notices step over a stand-in program.

 @param options - The first line the program prints, its status, the optional prefix check and a notices file to compare
 with

 @returns What the step left and the bytes of the notices file

 @example
 ```ts
 const { run, bytes, } = await runNoticesStep({ first: 'Monochromatic IDE 1.2.3 carries these 1 license and notice texts, each in full below.', },);
 ```
 */
async function runNoticesStep(
  {
    first,
    status = 0,
    prefix = 'Monochromatic IDE 1.2.3 carries ',
    compareWith,
  }: {
    readonly first: string;
    readonly status?: number;
    readonly prefix?: string;
    readonly compareWith?: Buffer;
  },
) {
  await using fixture = await createStepFixture();
  // No recording stand-in: the program runs with an empty environment, which names no record folder. The two bytes after
  // the first line are no UTF-8 text, so a step that decoded and re-encoded the output would change them.
  await fixture.writeProgram({
    name: 'program',
    source: `process.stdout.write(Buffer.concat([Buffer.from(${JSON.stringify(`${first}\n`,)} + process.argv.slice(2).join(' ') + '\\n'), Buffer.from([255, 254])])); process.exitCode = ${String(status,)};`,
  },);
  /**
   Where the workflow has the notices written.
   */
  const notices = join(
    fixture.runnerTemp,
    'ide-assets',
    'notices.txt',
  );
  /**
   A notices file the program's output must equal, when one is given.
   */
  const compared = compareWith === undefined ? undefined : join(
    fixture.checkout,
    'expected-notices.txt',
  );
  if ((compared !== undefined) && (compareWith !== undefined)) {
    await writeFile(
      compared,
      compareWith,
    );
  }
  const run = await runStepProgram({
    fixture,
    program: 'write-license-notices-of-program.ts',
    env: {
      PROGRAM: join(
        fixture.root,
        'programs',
        'program',
      ),
      NOTICES_FILE: notices,
      ...(prefix === '' ? {} : { FIRST_LINE_PREFIX: prefix, }),
      ...(compared === undefined ? {} : { COMPARE_WITH: compared, }),
    },
  },);
  return {
    run,
    notices,
    bytes: run.status === 0 ? [...await readFile(notices,),] : [],
  };
}

await describe({
  name: 'release build record programs',
  children: [
    describe({
      name: 'free-runner-disk-space',
      children: [
        it({
          name: 'removes the named folders as root between two readings of the disk',
          fn: async function removes() {
            const { run, sudo, df, presentPaths, } = await runDiskStep({ folders: FOLDERS, },);
            expect(run.status,).toBe(0,);
            expect(sudo,).toEqual([
              [
                'rm',
                '--recursive',
                '--force',
                ...presentPaths,
              ],
            ],);
            expect(df,).toEqual([
              [
                '--human-readable',
                '/',
              ],
              [
                '--human-readable',
                '/',
              ],
            ],);
          },
        },),
        it({
          name: 'leaves out folders this machine does not have',
          fn: async function missing() {
            const { run, sudo, df, paths, presentPaths, } = await runDiskStep({
              folders: FOLDERS,
              present: ['android',],
            },);
            expect(run.status,).toBe(0,);
            expect(sudo,).toEqual([
              [
                'rm',
                '--recursive',
                '--force',
                ...presentPaths,
              ],
            ],);
            expect(presentPaths.length,).toBe(1,);
            expect(run.stdout,).toContain(`${paths[1] ?? ''} is not on this machine`,);
            expect(df.length,).toBe(2,);
          },
        },),
        it({
          name: 'removes nothing as root when none of the named folders is on this machine',
          fn: async function nonePresent() {
            const { run, sudo, df, } = await runDiskStep({
              folders: FOLDERS,
              present: [],
            },);
            expect(run.status,).toBe(0,);
            expect(sudo,).toEqual([],);
            expect(run.stdout,).toContain('none of the named folders is on this machine',);
            expect(df.length,).toBe(2,);
          },
        },),
        it({
          name: 'ends with the status of a removal that fails, without a second reading',
          fn: async function failedRemoval() {
            const { run, df, } = await runDiskStep({
              folders: FOLDERS,
              sudoStatus: 1,
            },);
            expect(run.status,).toBe(1,);
            expect(df.length,).toBe(1,);
          },
        },),
        it({
          name: 'runs nothing as root when no folder is named',
          fn: async function noFolder() {
            const { run, sudo, } = await runDiskStep({ folders: [], },);
            expect(run.status,).toBe(1,);
            expect(sudo,).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'record-rust-toolchain-of-container-image',
      children: [
        it({
          name: 'bounds both probes, limits open files on the first and writes the version line',
          fn: async function records() {
            const { run, calls, written, } = await runToolchainStep({},);
            expect(run.status,).toBe(0,);
            expect(written,).toBe('rustc 1.102.0-nightly (2be539647 2026-11-29)\n',);
            expect(run.stdout,).toContain('rustc host triple: x86_64-unknown-linux-gnu\n',);
            /**
             The bounds as one argument each.
             */
            const bounds = [
              '--memory=12g',
              '--cpus=4',
              '--pids-limit=1024',
              '--security-opt=no-new-privileges',
            ];
            expect(calls,).toEqual([
              ['--version',],
              [
                'run',
                '--rm',
                '--network=none',
                '--security-opt',
                'label=disable',
                ...bounds,
                '--ulimit',
                'nofile=4096:4096',
                'localhost/sample/release',
                'sh',
                '-c',
                'rustc --version --verbose && cargo --version && cargo-about --version',
              ],
              [
                'run',
                '--rm',
                '--network=none',
                ...bounds,
                '--security-opt',
                'label=disable',
                'localhost/sample/release',
                'rustc',
                '--version',
                '--verbose',
              ],
            ],);
          },
        },),
        it({
          name: 'fails an image whose compiler targets another machine',
          fn: async function otherMachine() {
            const { run, } = await runToolchainStep({ machine: 'aarch64', },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain("::error::The build image compiles for 'x86_64-unknown-linux-gnu', expected 'aarch64-unknown-linux-gnu'.",);
          },
        },),
        it({
          name: 'ends with the status of a container the runner refuses',
          fn: async function refusedContainer() {
            const { run, calls, } = await runToolchainStep({ runStatus: 126, },);
            expect(run.status,).toBe(126,);
            expect(calls.length,).toBe(2,);
          },
        },),
      ],
    },),
    describe({
      name: 'write-license-notices-of-program',
      children: [
        it({
          name: 'writes the bytes the program prints for --licenses, unchanged',
          fn: async function writes() {
            const first = 'Monochromatic IDE 1.2.3 carries these 1 license and notice texts, each in full below.';
            const { run, bytes, } = await runNoticesStep({ first, },);
            expect(run.status,).toBe(0,);
            expect(bytes,).toEqual([
              ...Buffer.from(`${first}\n--licenses\n`,),
              255,
              254,
            ],);
            expect(run.stdout,).toContain(`${first}\n`,);
          },
        },),
        it({
          name: 'fails notices that do not start with the version line of the release',
          fn: async function otherFirstLine() {
            const { run, } = await runNoticesStep({ first: 'Monochromatic IDE 1.2.4 carries these 1 license and notice texts.', },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain('::error::The notices file does not start with the version line.',);
          },
        },),
        it({
          name: 'accepts notices without a version line and compares them with the embedded notices when asked',
          fn: async function compares() {
            const first = 'Monochromatic System Monitor 1.2.3 carries these 1 license and notice texts.';
            const same = await runNoticesStep({
              first,
              prefix: '',
              compareWith: Buffer.concat([
                Buffer.from(`${first}\n--licenses\n`,),
                Buffer.from([255, 254,]),
              ],),
            },);
            expect(same.run.status,).toBe(0,);
            const other = await runNoticesStep({
              first,
              prefix: '',
              compareWith: Buffer.from('other notices\n',),
            },);
            expect(other.run.status,).toBe(1,);
          },
        },),
        it({
          name: 'ends with the status of a program that fails',
          fn: async function failingProgram() {
            const { run, } = await runNoticesStep({
              first: 'Monochromatic IDE 1.2.3 carries these 1 license and notice texts.',
              status: 7,
            },);
            expect(run.status,).toBe(7,);
          },
        },),
      ],
    },),
  ],
},);
