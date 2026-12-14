/**
 Exercises the deployed `repo-tools-setup.ts` step through a subprocess, as `.github/actions/repo-tools-setup` starts it.

 The source file is run, not a built copy of it: the action runs it right after checkout with the runner's Node and no
 installed dependencies, so the checked-in TypeScript is the artifact that ships. `curl` is a stand-in that answers from a
 scenario; `sha256sum` and `tar` are the real programs, so each check and unpack path really runs.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  NPM_PROGRAM_CALLS_FILE_SUFFIX,
} from './github-actions-step-fixture-fake-tools.ts';
import {
  binstallSource,
  createStepFixture,
  npmSource,
  releaseProgramSource,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region Fixtures: a lock, release archives and the answers that serve them

/**
 The program under test, which the action runs as `node package/monorepo-task/core-exec/src/repo-tools-setup.ts`.
 */
const PROGRAM = join(import.meta.dirname, 'repo-tools-setup.ts',);

/**
 Repository the fake releases belong to.
 */
const REPOSITORY = 'Example/Repository';

/**
 Fake secret the runner holds; no output of the step may show it.
 */
const FAKE_SECRET = 'FAKE_TOKEN_123';

/**
 Crate behind the `file-enforcer` program.
 */
const FILE_ENFORCER_CRATE = 'monochromatic-file-enforcer-cli';

/**
 Crate behind the `cargo-shadow` program.
 */
const CARGO_SHADOW_CRATE = 'monochromatic-cargo-shadow';

/**
 Version the lock records for every crate.
 */
const CRATE_VERSION = '0.4.2';

/**
 Rust target triple of the x64 runner.
 */
const X64_TARGET = 'x86_64-unknown-linux-gnu';

/**
 Rust target triple of the arm64 runner.
 */
const ARM64_TARGET = 'aarch64-unknown-linux-gnu';

/**
 Crate the cargo-install route installs in these tests.
 */
const NEXTEST_CRATE = 'cargo-nextest';

/**
 Version the lock records for {@link NEXTEST_CRATE}.
 */
const NEXTEST_VERSION = '0.9.152';

/**
 Version the lock records for the installer both routes read.
 */
const BINSTALL_VERSION = '1.29.0';

/**
 Address the installer's archive is served from in these tests.
 */
const BINSTALL_ARCHIVE_URL = 'https://example.invalid/cargo-binstall.tgz';

/**
 Address the release assets of a crate are served from.

 @param crate - Crate name

 @returns Address of the release folder

 @example
 ```ts
 const base = releaseBase(FILE_ENFORCER_CRATE,);
 ```
 */
function releaseBase(crate: string,): string {
  return `https://github.com/${REPOSITORY}/releases/download/${crate}-v${CRATE_VERSION}`;
}

/**
 Serves a release of a crate: an archive holding the program, and the release's checksums file.

 @param fixture - Runner to serve from

 @param crate - Crate name

 @param target - Rust target triple

 @param program - Program name inside the archive

 @returns Rules for the stand-in `curl`

 @example
 ```ts
 const rules = await serveRelease({ fixture, crate: FILE_ENFORCER_CRATE, target: X64_TARGET, program: 'file-enforcer', },);
 ```
 */
async function serveRelease(
  {
    fixture,
    crate,
    target,
    program,
  }: {
    readonly fixture: StepFixture;
    readonly crate: string;
    readonly target: string;
    readonly program: string;
  },
): Promise<readonly { urlIncludes: string; status: number; bodyFile?: string; body?: string; }[]> {
  /**
   File name of the archive.
   */
  const name = `${crate}-${CRATE_VERSION}-${target}.tar.gz`;
  /**
   The packed archive.
   */
  const archive = await fixture.makeArchive({
    name,
    top: `${crate}-${CRATE_VERSION}-${target}`,
    members: { [program]: releaseProgramSource(), },
  },);
  return [
    {
      urlIncludes: `${releaseBase(crate,)}/${name}`,
      status: 200,
      bodyFile: archive.path,
    },
    {
      urlIncludes: `${releaseBase(crate,)}/${crate}-${CRATE_VERSION}-sha256sums.txt`,
      status: 200,
      body: `${'0'.repeat(64,)}  some-other-file.tar.gz\n${archive.sha256}  ${name}\n`,
    },
  ];
}

/**
 Name of the lock file a checkout of the era since the rename holds.
 */
const CURRENT_LOCK = 'chromapm.lock.json';

/**
 Name of the lock file a checkout of the era before the rename holds.
 */
const LEGACY_LOCK = 'toolchain.lock.json';

/**
 Address the `chromapm` archive is served from in these tests.
 */
const CHROMAPM_X64_URL = 'https://example.invalid/chromapm-x64.tar.gz';

/**
 Address the `mpm-shadow` archive is served from in these tests, as {@link lockWith} records it.
 */
const MPM_SHADOW_X64_URL = 'https://example.invalid/mpm-shadow-x64.tar.gz';

/**
 The lock rows of the three tools for both runner platforms; `mpm-shadow` points at the given archive.

 @param mpmShadowSha256 - SHA-256 recorded for the `mpm-shadow` archive

 @returns A lock as `toolchain.lock.json` holds it

 @example
 ```ts
 await fixture.writeLock(lockWith('0'.repeat(64,),),);
 ```
 */
function lockWith(mpmShadowSha256: string,): unknown {
  return {
    tools: {
      'mpm-shadow': {
        artifacts: {
          'linux-x64': { url: MPM_SHADOW_X64_URL, sha256: mpmShadowSha256, },
          'linux-arm64': { url: 'https://example.invalid/mpm-shadow-arm64.tar.gz', sha256: mpmShadowSha256, },
        },
      },
      [`cargo:${FILE_ENFORCER_CRATE}`]: { version: CRATE_VERSION, },
      [`cargo:${CARGO_SHADOW_CRATE}`]: { version: CRATE_VERSION, },
    },
  };
}

/**
 The lock rows a checkout of the era since the rename holds: the toolchain tool's archive under the row `chromapm`.

 @param chromapmSha256 - SHA-256 recorded for the `chromapm` archive

 @returns A lock as `chromapm.lock.json` holds it

 @example
 ```ts
 await writeLockAs({ fixture, fileName: CURRENT_LOCK, lock: chromapmLock('0'.repeat(64,),), },);
 ```
 */
function chromapmLock(chromapmSha256: string,): unknown {
  return {
    tools: {
      chromapm: {
        artifacts: {
          'linux-x64': { url: CHROMAPM_X64_URL, sha256: chromapmSha256, },
        },
      },
    },
  };
}

