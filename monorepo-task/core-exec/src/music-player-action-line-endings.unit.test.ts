/**
 Exercises every reading of another program's output in the Music Player release action step programs with Windows line
 endings (`\r\n`) and Unix line endings (`\n`), so a trailing carriage return cannot survive where the old shell lines
 stripped it.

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

import {
  cargoManifestVersion,
  firstLowercaseWord,
  pythonSplitLines,
  rustcHost,
  withoutTrailingLineBreaks,
} from '../dist/final/node/testing-music-player-release.mjs';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { writeScript, } from './github-actions-step-fixture-process.ts';
import { createStepFixture, type StepRun, } from './github-actions-step-fixture.ts';

//region Fixture helpers

/**
 The three action step programs these tests run.
 */
const PROGRAMS = {
  alpine: join(import.meta.dirname, 'music-player-alpine-action.ts',),
  desktop: join(import.meta.dirname, 'music-player-desktop-action.ts',),
  windowsTests: join(import.meta.dirname, 'music-player-windows-tests-action.ts',),
} as const;

/**
 The container bounds every Alpine step needs.
 */
const BOUNDS = {
  BUILD_MEMORY: '12g',
  BUILD_CPUS: '4',
  BUILD_CPU_QUOTA: '400000',
  CONTAINER_EXTRA_OPTIONS: '--pids-limit=1024',
} as const;

/**
 The stand-in podman program: records every call and answers from the `PODMAN_RULES` JSON array.
 */
