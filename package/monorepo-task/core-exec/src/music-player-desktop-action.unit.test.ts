/**
 Exercises `music-player-desktop-action.ts` through subprocesses with stand-in tools and the real file commands of the
 disposable runner.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  access,
  mkdir,
  readFile,
  stat,
  writeFile,
} from 'node:fs/promises';
import { constants as fileConstants, } from 'node:fs';
import { join, } from 'node:path';

import { aptGetUpdateArgumentsForUbuntuPackageLists, } from '../dist/final/node/ci-push-checks-testing.mjs';
import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { writeScript, } from './github-actions-step-fixture-process.ts';
import { createStepFixture, type StepRun, } from './github-actions-step-fixture.ts';

/**
 The desktop action step program under test.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-desktop-action.ts',);

/**
 The stand-in program source that records arguments as JSON lines.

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
 Reads a record file's JSON lines.

 @param fixture - The disposable runner

 @param name - Record basename

 @returns One parsed value per line
 */
async function recordsOf(
  fixture: Awaited<ReturnType<typeof createStepFixture>>,
  name: string,
): Promise<readonly unknown[]> {
  /**
   The record text.
   */
  const text = await readOrEmpty(join(fixture.records, `${name}.jsonl`,),);
  return text.split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): unknown {
      return JSON.parse(line,) as unknown;
    },);
}

/**
 Runs one desktop subcommand.

 @param fixture - The disposable runner

 @param step - Subcommand name

 @param extra - Environment variables for the step

 @returns What the step left
 */
async function runDesktop(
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
    env: extra,
  },);
}

/**
 Whether a path exists.

 @param path - Path to test

 @returns True when it exists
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
 Makes the desktop fixture files a packaging smoke test needs.

 @param checkout - The disposable checkout

 @param runnerTemp - The runner temporary folder

 @returns Nothing when all fixture files are written
 */
async function prepareDesktopFiles(checkout: string, runnerTemp: string,): Promise<void> {
  /**
   The desktop package folder.
   */
  const app = join(checkout, 'package/music-player/desktop-app',);
  await mkdir(join(app, 'share/applications',), { recursive: true, },);
  await mkdir(join(app, 'share/dbus-1/services',), { recursive: true, },);
  await mkdir(join(app, 'asset',), { recursive: true, },);
  await mkdir(join(checkout, 'notices',), { recursive: true, },);
  await mkdir(join(runnerTemp, 'target/release',), { recursive: true, },);
  await writeFile(join(runnerTemp, 'target/release/music-player',), 'binary\n',);
  await writeFile(join(app, 'share/applications/monochromatic.music-player.desktop',), 'desktop\n',);
  await writeFile(join(app, 'share/dbus-1/services/monochromatic.music-player.service',), 'service\n',);
  await writeFile(join(app, 'asset/icon.svg',), '<svg/>\n',);
  await writeFile(join(checkout, 'LICENSE',), 'license\n',);
  await writeFile(join(checkout, 'notices/music-player-1.2.3-desktop-third-party-licenses.txt',), 'notices\n',);
}

