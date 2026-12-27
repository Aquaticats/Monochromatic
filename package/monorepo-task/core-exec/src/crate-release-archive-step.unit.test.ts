/**
 Exercises the build job's step program `crate-release-archive-step.ts` through subprocesses, as the workflow starts it:
 the real `tar`, and stand-ins for `cargo`, `rustc`, `7z`, `file`, `readelf` and `sudo`.

 The source file is run, not a built copy of it: the workflow runs it with the runner's Node and no installed
 dependencies, so the checked-in TypeScript is the artifact that ships.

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

import { aptGetUpdateArgumentsForUbuntuPackageLists, } from '../dist/final/node/ci-push-checks-testing.mjs';
import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { writeScript, } from './github-actions-step-fixture-process.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region The program, one crate and its stand-ins

/**
 The step program under test.
 */
const PROGRAM = join(
  import.meta.dirname,
  'crate-release-archive-step.ts',
);

/**
 The crate folder of these tests, below the checkout.
 */
const DIRECTORY = 'package/a/cli';

/**
 The Linux target most tests package.
 */
const LINUX = 'x86_64-unknown-linux-gnu';

/**
 A Windows target, whose archive is a `.zip`.
 */
const WINDOWS = 'x86_64-pc-windows-msvc';

/**
 The version the built binary of these tests reports.
 */
const VERSION = '1.0.0';

/**
 The sources of the planner that makes every matrix entry of a publish run from the crate registry.
 */
const PLANNER_SOURCES = new URL(
  '../../../crate-release/cli/src/',
  import.meta.url,
).href;

/**
 Node source that reads a registry and prints the build matrix entries the detect job plans for its crate `a`. It is run
 as its own program, as the detect job runs the planner, and the entries reach the step as JSON, as in the workflow.
 */
const PLAN_SCRIPT = `
const [sources, registryText] = process.argv.slice(1);
const { parseCrateRegistry } = await import(sources + 'crate-registry.ts');
const { planPublish } = await import(sources + 'publish-plan.ts');
const plan = await planPublish({
  registry: parseCrateRegistry(registryText),
  detection: {
    crates: new Map([['a', { shouldPublish: true, version: '${VERSION}', goesToCratesIo: true, beforeVersion: '' }]]),
    failedCrates: [],
  },
  dryRun: true,
  tagExists: async () => ({ found: true, value: false }),
  repositoryFiles: { filesOf: () => ({ pinFiles: [], lockDirectories: [] }) },
});
process.stdout.write(JSON.stringify(plan.builds));
`;

/**
 A matrix entry as the detect job plans it for one build.

 @param target - Rust target

 @param changes - Fields a test sets differently

 @returns The entry

 @example
 ```ts
 buildLeg({ target: LINUX, },);
 ```
 */
function buildLeg(
  {
    target,
    changes = {},
  }: {
    readonly target: string;
    readonly changes?: Readonly<Record<string, unknown>>;
  },
): Readonly<Record<string, unknown>> {
  /**
   Folder the archive holds.
   */
  const stage = `a-${VERSION}-${target}`;
  return {
    crate: 'a',
    version: VERSION,
    directory: DIRECTORY,
    sourcePackage: false,
    bins: ['a',],
    target,
    runner: 'ubuntu-24.04',
    stage,
    archive: `${stage}${target.includes('windows',) ? '.zip' : '.tar.gz'}`,
    systemPackages: [],
    lockedBuild: true,
    muslCompiler: true,
    checksStaticMusl: true,
    checksNoVisualCppRuntime: false,
    smoke: 'version-line',
    licenses: true,
    readmeOptional: false,
    ...changes,
  };
}

/**
 A stand-in program that records its arguments and the musl compiler variables, then runs extra code.

 @param name - Record basename

 @param body - Node source run after the record

 @returns The script source

 @example
 ```ts
 recorder({ name: 'cargo', body: '', },);
 ```
 */
