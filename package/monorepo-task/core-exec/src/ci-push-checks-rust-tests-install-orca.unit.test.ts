/**
 Exercises the Orca installer of the Rust tests check through a subprocess, as its task starts it.

 The source file is run, not a built copy of it, because the runner runs it from source. `curl`, `meson`, `sudo` and
 `orca` are stand-ins; `sha256sum` and `tar` are the real programs, so the check and the unpacking really run. The
 stand-in `orca` says the version a file of the fixture holds, which the stand-in install writes.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

/**
 The program under test, which the task runs as `node src/ci-push-checks-rust-tests-install-orca.ts`.
 */
const PROGRAM = join(import.meta.dirname, 'ci-push-checks-rust-tests-install-orca.ts',);

/**
 Release the program builds.
 */
const RELEASE = '51.2';

/**
 Folder the release's archive holds.
 */
const RELEASE_FOLDER = `orca-${RELEASE}`;

/**
 File name of the release's archive.
 */
const ARCHIVE = `${RELEASE_FOLDER}.tar.xz`;

/**
 The Orca that Ubuntu 26.04 ships.
 */
const OLD_VERSION = '50.3';

/**
 File of the fixture's records that holds the version the stand-in `orca` says.
 */
const VERSION_FILE = 'orca-version';

/**
 File of the fixture's records the stand-in `meson` writes its arguments to.
 */
const MESON_CALLS = 'meson-calls.jsonl';

/**
 Stand-in `orca --version`, in the words Orca prints (`debugging_tools_manager.py` of tag 50.3).
 */
const FAKE_ORCA_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const version = fs.readFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${VERSION_FILE}'), 'utf8');
console.log('Orca version ' + version + ' (rev abc), AT-SPI2 version: 2.60.4, Session: wayland');
`;

/**
 Stand-in `meson`: records its arguments, and on `install` makes the stand-in `orca` say the version in
 `FAKE_INSTALLED_ORCA_VERSION`.
 */
const FAKE_MESON_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
const records = process.env.${FAKE_RECORD_DIRECTORY_VARIABLE};
fs.appendFileSync(path.join(records, '${MESON_CALLS}'), JSON.stringify(args) + '\\n');
if (args[0] === 'install') {
  fs.writeFileSync(path.join(records, '${VERSION_FILE}'), process.env.FAKE_INSTALLED_ORCA_VERSION);
}
`;

/**
 Stand-in `sudo`, which runs what it is given.
 */
const FAKE_SUDO_SOURCE = `
const { spawnSync } = require('node:child_process');
const [program, ...rest] = process.argv.slice(2);
process.exit(spawnSync(program, rest, { stdio: 'inherit' }).status ?? 1);
`;

/**
 Makes a runner whose `orca` says one version, with the stand-ins the program calls.

 @param version - What the runner's `orca` says before anything is installed

 @returns the runner

 @example
 ```ts
 await using fixture = await runnerWithOrca('50.3',);
 ```
 */
async function runnerWithOrca(version: string,): Promise<StepFixture> {
  /**
   The runner.
   */
  const fixture = await createStepFixture();
  await Promise.all([
    writeFile(
      join(
        fixture.records,
        VERSION_FILE,
      ),
      version,
    ),
    fixture.writeProgram({ name: 'orca', source: FAKE_ORCA_SOURCE, },),
    fixture.writeProgram({ name: 'meson', source: FAKE_MESON_SOURCE, },),
    fixture.writeProgram({ name: 'sudo', source: FAKE_SUDO_SOURCE, },),
  ],);
  return fixture;
}

/**
 Serves the release's archive and a checksums file.

 @param fixture - Runner to serve from

 @param sha256 - Sum the checksums file gives for the archive, or nothing for the archive's own

 @example
 ```ts
 await serveRelease({ fixture, },);
 ```
 */
async function serveRelease(
  {
    fixture,
    sha256,
  }: {
    readonly fixture: StepFixture;
    readonly sha256?: string;
  },
): Promise<void> {
  /**
   The packed release.
   */
  const archive = await fixture.makeArchive({
    name: ARCHIVE,
    top: RELEASE_FOLDER,
    members: { 'meson.build': '', },
    compression: 'xz',
  },);
  await fixture.answerCurl([
    { urlIncludes: `/orca/51/${ARCHIVE}`, status: 200, bodyFile: archive.path, },
    {
      urlIncludes: `/orca/51/${RELEASE_FOLDER}.sha256sum`,
      status: 200,
      body: `${sha256 ?? archive.sha256}  ${ARCHIVE}\n`,
    },
  ],);
}