await describe({
  name: 'music player desktop action step program',
  children: [
    describe({
      name: 'install-toolchain',
      children: [
        it({
          name: 'installs the pinned toolchain, publishes the base version and verifies the host',
          fn: async function installsToolchain() {
            await using fixture = await createStepFixture();
            await fixture.writeLock({ tools: { rust: { version: 'nightly-2026-12-17', }, }, },);
            await fixture.writeProgram({
              name: 'rustup',
              source: recorder('rustup', 'process.exit(0);',),
            },);
            await fixture.writeProgram({
              name: 'rustc',
              source: recorder('rustc', String.raw`if (process.argv.includes("-vV")) process.stdout.write("host: x86_64-unknown-linux-gnu\n"); else process.stdout.write("rustc nightly-2026-12-17\n");`,),
            },);
            const run = await runDesktop({
              fixture,
              step: 'install-toolchain',
              extra: { TARGET: 'x86_64-unknown-linux-gnu', },
            },);
            expect(run.status,).toBe(0,);
            expect(run.githubOutput,).toBe('version=nightly-2026-12-17\n',);
            expect(run.githubEnv,).toBe('RUSTUP_TOOLCHAIN=nightly-2026-12-17\n',);
            expect(await recordsOf(fixture, 'rustup',),).toEqual([
              ['toolchain', 'install', 'nightly-2026-12-17', '--profile', 'minimal', '--target', 'x86_64-unknown-linux-gnu', '--no-self-update',],
            ],);
            expect(await recordsOf(fixture, 'rustc',),).toEqual([
              ['+nightly-2026-12-17', '-Vv',],
              ['+nightly-2026-12-17', '-vV',],
            ],);
          },
        },),
        it({
          name: 'installs clippy with the toolchain on a Mac, where the tests leg lints the crate',
          fn: async function installsClippyOnMac() {
            await using fixture = await createStepFixture();
            await fixture.writeLock({ tools: { rust: { version: 'nightly-2026-12-17', }, }, },);
            await fixture.writeProgram({
              name: 'rustup',
              source: recorder('rustup', 'process.exit(0);',),
            },);
            await fixture.writeProgram({
              name: 'rustc',
              source: recorder('rustc', String.raw`if (process.argv.includes("-vV")) process.stdout.write("host: aarch64-apple-darwin\n");`,),
            },);
            const run = await runDesktop({
              fixture,
              step: 'install-toolchain',
              extra: { TARGET: 'aarch64-apple-darwin', },
            },);
            expect(run.status,).toBe(0,);
            expect(await recordsOf(fixture, 'rustup',),).toEqual([
              ['toolchain', 'install', 'nightly-2026-12-17', '--profile', 'minimal', '--component', 'clippy', '--target', 'aarch64-apple-darwin', '--no-self-update',],
            ],);
          },
        },),
        it({
          name: 'adds the GNU host suffix after publishing the base version and fails on a host mismatch',
          fn: async function gnuSuffixAndHost() {
            await using fixture = await createStepFixture();
            await fixture.writeLock({ tools: { rust: { version: 'nightly-2026-12-17', }, }, },);
            await fixture.writeProgram({ name: 'rustup', source: recorder('rustup', 'process.exit(0);',), },);
            await fixture.writeProgram({
              name: 'rustc',
              source: recorder('rustc', String.raw`if (process.argv.includes("-vV")) process.stdout.write("host: x86_64-pc-windows-gnu\n");`,),
            },);
            const gnu = await runDesktop({
              fixture,
              step: 'install-toolchain',
              extra: { TARGET: 'x86_64-pc-windows-gnu', },
            },);
            expect(gnu.status,).toBe(0,);
            expect(gnu.githubOutput,).toBe('version=nightly-2026-12-17\n',);
            expect(gnu.githubEnv,).toBe('RUSTUP_TOOLCHAIN=nightly-2026-12-17-x86_64-pc-windows-gnu\n',);
            const bad = await runDesktop({
              fixture,
              step: 'install-toolchain',
              extra: { TARGET: 'aarch64-pc-windows-msvc', },
            },);
            expect(bad.status,).toBe(1,);
            expect(bad.stdout,).toContain('Runner host is x86_64-pc-windows-gnu but this job builds aarch64-pc-windows-msvc natively.');
            await fixture.writeLock({ tools: { rust: { version: 'not-a-pin', }, }, },);
            const weird = await runDesktop({
              fixture,
              step: 'install-toolchain',
              extra: { TARGET: 'x86_64-pc-windows-gnu', },
            },);
            expect(weird.status,).toBe(1,);
            expect(weird.stdout,).toContain("Unexpected Rust version in chromapm.lock.json: 'not-a-pin'");
          },
        },),
      ],
    },),
    describe({
      name: 'mingw-install and mingw-path',
      children: [
        it({
          name: 'runs pacman twice through the MSYS2 bash and reports the package cache size',
          fn: async function installsMinGW() {
            await using fixture = await createStepFixture();
            await fixture.writeProgram({
              name: 'cygpath',
              source: String.raw`process.stdout.write("fake-bash\n");`,
            },);
            await fixture.writeProgram({
              name: 'fake-bash',
              source: recorder('msys-bash', 'process.exit(0);',),
            },);
            await fixture.writeProgram({
              name: 'du',
              source: recorder('du', 'process.exit(0);',),
            },);
            const run = await runDesktop({ fixture, step: 'mingw-install', },);
            expect(run.status,).toBe(0,);
            expect(await recordsOf(fixture, 'msys-bash',),).toEqual([
              ['-lc', `pacman --sync --refresh --noconfirm --needed "\${MINGW_PACKAGE_PREFIX}-gcc"`,],
              ['-lc', 'pacman --sync --clean --noconfirm',],
            ],);
            expect(await recordsOf(fixture, 'du',),).toEqual([
              ['-sh', '/c/msys64/var/cache/pacman/pkg',],
            ],);
          },
        },),
        it({
          name: 'prepends the MinGW bin folder, prints each tool and checks gcc target',
          fn: async function putsToolsOnPath() {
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
                  ? String.raw`if (process.argv.includes("-dumpmachine")) console.log("x86_64-w64-mingw32"); else console.log("gcc first\ngcc second");`
                  : tool === 'ld'
                    ? String.raw`console.log("ld first\nld second");`
                    : 'process.exit(0);',
              },);
            },),);
            await fixture.writeProgram({
              name: 'cygpath',
              source: `console.log(${JSON.stringify(binDir,)});`,
            },);
            const run = await runDesktop({ fixture, step: 'mingw-path', },);
            expect(run.status,).toBe(0,);
            expect(run.githubPath,).toBe('C:\\msys64\\ucrt64\\bin\n',);
            expect(run.stdout,).toContain(`gcc: ${join(binDir, 'gcc',)}`);
            expect(run.stdout,).toContain(`ninja: ${join(binDir, 'ninja',)}`);
            expect(run.stdout,).toContain('gcc first');
            expect(run.stdout,).toContain('ld first');
            expect(run.stdout,).toContain('x86_64-w64-mingw32');
            // `writeScript` names the Node that runs this test: the step's `PATH` need not hold a `node`.
            await writeScript({ path: join(binDir, 'gcc',), source: 'console.log("i686-pc-windows-gnu");', },);
            const wrong = await runDesktop({ fixture, step: 'mingw-path', },);
            expect(wrong.status,).toBe(1,);
            expect(wrong.stdout,).toContain("gcc targets 'i686-pc-windows-gnu', expected x86_64-w64-mingw32.");
          },
        },),
      ],
    },),
    it({
      name: 'report-cache prints the cache notice and falls back when the target directory is absent',
      fn: async function reportsCache() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'du',
          source: recorder('du', String.raw`process.stderr.write("no such file\n"); process.exit(1);`,),
        },);
        const run = await runDesktop({
          fixture,
          step: 'report-cache',
          extra: { EXACT_HIT: 'true', MATCHED_KEY: 'm', PRIMARY_KEY: 'p', },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain("::notice title=cache::cargo cache exact_hit=true matched='m' primary='p'");
        expect(run.stdout,).toContain('no target directory restored');
        expect(run.stderr,).toBe('',);
      },
    },),
    it({
      name: 'system-libraries installs the apt packages in order',
      fn: async function installsLibraries() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'sudo',
          source: recorder('sudo', 'process.exit(0);',),
        },);
        const run = await runDesktop({ fixture, step: 'system-libraries', },);
        expect(run.status,).toBe(0,);
        const calls = await recordsOf(fixture, 'sudo',);
        expect(calls[0],).toEqual(['apt-get', ...aptGetUpdateArgumentsForUbuntuPackageLists(),],);
        expect(calls[1],).toEqual([
          'apt-get',
          'install',
          '-y',
          '--no-install-recommends',
          'pkg-config',
          'clang',
          'libclang-dev',
          'cmake',
          'libpipewire-0.3-dev',
          'libspa-0.2-dev',
          'libfontconfig1-dev',
          'libfreetype-dev',
        ],);
      },
    },),
    it({
      name: 'build-binary builds Linux, records Windows link arguments, and isolates the GNU registry',
      fn: async function buildsBinary() {
        await using fixture = await createStepFixture();
        await mkdir(join(fixture.checkout, 'package/music-player/desktop-app',), { recursive: true, });
        await fixture.writeProgram({
          name: 'cargo',
          source: recorder('cargo', String.raw`if (process.argv.includes("--print")) process.stdout.write("LINK.EXE /OUT:x\n"); else process.stdout.write("built\n");`,),
        },);
        await fixture.writeProgram({
          name: 'cygpath',
          source: String.raw`process.stdout.write("C:\\temp\\release-gnu-cargo\n");`,
        },);
        const linux = await runDesktop({
          fixture,
          step: 'build-binary',
          extra: { TARGET: 'x86_64-unknown-linux-gnu', OS: 'linux', },
        },);
        expect(linux.status,).toBe(0,);
        const windows = await runDesktop({
          fixture,
          step: 'build-binary',
          extra: { TARGET: 'x86_64-pc-windows-msvc', OS: 'windows', RUNNER_TEMP: fixture.runnerTemp, },
        },);
        expect(windows.status,).toBe(0,);
        expect(await readFile(join(fixture.runnerTemp, 'link-args.txt',), 'utf8',),).toBe('LINK.EXE /OUT:x\n',);
        const gnu = await runDesktop({
          fixture,
          step: 'build-binary',
          extra: { TARGET: 'x86_64-pc-windows-gnu', OS: 'windows', RUNNER_TEMP: fixture.runnerTemp, },
        },);
        expect(gnu.status,).toBe(0,);
        const cargoCalls = await recordsOf(fixture, 'cargo',);
        expect(cargoCalls[0],).toEqual(['build', '--release', '--locked', '--target', 'x86_64-unknown-linux-gnu',],);
        expect(cargoCalls[1],).toEqual(['rustc', '--release', '--locked', '--target', 'x86_64-pc-windows-msvc', '--bin', 'music-player', '--', '--print', 'link-args',],);
        expect(
          await exists(join(fixture.runnerTemp, 'release-gnu-cargo',),),
        ).toBe(true,);
      },
    },),
    describe({
      name: 'check-linker',
      children: [
        it({
          name: 'accepts link.exe for MSVC and gcc with GNU ld and subsystem for GNU',
          fn: async function linkerRules() {
            await using fixture = await createStepFixture();
            const cases: readonly {
              readonly target: string;
              readonly text: string;
              readonly status: number;
              readonly output: string;
            }[] = [
              { target: 'x86_64-pc-windows-msvc', text: '"C:\\\\VS\\\\link.exe" /OUT:x\n', status: 0, output: 'linker check passed', },
              { target: 'x86_64-pc-windows-msvc', text: '"C:\\\\VS\\\\lld-link.exe" /OUT:x\n', status: 1, output: 'rustc linked with lld', },
              { target: 'x86_64-pc-windows-msvc', text: '"C:\\\\mingw\\\\gcc.exe" /OUT:x\n', status: 1, output: 'was not linked by link.exe', },
              { target: 'x86_64-pc-windows-gnu', text: '"x86_64-w64-mingw32-gcc.exe" -fuse-ld=bfd -Wl,--subsystem,windows\n', status: 0, output: 'linker check passed', },
              { target: 'x86_64-pc-windows-gnu', text: '"gcc" -Wl,--subsystem,windows\n', status: 1, output: 'lacks -fuse-ld=bfd', },
              { target: 'x86_64-pc-windows-gnu', text: '"gcc" -fuse-ld=bfd\n', status: 1, output: '', },
              { target: 'x86_64-pc-windows-gnu', text: 'no quoted word\n', status: 1, output: 'No linker program found', },
            ];
            await cases.reduce(
              async function checkCase(previous: Promise<void>, testCase: (typeof cases)[number],): Promise<void> {
                await previous;
                await writeFile(join(fixture.runnerTemp, 'link-args.txt',), testCase.text,);
                const run = await runDesktop({
                  fixture,
                  step: 'check-linker',
                  extra: { TARGET: testCase.target, RUNNER_TEMP: fixture.runnerTemp, },
                },);
                if (run.status !== testCase.status)
                  throw new Error(`linker case ${JSON.stringify(testCase.text,)} ended ${String(run.status,)}: ${run.stdout}${run.stderr}`,);
                if (testCase.output !== '')
                  expect(run.stdout,).toContain(testCase.output,);
              },
              Promise.resolve(),
            );
          },
        },),
      ],
    },),
    it({
      name: 'smoke-test runs the binary, compares notices and counts the crates it names',
      fn: async function smokeTestsBinary() {
        await using fixture = await createStepFixture();
        const notices = 'slint 1.19.1\nsymphonia 0.6.1\ntwox-hash 2.1.5\naes-gcm 0.11.1\nicu_collator 2.4.1\n';
        const exe = join(fixture.checkout, 'package/music-player/desktop-app/target/x86_64-unknown-linux-gnu/release/music-player',);
        await mkdir(join(exe, '..',), { recursive: true, },);
        await writeScript({
          path: exe,
          source: `if (process.argv.includes("--version")) { console.log("music-player 1.2.3"); } else { process.stdout.write(${JSON.stringify(notices,)}); }`,
        },);
        await mkdir(join(fixture.checkout, 'notices',), { recursive: true, },);
        await writeFile(join(fixture.checkout, 'notices/music-player-1.2.3-desktop-third-party-licenses.txt',), notices,);
        const run = await runDesktop({
          fixture,
          step: 'smoke-test',
          extra: {
            TARGET: 'x86_64-unknown-linux-gnu',
            OS: 'linux',
            VERSION: '1.2.3',
            RUNNER_TEMP: fixture.runnerTemp,
          },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('music-player 1.2.3');
        expect(run.stdout,).toContain('--licenses printed');
        expect(run.stdout,).toContain('slint symphonia twox-hash aes-gcm icu_collator');
        await writeFile(join(fixture.checkout, 'notices/music-player-1.2.3-desktop-third-party-licenses.txt',), 'changed\n',);
        const mismatch = await runDesktop({
          fixture,
          step: 'smoke-test',
          extra: {
            TARGET: 'x86_64-unknown-linux-gnu',
            OS: 'linux',
            VERSION: '1.2.3',
            RUNNER_TEMP: fixture.runnerTemp,
          },
        },);
        expect(mismatch.status,).toBe(1,);
        expect(mismatch.stdout,).toContain('does not print the notices the notices job wrote');
      },
    },),
    it({
      name: 'package-linux creates the staged tarball with INSTALL.txt and publishes the asset',
      fn: async function packagesLinux() {
        await using fixture = await createStepFixture();
        await prepareDesktopFiles(fixture.checkout, fixture.runnerTemp,);
        await mkdir(join(fixture.checkout, 'package/music-player/desktop-app/target/x86_64-unknown-linux-gnu/release',), { recursive: true });
        await writeFile(join(fixture.checkout, 'package/music-player/desktop-app/target/x86_64-unknown-linux-gnu/release/music-player',), 'binary\n',);
        await fixture.writeProgram({
          name: 'git',
          source: recorder('git', 'console.log("1700000000");',),
        },);
        const run = await runDesktop({
          fixture,
          step: 'package-linux',
          extra: {
            VERSION: '1.2.3',
            ARCH: 'x64',
            TARGET: 'x86_64-unknown-linux-gnu',
            RUNNER_TEMP: fixture.runnerTemp,
          },
        },);
        expect(run.status,).toBe(0,);
        expect(run.githubOutput,).toBe('asset=dist/music-player-1.2.3-linux-x64.tar.gz\n',);
        expect(
          await exists(join(fixture.checkout, 'dist/music-player-1.2.3-linux-x64/INSTALL.txt',),),
        ).toBe(true,);
        const install = await readFile(join(fixture.checkout, 'dist/music-player-1.2.3-linux-x64/INSTALL.txt',), 'utf8',);
        expect(install,).toContain('Music Player for Linux');
      },
    },),
    it({
      name: 'package-windows checks the plain executable, builds and smoke-tests the setup and publishes both',
      fn: async function packagesWindows() {
        await using fixture = await createStepFixture();
        await prepareDesktopFiles(fixture.checkout, fixture.runnerTemp,);
        const exe = join(fixture.checkout, 'package/music-player/desktop-app/target/x86_64-pc-windows-msvc/release/music-player.exe',);
        await mkdir(join(exe, '..',), { recursive: true, },);
        await writeFile(exe, 'MZ\n',);
        await fixture.writeProgram({
          name: 'python',
          source: recorder('python', 'process.exit(0);',),
        },);
        const setupTemplate = join(fixture.root, 'fake-setup.js',);
        const installedSource = join(fixture.root, 'fake-installed-exe.js',);
        const uninstallerSource = join(fixture.root, 'fake-uninstaller.js',);
        await writeScript({
          path: setupTemplate,
          source: `
const fs = require('node:fs');
const path = require('node:path');
const installDir = path.join(process.env.LOCALAPPDATA, 'Programs', 'Music Player');
const exe = path.join(installDir, 'music-player.exe');
const shortcut = path.join(process.env.APPDATA, 'Microsoft', 'Windows', 'Start Menu', 'Programs', 'Music Player.lnk');
const uninstaller = path.join(installDir, 'unins000.exe');
fs.mkdirSync(installDir, { recursive: true });
fs.copyFileSync(process.env.FAKE_INSTALLED_SOURCE, exe);
fs.chmodSync(exe, 0o755);
fs.mkdirSync(path.dirname(shortcut), { recursive: true });
fs.writeFileSync(shortcut, '');
fs.copyFileSync(process.env.FAKE_UNINSTALLER_SOURCE, uninstaller);
fs.chmodSync(uninstaller, 0o755);
fs.writeFileSync(process.env.FAKE_REGISTRY_MARKER, 'installed');
`,
        },);
        await writeScript({
          path: installedSource,
          source: `
if (process.argv.includes('--version')) {
  process.stdout.write('music-player 1.2.3\\n');
  process.exit(0);
}
setInterval(() => {}, 60000);
`,
        },);
        await writeScript({
          path: uninstallerSource,
          source: `
const fs = require('node:fs');
const path = require('node:path');
fs.rmSync(path.join(process.env.LOCALAPPDATA, 'Programs', 'Music Player'), { recursive: true, force: true });
fs.rmSync(path.join(process.env.APPDATA, 'Microsoft', 'Windows', 'Start Menu', 'Programs', 'Music Player.lnk'), { force: true });
fs.rmSync(process.env.FAKE_REGISTRY_MARKER, { force: true });
`,
        },);
        await fixture.writeProgram({
          name: 'iscc',
          source: `
const fs = require('node:fs');
const path = require('node:path');
const argv = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'iscc.jsonl'), JSON.stringify(argv) + '\\n');
const outputDir = argv.find((word) => word.startsWith('/DOutputDir=')).slice('/DOutputDir='.length);
const outputBase = argv.find((word) => word.startsWith('/DOutputBaseFilename=')).slice('/DOutputBaseFilename='.length);
fs.mkdirSync(outputDir, { recursive: true });
const setup = path.join(outputDir, outputBase + '.exe');
fs.copyFileSync(process.env.FAKE_SETUP_TEMPLATE, setup);
fs.chmodSync(setup, 0o755);
`,
        },);
        await fixture.writeProgram({
          name: 'reg',
          source: `
const fs = require('node:fs');
const path = require('node:path');
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'reg.jsonl'), JSON.stringify(process.argv.slice(2)) + '\\n');
process.exit(fs.existsSync(process.env.FAKE_REGISTRY_MARKER) ? 0 : 1);
`,
        },);
        await fixture.writeProgram({ name: 'sleep', source: recorder('sleep', 'process.exit(0);',), },);
        await fixture.writeProgram({ name: 'taskkill', source: recorder('taskkill', 'process.exit(0);',), },);
        const run = await runDesktop({
          fixture,
          step: 'package-windows',
          extra: {
            VERSION: '1.2.3',
            ARCH: 'x64',
            TARGET: 'x86_64-pc-windows-msvc',
            RUNNER_TEMP: fixture.runnerTemp,
            ISCC_PATH: join(fixture.root, 'programs', 'iscc',),
            APPDATA: join(fixture.root, 'appdata',),
            LOCALAPPDATA: join(fixture.root, 'localappdata',),
            FAKE_SETUP_TEMPLATE: setupTemplate,
            FAKE_INSTALLED_SOURCE: installedSource,
            FAKE_UNINSTALLER_SOURCE: uninstallerSource,
            FAKE_REGISTRY_MARKER: join(fixture.root, 'registry-installed',),
          },
        },);
        if (run.status !== 0)
          throw new Error(`package-windows ended ${String(run.status,)}: ${run.stdout}${run.stderr}`,);
        expect(run.githubOutput,).toBe(`asset<<__MUSIC_PLAYER_ASSETS__\ndist/music-player-1.2.3-windows-x64.exe\ndist/music-player-1.2.3-windows-x64-setup.exe\n__MUSIC_PLAYER_ASSETS__\n`,);
        const calls = await recordsOf(fixture, 'python',);
        expect(calls[0],).toEqual(['-m', 'pip', 'install', '--disable-pip-version-check', '--quiet', 'pefile==2024.8.26',],);
        const check = calls[1] as readonly string[];
        expect((check[0] ?? '').endsWith('music-player-desktop-action-windows-pe-check.py',),).toBe(true,);
        expect(check.slice(1,),).toEqual(['dist/music-player-1.2.3-windows-x64.exe', 'x86_64-pc-windows-msvc',],);
        expect(await readFile(join(fixture.checkout, 'dist/music-player-1.2.3-windows-x64.exe',), 'utf8',),).toBe('MZ\n',);
        expect(
          await exists(join(fixture.checkout, 'dist/music-player-1.2.3-windows-x64-setup.exe',),),
        ).toBe(true,);
        const iscc = await recordsOf(fixture, 'iscc',);
        expect(iscc,).toHaveLength(1,);
        const isccArgs = iscc[0] as readonly string[];
        expect(isccArgs.some((word) => word === '/DOutputBaseFilename=music-player-1.2.3-windows-x64-setup',),).toBe(true,);
        expect(isccArgs.some((word) => word === '/DAppVersion=1.2.3',),).toBe(true,);
        expect(isccArgs.some((word) => word === '/DVersionInfoVersion=1.2.3.99',),).toBe(true,);
        expect(isccArgs.some((word) => word.endsWith('package/music-player/desktop-app/windows/music-player.iss',),),).toBe(true,);
        expect(isccArgs.includes('/DArm64Build=1',),).toBe(false,);
        expect(
          await exists(join(fixture.root, 'localappdata/Programs/Music Player',),),
        ).toBe(false,);
        expect(
          await exists(join(fixture.root, 'appdata/monochromatic/musicplayer/config/session.json',),),
        ).toBe(true,);
        expect(
          await exists(join(fixture.root, 'localappdata/monochromatic/musicplayer/cache/smoke-test-cache',),),
        ).toBe(true,);
      },
    },),
    it({
      name: 'package-macos retries hdiutil, signs, compares both notices copies and publishes the disk image',
      fn: async function packagesMacOs() {
        await using fixture = await createStepFixture();
        await prepareDesktopFiles(fixture.checkout, fixture.runnerTemp,);
        const app = join(fixture.checkout, 'package/music-player/desktop-app',);
        await mkdir(join(app, 'target/aarch64-apple-darwin/release',), { recursive: true, },);
        await mkdir(join(app, 'dist/Music Player.app/Contents/Resources',), { recursive: true },);
        await writeFile(join(app, 'target/aarch64-apple-darwin/release/music-player',), 'mac binary\n',);
        await fixture.writeProgram({ name: 'codesign', source: recorder('codesign', 'process.exit(0);',), },);
        await fixture.writeProgram({ name: 'plutil', source: recorder('plutil', 'process.exit(0);',), },);
        await fixture.writeProgram({ name: 'pants', source: recorder('pants', 'process.exit(0);',), },);
        await fixture.writeProgram({ name: 'sleep', source: recorder('sleep', 'process.exit(0);',), },);
        await fixture.writeProgram({
          name: 'hdiutil',
          source: `
const fs = require('node:fs');
const path = require('node:path');
const argv = process.argv.slice(2);
fs.appendFileSync(path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'hdiutil.jsonl'), JSON.stringify(argv) + '\\n');
if (argv[0] === 'create') {
  const countFile = path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'create-count');
  const count = Number(fs.existsSync(countFile) ? fs.readFileSync(countFile, 'utf8') : '0') + 1;
  fs.writeFileSync(countFile, String(count));
  if (count <= 2) process.exit(1);
  const out = argv[argv.indexOf('-ov') + 1];
  fs.mkdirSync(path.dirname(out), { recursive: true });
  fs.writeFileSync(out, 'dmg');
  process.exit(0);
}
if (argv[0] === 'attach') {
  const mount = argv[argv.indexOf('-mountpoint') + 1];
  const exeDir = path.join(mount, 'Music Player.app/Contents/MacOS');
  const resDir = path.join(mount, 'Music Player.app/Contents/Resources');
  fs.mkdirSync(exeDir, { recursive: true });
  fs.mkdirSync(resDir, { recursive: true });
  const exe = path.join(exeDir, 'music-player');
  fs.writeFileSync(exe, '#!' + ${JSON.stringify(process.execPath,)} + '\\nprocess.exit(0);\\n', { mode: 0o755 });
  const notices = path.join(process.cwd(), 'notices/music-player-1.2.3-desktop-third-party-licenses.txt');
  fs.copyFileSync(notices, path.join(mount, 'THIRD-PARTY-LICENSES.txt'));
  fs.copyFileSync(notices, path.join(resDir, 'THIRD-PARTY-LICENSES.txt'));
  process.exit(0);
}
process.exit(0);
`,
        },);
        const run = await runDesktop({
          fixture,
          step: 'package-macos',
          extra: {
            VERSION: '1.2.3',
            ARCH: 'arm64',
            TARGET: 'aarch64-apple-darwin',
            RUNNER_TEMP: fixture.runnerTemp,
          },
        },);
        if (run.status !== 0)
          throw new Error(`package-macos ended ${String(run.status,)}: ${run.stdout}${run.stderr}`,);
        expect(run.githubOutput,).toBe('asset=dist/music-player-1.2.3-macos-arm64.dmg\n',);
        expect(run.stdout,).toContain('failed (attempt 1); retrying.');
        expect(run.stdout,).toContain('failed (attempt 2); retrying.');
        expect(await recordsOf(fixture, 'sleep',),).toEqual([['10',], ['10',],],);
        const hdiutil = await recordsOf(fixture, 'hdiutil',);
        expect(hdiutil.filter(function isCreate(call,) {
          return (call as readonly string[])[0] === 'create';
        },),).toHaveLength(3,);
      },
    },),
    ...[
      { name: 'install-macos-nextest checks the archive, unpacks it and puts it on PATH', checksumStatus: 0, },
      { name: 'install-macos-nextest unpacks nothing when the checksum differs', checksumStatus: 1, },
    ].map(function installsNextest({ name, checksumStatus, },) {
      return it({
        name,
        fn: async function installsMacOsNextest() {
          await using fixture = await createStepFixture();
          await fixture.writeProgram({ name: 'curl', source: recorder('curl', 'process.exit(0);',), },);
          await fixture.writeProgram({
            name: 'shasum',
            source: recorder('shasum', `process.exit(${String(checksumStatus,)});`,),
          },);
          await fixture.writeProgram({ name: 'tar', source: recorder('tar', 'process.exit(0);',), },);
          const run = await runDesktop({
            fixture,
            step: 'install-macos-nextest',
            extra: {
              NEXTEST_VERSION: '1.2.3',
              NEXTEST_SHA256: 'recorded-digest',
              RUNNER_TEMP: fixture.runnerTemp,
            },
          },);
          expect(run.status,).toBe(checksumStatus,);
          expect(await recordsOf(fixture, 'tar',),).toHaveLength(checksumStatus === 0 ? 1 : 0,);
          expect(run.githubPath,).toBe(checksumStatus === 0 ? `${fixture.runnerTemp}/nextest\n` : '',);
        },
      },);
    },),
    it({
      name: 'trim-target removes incremental, binaries and this package deps while keeping other files',
      fn: async function trimsTarget() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'du', source: recorder('du', 'process.exit(0);',), },);
        const targetRelease = join(fixture.checkout, 'package/music-player/desktop-app/target/release',);
        await mkdir(join(targetRelease, 'incremental',), { recursive: true, },);
        await mkdir(join(targetRelease, 'deps',), { recursive: true, },);
        await mkdir(join(targetRelease, '.fingerprint/music_player-abc',), { recursive: true, },);
        await mkdir(join(targetRelease, '.fingerprint/search_core-abc',), { recursive: true, },);
        await mkdir(join(targetRelease, 'build/search-core-abc',), { recursive: true, },);
        await writeFile(join(targetRelease, 'music-player',), 'x',);
        await writeFile(join(targetRelease, 'music-player.d',), 'x',);
        await writeFile(join(targetRelease, 'other.d',), 'x',);
        await writeFile(join(targetRelease, 'deps/libmusic_player-abc.rlib',), 'x',);
        await writeFile(join(targetRelease, 'deps/libpaired_text-abc.rlib',), 'x',);
        await writeFile(join(targetRelease, 'deps/search_core-abc.rlib',), 'x',);
        await writeFile(join(targetRelease, 'deps/search-core-abc.rlib',), 'x',);
        await writeFile(join(targetRelease, 'deps/libsearch_core-abc.rlib',), 'x',);
        await writeFile(join(targetRelease, 'deps/libmonochromatic_desktop_notification-abc.rlib',), 'x',);
        await writeFile(join(targetRelease, 'deps/other.rlib',), 'x',);
        const run = await runDesktop({
          fixture,
          step: 'trim-target',
          extra: { TARGET: 'x86_64-unknown-linux-gnu', },
        },);
        expect(run.status,).toBe(0,);
        expect(
          await exists(join(targetRelease, 'incremental',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'music-player',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'music-player.d',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'deps/libmusic_player-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'deps/libpaired_text-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'deps/libmonochromatic_desktop_notification-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'deps/search_core-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'deps/search-core-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'deps/libsearch_core-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, '.fingerprint/music_player-abc',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, '.fingerprint/search_core-abc',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'build/search-core-abc',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'other.d',),),
        ).toBe(false,);
        expect(
          await exists(join(targetRelease, 'deps/other.rlib',),),
        ).toBe(true,);
        const du = await recordsOf(fixture, 'du',);
        expect(du[0],).toEqual([
          '-sh',
          'package/music-player/desktop-app/target',
          `${fixture.root}/.cargo/registry/index`,
          `${fixture.root}/.cargo/registry/cache`,
          `${fixture.root}/.cargo/git/db`,
        ],);
      },
    },),
    it({
      name: 'gives Inno Setup the full alpha version and a numeric VersionInfoVersion, and the script uses both',
      fn: async function windowsSetupAlpha() {
        const module = await import(new URL('music-player-desktop-action-windows-setup.ts', import.meta.url,).href,) as {
          readonly innoSetupArguments?: (options: {
            readonly sourceExe: string;
            readonly outputDir: string;
            readonly outputBaseFilename: string;
            readonly version: string;
            readonly target: string;
          },) => readonly string[];
        };
        const { innoSetupArguments, } = module;
        if (innoSetupArguments === undefined)
          throw new Error('innoSetupArguments is not exported',);
        const alpha = innoSetupArguments({ sourceExe: 'dist/a.exe', outputDir: 'dist', outputBaseFilename: 'setup', version: '0.2.1-alpha.1', target: 'x86_64-pc-windows-msvc', },);
        expect(alpha,).toContain('/DAppVersion=0.2.1-alpha.1',);
        expect(alpha,).toContain('/DVersionInfoVersion=0.2.1.1',);
        const stable = innoSetupArguments({ sourceExe: 'dist/a.exe', outputDir: 'dist', outputBaseFilename: 'setup', version: '0.2.1', target: 'x86_64-pc-windows-msvc', },);
        expect(stable,).toContain('/DVersionInfoVersion=0.2.1.99',);
        const script = await readFile(new URL('../../../music-player/desktop-app/windows/music-player.iss', import.meta.url,), 'utf8',);
        expect(script,).toContain('VersionInfoVersion={#VersionInfoVersion}',);
        expect(script,).toContain('VersionInfoProductVersion={#VersionInfoVersion}',);
        expect(script,).toContain('VersionInfoProductTextVersion={#AppVersion}',);
      },
    },),
    it({
      name: 'assembles a macOS Info.plist with numeric short and build versions for an alpha and a plain version',
      fn: async function macOsInfoPlistNumeric() {
        const template = await readFile(new URL('../../../music-player/desktop-app/macos/Info.plist', import.meta.url,), 'utf8',);
        const scriptPath = join(import.meta.dirname, '../../../music-player/desktop-app/bin/assemble-macos-bundle.ts',);
        await Promise.all(([['0.2.1-alpha.1', '0.2.101',], ['0.2.1', '0.2.199',],] as const).map(async function assemblesOne([version, buildVersion,]: readonly [string, string,]) {
          const fixture = await createStepFixture();
          const app = join(fixture.checkout, 'package/music-player/desktop-app',);
          await mkdir(join(app, 'macos',), { recursive: true, },);
          await mkdir(join(app, 'asset',), { recursive: true, },);
          await mkdir(join(app, 'dist',), { recursive: true, },);
          await writeFile(join(app, 'Cargo.toml',), `[package]\nname = "music-player"\nversion = "${version}"\n`,);
          await writeFile(join(app, 'macos/Info.plist',), template,);
          await writeFile(join(app, 'asset/music-player.icns',), 'icon',);
          await writeFile(join(app, 'dist/music-player',), 'binary',);
          const run = await fixture.run({
            command: [process.execPath, scriptPath,],
            cwd: app,
            env: { MP_MACOS_BINARY: 'dist/music-player', },
          },);
          expect(run.status,).toBe(0,);
          const plist = await readFile(join(app, 'dist/Music Player.app/Contents/Info.plist',), 'utf8',);
          expect(plist,).toContain(`<key>CFBundleShortVersionString</key>\n  <string>0.2.1</string>`,);
          expect(plist,).toContain(`<key>CFBundleVersion</key>\n  <string>${buildVersion}</string>`,);
          expect(plist,).not.toContain('-alpha',);
          await fixture[Symbol.asyncDispose]();
        },),);
      },
    },),
    it({
      name: 'an unknown subcommand ends with status 1',
      fn: async function unknownStep() {
        await using fixture = await createStepFixture();
        const run = await runDesktop({ fixture, step: 'nope', },);
        expect(run.status,).toBe(1,);
      },
    },),
  ],
},);
