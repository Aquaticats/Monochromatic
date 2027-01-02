/**
 Exercises the Orca installer of the Rust tests check through a subprocess, as its task starts it.

 The source file is run, not a built copy of it, because the runner runs it from source. `curl`, `meson`, `sudo`,
 `orca` and `sha256sum` are stand-ins; `tar` is the real program, so the unpacking really runs. The stand-in `orca`
 says the version a file of the fixture holds, which the stand-in install writes. The stand-in `sha256sum` records
 the line it is asked to check against the digest the recipe pins.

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

import { CURL_CALLS_FILE, FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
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
 The one pin the dev-tools recipe and the program both read: the release's version, address and digest.
 */
const orcaRelease: {
  readonly release: string;
  readonly sha256: string;
  readonly url: string;
} = JSON.parse(await readFile(
  join(import.meta.dirname, '../../../mvm/dev-tools-recipe/src/orca-release.json',),
  'utf8',
),) as {
  readonly release: string;
  readonly sha256: string;
  readonly url: string;
};

/**
 Release the program builds.
 */
const ORCA_RELEASE: string = orcaRelease.release;

/**
 Address of that release's archive.
 */
const ORCA_ARCHIVE_URL: string = orcaRelease.url;

/**
 Its sha256 digest.
 */
const ORCA_ARCHIVE_SHA256: string = orcaRelease.sha256;

/**
 Folder the release's archive holds.
 */
const RELEASE_FOLDER = `orca-${ORCA_RELEASE}`;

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
 File of the fixture's records the stand-in `sha256sum` writes the lines it checks.
 */
const SHA256SUM_CALLS = 'sha256sum-lines.log';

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
 Stand-in `sha256sum --check`, which records the lines it reads and exits with `FAKE_SHA256SUM_EXIT`.
 */
const FAKE_SHA256SUM_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const records = process.env.${FAKE_RECORD_DIRECTORY_VARIABLE};
fs.appendFileSync(path.join(records, '${SHA256SUM_CALLS}'), fs.readFileSync(0, 'utf8'));
process.exit(Number(process.env.FAKE_SHA256SUM_EXIT ?? 0));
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
    fixture.writeProgram({ name: 'sha256sum', source: FAKE_SHA256SUM_SOURCE, },),
    fixture.writeProgram({ name: 'sudo', source: FAKE_SUDO_SOURCE, },),
  ],);
  return fixture;
}

/**
 Serves the release's archive.

 @param fixture - Runner to serve from

 @example
 ```ts
 await serveRelease({ fixture, },);
 ```
 */
async function serveRelease({ fixture, }: { readonly fixture: StepFixture; },): Promise<void> {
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
    { urlIncludes: ORCA_ARCHIVE_URL, status: 200, bodyFile: archive.path, },
  ],);
}

/**
 Runs the program as its task does.

 @param fixture - Runner to run in

 @param inActions - What `GITHUB_ACTIONS` says

 @param installed - What the stand-in install leaves `orca` saying

 @param sha256sumExit - Status the stand-in `sha256sum` ends with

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
    installed = ORCA_RELEASE,
    sha256sumExit = 0,
  }: {
    readonly fixture: StepFixture;
    readonly inActions: string;
    readonly installed?: string;
    readonly sha256sumExit?: number;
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
      FAKE_SHA256SUM_EXIT: String(sha256sumExit,),
    },
  },);
}

/**
 One list per JSON line of a stand-in's record, none when the stand-in never ran.

 @param fixture - Runner that holds the record

 @param recordFile - Name of the record file under the runner's records folder

 @returns one parsed list per line

 @example
 ```ts
 const calls = await recordedJsonLines(fixture, MESON_CALLS);
 ```
 */
async function recordedJsonLines(
  fixture: StepFixture,
  recordFile: string,
): Promise<readonly (readonly string[])[]> {
  try {
    /**
     The record's text.
     */
    const text = await readFile(
      join(
        fixture.records,
        recordFile,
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

/**
 The argument lists the stand-in `meson` recorded.

 @param fixture - Runner that holds them

 @returns one list per run

 @example
 ```ts
 const calls = await mesonCalls(fixture,);
 ```
 */
async function mesonCalls(fixture: StepFixture,): Promise<readonly (readonly string[])[]> {
  return await recordedJsonLines(fixture, MESON_CALLS,);
}

/**
 The argument lists the stand-in `curl` recorded.

 @param fixture - Runner that holds them

 @returns one list per call

 @example
 ```ts
 const calls = await curlCalls(fixture,);
 ```
 */
async function curlCalls(fixture: StepFixture,): Promise<readonly (readonly string[])[]> {
  return await recordedJsonLines(fixture, CURL_CALLS_FILE,);
}

await describe({
  name: 'Orca installer of the Rust tests check',
  children: [
    it({
      name: 'builds nothing when the orca on PATH is already 51 or newer',
      fn: async function alreadyNewEnough() {
        await using fixture = await runnerWithOrca(ORCA_RELEASE,);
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
        expect(onRunner.stdout,).toContain(`Building Orca ${ORCA_RELEASE}: no orca on PATH says its version.`,);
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
        /**
         Every call of `curl`, in order.
         */
        const downloads = await curlCalls(fixture,);
        expect(downloads,).toHaveLength(1,);
        expect(downloads[0]?.at(-1,),).toBe(ORCA_ARCHIVE_URL,);
        /**
         What the stand-in `sha256sum` was asked to check.
         */
        const checked = await readFile(join(fixture.records, SHA256SUM_CALLS,), 'utf8',);
        expect(checked,).toContain(`${ORCA_ARCHIVE_SHA256}  `,);
        expect(checked,).toContain(`${ARCHIVE}\n`,);
      },
    },),
    it({
      name: 'builds nothing when sha256sum rejects the archive',
      fn: async function wrongSum() {
        await using fixture = await runnerWithOrca(OLD_VERSION,);
        await serveRelease({ fixture, },);
        const run = await runInstaller({ fixture, inActions: 'true', sha256sumExit: 1, },);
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