function recorder(
  {
    name,
    body = '',
  }: {
    readonly name: string;
    readonly body?: string;
  },
): string {
  return `
const fs = require('node:fs');
const path = require('node:path');
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${name}.jsonl'), JSON.stringify({ args: process.argv.slice(2), cwd: process.cwd(), cc: process.env.CC_x86_64_unknown_linux_musl ?? '' }) + '\\n');
${body}
`;
}

/**
 Stand-in `7z`: `a <archive> <folder>` keeps a copy of the folder beside the archive name, and `x <archive> -o<into>`
 copies it out, so the zip route runs without 7-Zip.
 */
const FAKE_SEVEN_ZIP = `
const fs = require('node:fs');
const [command, archive, second] = process.argv.slice(2);
if (command === 'a') {
  fs.cpSync(second, archive + '.held/' + second, { recursive: true });
  fs.writeFileSync(archive, 'stand-in zip');
} else {
  fs.cpSync(archive + '.held', second.slice('-o'.length), { recursive: true });
}
`;

/**
 What the records hold for one stand-in.

 @param fixture - The disposable runner

 @param name - Record basename

 @returns One parsed object per run

 @example
 ```ts
 await runsOf({ fixture, name: 'cargo', },);
 ```
 */
async function runsOf(
  {
    fixture,
    name,
  }: {
    readonly fixture: StepFixture;
    readonly name: string;
  },
): Promise<readonly { readonly args: readonly string[]; readonly cwd: string; readonly cc: string; }[]> {
  /**
   The record text.
   */
  const text = await readFile(
    join(
      fixture.records,
      `${name}.jsonl`,
    ),
    'utf8',
  );
  return text.split('\n',)
    .filter(function isLine(line,) {
      return line !== '';
    },)
    .map(function parse(line,) {
      return JSON.parse(line,) as {
        readonly args: readonly string[];
        readonly cwd: string;
        readonly cc: string;
      };
    },);
}

/**
 Writes the crate's files and its built binary into the checkout.

 @param fixture - The disposable runner

 @param target - Rust target of the built binary

 @param line - What the binary prints

 @param readme - Whether the crate has a README

 @param others - Further binaries cargo leaves beside `a`, each printing its name and the version

 @example
 ```ts
 await writeCrate({ fixture, target: LINUX, line: 'a 1.0.0', },);
 ```
 */
async function writeCrate(
  {
    fixture,
    target,
    line,
    readme = true,
    others = [],
  }: {
    readonly fixture: StepFixture;
    readonly target: string;
    readonly line: string;
    readonly readme?: boolean;
    readonly others?: readonly string[];
  },
): Promise<void> {
  /**
   The crate folder.
   */
  const crate = join(
    fixture.checkout,
    DIRECTORY,
  );
  /**
   Where cargo leaves the binary.
   */
  const release = join(
    crate,
    'target',
    target,
    'release',
  );
  await mkdir(
    release,
    { recursive: true, },
  );
  await mkdir(
    join(
      crate,
      'LICENSES',
    ),
    { recursive: true, },
  );
  await Promise.all([
    writeFile(
      join(
        crate,
        'LICENSES/LGPL-3.0-or-later.txt',
      ),
      'lgpl\n',
    ),
    writeFile(
      join(
        crate,
        'LICENSES/GPL-3.0-or-later.txt',
      ),
      'gpl\n',
    ),
    ...(readme ? [writeFile(
      join(
        crate,
        'README.md',
      ),
      'readme\n',
    ),] : []),
    writeScript({
      path: join(
        release,
        target.includes('windows',) ? 'a.exe' : 'a',
      ),
      source: `console.log(${JSON.stringify(line,)});\n`,
    },),
    ...others.map(async function writeOther(bin,) {
      await writeScript({
        path: join(
          release,
          bin,
        ),
        source: `console.log(${JSON.stringify(`${bin} ${VERSION}`,)});\n`,
      },);
    },),
  ],);
}