/**
 Writes a lock under one era's file name, which is what decides the era the step reads that checkout as.

 @param fixture - Runner to write in

 @param fileName - Either era's lock file name

 @param lock - Lock to write

 @example
 ```ts
 await writeLockAs({ fixture, fileName: CURRENT_LOCK, lock: chromapmLock(sha,), },);
 ```
 */
async function writeLockAs(
  {
    fixture,
    fileName,
    lock,
  }: {
    readonly fixture: StepFixture;
    readonly fileName: string;
    readonly lock: unknown;
  },
): Promise<void> {
  await writeFile(
    join(
      fixture.checkout,
      fileName,
    ),
    JSON.stringify(lock,),
  );
}

/**
 Runs the step with the environment the action gives it.

 @param fixture - Runner to run in

 @param tools - Value of the `tools` input

 @param platform - Value of `RUNNER_PLATFORM`

 @param extra - More environment variables

 @returns What the step left behind

 @example
 ```ts
 const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
 ```
 */
async function runSetup(
  {
    fixture,
    tools,
    platform,
    extra = {},
  }: {
    readonly fixture: StepFixture;
    readonly tools: string;
    readonly platform: string;
    readonly extra?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [
      process.execPath,
      PROGRAM,
    ],
    env: {
      TOOLS: tools,
      RUNNER_PLATFORM: platform,
      GITHUB_REPOSITORY: REPOSITORY,
      GITHUB_TOKEN: FAKE_SECRET,
      ...extra,
    },
  },);
}

/**
 Whether a file of the runner's record folder exists.

 @param records - The record folder

 @param name - File name to look for

 @returns True when the stand-ins wrote that record

 @example
 ```ts
 const called = await hasRecord({ records: fixture.records, name: 'curl-calls.jsonl', },);
 ```
 */
async function hasRecord(
  {
    records,
    name,
  }: {
    readonly records: string;
    readonly name: string;
  },
): Promise<boolean> {
  return (await readdir(records,)).includes(name,);
}

/**
 Version the lock records for the npm package the build runs.
 */
const PAGEFIND_VERSION = '1.6.0';

/**
 npm package behind the `pagefind` program.
 */
const PAGEFIND_PACKAGE = 'pagefind';

/**
 Version the lock records for the browser driver the sweep runs.
 */
const AGENT_BROWSER_VERSION = '0.45.0';

/**
 npm package behind the `agent-browser` program.
 */
const AGENT_BROWSER_PACKAGE = 'agent-browser';

/**
 The lines the stand-in installer recorded, one parsed record each.

 @param fixture - Runner that holds them

 @returns One record per install the step started

 @example
 ```ts
 const calls = await binstallCalls(fixture,);
 ```
 */
async function binstallCalls(fixture: StepFixture,): Promise<readonly unknown[]> {
  return (await readFile(join(fixture.records, 'binstall-calls.jsonl',), 'utf8',))
    .split('\n',)
    .filter(function isRecord(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as unknown;
    },);
}

/**
 The lines the stand-in npm recorded, one parsed argument list each.

 @param fixture - Runner that holds them

 @returns One argument list per `npm` run the step started

 @example
 ```ts
 const calls = await npmCalls(fixture,);
 ```
 */