/**
 Runs the program as its task does.

 @param fixture - Runner to run in

 @param inActions - What `GITHUB_ACTIONS` says

 @param installed - What the stand-in install leaves `orca` saying

 @returns What the program left behind

 @example
 ```ts
 const run = await runInstaller({ fixture, inActions: 'true', installed: '51.2', },);
 ```
 */
async function runInstaller(
  {
    fixture,
    inActions,
    installed = RELEASE,
  }: {
    readonly fixture: StepFixture;
    readonly inActions: string;
    readonly installed?: string;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
    ],
    env: {
      GITHUB_ACTIONS: inActions,
      FAKE_INSTALLED_ORCA_VERSION: installed,
    },
  },);
}

/**
 The argument lists the stand-in `meson` recorded, none when it never ran.

 @param fixture - Runner that holds them

 @returns one list per run

 @example
 ```ts
 const calls = await mesonCalls(fixture,);
 ```
 */
async function mesonCalls(fixture: StepFixture,): Promise<readonly (readonly string[])[]> {
  try {
    /**
     The record's text.
     */
    const text = await readFile(
      join(
        fixture.records,
        MESON_CALLS,
      ),
      'utf8',
    );
    return text.split('\n',)
      .filter(function isRecord(line: string,): boolean {
        return line !== '';
      },)
      .map(function parse(line: string,): readonly string[] {
        return JSON.parse(line,) as readonly string[];
      },);
  }
  catch (error) {
    // No record means the stand-in never ran; any other failure to read it is a fault of the test.
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
    return [];
  }
}

await describe({
  name: 'Orca installer of the Rust tests check',
  children: [
    it({
      name: 'builds nothing when the orca on PATH is already 51 or newer',
      fn: async function alreadyNewEnough() {
        await using fixture = await runnerWithOrca(RELEASE,);
        const run = await runInstaller({ fixture, inActions: 'false', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe('Orca 51 is on PATH, so nothing is built.\n',);
        expect(await mesonCalls(fixture,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses to build outside GitHub Actions, where it would write system folders of a developer',
      fn: async function outsideActions() {
        await using fixture = await runnerWithOrca(OLD_VERSION,);
        const run = await runInstaller({ fixture, inActions: 'false', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('on a GitHub runner only',);
        expect(await mesonCalls(fixture,),).toEqual([],);
      },
    },),
    it({
      name: 'says that no orca gives a version when the one on PATH prints none',
      fn: async function printsNoVersion() {
        await using fixture = await runnerWithOrca(OLD_VERSION,);
        await fixture.writeProgram({ name: 'orca', source: 'process.exit(1);', },);
        const run = await runInstaller({ fixture, inActions: 'false', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('on a GitHub runner only',);
        await serveRelease({ fixture, },);
        const onRunner = await runInstaller({ fixture, inActions: 'true', },);
        expect(onRunner.stdout,).toContain(`Building Orca ${RELEASE}: no orca on PATH says its version.`,);
      },
    },),
    it({
      name: 'downloads and checks the release, builds it, and installs it under /usr/local with sudo',
      fn: async function buildsOnARunner() {
        await using fixture = await runnerWithOrca(OLD_VERSION,);
        await serveRelease({ fixture, },);
        const run = await runInstaller({ fixture, inActions: 'true', },);
        expect(run.status,).toBe(0,);
        /**
         The three calls of `meson`, in order.
         */
        const [setup, compile, install,] = await mesonCalls(fixture,);
        expect(setup?.[0],).toBe('setup',);
        expect(setup?.[2],).toContain(RELEASE_FOLDER,);
        expect(setup?.slice(3,),).toEqual(['--prefix=/usr/local', '-Dmathcat=false',],);
        /**
         The folder meson builds in, as the program named it.
         */
        const build = setup?.[1] ?? '';
        expect(compile,).toEqual(['compile', '-C', build,],);
        expect(install,).toEqual(['install', '--no-rebuild', '-C', build,],);
      },
    },),
    it({
      name: 'builds nothing from an archive that differs from the checksums file',
      fn: async function wrongSum() {
        await using fixture = await runnerWithOrca(OLD_VERSION,);
        await serveRelease({ fixture, sha256: '0'.repeat(64,), },);
        const run = await runInstaller({ fixture, inActions: 'true', },);
        expect(run.status,).toBe(1,);
        expect(await mesonCalls(fixture,),).toEqual([],);
      },
    },),
    it({
      name: 'fails when the orca on PATH is still old after the install',
      fn: async function staysOld() {
        await using fixture = await runnerWithOrca(OLD_VERSION,);
        await serveRelease({ fixture, },);
        const run = await runInstaller({ fixture, inActions: 'true', installed: OLD_VERSION, },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('still the orca on PATH has major version 50',);
      },
    },),
  ],
},);