/**
 The one build matrix entry the detect job plans for a Linux archive of a crate whose registry entry lists the given
 `checkBins`.

 @param fixture - The disposable runner

 @param checkBins - Binaries the registry entry names

 @returns The planned entry

 @example
 ```ts
 await plannedBuild({ fixture, checkBins: ['a',], },);
 ```
 */
async function plannedBuild(
  {
    fixture,
    checkBins,
  }: {
    readonly fixture: StepFixture;
    readonly checkBins: readonly string[];
  },
): Promise<Readonly<Record<string, unknown>>> {
  /**
   What the planner printed.
   */
  const run = await fixture.run({
    command: [
      process.execPath,
      '--input-type=module-typescript',
      '--eval',
      PLAN_SCRIPT,
      PLANNER_SOURCES,
      JSON.stringify({
        a: {
          crateDir: DIRECTORY,
          scope: 'a',
          checkBins,
          githubRelease: { builds: { [LINUX]: 'ubuntu-24.04', }, },
        },
      },),
    ],
    env: {},
  },);
  expect(run.status,).toBe(0,);
  /**
   The build entries of the plan.
   */
  const builds = JSON.parse(run.stdout,) as readonly Readonly<Record<string, unknown>>[];
  expect(builds,).toHaveLength(1,);
  return builds[0] ?? {};
}

/**
 Runs one subcommand with a matrix entry.

 @param fixture - The disposable runner

 @param step - Subcommand

 @param leg - Matrix entry

 @param env - More environment variables

 @returns What the step left

 @example
 ```ts
 await runArchiveStep({ fixture, step: 'package', leg, },);
 ```
 */
async function runArchiveStep(
  {
    fixture,
    step,
    leg,
    env = {},
  }: {
    readonly fixture: StepFixture;
    readonly step: string;
    readonly leg: Readonly<Record<string, unknown>>;
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
      step,
    ],
    env: {
      LEG: JSON.stringify(leg,),
      ...env,
    },
  },);
}

/**
 The members a gzip archive lists, in name order.

 @param fixture - The disposable runner

 @param archive - Archive path below the checkout

 @returns The member names

 @example
 ```ts
 await membersOf({ fixture, archive: 'dist/a.tar.gz', },);
 ```
 */
async function membersOf(
  {
    fixture,
    archive,
  }: {
    readonly fixture: StepFixture;
    readonly archive: string;
  },
): Promise<readonly string[]> {
  /**
   What `tar` listed.
   */
  const run = await fixture.run({
    command: [
      '/usr/bin/tar',
      '--list',
      '--gzip',
      '--file',
      archive,
    ],
    env: {},
  },);
  return run.stdout
    .split('\n',)
    .filter(function isMember(name,) {
      return (name !== '') && (!name.endsWith('/',));
    },)
    .toSorted();
}

//endregion The program, one crate and its stand-ins

