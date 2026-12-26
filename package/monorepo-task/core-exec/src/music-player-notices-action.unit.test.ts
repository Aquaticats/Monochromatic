/**
 Exercises `music-player-notices-action.ts` through subprocesses with the disposable runner: the lock validation, the
 cargo-binstall checksum before unpacking, and the notices file staging.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createHash, } from 'node:crypto';
import {
  access,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { constants as fileConstants, } from 'node:fs';
import { join, } from 'node:path';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { createStepFixture, type StepRun, } from './github-actions-step-fixture.ts';

/**
 The notices step program under test.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-notices-action.ts',);

/**
 The cargo-binstall URL the lock fixture records.
 */
const BINSTALL_URL = 'https://github.com/cargo-bins/cargo-binstall/releases/download/v1.25.3/cargo-binstall.tgz';

/**
 Builds a stand-in program source that records its arguments and runs a body.

 @param name - Record basename

 @param body - Extra Node source

 @returns The stand-in source
 */
function recorder(name: string, body: string,): string {
  return `
const fs = require('node:fs');
const path = require('node:path');
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${name}.jsonl'), JSON.stringify(process.argv.slice(2)) + '\\n');
${body}
`;
}

/**
 Reads a file that may be absent.

 @param path - File to read

 @returns Its text, or an empty string when the file is absent

 @throws When reading fails for a reason other than absence
 */
async function readOrEmpty(path: string,): Promise<string> {
  try {
    return await readFile(path, 'utf8',);
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;
    return '';
  }
}


/**
 Whether a path exists.

 @param path - Path to test

 @returns True when the path exists

 @throws When the lookup fails for a reason other than absence
 */
async function exists(path: string,): Promise<boolean> {
  try {
    await access(path, fileConstants.F_OK,);
    return true;
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;
    return false;
  }
}

/**
 Reads the JSON lines a stand-in recorded.

 @param fixture - The disposable runner

 @param name - Record file name without extension

 @returns One parsed argument list per line
 */
async function callsOf(
  fixture: Awaited<ReturnType<typeof createStepFixture>>,
  name: string,
): Promise<readonly (readonly string[])[]> {
  /**
   The record file's text.
   */
  const text = await readOrEmpty(join(fixture.records, `${name}.jsonl`,),);
  return text.split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): readonly string[] {
      return JSON.parse(line,) as readonly string[];
    },);
}

/**
 Runs the notices step program with the fixture runner.

 @param fixture - The disposable runner

 @param step - Subcommand name

 @param extra - Additional environment variables

 @returns What the step left

 @example
 ```ts
 const run = await runNotices({ fixture, step: 'write-notices', extra: { VERSION: '1.2.3', }, },);
 ```
 */
async function runNotices(
  {
    fixture,
    step,
    extra = {},
  }: {
    readonly fixture: Awaited<ReturnType<typeof createStepFixture>>;
    readonly step: string;
    readonly extra?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [process.execPath, PROGRAM, step,],
    env: {
      // Named, so the test says the same on a runner, which sets it, and on a developer's machine.
      GITHUB_ACTIONS: 'true',
      ...extra,
    },
  },);
}