const PODMAN_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const argv = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'podman.jsonl'), JSON.stringify(argv) + '\\n');
const rules = JSON.parse(process.env.PODMAN_RULES ?? '[]');
const joined = argv.join(' ');
for (const rule of rules) {
  if (rule.all.every((part) => joined.includes(part))) {
    if (rule.stdout !== undefined) process.stdout.write(rule.stdout);
    if (rule.stderr !== undefined) process.stderr.write(rule.stderr);
    process.exit(rule.status ?? 0);
  }
}
process.exit(0);
`;

/**
 Builds a stand-in program that records its arguments and runs the given body.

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
 Reads a JSON line record written by a stand-in.

 @param fixture - The disposable runner

 @param name - Record basename

 @returns One parsed value per line
 */
async function recordsOf(
  fixture: Awaited<ReturnType<typeof createStepFixture>>,
  name: string,
): Promise<readonly unknown[]> {
  /**
   The record file's text.
   */
  const text = await readFile(join(fixture.records, `${name}.jsonl`,), 'utf8',);
  return text.split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): unknown {
      return JSON.parse(line,) as unknown;
    },);
}

/**
 Runs a step subcommand of one of the action programs.

 @param fixture - The disposable runner

 @param program - The step program path

 @param step - Subcommand name

 @param extra - Environment variables of the step

 @returns What the step left
 */
async function runStep(
  {
    fixture,
    program,
    step,
    extra = {},
  }: {
    readonly fixture: Awaited<ReturnType<typeof createStepFixture>>;
    readonly program: string;
    readonly step: string;
    readonly extra?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [process.execPath, program, step,],
    env: extra,
  },);
}

/**
 Writes stand-in `tar` and `gzip` programs that record the arguments and produce an empty archive.

 @param fixture - The disposable runner
 */
async function writeRecordingPipeline(fixture: Awaited<ReturnType<typeof createStepFixture>>,): Promise<void> {
  await fixture.writeProgram({
    name: 'tar',
    source: recorder('tar', 'process.exit(0);',),
  },);
  await fixture.writeProgram({
    name: 'gzip',
    source: 'process.stdin.resume(); process.stdin.on("end", () => process.exit(0));',
  },);
}

/**
 Makes the files an Alpine package run stages.

 @param fixture - The disposable runner
 */
async function prepareAlpinePackage(fixture: Awaited<ReturnType<typeof createStepFixture>>,): Promise<void> {
  await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
  /**
   The desktop package folder.
   */
  const app = join(fixture.checkout, 'package/music-player/desktop-app',);
  await mkdir(join(app, 'share/applications',), { recursive: true, },);
  await mkdir(join(app, 'share/dbus-1/services',), { recursive: true, },);
  await mkdir(join(app, 'asset',), { recursive: true, },);
  await mkdir(join(fixture.checkout, 'notices',), { recursive: true, },);
  await mkdir(join(fixture.runnerTemp, 'target/release',), { recursive: true, },);
  await writeFile(join(fixture.runnerTemp, 'target/release/music-player',), 'binary\n',);
  await writeFile(join(app, 'share/applications/monochromatic.music-player.desktop',), 'desktop\n',);
  await writeFile(join(app, 'share/dbus-1/services/monochromatic.music-player.service',), 'service\n',);
  await writeFile(join(app, 'asset/icon.svg',), '<svg/>\n',);
  await writeFile(join(fixture.checkout, 'LICENSE',), 'license\n',);
  await writeFile(join(fixture.checkout, 'notices/notices.txt',), 'notices\n',);
}

/**
 Makes the files a desktop Linux package run stages.

 @param fixture - The disposable runner
 */
async function prepareDesktopPackage(fixture: Awaited<ReturnType<typeof createStepFixture>>,): Promise<void> {
  /**
   The desktop package folder.
   */
  const app = join(fixture.checkout, 'package/music-player/desktop-app',);
  await mkdir(join(app, 'share/applications',), { recursive: true, },);
  await mkdir(join(app, 'share/dbus-1/services',), { recursive: true, },);
  await mkdir(join(app, 'asset',), { recursive: true, },);
  await mkdir(join(app, 'target/x86_64-unknown-linux-gnu/release',), { recursive: true, },);
  await mkdir(join(fixture.checkout, 'notices',), { recursive: true, },);
  await writeFile(join(app, 'target/x86_64-unknown-linux-gnu/release/music-player',), 'binary\n',);
  await writeFile(join(app, 'share/applications/monochromatic.music-player.desktop',), 'desktop\n',);
  await writeFile(join(app, 'share/dbus-1/services/monochromatic.music-player.service',), 'service\n',);
  await writeFile(join(app, 'asset/icon.svg',), '<svg/>\n',);
  await writeFile(join(fixture.checkout, 'LICENSE',), 'license\n',);
  await writeFile(join(fixture.checkout, 'notices/music-player-1.2.3-desktop-third-party-licenses.txt',), 'notices\n',);
}

/**
 Writes the desktop manifest and a debug executable script for a Windows test step.

 @param fixture - The disposable runner

 @param manifest - The `Cargo.toml` text

 @param executableSource - Node source of the debug executable

 @returns The executable path
 */
async function prepareWindowsApp(
  {
    fixture,
    manifest,
    executableSource,
  }: {
    readonly fixture: Awaited<ReturnType<typeof createStepFixture>>;
    readonly manifest: string;
    readonly executableSource: string;
  },
): Promise<string> {
  /**
   The desktop package folder.
   */
  const app = join(fixture.checkout, 'package/music-player/desktop-app',);
  await mkdir(join(app, 'fixture',), { recursive: true, },);
  await writeFile(join(app, 'Cargo.toml',), manifest,);
  /**
   The debug executable path.
   */
  const exe = join(app, 'target/x86_64-pc-windows-msvc/debug/music-player.exe',);
  await mkdir(join(exe, '..',), { recursive: true, },);
  await writeScript({
    path: exe,
    source: executableSource,
  },);
  return exe;
}

//endregion Fixture helpers

await describe({
  name: 'music player action line endings',
  children: [
    //region Shared readers

    describe({
      name: 'shared readers',
      children: [
        it({
          name: 'withoutTrailingLineBreaks drops LF and CRLF endings and keeps inner line endings',
          fn: async function dropsLineEndings() {
            expect(withoutTrailingLineBreaks('200\n',),).toBe('200',);
            expect(withoutTrailingLineBreaks('200\r\n',),).toBe('200',);
            expect(withoutTrailingLineBreaks('a\r\nb\r\n',),).toBe('a\r\nb',);
            expect(withoutTrailingLineBreaks('a\n\n',),).toBe('a',);
            expect(withoutTrailingLineBreaks('a\r\n\r\n',),).toBe('a',);
          },
        },),
        it({
          name: 'cargoManifestVersion reads a CRLF Cargo.toml and returns the version without the carriage return',
          fn: async function readsCrlfManifest() {
            expect(
              cargoManifestVersion('[package]\r\nname = "music-player"\r\nversion = "1.2.3"\r\n',),
            ).toBe('1.2.3',);
          },
        },),
        it({
          name: 'rustcHost, firstLowercaseWord and pythonSplitLines accept CRLF input',
          fn: async function readsOtherReaders() {
            expect(
              rustcHost('rustc 1.0\r\nhost: x86_64-pc-windows-gnu\r\nrelease: 1.0\r\n',),
            ).toBe('x86_64-pc-windows-gnu',);
            expect(firstLowercaseWord('LINK.EXE /OUT:x\r\n',),).toBe('link.exe',);
            expect(pythonSplitLines('a\r\nb\n',),).toEqual(['a', 'b',],);
          },
        },),
      ],
    },),

    //endregion Shared readers

    //region Alpine action

    describe({
      name: 'alpine action',
      children: [
        it({
          name: 'check-toolchain prints a CRLF verbose version without the trailing carriage return',
          fn: async function checksCrlfToolchain() {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.alpine,
              step: 'check-toolchain',
              extra: {
                ...BOUNDS,
                ALPINE_HOST: 'x86_64-alpine-linux-musl',
                PODMAN_RULES: JSON.stringify([
                  { all: ['rustc', '--version', '--verbose',], stdout: 'host: x86_64-alpine-linux-musl\r\n', },
                ],),
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toBe('host: x86_64-alpine-linux-musl\n',);
          },
        },),
        it({
          name: 'read-toolchain strips a CRLF rustc version before hashing the key',
          fn: async function readsCrlfToolchain() {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
            const apk = 'pkg-b-1.0\npkg-a-2.0\n';
            const run = await runStep({
              fixture,
              program: PROGRAMS.alpine,
              step: 'read-toolchain',
              extra: {
                ...BOUNDS,
                PODMAN_RULES: JSON.stringify([
                  { all: ['apk', 'info',], stdout: apk, },
                  { all: ['rustc', '--version',], stdout: 'rustc 1.96.1 (abcdef 2026-01-01)\r\n', },
                ],),
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.githubOutput,).toContain('key=rustc_1.96.1_abcdef_2026-01-01-',);
            expect(run.stdout,).toContain('toolchain: rustc_1.96.1_abcdef_2026-01-01 packages ');
            expect(run.githubOutput,).not.toContain('\r',);
            expect(run.stdout,).not.toContain('\r',);
          },
        },),
        it({
          name: 'package reads a CRLF alpine-release and fills INSTALL.txt with the branch',
          fn: async function packagesCrlfRelease() {
            await using fixture = await createStepFixture();
            await prepareAlpinePackage(fixture,);
            await writeRecordingPipeline(fixture,);
            await fixture.writeProgram({ name: 'git', source: recorder('git', 'console.log("1700000000");',), },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.alpine,
              step: 'package',
              extra: {
                VERSION: '1.2.3',
                ARCH: 'x64',
                RUNNER_TEMP: fixture.runnerTemp,
                NOTICES: 'notices/notices.txt',
                CONTAINER_EXTRA_OPTIONS: '--pids-limit=1024',
                PODMAN_RULES: JSON.stringify([
                  { all: ['cat', '/etc/alpine-release',], stdout: '3.25.0\r\n', },
                ],),
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.githubOutput,).toBe('asset=dist/music-player-1.2.3-linux-musl-x64.tar.gz\n',);
            /**
             The staged install instructions.
             */
            const install = await readFile(
              join(fixture.checkout, 'dist/music-player-1.2.3-linux-musl-x64/INSTALL.txt',),
              'utf8',
            );
            expect(install,).toContain('Needs Alpine 3.25 or newer',);
          },
        },),
        it({
          name: 'package passes a CRLF git epoch as --mtime without its carriage return',
          fn: async function packagesCrlfEpoch() {
            await using fixture = await createStepFixture();
            await prepareAlpinePackage(fixture,);
            await writeRecordingPipeline(fixture,);
            await fixture.writeProgram({
              name: 'git',
              source: recorder('git', String.raw`process.stdout.write("1700000000\r\n");`,),
            },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.alpine,
              step: 'package',
              extra: {
                VERSION: '1.2.3',
                ARCH: 'x64',
                RUNNER_TEMP: fixture.runnerTemp,
                NOTICES: 'notices/notices.txt',
                CONTAINER_EXTRA_OPTIONS: '--pids-limit=1024',
                PODMAN_RULES: JSON.stringify([
                  { all: ['cat', '/etc/alpine-release',], stdout: '3.25.0\n', },
                ],),
              },
            },);
            expect(run.status,).toBe(0,);
            const tarCalls = await recordsOf(fixture, 'tar',);
            expect(tarCalls[0],).toContain('--mtime=@1700000000',);
            expect(tarCalls[0],).not.toContain('--mtime=@1700000000\r',);
          },
        },),
        it({
          name: 'smoke-runtime accepts a CRLF version line from the runtime container',
          fn: async function smokeRuntimeCrlf() {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
            /**
             The notices path relative to the checkout.
             */
            const noticesPath = join(fixture.checkout, 'notices/notices.txt',);
            await mkdir(join(fixture.checkout, 'notices',), { recursive: true, },);
            const notices = 'slint 1.19.1\nopus1 0.3.0\noxideav-opus 0.1.4\nrusty_vorbis 0.6.0\ntwox-hash 2.1.5\naes-gcm 0.11.1\nicu_collator 2.4.1\ncpal 0.18.2\nalsa 0.11.0\n';
            await writeFile(noticesPath, notices,);
            const run = await runStep({
              fixture,
              program: PROGRAMS.alpine,
              step: 'smoke-runtime',
              extra: {
                ...BOUNDS,
                RUNNER_TEMP: fixture.runnerTemp,
                VERSION: '1.2.3',
                NOTICES: 'notices/notices.txt',
                PODMAN_RULES: JSON.stringify([
                  { all: ['--licenses',], stdout: notices, },
                  { all: ['music-player', '--version',], stdout: 'music-player 1.2.3\r\n', },
                ],),
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('music-player 1.2.3\n',);
          },
        },),
      ],
    },),

    //endregion Alpine action

    //region Desktop action

    describe({
      name: 'desktop action',
      children: [
        it({
          name: 'mingw-install strips a CRLF cygpath answer before running the MSYS2 bash',
          fn: async function installsCrlfCygpath() {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'cygpath',
              source: String.raw`process.stdout.write("fake-bash\r\n");`,
            },);
            await fixture.writeProgram({
              name: 'fake-bash',
              source: recorder('msys-bash', 'process.exit(0);',),
            },);
            await fixture.writeProgram({
              name: 'du',
              source: recorder('du', 'process.exit(0);',),
            },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.desktop,
              step: 'mingw-install',
            },);
            expect(run.status,).toBe(0,);
            expect(await recordsOf(fixture, 'msys-bash',),).toEqual([
              ['-lc', `pacman --sync --refresh --noconfirm --needed "\${MINGW_PACKAGE_PREFIX}-gcc"`,],
              ['-lc', 'pacman --sync --clean --noconfirm',],
            ],);
          },
        },),
        it({
          name: 'mingw-path strips a CRLF cygpath bin folder and finds the tools on PATH',
          fn: async function findsToolsWithCrlfBin() {
            await using fixture = await createStepFixture();
            /**
             A fixture folder the fake UCRT64 tool scripts live in.
             */
            const binDir = join(fixture.checkout, 'ucrt64/bin',);
            await mkdir(binDir, { recursive: true, },);
            await Promise.all(['gcc', 'ld', 'dlltool', 'windres', 'ar', 'cmake', 'ninja',].map(async function makeTool(tool: string,): Promise<void> {
              await writeScript({
                path: join(binDir, tool,),
                source: tool === 'gcc'
                  ? String.raw`if (process.argv.includes("-dumpmachine")) process.stdout.write("x86_64-w64-mingw32\n"); else process.stdout.write("gcc first\r\ngcc second\r\n");`
                  : tool === 'ld'
                    ? String.raw`process.stdout.write("ld first\r\nld second\r\n");`
                    : 'process.exit(0);',
              },);
            },),);
            await fixture.writeProgram({
              name: 'cygpath',
              source: `process.stdout.write(${JSON.stringify(`${binDir}\r\n`,)});`,
            },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.desktop,
              step: 'mingw-path',
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain(`gcc: ${join(binDir, 'gcc',)}`);
            expect(run.stdout,).toContain('gcc first');
          },
        },),
        it({
          name: 'mingw-path strips a CRLF gcc -dumpmachine answer before checking the target',
          fn: async function checksCrlfMachine() {
            await using fixture = await createStepFixture();
            /**
             A fixture folder the fake UCRT64 tool scripts live in.
             */
            const binDir = join(fixture.checkout, 'ucrt64/bin',);
            await mkdir(binDir, { recursive: true, },);
            await Promise.all(['gcc', 'ld', 'dlltool', 'windres', 'ar', 'cmake', 'ninja',].map(async function makeTool(tool: string,): Promise<void> {
              await writeScript({
                path: join(binDir, tool,),
                source: tool === 'gcc'
                  ? String.raw`if (process.argv.includes("-dumpmachine")) process.stdout.write("x86_64-w64-mingw32\r\n"); else process.stdout.write("gcc first\n");`
                  : 'process.exit(0);',
              },);
            },),);
            await fixture.writeProgram({
              name: 'cygpath',
              source: `process.stdout.write(${JSON.stringify(`${binDir}\n`,)});`,
            },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.desktop,
              step: 'mingw-path',
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('x86_64-w64-mingw32\n',);
            expect(run.stdout,).not.toContain('gcc targets',);
          },
        },),
        it({
          name: 'build-binary passes a CRLF cygpath CARGO_HOME without its carriage return',
          fn: async function buildsWithCrlfCargoHome() {
            await using fixture = await createStepFixture();
            await mkdir(join(fixture.checkout, 'package/music-player/desktop-app',), { recursive: true, },);
            await fixture.writeProgram({
              name: 'cygpath',
              source: String.raw`process.stdout.write("C:\\temp\\release-gnu-cargo\r\n");`,
            },);
            await fixture.writeProgram({
              name: 'cargo',
              source: `