await describe({
  name: 'crate release archive step program',
  children: [
    describe({
      name: 'package and verify',
      children: [
        it({
          name: 'packs the binary, the README and the licenses into the folder of the binstall layout, and verifies them',
          fn: async () => {
            await using fixture = await createStepFixture();
            await writeCrate({
              fixture,
              target: LINUX,
              line: `a ${VERSION}`,
            },);
            const leg = buildLeg({ target: LINUX, },);
            const packaged = await runArchiveStep({
              fixture,
              step: 'package',
              leg,
            },);
            expect(packaged.stderr,).toBe('',);
            expect(packaged.status,).toBe(0,);
            const archive = `dist/a-${VERSION}-${LINUX}.tar.gz`;
            expect(packaged.githubOutput,).toBe(`archive_path=${archive}\narchive_name=a-${VERSION}-${LINUX}.tar.gz\n`,);
            expect(await membersOf({
              fixture,
              archive,
            },),).toEqual([
              `a-${VERSION}-${LINUX}/LICENSES/GPL-3.0-or-later.txt`,
              `a-${VERSION}-${LINUX}/LICENSES/LGPL-3.0-or-later.txt`,
              `a-${VERSION}-${LINUX}/README.md`,
              `a-${VERSION}-${LINUX}/a`,
            ],);
            const verified = await runArchiveStep({
              fixture,
              step: 'verify',
              leg,
              env: { ARCHIVE_PATH: archive, },
            },);
            expect(verified.status,).toBe(0,);
            expect(verified.stdout,).toContain(`extracted binary: a ${VERSION}`,);
          },
        },),
        it({
          name: 'refuses an archive whose binary reports another version than the release',
          fn: async () => {
            await using fixture = await createStepFixture();
            await writeCrate({
              fixture,
              target: LINUX,
              line: 'a 0.9.0',
            },);
            const leg = buildLeg({ target: LINUX, },);
            await runArchiveStep({
              fixture,
              step: 'package',
              leg,
            },);
            const verified = await runArchiveStep({
              fixture,
              step: 'verify',
              leg,
              env: { ARCHIVE_PATH: `dist/a-${VERSION}-${LINUX}.tar.gz`, },
            },);
            expect(verified.status,).toBe(1,);
            expect(verified.stderr,).toContain('a 0.9.0',);
          },
        },),
        it({
          name: 'refuses an archive that lacks a license the entry promises',
          fn: async () => {
            await using fixture = await createStepFixture();
            await writeCrate({
              fixture,
              target: LINUX,
              line: `a ${VERSION}`,
            },);
            await runArchiveStep({
              fixture,
              step: 'package',
              leg: buildLeg({
                target: LINUX,
                changes: { licenses: false, },
              },),
            },);
            const verified = await runArchiveStep({
              fixture,
              step: 'verify',
              leg: buildLeg({ target: LINUX, },),
              env: { ARCHIVE_PATH: `dist/a-${VERSION}-${LINUX}.tar.gz`, },
            },);
            expect(verified.status,).toBe(1,);
            expect(verified.stderr,).toContain('LICENSES/LGPL-3.0-or-later.txt',);
          },
        },),
        it({
          name: 'releases a crate without a README only where the entry says the README is optional',
          fn: async () => {
            await using fixture = await createStepFixture();
            await writeCrate({
              fixture,
              target: LINUX,
              line: `a ${VERSION}`,
              readme: false,
            },);
            const required = await runArchiveStep({
              fixture,
              step: 'package',
              leg: buildLeg({
                target: LINUX,
                changes: { licenses: false, },
              },),
            },);
            expect(required.status,).not.toBe(0,);
            const optional = buildLeg({
              target: LINUX,
              changes: {
                licenses: false,
                readmeOptional: true,
              },
            },);
            const packaged = await runArchiveStep({
              fixture,
              step: 'package',
              leg: optional,
            },);
            expect(packaged.status,).toBe(0,);
            expect(await membersOf({
              fixture,
              archive: `dist/a-${VERSION}-${LINUX}.tar.gz`,
            },),).toEqual([`a-${VERSION}-${LINUX}/a`,],);
            const verified = await runArchiveStep({
              fixture,
              step: 'verify',
              leg: optional,
              env: { ARCHIVE_PATH: `dist/a-${VERSION}-${LINUX}.tar.gz`, },
            },);
            expect(verified.status,).toBe(0,);
          },
        },),
        it({
          name: 'packs a Windows target as a .zip holding a.exe, through 7z',
          fn: async () => {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: '7z',
              source: FAKE_SEVEN_ZIP,
            },);
            await writeCrate({
              fixture,
              target: WINDOWS,
              line: `a ${VERSION}`,
            },);
            const leg = buildLeg({ target: WINDOWS, },);
            const packaged = await runArchiveStep({
              fixture,
              step: 'package',
              leg,
            },);
            expect(packaged.status,).toBe(0,);
            const archive = `dist/a-${VERSION}-${WINDOWS}.zip`;
            expect(packaged.githubOutput,).toContain(`archive_path=${archive}\n`,);
            const verified = await runArchiveStep({
              fixture,
              step: 'verify',
              leg,
              env: { ARCHIVE_PATH: join(
                fixture.checkout,
                archive,
              ), },
            },);
            expect(verified.stderr,).toBe('',);
            expect(verified.status,).toBe(0,);
          },
        },),
        it({
          name: 'checks the Git wrapper\'s extracted executable with release_smoke instead of a version line',
          fn: async () => {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'cargo',
              source: recorder({ name: 'cargo', },),
            },);
            await writeCrate({
              fixture,
              target: LINUX,
              line: 'unused',
            },);
            const leg = buildLeg({
              target: LINUX,
              changes: {
                smoke: 'git-policy-release-smoke',
                licenses: false,
              },
            },);
            await runArchiveStep({
              fixture,
              step: 'package',
              leg,
            },);
            const verified = await runArchiveStep({
              fixture,
              step: 'verify',
              leg,
              env: { ARCHIVE_PATH: `dist/a-${VERSION}-${LINUX}.tar.gz`, },
            },);
            expect(verified.status,).toBe(0,);
            const [run,] = await runsOf({
              fixture,
              name: 'cargo',
            },);
            const args = run?.args ?? [];
            expect(args.slice(
              0,
              args.indexOf('--binary',),
            ),).toEqual([
              'run',
              '--locked',
              '--quiet',
              '--manifest-path',
              'package/git-policy/cli.container-tests/Cargo.toml',
              '--bin',
              'release_smoke',
              '--',
            ],);
            expect(args[args.indexOf('--binary',) + 1],).toContain(`a-${VERSION}-${LINUX}/a`,);
            expect(args.at(-1,),).toBe(VERSION,);
          },
        },),
      ],
    },),
    describe({
      name: 'the binaries of a registry entry',
      children: [
        it({
          name: 'builds and packs exactly the binaries the entry\'s checkBins names, through the detect job\'s own plan',
          fn: async () => {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'cargo',
              source: recorder({ name: 'cargo', },),
            },);
            // Cargo also left a binary the entry does not name, which no archive may hold.
            await writeCrate({
              fixture,
              target: LINUX,
              line: `a ${VERSION}`,
              others: [
                'a-helper',
                'a-unlisted',
              ],
            },);
            const leg = await plannedBuild({
              fixture,
              checkBins: [
                'a',
                'a-helper',
              ],
            },);
            const built = await runArchiveStep({
              fixture,
              step: 'build',
              leg,
            },);
            expect(built.status,).toBe(0,);
            const [cargo,] = await runsOf({
              fixture,
              name: 'cargo',
            },);
            expect(cargo?.args,).toEqual([
              'build',
              '--release',
              '--locked',
              '--target',
              LINUX,
              '--bin',
              'a',
              '--bin',
              'a-helper',
            ],);
            const packaged = await runArchiveStep({
              fixture,
              step: 'package',
              leg,
            },);
            expect(packaged.status,).toBe(0,);
            const archive = `dist/a-${VERSION}-${LINUX}.tar.gz`;
            expect(await membersOf({
              fixture,
              archive,
            },),).toEqual([
              `a-${VERSION}-${LINUX}/LICENSES/GPL-3.0-or-later.txt`,
              `a-${VERSION}-${LINUX}/LICENSES/LGPL-3.0-or-later.txt`,
              `a-${VERSION}-${LINUX}/README.md`,
              `a-${VERSION}-${LINUX}/a`,
              `a-${VERSION}-${LINUX}/a-helper`,
            ],);
            const verified = await runArchiveStep({
              fixture,
              step: 'verify',
              leg,
              env: { ARCHIVE_PATH: archive, },
            },);
            expect(verified.status,).toBe(0,);
            expect(verified.stdout,).toBe(`extracted binary: a ${VERSION}\nextracted binary: a-helper ${VERSION}\n`,);
            const smoked = await runArchiveStep({
              fixture,
              step: 'smoke',
              leg,
            },);
            expect(smoked.status,).toBe(0,);
            expect(smoked.stdout,).toContain(`want: a-helper ${VERSION}`,);
          },
        },),
        it({
          name: 'refuses an archive that lacks one of the entry\'s binaries, naming it',
          fn: async () => {
            await using fixture = await createStepFixture();
            await writeCrate({
              fixture,
              target: LINUX,
              line: `a ${VERSION}`,
              others: ['a-helper',],
            },);
            await runArchiveStep({
              fixture,
              step: 'package',
              leg: buildLeg({ target: LINUX, },),
            },);
            const verified = await runArchiveStep({
              fixture,
              step: 'verify',
              leg: buildLeg({
                target: LINUX,
                changes: { bins: [
                  'a',
                  'a-helper',
                ], },
              },),
              env: { ARCHIVE_PATH: `dist/a-${VERSION}-${LINUX}.tar.gz`, },
            },);
            expect(verified.status,).toBe(1,);
            expect(verified.stderr,).toContain('holds no a-helper in its folder',);
          },
        },),
      ],
    },),
    describe({
      name: 'smoke',
      children: [
        it({
          name: 'runs the built binary and accepts its version line',
          fn: async () => {
            await using fixture = await createStepFixture();
            await writeCrate({
              fixture,
              target: LINUX,
              line: `a ${VERSION}`,
            },);
            const run = await runArchiveStep({
              fixture,
              step: 'smoke',
              leg: buildLeg({ target: LINUX, },),
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toBe(`got:  a ${VERSION}\nwant: a ${VERSION}\n`,);
          },
        },),
        it({
          name: 'refuses a built binary that reports another version',
          fn: async () => {
            await using fixture = await createStepFixture();
            await writeCrate({
              fixture,
              target: LINUX,
              line: 'a 2.0.0',
            },);
            const run = await runArchiveStep({
              fixture,
              step: 'smoke',
              leg: buildLeg({ target: LINUX, },),
            },);
            expect(run.status,).toBe(1,);
          },
        },),
      ],
    },),
    describe({
      name: 'build',
      children: [
        {
          name: 'builds one binary with --locked and names musl-gcc for musl C code',
          changes: {},
          locked: ['--locked',],
          compiler: 'musl-gcc',
        },
        {
          name: 'leaves both out where the entry says so, as forbidden-strings does',
          changes: {
            lockedBuild: false,
            muslCompiler: false,
          },
          locked: [],
          compiler: '',
        },
      ].map(function buildCase({
        name,
        changes,
        locked,
        compiler,
      },) {
        return it({
          name,
          fn: async () => {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'cargo',
              source: recorder({ name: 'cargo', },),
            },);
            await mkdir(
              join(
                fixture.checkout,
                DIRECTORY,
              ),
              { recursive: true, },
            );
            const run = await runArchiveStep({
              fixture,
              step: 'build',
              leg: buildLeg({
                target: LINUX,
                changes,
              },),
            },);
            expect(run.status,).toBe(0,);
            const [cargo,] = await runsOf({
              fixture,
              name: 'cargo',
            },);
            expect(cargo?.args,).toEqual([
              'build',
              '--release',
              ...locked,
              '--target',
              LINUX,
              '--bin',
              'a',
            ],);
            expect(cargo?.cwd,).toBe(join(
              fixture.checkout,
              DIRECTORY,
            ),);
            expect(cargo?.cc,).toBe(compiler,);
          },
        },);
      },),
    },),
    describe({
      name: 'check-static',
      children: [
        {
          name: 'passes a binary with no interpreter and no shared library',
          headers: 'LOAD',
          dynamic: 'There is no dynamic section in this file.',
          status: 0,
        },
        {
          name: 'refuses a binary that names a program interpreter',
          headers: '[Requesting program interpreter: /lib64/ld-linux-x86-64.so.2]',
          dynamic: '',
          status: 1,
        },
        {
          name: 'refuses a binary that needs a shared library',
          headers: 'LOAD',
          dynamic: '0x0000000000000001 (NEEDED) Shared library: [libc.so.6]',
          status: 1,
        },
      ].map(function staticCase({
        name,
        headers,
        dynamic,
        status,
      },) {
        return it({
          name,
          fn: async () => {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'file',
              source: 'console.log("stand-in file");\n',
            },);
            await fixture.writeProgram({
              name: 'readelf',
              source: `console.log(process.argv[2] === '--program-headers' ? ${JSON.stringify(headers,)} : ${JSON.stringify(dynamic,)});\n`,
            },);
            const run = await runArchiveStep({
              fixture,
              step: 'check-static',
              leg: buildLeg({ target: 'x86_64-unknown-linux-musl', },),
            },);
            expect(run.status,).toBe(status,);
          },
        },);
      },),
    },),
    describe({
      name: 'check-no-visual-cpp-runtime',
      children: [
        {
          name: 'passes a program that imports no runtime',
          bytes: 'MZ kernel32.dll',
          status: 0,
        },
        {
          name: 'refuses a program that imports the runtime, whatever the case of its name',
          bytes: 'MZ VCRUNTIME140_1.DLL',
          status: 1,
        },
      ].map(function runtimeCase({
        name,
        bytes,
        status,
      },) {
        return it({
          name,
          fn: async () => {
            await using fixture = await createStepFixture();
            const release = join(
              fixture.checkout,
              DIRECTORY,
              'target',
              WINDOWS,
              'release',
            );
            await mkdir(
              release,
              { recursive: true, },
            );
            await writeFile(
              join(
                release,
                'a.exe',
              ),
              bytes,
            );
            const run = await runArchiveStep({
              fixture,
              step: 'check-no-visual-cpp-runtime',
              leg: buildLeg({ target: WINDOWS, },),
            },);
            expect(run.status,).toBe(status,);
          },
        },);
      },),
    },),
    describe({
      name: 'system-packages',
      children: [
        it({
          name: 'installs musl-tools for a musl target and the crate\'s packages without their recommendations',
          fn: async () => {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'sudo',
              source: recorder({ name: 'sudo', },),
            },);
            const run = await runArchiveStep({
              fixture,
              step: 'system-packages',
              leg: buildLeg({
                target: 'x86_64-unknown-linux-musl',
                changes: { systemPackages: ['pkg-config',], },
              },),
            },);
            expect(run.status,).toBe(0,);
            expect((await runsOf({
              fixture,
              name: 'sudo',
            },)).map(function argsOf(one,) {
              return one.args;
            },),).toEqual([
              ['apt-get', ...aptGetUpdateArgumentsForUbuntuPackageLists(),],
              ['apt-get', 'install', '--yes', 'musl-tools',],
              ['apt-get', 'install', '--yes', '--no-install-recommends', 'pkg-config',],
            ],);
          },
        },),
      ],
    },),
    describe({
      name: 'a plan the program cannot read',
      children: [
        it({
          name: 'names the missing field, and refuses a step it does not have',
          fn: async () => {
            await using fixture = await createStepFixture();
            const missing = await runArchiveStep({
              fixture,
              step: 'build',
              leg: {},
            },);
            expect(missing.status,).toBe(1,);
            expect(missing.stderr,).toContain('"lockedBuild"',);
            const unknown = await runArchiveStep({
              fixture,
              step: 'nothing',
              leg: {},
            },);
            expect(unknown.status,).toBe(1,);
            expect(unknown.stderr,).toContain('No step of this program is named "nothing"',);
          },
        },),
      ],
    },),
  ],
},);