await describe({
  name: 'music player notices action step program',
  children: [
    describe({
      name: 'install-toolchain',
      children: [
        it({
          name: 'verifies the locked archive SHA-256 before unpacking it and appends the toolchain, path and marker',
          fn: async function installsTools() {
            await using fixture = await createStepFixture();
            const archive = await fixture.makeArchive({
              name: 'binstall.tgz',
              top: '',
              members: { 'cargo-binstall': 'console.log("installed");\n', },
            },);
            await fixture.answerCurl([{ urlIncludes: BINSTALL_URL, status: 200, bodyFile: archive.path, },],);
            await fixture.writeLock({
              tools: {
                rust: { version: 'nightly-2026-12-17', },
                'cargo-binstall': {
                  artifacts: {
                    'linux-x64': { url: BINSTALL_URL, sha256: archive.sha256, },
                  },
                },
                'cargo:cargo-about': { version: '0.9.2', },
              },
            },);
            await fixture.writeProgram({ name: 'rustup', source: recorder('rustup', 'process.exit(0);',), },);
            await fixture.writeProgram({ name: 'cargo', source: recorder('cargo', 'process.exit(0);',), },);
            const run = await runNotices({
              fixture,
              step: 'install-toolchain',
              extra: { RUNNER_TEMP: fixture.runnerTemp, },
            },);
            expect(run.status,).toBe(0,);
            expect(await callsOf(fixture, 'rustup',),).toEqual([
              ['toolchain', 'install', 'nightly-2026-12-17', '--profile', 'minimal', '--no-self-update',],
              ['default', 'nightly-2026-12-17',],
            ],);
            expect(await callsOf(fixture, 'cargo',),).toEqual([
              ['binstall', '--no-confirm', '--version', '0.9.2', 'cargo-about',],
              ['about', '--version',],
            ],);
            expect(run.githubEnv,).toBe('RUSTUP_TOOLCHAIN=nightly-2026-12-17\n',);
            expect(run.githubPath,).toBe(`${fixture.runnerTemp}/binstall\n`,);
            expect(await readFile(join(fixture.runnerTemp, 'binstall', 'cargo-binstall',), 'utf8',),)
              .toContain('installed',);
          },
        },),
        it({
          name: 'fails on a checksum mismatch before unpacking the archive or installing cargo-about',
          fn: async function checksumGuard() {
            await using fixture = await createStepFixture();
            const archive = await fixture.makeArchive({
              name: 'binstall.tgz',
              top: '',
              members: { 'cargo-binstall': 'console.log("installed");\n', },
            },);
            await fixture.answerCurl([{ urlIncludes: BINSTALL_URL, status: 200, bodyFile: archive.path, },],);
            const wrong = createHash('sha256',)
              .update('not the archive',)
              .digest('hex',);
            await fixture.writeLock({
              tools: {
                rust: { version: 'nightly-2026-12-17', },
                'cargo-binstall': {
                  artifacts: {
                    'linux-x64': { url: BINSTALL_URL, sha256: wrong, },
                  },
                },
                'cargo:cargo-about': { version: '0.9.2', },
              },
            },);
            await fixture.writeProgram({ name: 'rustup', source: 'process.exit(0);', },);
            await fixture.writeProgram({ name: 'cargo', source: 'process.exit(0);', },);
            const run = await runNotices({
              fixture,
              step: 'install-toolchain',
              extra: { RUNNER_TEMP: fixture.runnerTemp, },
            },);
            expect(run.status,).toBe(1,);
            expect(run.githubPath,).toBe('',);
            expect(run.githubEnv,).toBe('RUSTUP_TOOLCHAIN=nightly-2026-12-17\n',);
            expect(
              await exists(join(fixture.runnerTemp, 'binstall', 'cargo-binstall',),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'refuses a lock whose Rust version or cargo-binstall URL is not the expected shape',
          fn: async function refusesBadPins() {
            await using fixture = await createStepFixture();
            await fixture.writeLock({
              tools: {
                rust: { version: 'stable', },
                'cargo-binstall': {
                  artifacts: {
                    'linux-x64': { url: BINSTALL_URL, sha256: 'a'.repeat(64,), },
                  },
                },
                'cargo:cargo-about': { version: '0.9.2', },
              },
            },);
            const badVersion = await runNotices({
              fixture,
              step: 'install-toolchain',
              extra: { RUNNER_TEMP: fixture.runnerTemp, },
            },);
            expect(badVersion.status,).toBe(1,);
            expect(badVersion.stdout,).toContain("Unexpected Rust version in chromapm.lock.json: 'stable'",);
            await fixture.writeLock({
              tools: {
                rust: { version: 'nightly-2026-12-17', },
                'cargo-binstall': {
                  artifacts: {
                    'linux-x64': { url: 'https://example.invalid/binstall.tgz', sha256: 'a'.repeat(64,), },
                  },
                },
                'cargo:cargo-about': { version: '0.9.2', },
              },
            },);
            const badUrl = await runNotices({
              fixture,
              step: 'install-toolchain',
              extra: { RUNNER_TEMP: fixture.runnerTemp, },
            },);
            expect(badUrl.status,).toBe(1,);
            expect(badUrl.stdout,).toContain("Unexpected cargo-binstall archive in chromapm.lock.json: 'https://example.invalid/binstall.tgz'",);
          },
        },),
      ],
    },),
    describe({
      name: 'write-notices',
      children: [
        it({
          name: 'runs the notices task and copies the notices file under the release name',
          fn: async function stagesNotices() {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'pants',
              source: recorder('pants', 'process.exit(0);',),
            },);
            const source = join(fixture.checkout, 'package/music-player/desktop-app/target/THIRD-PARTY-LICENSES.txt',);
            await mkdir(join(fixture.checkout, 'package/music-player/desktop-app/target',), { recursive: true, },);
            const notices = 'license notices\nCompiled into the program from rustc 1.2.3. This is the notice that toolchain ships\n';
            await writeFile(source, notices,);
            await fixture.writeProgram({ name: 'rustc', source: 'console.log("rustc 1.2.3");', },);
            const run = await runNotices({
              fixture,
              step: 'write-notices',
              extra: { VERSION: '1.2.3', },
            },);
            expect(run.status,).toBe(0,);
            expect(await callsOf(fixture, 'pants',),).toEqual([
              ['--no-pantsd', 'export-codegen', '//package/music-player/desktop-app:notices',],
            ],);
            expect(await readFile(join(fixture.checkout, 'dist/music-player-1.2.3-desktop-third-party-licenses.txt',), 'utf8',),)
              .toBe(notices,);
            expect(run.stdout,).toContain('music-player-1.2.3-desktop-third-party-licenses.txt',);
          },
        },),
        it({
          name: 'stops before creating dist when the notices name another compiler than the job has',
          fn: async function otherCompiler() {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({ name: 'pants', source: 'process.exit(0);', },);
            await fixture.writeProgram({ name: 'rustc', source: 'console.log("rustc 1.2.3");', },);
            await mkdir(join(fixture.checkout, 'package/music-player/desktop-app/target',), { recursive: true, },);
            await writeFile(
              join(fixture.checkout, 'package/music-player/desktop-app/target/THIRD-PARTY-LICENSES.txt',),
              'Compiled into the program from rustc 1.2.2. This is the notice that toolchain ships\n',
            );
            const run = await runNotices({
              fixture,
              step: 'write-notices',
              extra: { VERSION: '1.2.3', },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain('::error::The notices name rustc 1.2.2, and this job builds the program with rustc 1.2.3',);
            expect(
              await exists(join(fixture.checkout, 'dist',),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'stops before creating dist when the notices task fails',
          fn: async function taskFails() {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({ name: 'pants', source: 'process.exit(7);', },);
            const run = await runNotices({
              fixture,
              step: 'write-notices',
              extra: { VERSION: '1.2.3', },
            },);
            expect(run.status,).toBe(7,);
            expect(
              await exists(join(fixture.checkout, 'dist',),),
            ).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