const fs = require('node:fs');
const path = require('node:path');
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'cargo-home.txt'), (process.env.CARGO_HOME ?? '') + '\\n');
process.exit(0);
`,
            },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.desktop,
              step: 'build-binary',
              extra: {
                TARGET: 'x86_64-pc-windows-gnu',
                OS: 'windows',
                RUNNER_TEMP: fixture.runnerTemp,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(await readFile(join(fixture.records, 'cargo-home.txt',), 'utf8',),)
              .toBe('C:\\temp\\release-gnu-cargo\n',);
          },
        },),
        it({
          name: 'package-linux passes a CRLF git epoch as --mtime without its carriage return',
          fn: async function packagesCrlfEpoch() {
            await using fixture = await createStepFixture();
            await prepareDesktopPackage(fixture,);
            await writeRecordingPipeline(fixture,);
            await fixture.writeProgram({
              name: 'git',
              source: recorder('git', String.raw`process.stdout.write("1700000000\r\n");`,),
            },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.desktop,
              step: 'package-linux',
              extra: {
                VERSION: '1.2.3',
                ARCH: 'x64',
                TARGET: 'x86_64-unknown-linux-gnu',
                RUNNER_TEMP: fixture.runnerTemp,
              },
            },);
            expect(run.status,).toBe(0,);
            const tarCalls = await recordsOf(fixture, 'tar',);
            expect(tarCalls[0],).toContain('--mtime=@1700000000',);
            expect(tarCalls[0],).not.toContain('--mtime=@1700000000\r',);
          },
        },),
        it({
          name: 'smoke-test accepts a CRLF --version and keeps the notices comparison byte for byte',
          fn: async function smokeTestsCrlfVersion() {
            await using fixture = await createStepFixture();
            const notices = 'slint 1.19.1\nopus1 0.3.0\noxideav-opus 0.1.4\nrusty_vorbis 0.6.0\ntwox-hash 2.1.5\naes-gcm 0.11.1\nicu_collator 2.4.1\n';
            /**
             The built desktop binary.
             */
            const exe = join(
              fixture.checkout,
              'package/music-player/desktop-app/target/x86_64-unknown-linux-gnu/release/music-player',
            );
            await mkdir(join(exe, '..',), { recursive: true, },);
            await writeScript({
              path: exe,
              source: `if (process.argv.includes("--version")) { process.stdout.write("music-player 1.2.3\\r\\n"); } else { process.stdout.write(${JSON.stringify(notices,)}); }`,
            },);
            await mkdir(join(fixture.checkout, 'notices',), { recursive: true, },);
            await writeFile(
              join(fixture.checkout, 'notices/music-player-1.2.3-desktop-third-party-licenses.txt',),
              notices,
            );
            const run = await runStep({
              fixture,
              program: PROGRAMS.desktop,
              step: 'smoke-test',
              extra: {
                TARGET: 'x86_64-unknown-linux-gnu',
                OS: 'linux',
                VERSION: '1.2.3',
                RUNNER_TEMP: fixture.runnerTemp,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('music-player 1.2.3\n',);
          },
        },),
        it({
          name: 'check-linker reads a CRLF link arguments file',
          fn: async function checksCrlfLinkArgs() {
            await using fixture = await createStepFixture();
            await writeFile(
              join(fixture.runnerTemp, 'link-args.txt',),
              '"C:\\\\VS\\\\link.exe" /OUT:x\r\n',
            );
            const run = await runStep({
              fixture,
              program: PROGRAMS.desktop,
              step: 'check-linker',
              extra: {
                TARGET: 'x86_64-pc-windows-msvc',
                RUNNER_TEMP: fixture.runnerTemp,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('linker check passed for x86_64-pc-windows-msvc');
          },
        },),
      ],
    },),

    //endregion Desktop action

    //region Windows tests action

    describe({
      name: 'windows tests action',
      children: [
        it({
          name: 'install-nextest appends a CRLF cygpath answer without its carriage return',
          fn: async function installsNextestCrlf() {
            await using fixture = await createStepFixture();
            const version = '1.2.3';
            const target = 'x86_64-pc-windows-msvc';
            const releaseName = `cargo-nextest-${version}-${target}`;
            await fixture.writeLock({ tools: { 'cargo:cargo-nextest': { version, }, }, },);
            const archive = await fixture.makeArchive({
              name: `${releaseName}.tar.gz`,
              top: '',
              members: { 'cargo-nextest.exe': 'binary\n', },
            },);
            /**
             The release address the stand-in curl answers.
             */
            const release = `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${version}/`;
            await fixture.answerCurl([
              { urlIncludes: `${release}${releaseName}.sha256`, status: 200, body: `${archive.sha256} *${releaseName}.tar.gz\n`, },
              { urlIncludes: `${release}${releaseName}.tar.gz`, status: 200, bodyFile: archive.path, },
            ],);
            await fixture.writeProgram({
              name: 'cygpath',
              source: String.raw`process.stdout.write("C:\\runner\\nextest\r\n");`,
            },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.windowsTests,
              step: 'install-nextest',
              extra: { RUNNER_TEMP: fixture.runnerTemp, },
            },);
            expect(run.status,).toBe(0,);
            expect(run.githubPath,).toBe('C:\\runner\\nextest\n',);
          },
        },),
        it({
          name: 'print-linker checks a CRLF link arguments output',
          fn: async function printsCrlfLinker() {
            await using fixture = await createStepFixture();
            await mkdir(join(fixture.checkout, 'package/music-player/desktop-app',), { recursive: true, },);
            await fixture.writeProgram({
              name: 'cargo',
              source: recorder('cargo', 'process.stdout.write(process.env.LINKER_TEXT);',),
            },);
            /**
             The linker command with Windows line endings.
             */
            const gnuText = '"x86_64-w64-mingw32-gcc.exe" -fuse-ld=bfd -Wl,--subsystem,windows\r\n';
            const run = await runStep({
              fixture,
              program: PROGRAMS.windowsTests,
              step: 'print-linker',
              extra: {
                TARGET: 'x86_64-pc-windows-gnu',
                RUNNER_TEMP: fixture.runnerTemp,
                FLAVOR: 'gnu',
                LINKER_TEXT: gnuText,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('the linker was told to build a GUI-subsystem program');
            expect(await readFile(join(fixture.runnerTemp, 'link-args.txt',), 'utf8',),).toBe(gnuText,);
          },
        },),
        it({
          name: 'run-bash-version strips CRLF from both piped and file --version output',
          fn: async function runsBashVersionCrlf() {
            await using fixture = await createStepFixture();
            await prepareWindowsApp({
              fixture,
              manifest: '[package]\nname = "music-player"\nversion = "1.2.3"\n',
              executableSource: String.raw`if (process.argv.includes("--version")) process.stdout.write("music-player 1.2.3\r\n"); else { process.stderr.write("error: no-such-option\r\n"); process.exit(2); }`,
            },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.windowsTests,
              step: 'run-bash-version',
              extra: {
                TARGET: 'x86_64-pc-windows-msvc',
                RUNNER_TEMP: fixture.runnerTemp,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('pipe: music-player 1.2.3\n',);
            expect(run.stdout,).toContain('file: music-player 1.2.3\n',);
            expect(run.stdout,).not.toContain('pipe: music-player 1.2.3\r',);
            expect(run.stdout,).not.toContain('file: music-player 1.2.3\r',);
          },
        },),
        it({
          name: 'run-bash-version reads a CRLF Cargo.toml version',
          fn: async function readsCrlfManifest() {
            await using fixture = await createStepFixture();
            await prepareWindowsApp({
              fixture,
              manifest: '[package]\r\nname = "music-player"\r\nversion = "1.2.3"\r\n',
              executableSource: String.raw`if (process.argv.includes("--version")) process.stdout.write("music-player 1.2.3\n"); else { process.stderr.write("error: no-such-option\n"); process.exit(2); }`,
            },);
            const run = await runStep({
              fixture,
              program: PROGRAMS.windowsTests,
              step: 'run-bash-version',
              extra: {
                TARGET: 'x86_64-pc-windows-msvc',
                RUNNER_TEMP: fixture.runnerTemp,
              },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('pipe: music-player 1.2.3\n',);
          },
        },),
        it({
          name: 'missing-handles and console-colors pass CRLF cygpath answers without the carriage return',
          fn: async function pythonConsoleCrlfPaths() {
            await using fixture = await createStepFixture();
            await prepareWindowsApp({
              fixture,
              manifest: '[package]\nname = "music-player"\nversion = "1.2.3"\n',
              executableSource: 'process.exit(0);',
            },);
            await fixture.writeProgram({
              name: 'cygpath',
              source: recorder('cygpath', String.raw`process.stdout.write("WIN(" + process.argv[3] + ")\r\n");`,),
            },);
            await fixture.writeProgram({
              name: 'python',
              source: recorder('python', 'process.exit(0);',),
            },);
            const missing = await runStep({
              fixture,
              program: PROGRAMS.windowsTests,
              step: 'missing-handles',
              extra: {
                TARGET: 'x86_64-pc-windows-msvc',
                RUNNER_TEMP: fixture.runnerTemp,
              },
            },);
            const colors = await runStep({
              fixture,
              program: PROGRAMS.windowsTests,
              step: 'console-colors',
              extra: {
                TARGET: 'x86_64-pc-windows-msvc',
                RUNNER_TEMP: fixture.runnerTemp,
              },
            },);
            expect(missing.status,).toBe(0,);
            expect(colors.status,).toBe(0,);
            const calls = await recordsOf(fixture, 'python',);
            const missingCall = calls[0] as readonly string[];
            expect((missingCall[0] ?? '').endsWith('music-player-windows-tests-missing-standard-handles.py',),).toBe(true,);
            expect(missingCall.slice(1,),).toEqual([
              `WIN(${join(fixture.checkout, 'package/music-player/desktop-app/target/x86_64-pc-windows-msvc/debug/music-player.exe',)})`,
              'music-player 1.2.3',
              `WIN(${fixture.runnerTemp})`,
              `WIN(${join(fixture.runnerTemp, 'music-player-fixture-copy',)})`,
            ],);
            const colorsCall = calls[1] as readonly string[];
            expect((colorsCall[0] ?? '').endsWith('music-player-windows-tests-console-colors-startup-failure.py',),).toBe(true,);
            expect(colorsCall.slice(1,),).toEqual([
              `WIN(${join(fixture.checkout, 'package/music-player/desktop-app/target/x86_64-pc-windows-msvc/debug/music-player.exe',)})`,
              `WIN(${fixture.runnerTemp})`,
            ],);
          },
        },),
      ],
    },),

    //endregion Windows tests action
  ],
},);