async function npmCalls(fixture: StepFixture,): Promise<readonly (readonly string[])[]> {
  if (!(await hasRecord({ records: fixture.records, name: 'npm-calls.jsonl', },))) return [];
  return (await readFile(join(fixture.records, 'npm-calls.jsonl',), 'utf8',))
    .split('\n',)
    .filter(function isRecord(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 The argument lists the program a stand-in npm wrote recorded, one per run.

 @param fixture - Runner that holds them

 @param program - Package name, which is the program's name too

 @returns One argument list per run of the installed program

 @example
 ```ts
 const calls = await programCalls({ fixture, program: 'agent-browser', },);
 ```
 */
async function programCalls(
  {
    fixture,
    program,
  }: {
    readonly fixture: StepFixture;
    readonly program: string;
  },
): Promise<readonly (readonly string[])[]> {
  /**
   The record file the installed program writes into.
   */
  const name = `${program}${NPM_PROGRAM_CALLS_FILE_SUFFIX}`;
  if (!(await hasRecord({ records: fixture.records, name, },))) return [];
  return (await readFile(join(
    fixture.records,
    name,
  ), 'utf8',))
    .split('\n',)
    .filter(function isRecord(line: string,) {
      return line !== '';
    },)
    .map(function parse(line: string,) {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 The lock row the npm route reads: a package with a version and its programs, and no archive, as `toolchain.lock.json`
 holds `npm:pagefind`.

 @param npmPackage - Package name

 @param version - Version the lock records

 @param bins - Programs the row names

 @returns A lock as `toolchain.lock.json` holds it

 @example
 ```ts
 await fixture.writeLock(npmLock({ npmPackage: 'pagefind', version: '1.6.0', bins: ['pagefind',], },),);
 ```
 */
function npmLock(
  {
    npmPackage,
    version,
    bins,
  }: {
    readonly npmPackage: string;
    readonly version?: string;
    readonly bins?: readonly string[];
  },
): unknown {
  return {
    tools: {
      [`npm:${npmPackage}`]: {
        // A row that records no version writes none at all, as one that records no program writes an empty list.
        ...(version === undefined ? {} : { version, }),
        bins: bins ?? [npmPackage,],
      },
    },
  };
}

/**
 The lock rows the cargo-install route reads: the installer's archive and the crate's version and program, with no
 archive of the crate itself, as `toolchain.lock.json` holds `cargo nextest`.

 @param archive - Packed stand-in installer archive the row names

 @returns A lock as `toolchain.lock.json` holds it

 @example
 ```ts
 await fixture.writeLock(cargoInstallLock({ archive, },),);
 ```
 */
function cargoInstallLock(
  {
    archive,
    version = NEXTEST_VERSION,
    program = NEXTEST_CRATE,
    noDefaultFeatures = false,
  }: {
    readonly archive: { readonly path: string; readonly sha256: string; };
    readonly version?: string;
    readonly program?: string;
    readonly noDefaultFeatures?: boolean;
  },
): unknown {
  return {
    tools: {
      'cargo-binstall': {
        version: BINSTALL_VERSION,
        artifacts: {
          'linux-x64': { url: BINSTALL_ARCHIVE_URL, sha256: archive.sha256, },
        },
      },
      [`cargo:${NEXTEST_CRATE}`]: {
        version,
        bins: [program,],
        // A row that does not ask for the switch writes no `options` at all, as `mpm-shadow` renders a row whose
        // default features stay on.
        ...(noDefaultFeatures
          ? { options: { cargoNoDefaultFeatures: true, }, }
          : {}),
      },
    },
  };
}

/**
 Checks that the fake secret is in no stream or runner file of a run.

 @param run - What the step left behind

 @example
 ```ts
 expectNoSecret(run,);
 ```
 */
function expectNoSecret(run: StepRun,): void {
  expect(JSON.stringify(run,),).not.toContain(FAKE_SECRET,);
}

//endregion Fixtures: a lock, release archives and the answers that serve them

await describe({
  name: 'repo-tools-setup step',
  children: [
    it({
      name: 'installs file-enforcer from its release, checks it and puts its folder on PATH',
      fn: async function installsOne() {
        await using fixture = await createStepFixture();
        await fixture.writeLock(
          lockWith('0'.repeat(64,),),
        );
        await fixture.answerCurl(await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'file-enforcer',
        },),);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        // The release check runs in the work folder, so `sha256sum --check` names the archive by its file name.
        expect(run.stdout,).toBe(
          `${FILE_ENFORCER_CRATE}-${CRATE_VERSION}-${X64_TARGET}.tar.gz: OK\nfile-enforcer 1.2.3-fake\n`,
        );
        expect(run.stderr,).toBe('',);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['file-enforcer',],);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'installs all three tools on an arm64 runner, in the order asked',
      fn: async function installsAll() {
        await using fixture = await createStepFixture();
        /**
         The archive of `mpm-shadow`, whose SHA-256 the lock records.
         */
        const mpm = await fixture.makeArchive({
          name: 'mpm-shadow-arm64.tar.gz',
          top: 'mpm-shadow-0.0.1',
          members: { 'mpm-shadow': releaseProgramSource(), },
        },);
        await fixture.writeLock(lockWith(mpm.sha256,),);
        await fixture.answerCurl([
          {
            urlIncludes: 'https://example.invalid/mpm-shadow-arm64.tar.gz',
            status: 200,
            bodyFile: mpm.path,
          },
          ...await serveRelease({
            fixture,
            crate: FILE_ENFORCER_CRATE,
            target: ARM64_TARGET,
            program: 'file-enforcer',
          },),
          ...await serveRelease({
            fixture,
            crate: CARGO_SHADOW_CRATE,
            target: ARM64_TARGET,
            program: 'cargo-shadow',
          },),
        ],);
        const run = await runSetup({
          fixture,
          tools: 'mpm-shadow file-enforcer cargo-shadow',
          platform: 'Linux-ARM64',
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout.split('\n',)
          .filter(function isVersion(line: string,) {
            return line.endsWith('1.2.3-fake',);
          },),).toEqual([
            'mpm-shadow 1.2.3-fake',
            'file-enforcer 1.2.3-fake',
            'cargo-shadow 1.2.3-fake',
          ],);
        expect(run.stdout,).toContain(`/mpm-shadow.tar.gz: OK\n`,);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
      },
    },),
    it({
      name: 'reads the tools input split on blanks, tabs and line breaks',
      fn: async function splitsInput() {
        await using fixture = await createStepFixture();
        await fixture.writeLock(
          lockWith('0'.repeat(64,),),
        );
        await fixture.answerCurl([
          ...await serveRelease({
            fixture,
            crate: FILE_ENFORCER_CRATE,
            target: X64_TARGET,
            program: 'file-enforcer',
          },),
          ...await serveRelease({
            fixture,
            crate: CARGO_SHADOW_CRATE,
            target: X64_TARGET,
            program: 'cargo-shadow',
          },),
        ],);
        const run = await runSetup({
          fixture,
          tools: '  file-enforcer\t\tcargo-shadow\n',
          platform: 'Linux-X64',
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('file-enforcer 1.2.3-fake\n',);
        expect(run.stdout,).toContain('cargo-shadow 1.2.3-fake\n',);
      },
    },),
    it({
      name: 'installs nothing for an empty tools input but still puts the folder on PATH, without reading the lock',
      fn: async function installsNothing() {
        await using fixture = await createStepFixture();
        const run = await runSetup({ fixture, tools: '', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe('',);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expect(await hasRecord({ records: fixture.records, name: 'curl-calls.jsonl', },),).toBe(false,);
      },
    },),
    it({
      name: 'refuses a runner platform that has no prebuilt archive',
      fn: async function refusesPlatform() {
        await using fixture = await createStepFixture();
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Windows-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          '::error::repo-tools-setup: no prebuilt archive for runner Windows-X64. The tools are published for Linux-X64 and Linux-ARM64 only; run the job on one of those runners.\n',
        );
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'stops at an unknown tool after installing the tools before it, and writes no PATH entry',
      fn: async function stopsAtUnknown() {
        await using fixture = await createStepFixture();
        await fixture.writeLock(
          lockWith('0'.repeat(64,),),
        );
        await fixture.answerCurl(await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'file-enforcer',
        },),);
        const run = await runSetup({ fixture, tools: 'file-enforcer bogus', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: unknown tool 'bogus'. The tools input takes names separated by blanks, from: chromapm, mpm-shadow, file-enforcer, cargo-shadow, git-policy-cli, monochromatic-lint, nextest, caddy, pagefind, agent-browser.\n`,
        );
        expect(run.stdout,).toContain('file-enforcer 1.2.3-fake\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'reports a lock without the mpm-shadow archive row of this platform',
      fn: async function missingArchiveRow() {
        await using fixture = await createStepFixture();
        await fixture.writeLock({ tools: { 'mpm-shadow': { artifacts: {}, }, }, },);
        const run = await runSetup({ fixture, tools: 'mpm-shadow', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: toolchain.lock.json has no mpm-shadow archive row for linux-x64; run 'mise run toolchain:update'\n`,
        );
      },
    },),
    it({
      name: 'reports a lock without the crate row of a release tool',
      fn: async function missingCrateRow() {
        await using fixture = await createStepFixture();
        await fixture.writeLock({ tools: {}, },);
        const run = await runSetup({ fixture, tools: 'cargo-shadow', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: toolchain.lock.json has no cargo:${CARGO_SHADOW_CRATE} row; run 'mise run toolchain:update'\n`,
        );
      },
    },),
    it({
      name: 'fails the SHA-256 check of an mpm-shadow archive that differs from the lock',
      fn: async function mpmShadowMismatch() {
        await using fixture = await createStepFixture();
        /**
         An archive other than the one the lock describes.
         */
        const mpm = await fixture.makeArchive({
          name: 'mpm-shadow-x64.tar.gz',
          top: 'mpm-shadow-0.0.1',
          members: { 'mpm-shadow': releaseProgramSource(), },
        },);
        await fixture.writeLock(
          lockWith('1'.repeat(64,),),
        );
        await fixture.answerCurl([{ urlIncludes: 'mpm-shadow-x64.tar.gz', status: 200, bodyFile: mpm.path, },],);
        const run = await runSetup({ fixture, tools: 'mpm-shadow', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('mpm-shadow.tar.gz: FAILED\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    //region The toolchain tool, whose two eras spell it and record it differently

    it({
      name: 'installs chromapm from the row chromapm.lock.json records, whose archive holds the program under its own name',
      fn: async function installsChromapm() {
        await using fixture = await createStepFixture();
        /**
         The release archive the current lock names: a folder named for the crate and the version, holding `chromapm`.
         */
        const archive = await fixture.makeArchive({
          name: 'chromapm-x64.tar.gz',
          top: 'monochromatic-mpm-shadow-0.3.0-x86_64-unknown-linux-gnu',
          members: { chromapm: releaseProgramSource(), },
        },);
        await writeLockAs({ fixture, fileName: CURRENT_LOCK, lock: chromapmLock(archive.sha256,), },);
        await fixture.answerCurl([{ urlIncludes: CHROMAPM_X64_URL, status: 200, bodyFile: archive.path, },],);
        const run = await runSetup({ fixture, tools: 'chromapm', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('/chromapm.tar.gz: OK\n',);
        expect(run.stdout,).toContain('chromapm 1.2.3-fake\n',);
        expect(run.stderr,).toBe('',);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['chromapm',],);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'refuses chromapm in a checkout that holds only the older lock, and downloads nothing for it',
      fn: async function chromapmInOlderCheckout() {
        await using fixture = await createStepFixture();
        await fixture.writeLock(
          lockWith('0'.repeat(64,),),
        );
        const run = await runSetup({ fixture, tools: 'chromapm', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: this checkout has ${LEGACY_LOCK} and no ${CURRENT_LOCK}, and the archive that lock records is mpm-shadow, so a request for 'chromapm' here would install the older program under the newer name. Ask this step for 'mpm-shadow' on this checkout, or run it in one whose ${CURRENT_LOCK} records the chromapm archive.\n`,
        );
        expect(await hasRecord({ records: fixture.records, name: 'curl-calls.jsonl', },),).toBe(false,);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'refuses mpm-shadow in a checkout that holds only the newer lock, and downloads nothing for it',
      fn: async function olderNameInNewerCheckout() {
        await using fixture = await createStepFixture();
        await writeLockAs({ fixture, fileName: CURRENT_LOCK, lock: chromapmLock('0'.repeat(64,),), },);
        const run = await runSetup({ fixture, tools: 'mpm-shadow', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: this checkout has ${CURRENT_LOCK} and no ${LEGACY_LOCK}, and the archive that lock records is chromapm, so a request for 'mpm-shadow' here would install the newer program under the older name. Ask this step for 'chromapm' on this checkout, or run it in one whose ${LEGACY_LOCK} records the mpm-shadow archive.\n`,
        );
        expect(await hasRecord({ records: fixture.records, name: 'curl-calls.jsonl', },),).toBe(false,);
      },
    },),
    it({
      name: 'reads each era\'s own lock when a checkout holds both, so each program comes from its own archive',
      fn: async function bothLocks() {
        await using fixture = await createStepFixture();
        /**
         The newer era's archive, whose program is `chromapm`.
         */
        const current = await fixture.makeArchive({
          name: 'chromapm-x64.tar.gz',
          top: 'chromapm-0.3.0-x86_64-unknown-linux-gnu',
          members: { chromapm: releaseProgramSource(), },
        },);
        /**
         The older era's archive, whose program is `mpm-shadow`.
         */
        const legacy = await fixture.makeArchive({
          name: 'mpm-shadow-x64.tar.gz',
          top: 'mpm-shadow-0.2.7',
          members: { 'mpm-shadow': releaseProgramSource(), },
        },);
        await writeLockAs({ fixture, fileName: CURRENT_LOCK, lock: chromapmLock(current.sha256,), },);
        await writeLockAs({ fixture, fileName: LEGACY_LOCK, lock: lockWith(legacy.sha256,), },);
        await fixture.answerCurl([
          { urlIncludes: CHROMAPM_X64_URL, status: 200, bodyFile: current.path, },
          { urlIncludes: MPM_SHADOW_X64_URL, status: 200, bodyFile: legacy.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'chromapm mpm-shadow', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout.split('\n',)
          .filter(function isVersion(line: string,) {
            return line.endsWith('1.2.3-fake',);
          },),).toEqual([
            'chromapm 1.2.3-fake',
            'mpm-shadow 1.2.3-fake',
          ],);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['chromapm', 'mpm-shadow',],);
      },
    },),
    it({
      name: 'reads the newer lock for a tool of neither era when a checkout holds both',
      fn: async function newerLockForOtherTools() {
        await using fixture = await createStepFixture();
        /**
         The archive the newer lock names for caddy.
         */
        const archive = await fixture.makeArchive({
          name: 'caddy-x64.tar.gz',
          top: '',
          members: { caddy: releaseProgramSource(), },
        },);
        await writeLockAs({
          fixture,
          fileName: CURRENT_LOCK,
          lock: { tools: { caddy: { artifacts: { 'linux-x64': { url: 'https://example.invalid/caddy-x64.tar.gz', sha256: archive.sha256, }, }, }, }, },
        },);
        // The older file names the same tool under another address, which the step never reads while the newer one is there.
        await writeLockAs({
          fixture,
          fileName: LEGACY_LOCK,
          lock: { tools: { caddy: { artifacts: { 'linux-x64': { url: 'https://example.invalid/older-caddy-x64.tar.gz', sha256: '1'.repeat(64,), }, }, }, }, },
        },);
        await fixture.answerCurl([{ urlIncludes: 'https://example.invalid/caddy-x64.tar.gz', status: 200, bodyFile: archive.path, },],);
        const run = await runSetup({ fixture, tools: 'caddy', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('caddy 1.2.3-fake\n',);
        expect(run.stderr,).toBe('',);
      },
    },),
    it({
      name: 'fails the SHA-256 check of a chromapm archive that differs from the lock',
      fn: async function chromapmMismatch() {
        await using fixture = await createStepFixture();
        /**
         An archive other than the one the lock describes.
         */
        const archive = await fixture.makeArchive({
          name: 'chromapm-x64.tar.gz',
          top: 'chromapm-0.3.0',
          members: { chromapm: releaseProgramSource(), },
        },);
        await writeLockAs({ fixture, fileName: CURRENT_LOCK, lock: chromapmLock('1'.repeat(64,),), },);
        await fixture.answerCurl([{ urlIncludes: CHROMAPM_X64_URL, status: 200, bodyFile: archive.path, },],);
        const run = await runSetup({ fixture, tools: 'chromapm', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain('/chromapm.tar.gz: FAILED\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'refuses an archive that holds only the older program when the lock names it as chromapm',
      fn: async function olderArchiveAsNewerProgram() {
        await using fixture = await createStepFixture();
        /**
         The archive of the era before the rename, whose SHA-256 the newer lock records for `chromapm`.
         */
        const archive = await fixture.makeArchive({
          name: 'chromapm-x64.tar.gz',
          top: 'monochromatic-mpm-shadow-0.2.7-x86_64-unknown-linux-gnu',
          members: { 'mpm-shadow': releaseProgramSource(), },
        },);
        await writeLockAs({ fixture, fileName: CURRENT_LOCK, lock: chromapmLock(archive.sha256,), },);
        await fixture.answerCurl([{ urlIncludes: CHROMAPM_X64_URL, status: 200, bodyFile: archive.path, },],);
        const run = await runSetup({ fixture, tools: 'chromapm', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: the archive of chromapm holds no file named chromapm, so nothing was installed. Either the archive could not be read (tar says why above) or the release lays its files out differently from what this action expects; open the release named in ${CURRENT_LOCK} and check the file names in it.\n`,
        );
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual([],);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'installs nothing when chromapm.lock.json records no chromapm row, and never falls back to the older row',
      fn: async function chromapmRowMissing() {
        await using fixture = await createStepFixture();
        await writeLockAs({ fixture, fileName: CURRENT_LOCK, lock: lockWith('0'.repeat(64,),), },);
        const run = await runSetup({ fixture, tools: 'chromapm', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: ${CURRENT_LOCK} has no chromapm archive row for linux-x64; run 'mise run chromapm:update'\n`,
        );
        expect(await hasRecord({ records: fixture.records, name: 'curl-calls.jsonl', },),).toBe(false,);
      },
    },),
    it({
      name: 'ends with status 2 when the checkout holds neither lock file',
      fn: async function lockMissing() {
        await using fixture = await createStepFixture();
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(run.status,).toBe(2,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: the checkout at ${fixture.checkout} holds neither ${CURRENT_LOCK} nor ${LEGACY_LOCK}, so no tool has a row to install from. Run the step from the repository root after the checkout step, and restore the lock file with git.\n`,
        );
        expect(run.githubPath,).toBe('',);
      },
    },),

    //endregion The toolchain tool, whose two eras spell it and record it differently

    it({
      name: 'fails when the release checksums file does not list the archive, or lists another SHA-256',
      fn: async function releaseMismatch() {
        await using fixture = await createStepFixture();
        await fixture.writeLock(
          lockWith('0'.repeat(64,),),
        );
        /**
         A release whose checksums file has no line for the archive.
         */
        const [archiveRule,] = await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'file-enforcer',
        },);
        const sumsUrl = `${releaseBase(FILE_ENFORCER_CRATE,)}/${FILE_ENFORCER_CRATE}-${CRATE_VERSION}-sha256sums.txt`;
        await fixture.answerCurl([
          archiveRule as { urlIncludes: string; status: number; },
          { urlIncludes: sumsUrl, status: 200, body: `${'0'.repeat(64,)}  another.tar.gz\n`, },
        ],);
        const unlisted = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(unlisted.status,).toBe(1,);
        expect(unlisted.stderr,).toContain('no properly formatted checksum lines found',);
        await fixture.answerCurl([
          archiveRule as { urlIncludes: string; status: number; },
          {
            urlIncludes: sumsUrl,
            status: 200,
            body: `${'f'.repeat(64,)}  ${FILE_ENFORCER_CRATE}-${CRATE_VERSION}-${X64_TARGET}.tar.gz\n`,
          },
        ],);
        const wrong = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(wrong.status,).toBe(1,);
        expect(wrong.stdout,).toContain('.tar.gz: FAILED\n',);
      },
    },),
    it({
      name: 'ends with the status of a failing download, curl status 22 for an HTTP error',
      fn: async function downloadFails() {
        await using fixture = await createStepFixture();
        await fixture.writeLock(
          lockWith('0'.repeat(64,),),
        );
        await fixture.answerCurl([{ urlIncludes: releaseBase(FILE_ENFORCER_CRATE,), status: 404, },],);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(run.status,).toBe(22,);
        expect(run.stderr,).toContain('curl: (22) The requested URL returned error: 404\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'ends with status 1 and a message naming the archive and the missing file when the archive has no member named for the tool',
      fn: async function noMember() {
        await using fixture = await createStepFixture();
        await fixture.writeLock(
          lockWith('0'.repeat(64,),),
        );
        await fixture.answerCurl(await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'something-else',
        },),);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          '::error::repo-tools-setup: the archive of file-enforcer holds no file named file-enforcer, so nothing was installed. Either the archive could not be read (tar says why above) or the release lays its files out differently from what this action expects; open the release named in toolchain.lock.json and check the file names in it.\n',
        );
      },
    },),
    it({
      name: 'ends with the status of the installed program when its --version fails',
      fn: async function versionFails() {
        await using fixture = await createStepFixture();
        await fixture.writeLock(
          lockWith('0'.repeat(64,),),
        );
        await fixture.answerCurl(await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'file-enforcer',
        },),);
        const run = await runSetup({
          fixture,
          tools: 'file-enforcer',
          platform: 'Linux-X64',
          extra: { FAKE_TOOL_VERSION_EXIT: '3', },
        },);
        expect(run.status,).toBe(3,);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'ends with status 5 when the lock is not JSON, as jq did',
      fn: async function lockNotJson() {
        await using fixture = await createStepFixture();
        await writeFile(join(fixture.checkout, 'toolchain.lock.json',), '{ not json',);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expect(run.status,).toBe(5,);
        expect(run.githubPath,).toBe('',);
        expect(run.stderr,).toContain('::error::toolchain.lock.json is not valid JSON (',);
        expect(run.stderr,).toContain(`Restore the file from git, or regenerate it with 'mpm-shadow update'`,);
      },
    },),
    it({
      name: 'ends with status 127 and names the program when curl is not on PATH',
      fn: async function curlMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeLock(
          lockWith('0'.repeat(64,),),
        );
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', extra: { PATH: '/nonexistent', }, },);
        expect(run.status,).toBe(127,);
        expect(run.stderr,).toContain('::error::The program curl could not be started (',);
        expect(run.stderr,).toContain('Install it on the runner or put it on PATH before this step',);
      },
    },),
    it({
      name: 'ends with status 1 and names the variable when the tools input is not set',
      fn: async function toolsUnset() {
        await using fixture = await createStepFixture();
        const run = await fixture.run({
          command: [
            process.execPath,
            PROGRAM,
          ],
          env: { RUNNER_PLATFORM: 'Linux-X64', },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          '::error::The environment variable TOOLS is not set, and this step cannot run without it. Set it in the env block of the workflow step (or job) that runs this step; GitHub itself provides only the GITHUB_* and RUNNER_* variables.\n',
        );
      },
    },),
    it({
      name: 'installs the git policy CLI from the archive row of the lock, which is a GitHub release and never crates.io',
      fn: async function installsPolicyCli() {
        await using fixture = await createStepFixture();
        /**
         The release archive the lock row names, with the program inside one top folder as a release has it.
         */
        const archive = await fixture.makeArchive({
          name: 'policy-cli-x64.tar.gz',
          top: 'monochromatic-git-policy-cli-0.6.1-x86_64-unknown-linux-gnu',
          members: { 'monochromatic-git-policy-cli': releaseProgramSource(), },
        },);
        await fixture.writeLock({
          tools: {
            'cargo:monochromatic-git-policy-cli': {
              version: '0.6.1',
              artifacts: {
                'linux-x64': { url: 'https://example.invalid/policy-cli-x64.tar.gz', sha256: archive.sha256, },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/policy-cli-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'git-policy-cli', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('monochromatic-git-policy-cli 1.2.3-fake\n',);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['monochromatic-git-policy-cli',],);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
      },
    },),
    it({
      name: 'names the lock row and the fix when the lock has no archive row of this platform for the git policy CLI',
      fn: async function policyCliRowMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeLock({ tools: { 'cargo:monochromatic-git-policy-cli': { version: '0.6.1', artifacts: {}, }, }, },);
        const run = await runSetup({ fixture, tools: 'git-policy-cli', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: toolchain.lock.json has no cargo:monochromatic-git-policy-cli archive row for linux-x64; run 'mise run toolchain:update'\n`,
        );
      },
    },),
    it({
      name: 'installs the repository linter from the archive row of the lock',
      fn: async function installsLinter() {
        await using fixture = await createStepFixture();
        /**
         The release archive the lock row names, with the program inside one top folder as a release has it.
         */
        const archive = await fixture.makeArchive({
          name: 'linter-x64.tar.gz',
          top: 'monochromatic-lint-0.5.2-alpha.31-x86_64-unknown-linux-gnu',
          members: { 'monochromatic-lint': releaseProgramSource(), },
        },);
        await fixture.writeLock({
          tools: {
            'cargo:monochromatic-lint': {
              version: '0.5.2-alpha.31',
              artifacts: {
                'linux-x64': { url: 'https://example.invalid/linter-x64.tar.gz', sha256: archive.sha256, },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/linter-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'monochromatic-lint', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('monochromatic-lint 1.2.3-fake\n',);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['monochromatic-lint',],);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
      },
    },),
    it({
      name: 'names the lock row and the fix when the lock has no archive row of this platform for the repository linter',
      fn: async function linterRowMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeLock({ tools: { 'cargo:monochromatic-lint': { version: '0.5.2-alpha.31', artifacts: {}, }, }, },);
        const run = await runSetup({ fixture, tools: 'monochromatic-lint', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: toolchain.lock.json has no cargo:monochromatic-lint archive row for linux-x64; run 'mise run toolchain:update'\n`,
        );
      },
    },),
    //region Caddy, whose archive holds its program at the root

    it({
      name: 'installs caddy from the archive row of the lock, whose program sits at the archive root',
      fn: async function installsCaddy() {
        await using fixture = await createStepFixture();
        /**
         The archive as Caddy publishes it: `caddy` at the root, beside `LICENSE` and `README.md`.
         */
        const archive = await fixture.makeArchive({
          name: 'caddy_2.11.9_linux_amd64.tar.gz',
          top: '',
          members: {
            caddy: releaseProgramSource(),
            LICENSE: '// the license file Caddy publishes beside the program',
          },
        },);
        await fixture.writeLock({
          tools: {
            caddy: {
              version: '2.11.9',
              bins: ['caddy',],
              artifacts: {
                'linux-x64': { url: 'https://example.invalid/caddy-x64.tar.gz', sha256: archive.sha256, },
              },
            },
          },
        },);
        await fixture.answerCurl([
          { urlIncludes: 'https://example.invalid/caddy-x64.tar.gz', status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'caddy', platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        // The program lands in the archives' folder, so `tar --strip-components=0` is what this case holds: a member at the
        // root extracts with nothing stripped, and one folder above it would need `=1`. The lock's own check names the
        // archive by the full path it was saved at, as the `mpm-shadow` route's does.
        expect(run.stdout,).toContain('/caddy.tar.gz: OK\n',);
        expect(run.stdout,).toContain('caddy 1.2.3-fake\n',);
        expect(run.stderr,).toBe('',);
        expect(
          await readdir(join(fixture.runnerTemp, 'repo-tools-bin',),),
        ).toEqual(['caddy',],);
        expect(run.githubPath,).toBe(`${join(fixture.runnerTemp, 'repo-tools-bin',)}\n`,);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'names the lock row and the fix when the lock has no archive row of this platform for caddy',
      fn: async function caddyRowMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeLock({ tools: { caddy: { version: '2.11.9', bins: ['caddy',], artifacts: {}, }, }, },);
        const run = await runSetup({ fixture, tools: 'caddy', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: toolchain.lock.json has no caddy archive row for linux-x64; run 'mise run toolchain:update'\n`,
        );
      },
    },),

    //endregion Caddy, whose archive holds its program at the root

    //region The npm route

    it({
      name: 'installs pagefind with npm at the version the lock records, and puts the folder its program landed in on PATH',
      fn: async function installsPagefind() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await fixture.writeLock(npmLock({ npmPackage: PAGEFIND_PACKAGE, version: PAGEFIND_VERSION, },),);
        const run = await runSetup({ fixture, tools: PAGEFIND_PACKAGE, platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        /**
         The one install the step ran, whose `--prefix` folder is the step's own temporary one and so is read from the
         record rather than written here.
         */
        const [install,] = await npmCalls(fixture,);
        expect(install?.slice(
          0,
          3,
        ),).toEqual([
          'install',
          '--global',
          '--prefix',
        ],);
        expect(install?.[3],).toContain('npm-prefix',);
        // The package and the version come from the lock, so a lock that moves moves this word with it.
        expect(install?.[4],).toBe(`${PAGEFIND_PACKAGE}@${PAGEFIND_VERSION}`,);
        expect(run.stdout,).toBe(`pagefind ${PAGEFIND_VERSION}\n`,);
        expect(run.githubPath,).toContain('npm-prefix/bin\n',);
        expect(await programCalls({ fixture, program: PAGEFIND_PACKAGE, },),).toEqual([['--version',],],);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'runs the words agent-browser needs after its package lands, so the tool has the browser it drives',
      fn: async function installsAgentBrowser() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await fixture.writeLock(npmLock({ npmPackage: AGENT_BROWSER_PACKAGE, version: AGENT_BROWSER_VERSION, },),);
        const run = await runSetup({ fixture, tools: AGENT_BROWSER_PACKAGE, platform: 'Linux-X64', },);
        expect(run.status,).toBe(0,);
        expect((await npmCalls(fixture,)).length,).toBe(1,);
        // The version check comes first, so a package whose program does not start fails the step before the browser
        // download begins.
        expect(await programCalls({ fixture, program: AGENT_BROWSER_PACKAGE, },),).toEqual([
          ['--version',],
          ['install', '--with-deps',],
        ],);
        expect(run.stdout,).toBe(`agent-browser ${AGENT_BROWSER_VERSION}\n`,);
        expect(run.githubPath,).toContain('npm-prefix/bin\n',);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'stops before installing anything when the lock records no version for the npm package',
      fn: async function npmVersionMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await fixture.writeLock(npmLock({ npmPackage: PAGEFIND_PACKAGE, },),);
        const run = await runSetup({ fixture, tools: PAGEFIND_PACKAGE, platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: toolchain.lock.json has no npm:${PAGEFIND_PACKAGE} version; run 'mise run toolchain:update'\n`,
        );
        expect(await hasRecord({ records: fixture.records, name: 'npm-calls.jsonl', },),).toBe(false,);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'stops before installing anything when the lock records no program for the npm package',
      fn: async function npmProgramMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await fixture.writeLock(npmLock({ npmPackage: PAGEFIND_PACKAGE, version: PAGEFIND_VERSION, bins: [], },),);
        const run = await runSetup({ fixture, tools: PAGEFIND_PACKAGE, platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: toolchain.lock.json has no npm:${PAGEFIND_PACKAGE} bins; run 'mise run toolchain:update'\n`,
        );
        expect(await hasRecord({ records: fixture.records, name: 'npm-calls.jsonl', },),).toBe(false,);
      },
    },),
    it({
      name: 'names the step that installs Node when there is no npm on PATH',
      fn: async function npmMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await fixture.writeLock(npmLock({ npmPackage: PAGEFIND_PACKAGE, version: PAGEFIND_VERSION, },),);
        const run = await runSetup({
          fixture,
          tools: PAGEFIND_PACKAGE,
          platform: 'Linux-X64',
          extra: { PATH: '/nonexistent', },
        },);
        expect(run.status,).toBe(127,);
        expect(run.stderr,).toContain('::error::The program npm could not be started (',);
        expect(run.stderr,).toContain('npm is not on PATH, so no npm-route tool could be installed.');
        expect(run.stderr,).toContain('Run ./.github/actions/task-cli-setup before this step in the same job');
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'ends with the installer status and writes no PATH entry when npm fails',
      fn: async function npmFails() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await fixture.writeLock(npmLock({ npmPackage: PAGEFIND_PACKAGE, version: PAGEFIND_VERSION, },),);
        const run = await runSetup({
          fixture,
          tools: PAGEFIND_PACKAGE,
          platform: 'Linux-X64',
          extra: { FAKE_NPM_EXIT: '3', },
        },);
        expect(run.status,).toBe(3,);
        expect(run.stderr,).toContain('npm error fake failure\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'ends with the status of the installed npm program when its --version fails',
      fn: async function npmProgramVersionFails() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'npm', source: npmSource(), },);
        await fixture.writeLock(npmLock({ npmPackage: AGENT_BROWSER_PACKAGE, version: AGENT_BROWSER_VERSION, },),);
        const run = await runSetup({
          fixture,
          tools: AGENT_BROWSER_PACKAGE,
          platform: 'Linux-X64',
          extra: { FAKE_TOOL_VERSION_EXIT: '3', },
        },);
        expect(run.status,).toBe(3,);
        // The browser is never fetched, because the version check that runs first already failed.
        expect(await programCalls({ fixture, program: AGENT_BROWSER_PACKAGE, },),).toEqual([['--version',],],);
        expect(run.githubPath,).toBe('',);
      },
    },),

    //endregion The npm route

    it({
      name: 'installs nextest with the locked cargo-binstall, at the version the lock records, and puts its cabinet on PATH',
      fn: async function installsNextest() {
        await using fixture = await createStepFixture();
        /**
         The installer's archive, flat as `cargo-binstall` publishes it: its program at the root, in no folder.
         */
        const archive = await fixture.makeArchive({
          name: 'cargo-binstall.tgz',
          top: '',
          members: { 'cargo-binstall': binstallSource(), },
        },);
        await fixture.writeLock(cargoInstallLock({ archive, },),);
        await fixture.answerCurl([
          { urlIncludes: BINSTALL_ARCHIVE_URL, status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({
          fixture,
          tools: 'nextest',
          platform: 'Linux-X64',
          extra: { FAKE_BINSTALL_PROGRAM: NEXTEST_CRATE, },
        },);
        expect(run.status,).toBe(0,);
        expect(await binstallCalls(fixture,),).toEqual([
          {
            args: [
              '--no-confirm',
              '--disable-strategies',
              'compile,quick-install',
              '--version',
              NEXTEST_VERSION,
              '--root',
              join(fixture.runnerTemp, 'repo-tools-cargo',),
              NEXTEST_CRATE,
            ],
            // The fixture's environment carries GITHUB_TOKEN, as a step that has one does, and the installer may read it
            // to stay under GitHub's anonymous rate limit; nothing of its value reaches a stream or a runner file.
            tokenPresent: true,
          },
        ],);
        expect(run.stdout,).toContain(`${NEXTEST_CRATE} 9.9.9-fake\n`,);
        expect(run.githubPath,).toBe(
          `${join(fixture.runnerTemp, 'repo-tools-bin',)}\n${join(fixture.runnerTemp, 'repo-tools-cargo', 'bin',)}\n`,
        );
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'passes the recorded default-features switch to the installer',
      fn: async function installsWithoutDefaultFeatures() {
        await using fixture = await createStepFixture();
        const archive = await fixture.makeArchive({
          name: 'cargo-binstall.tgz',
          top: '',
          members: { 'cargo-binstall': binstallSource(), },
        },);
        await fixture.writeLock(cargoInstallLock({ archive, noDefaultFeatures: true, },),);
        await fixture.answerCurl([
          { urlIncludes: BINSTALL_ARCHIVE_URL, status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({
          fixture,
          tools: 'nextest',
          platform: 'Linux-X64',
          extra: { FAKE_BINSTALL_PROGRAM: NEXTEST_CRATE, },
        },);
        expect(run.status,).toBe(0,);
        expect(await binstallCalls(fixture,),).toEqual([
          {
            args: [
              '--no-confirm',
              '--disable-strategies',
              'compile,quick-install',
              '--version',
              NEXTEST_VERSION,
              '--root',
              join(fixture.runnerTemp, 'repo-tools-cargo',),
              '--no-default-features',
              NEXTEST_CRATE,
            ],
            tokenPresent: true,
          },
        ],);
        expect(run.stdout,).toContain(`${NEXTEST_CRATE} 9.9.9-fake\n`,);
        expectNoSecret(run,);
      },
    },),
    it({
      name: 'ends with the installer status and writes no PATH entry when the installer fails',
      fn: async function installerFails() {
        await using fixture = await createStepFixture();
        const archive = await fixture.makeArchive({
          name: 'cargo-binstall.tgz',
          top: '',
          members: { 'cargo-binstall': binstallSource(), },
        },);
        await fixture.writeLock(cargoInstallLock({ archive, },),);
        await fixture.answerCurl([
          { urlIncludes: BINSTALL_ARCHIVE_URL, status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({
          fixture,
          tools: 'nextest',
          platform: 'Linux-X64',
          extra: { FAKE_BINSTALL_PROGRAM: NEXTEST_CRATE, FAKE_BINSTALL_EXIT: '3', },
        },);
        expect(run.status,).toBe(3,);
        expect(run.stderr,).toContain('cargo-binstall: ERROR Fatal error: fake failure\n',);
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'stops before downloading the installer when the lock records no version for the crate',
      fn: async function crateVersionMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeLock({ tools: { [`cargo:${NEXTEST_CRATE}`]: { bins: [NEXTEST_CRATE,], }, }, },);
        const run = await runSetup({ fixture, tools: 'nextest', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: toolchain.lock.json has no cargo:${NEXTEST_CRATE} version; run 'mise run toolchain:update'\n`,
        );
        expect(await hasRecord({ records: fixture.records, name: 'curl-calls.jsonl', },),).toBe(false,);
      },
    },),
    it({
      name: 'stops before downloading the installer when the lock records no program for the crate',
      fn: async function crateProgramMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeLock({ tools: { [`cargo:${NEXTEST_CRATE}`]: { version: NEXTEST_VERSION, bins: [], }, }, },);
        const run = await runSetup({ fixture, tools: 'nextest', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: toolchain.lock.json has no cargo:${NEXTEST_CRATE} bins; run 'mise run toolchain:update'\n`,
        );
      },
    },),
    it({
      name: 'names the installer row when the lock has no archive row of this platform for it',
      fn: async function installerRowMissing() {
        await using fixture = await createStepFixture();
        await fixture.writeLock({ tools: { [`cargo:${NEXTEST_CRATE}`]: { version: NEXTEST_VERSION, bins: [NEXTEST_CRATE,], }, }, },);
        const run = await runSetup({ fixture, tools: 'nextest', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          `::error::repo-tools-setup: toolchain.lock.json has no cargo-binstall archive row for linux-x64; run 'mise run toolchain:update'\n`,
        );
      },
    },),
    it({
      name: 'reports an installer archive that keeps its program inside a folder, which this route does not strip',
      fn: async function installerArchiveNotFlat() {
        await using fixture = await createStepFixture();
        /**
         An archive with the installer inside a folder of its own, which is not how `cargo-binstall` publishes it.
         */
        const archive = await fixture.makeArchive({
          name: 'cargo-binstall.tgz',
          top: `cargo-binstall-${BINSTALL_VERSION}`,
          members: { 'cargo-binstall': binstallSource(), },
        },);
        await fixture.writeLock(cargoInstallLock({ archive, },),);
        await fixture.answerCurl([
          { urlIncludes: BINSTALL_ARCHIVE_URL, status: 200, bodyFile: archive.path, },
        ],);
        const run = await runSetup({ fixture, tools: 'nextest', platform: 'Linux-X64', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toBe(
          '::error::repo-tools-setup: the archive of cargo-binstall holds no file named cargo-binstall at its root, so nothing was installed. The lock names the archive; open it and check where the release lays its files out, which this route expects at the root.\n',
        );
        expect(run.githubPath,).toBe('',);
      },
    },),
    it({
      name: 'keeps the secret out of every output and file, and off every command line',
      fn: async function keepsSecret() {
        await using fixture = await createStepFixture();
        await fixture.writeLock(
          lockWith('0'.repeat(64,),),
        );
        await fixture.answerCurl(await serveRelease({
          fixture,
          crate: FILE_ENFORCER_CRATE,
          target: X64_TARGET,
          program: 'file-enforcer',
        },),);
        const run = await runSetup({ fixture, tools: 'file-enforcer', platform: 'Linux-X64', },);
        expectNoSecret(run,);
        expect(await readFile(join(fixture.records, 'curl-calls.jsonl',), 'utf8',),).not.toContain(FAKE_SECRET,);
      },
    },),
  ],
},);
