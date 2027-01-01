/**
 Exercises `music-player-windows-tests-action.ts` through subprocesses with stand-in Windows tools and the real file
 tools of the disposable runner.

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
  writeFile,
} from 'node:fs/promises';
import { constants as fileConstants, } from 'node:fs';
import { join, } from 'node:path';

import { createHash, } from 'node:crypto';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { writeScript, } from './github-actions-step-fixture-process.ts';
import { createStepFixture, type StepRun, } from './github-actions-step-fixture.ts';

/**
 The Windows tests action step program under test.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-windows-tests-action.ts',);

/**
 How long the stand-in `sleep` of the launch check waits for the launched program to start or to be reaped
 before it gives up, so a step that never gets there ends the test instead of hanging it.
 */
const LAUNCHED_PROGRAM_REAP_WAIT_MILLISECONDS = 10_000;

/**
 How often the stand-in `sleep` of the launch check asks whether the launched program has started or is gone.
 */
const LAUNCHED_PROGRAM_POLL_MILLISECONDS = 10;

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
   The record file text.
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
 Runs one Windows-tests subcommand.

 @param fixture - The disposable runner

 @param step - Subcommand name

 @param extra - Environment variables for the step

 @returns What the step left
 */
async function runWindows(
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
 Writes the desktop manifest and debug executable a Windows step checks.

 @param checkout - The disposable checkout

 @param target - The target triple

 @returns The executable's path
 */
async function prepareWindowsApp(checkout: string, target: string,): Promise<string> {
  /**
   The desktop package folder.
   */
  const app = join(checkout, 'package/music-player/desktop-app',);
  await mkdir(join(app, 'fixture',), { recursive: true, },);
  await writeFile(join(app, 'Cargo.toml',), '[package]\nname = "music-player"\nversion = "1.2.3"\n',);
  /**
   The debug executable path the old step expected.
   */
  const exe = join(app, `target/${target}/debug/music-player.exe`,);
  await mkdir(join(exe, '..',), { recursive: true, },);
  return exe;
}

await describe({
  name: 'music player windows tests action step program',
  children: [
    it({
      name: 'install-nextest checks the locked archive against its published checksum, prints the version and appends PATH',
      fn: async function installsNextest() {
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
        const release = `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${version}/`;
        await fixture.answerCurl([
          { urlIncludes: `${release}${releaseName}.sha256`, status: 200, body: `${archive.sha256} *${releaseName}.tar.gz\n`, },
          { urlIncludes: `${release}${releaseName}.tar.gz`, status: 200, bodyFile: archive.path, },
        ],);
        await fixture.writeProgram({
          name: 'cygpath',
          source: String.raw`process.stdout.write("C:\\runner\\nextest\n");`,
        },);
        const run = await runWindows({ fixture, step: 'install-nextest', extra: { RUNNER_TEMP: fixture.runnerTemp, }, },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain(`installed cargo-nextest ${version} for ${target}`);
        expect(run.githubPath,).toBe('C:\\runner\\nextest\n',);
        expect(run.githubEnv,).toBe('',);
        expect(
          await exists(join(fixture.runnerTemp, 'nextest/cargo-nextest.exe',),),
        ).toBe(true,);
      },
    },),
    it({
      name: 'install-nextest unpacks nothing when the archive does not match the archive checksum its release publishes',
      fn: async function refusesMismatchedNextest() {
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
        const release = `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${version}/`;
        await fixture.answerCurl([
          {
            urlIncludes: `${release}${releaseName}.sha256`,
            status: 200,
            body: `${createHash('sha256',).update('wrong',).digest('hex',)} *${releaseName}.tar.gz\n`,
          },
          { urlIncludes: `${release}${releaseName}.tar.gz`, status: 200, bodyFile: archive.path, },
        ],);
        await fixture.writeProgram({
          name: 'cygpath',
          source: String.raw`process.stdout.write("C:\\runner\\nextest\n");`,
        },);
        const wrong = await runWindows({ fixture, step: 'install-nextest', extra: { RUNNER_TEMP: fixture.runnerTemp, }, },);
        expect(wrong.status,).toBe(1,);
        expect(wrong.githubPath,).toBe('',);
        expect(wrong.githubEnv,).toBe('',);
        expect(wrong.stdout,).not.toContain('installed cargo-nextest');
        expect(
          await exists(join(fixture.runnerTemp, 'nextest/cargo-nextest.exe',),),
        ).toBe(false,);
      },
    },),
    it({
      name: 'report-cache prints the cache lines, writes the summary and reports the restored sizes',
      fn: async function reportsCache() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'du',
          source: recorder('du', 'process.exit(0);',),
        },);
        const run = await runWindows({
          fixture,
          step: 'report-cache',
          extra: {
            EXACT: 'true',
            MATCHED: 'm',
            MSYS2_EXACT: 'false',
            FLAVOR: 'gnu',
            JOB_NAME: 'msvc-x64',
            HOME: fixture.root,
          },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toBe('cargo and target cache: exact hit\nmsys2 package cache exact hit: false\n',);
        expect(run.githubSummary,).toBe('### msvc-x64\n- cargo and target cache: exact hit\n',);
        expect(await recordsOf(fixture, 'du',),).toEqual([[
          '-sh',
          `${fixture.root}/.cargo/registry`,
          `${fixture.root}/.cargo/git`,
          'package/music-player/desktop-app/target',
        ],],);
        const miss = await runWindows({
          fixture,
          step: 'report-cache',
          extra: {
            EXACT: 'false',
            MATCHED: '',
            FLAVOR: 'msvc',
            JOB_NAME: 'msvc-x64',
            HOME: fixture.root,
          },
        },);
        expect(miss.stdout,).toBe('cargo and target cache: miss\n',);
      },
    },),
    describe({
      name: 'print-linker',
      children: [
        it({
          name: 'writes the link arguments, prints the first 400 bytes and checks GNU or MSVC linker rules',
          fn: async function printAndCheck() {
            await using fixture = await createStepFixture();
            await mkdir(join(fixture.checkout, 'package/music-player/desktop-app',), { recursive: true });
            await fixture.writeProgram({
              name: 'cargo',
              source: recorder('cargo', 'process.stdout.write(process.env.LINKER_TEXT);',),
            },);
            const gnuText = `"x86_64-w64-mingw32-gcc.exe" -fuse-ld=bfd -Wl,--subsystem,windows ${'x'.repeat(500,)}\n`;
            const gnu = await runWindows({
              fixture,
              step: 'print-linker',
              extra: {
                TARGET: 'x86_64-pc-windows-gnu',
                RUNNER_TEMP: fixture.runnerTemp,
                FLAVOR: 'gnu',
                LINKER_TEXT: gnuText,
              },
            },);
            expect(gnu.status,).toBe(0,);
            expect(gnu.stdout,).toContain('the linker was told to build a GUI-subsystem program');
            expect(gnu.stdout.split('\n',)[0],).toHaveLength(400,);
            expect(await readFile(join(fixture.runnerTemp, 'link-args.txt',), 'utf8',),).toBe(gnuText,);
            const lld = await runWindows({
              fixture,
              step: 'print-linker',
              extra: {
                TARGET: 'x86_64-pc-windows-gnu',
                RUNNER_TEMP: fixture.runnerTemp,
                FLAVOR: 'gnu',
                LINKER_TEXT: '"lld-link.exe" -fuse-ld=bfd --subsystem,windows\n',
              },
            },);
            expect(lld.status,).toBe(1,);
            expect(lld.stdout,).toContain('rustc linked with lld: "lld-link.exe"');
            const missing = await runWindows({
              fixture,
              step: 'print-linker',
              extra: {
                TARGET: 'x86_64-pc-windows-msvc',
                RUNNER_TEMP: fixture.runnerTemp,
                FLAVOR: 'msvc',
                LINKER_TEXT: '"link.exe" /OUT:x\n',
              },
            },);
            expect(missing.status,).toBe(1,);
            expect(missing.stdout,).toContain('"link.exe" /OUT:x');
          },
        },),
      ],
    },),
    it({
      name: 'inspect-pe installs pefile, lists the executable and runs the Python inspection script',
      fn: async function inspectsPe() {
        await using fixture = await createStepFixture();
        const target = 'x86_64-pc-windows-msvc';
        const exe = await prepareWindowsApp(fixture.checkout, target,);
        await writeFile(exe, 'MZ\n',);
        await fixture.writeProgram({
          name: 'python',
          source: recorder('python', 'process.exit(0);',),
        },);
        const run = await runWindows({
          fixture,
          step: 'inspect-pe',
          extra: { TARGET: target, },
        },);
        expect(run.status,).toBe(0,);
        const calls = await recordsOf(fixture, 'python',);
        expect(calls[0],).toEqual(['-m', 'pip', 'install', '--disable-pip-version-check', '--quiet', 'pefile==2024.8.26',],);
        const inspect = calls[1] as readonly string[];
        expect((inspect[0] ?? '').endsWith('music-player-windows-tests-inspect-pe.py',),).toBe(true,);
        expect(inspect[1],).toBe(`target/${target}/debug/music-player.exe`,);
      },
    },),
    describe({
      name: 'run-bash-version',
      children: [
        it({
          name: 'checks the piped version, the version file and the bad argument status and stderr',
          fn: async function checksBashVersion() {
            await using fixture = await createStepFixture();
            const target = 'x86_64-pc-windows-msvc';
            const exe = await prepareWindowsApp(fixture.checkout, target,);
            await writeScript({
              path: exe,
              source: String.raw`if (process.argv.includes("--version")) console.log("music-player 1.2.3"); else { process.stderr.write("error: no-such-option\n"); process.exit(2); }`,
            },);
            const run = await runWindows({
              fixture,
              step: 'run-bash-version',
              extra: { TARGET: target, RUNNER_TEMP: fixture.runnerTemp, },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('pipe: music-player 1.2.3');
            expect(run.stdout,).toContain('file: music-player 1.2.3');
            expect(run.stdout,).toContain('bad argument exit status: 2');
            expect(run.stdout,).toContain('error: no-such-option');
            expect(await readFile(join(fixture.runnerTemp, 'bad-stderr.txt',), 'utf8',),).toContain('no-such-option');
            expect(await readFile(join(fixture.runnerTemp, 'version-stdout.txt',), 'utf8',),).toBe('music-player 1.2.3\n',);
          },
        },),
        it({
          name: 'fails when the binary prints a different version',
          fn: async function wrongVersion() {
            await using fixture = await createStepFixture();
            const target = 'x86_64-pc-windows-msvc';
            const exe = await prepareWindowsApp(fixture.checkout, target,);
            await writeScript({
              path: exe,
              source: 'console.log("music-player 9.9.9");',
            },);
            const run = await runWindows({
              fixture,
              step: 'run-bash-version',
              extra: { TARGET: target, RUNNER_TEMP: fixture.runnerTemp, },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toBe('pipe: music-player 9.9.9\n',);
          },
        },),
      ],
    },),
    it({
      name: 'run-powershell-version runs the PowerShell script and propagates its status',
      fn: async function runsPowerShell() {
        await using fixture = await createStepFixture();
        await mkdir(join(fixture.checkout, 'package/music-player/desktop-app',), { recursive: true });
        await fixture.writeProgram({
          name: 'pwsh',
          source: recorder('pwsh', 'process.exit(Number(process.env.PWSH_EXIT ?? 0));',),
        },);
        const run = await runWindows({
          fixture,
          step: 'run-powershell-version',
          extra: { PWSH_EXIT: '0', },
        },);
        expect(run.status,).toBe(0,);
        const calls = await recordsOf(fixture, 'pwsh',);
        const args = calls[0] as readonly string[];
        expect(args[0],).toBe('-NoProfile',);
        expect(args[1],).toBe('-EncodedCommand',);
        const script = Buffer.from(args[2] ?? '', 'base64',).toString('utf16le',);
        expect(script.startsWith("$ErrorActionPreference = 'Stop'",),).toBe(true,);
        const failed = await runWindows({
          fixture,
          step: 'run-powershell-version',
          extra: { PWSH_EXIT: '5', },
        },);
        expect(failed.status,).toBe(5,);
      },
    },),
    it({
      name: 'missing-handles and console-colors pass the Windows paths and expected version to the Python scripts',
      fn: async function pythonConsoleScripts() {
        await using fixture = await createStepFixture();
        const target = 'x86_64-pc-windows-msvc';
        const exe = await prepareWindowsApp(fixture.checkout, target,);
        await writeFile(join(fixture.checkout, 'package/music-player/desktop-app/fixture/song.flac',), 'a song',);
        await fixture.writeProgram({
          name: 'cygpath',
          source: recorder('cygpath', 'console.log("WIN(" + process.argv[3] + ")");'),
        },);
        await fixture.writeProgram({
          name: 'python',
          source: recorder('python', 'process.exit(0);',),
        },);
        expect((await runWindows({
          fixture,
          step: 'missing-handles',
          extra: { TARGET: target, RUNNER_TEMP: fixture.runnerTemp, },
        },)).status,).toBe(0,);
        expect((await runWindows({
          fixture,
          step: 'console-colors',
          extra: { TARGET: target, RUNNER_TEMP: fixture.runnerTemp, },
        },)).status,).toBe(0,);
        const calls = await recordsOf(fixture, 'python',);
        const missing = calls[0] as readonly string[];
        expect((missing[0] ?? '').endsWith('music-player-windows-tests-missing-standard-handles.py',),).toBe(true,);
        expect(missing.slice(1,),).toEqual([
          `WIN(${exe})`,
          'music-player 1.2.3',
          `WIN(${fixture.runnerTemp})`,
          `WIN(${join(fixture.runnerTemp, 'music-player-fixture-copy',)})`,
        ],);
        // The player leaves its cache folder where it is pointed, so it must be a copy and hold the songs.
        expect(await readFile(join(fixture.runnerTemp, 'music-player-fixture-copy/song.flac',), 'utf8',),).toBe('a song',);
        const colors = calls[1] as readonly string[];
        expect((colors[0] ?? '').endsWith('music-player-windows-tests-console-colors-startup-failure.py',),).toBe(true,);
        expect(colors.slice(1,),).toEqual([
          `WIN(${exe})`,
          `WIN(${fixture.runnerTemp})`,
        ],);
      },
    },),
    describe({
      name: 'launch-check',
      children: [
        it({
          name: 'keeps a program that stays up, kills it and checks its log text',
          fn: async function programStaysUp() {
            await using fixture = await createStepFixture();
            const target = 'x86_64-pc-windows-msvc';
            const exe = await prepareWindowsApp(fixture.checkout, target,);
            // The program writes a file once it has printed its word, and the stand-in `sleep` ends only then, so the step
            // kills a program that has said it started, however slowly Node starts.
            const startedPath = join(fixture.runnerTemp, 'launched-program.started',);
            await writeFile(join(fixture.checkout, 'package/music-player/desktop-app/fixture/song.flac',), 'a song',);
            await writeScript({
              path: exe,
              source: `console.log("started"); console.log("opened " + process.argv[2]); process.getBuiltinModule('node:fs').writeFileSync(${JSON.stringify(startedPath,)}, 'yes'); setInterval(function wait() {}, 1000);`,
            },);
            await fixture.writeProgram({
              name: 'sleep',
              source: recorder('sleep', `
const deadline = Date.now() + ${LAUNCHED_PROGRAM_REAP_WAIT_MILLISECONDS};
(function waitForTheProgramToStart() {
  if (fs.existsSync(${JSON.stringify(startedPath,)}) || (Date.now() > deadline)) process.exit(0);
  setTimeout(waitForTheProgramToStart, ${LAUNCHED_PROGRAM_POLL_MILLISECONDS});
})();
`,),
            },);
            const run = await runWindows({
              fixture,
              step: 'launch-check',
              extra: { TARGET: target, RUNNER_TEMP: fixture.runnerTemp, RUST_LOG: 'info', },
            },);
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('still running after 15 seconds');
            expect(run.stdout,).toContain('started');
            // The player leaves its cache folder where it is pointed, so it must be a copy and hold the songs.
            const opened = join(fixture.runnerTemp, 'music-player-launch-fixture-copy',);
            expect(run.stdout,).toContain(`opened ${opened}`,);
            expect(await readFile(join(opened, 'song.flac',), 'utf8',),).toBe('a song',);
            expect(run.stdout,).toContain('the log file holds no escape sequence');
            expect(await recordsOf(fixture, 'sleep',),).toEqual([['15',],],);
          },
        },),
        it({
          name: 'fails when the program exits during the wait and prints the log',
          fn: async function programExits() {
            await using fixture = await createStepFixture();
            const target = 'x86_64-pc-windows-msvc';
            const exe = await prepareWindowsApp(fixture.checkout, target,);
            // The program writes its process id, and the stand-in `sleep` ends only once that process is gone:
            // `kill(pid, 0)` answers ESRCH only after the step has reaped the program and set its exit code,
            // so the step reads the exit it waits for however slowly the program starts.
            const pidPath = join(fixture.runnerTemp, 'launched-program.pid',);
            await writeScript({
              path: exe,
              source: `process.getBuiltinModule('node:fs').writeFileSync(${JSON.stringify(pidPath,)}, String(process.pid)); console.log("started"); process.exit(0);`,
            },);
            await fixture.writeProgram({
              name: 'sleep',
              source: recorder('sleep', `
const deadline = Date.now() + ${LAUNCHED_PROGRAM_REAP_WAIT_MILLISECONDS};
(function waitForTheProgramToBeReaped() {
  let gone = false;
  try { process.kill(Number(fs.readFileSync(${JSON.stringify(pidPath,)}, 'utf8')), 0); }
  catch (error) { gone = error.code === 'ESRCH'; }
  if (gone || (Date.now() > deadline)) process.exit(0);
  setTimeout(waitForTheProgramToBeReaped, ${LAUNCHED_PROGRAM_POLL_MILLISECONDS});
})();
`,),
            },);
            const run = await runWindows({
              fixture,
              step: 'launch-check',
              extra: { TARGET: target, RUNNER_TEMP: fixture.runnerTemp, },
            },);
            expect(run.status,).toBe(1,);
            expect(run.stdout,).toContain('the program exited within 15 seconds');
            expect(run.stdout,).toContain('started');
          },
        },),
      ],
    },),
    it({
      name: 'prune removes incremental folders and this package artifacts and reports sizes',
      fn: async function prunesTarget() {
        await using fixture = await createStepFixture();
        // The real program, refused while another one runs: a search that walks the tree while a second one deletes from
        // it meets folders that are gone and ends with an error, which showed as a red run now and then.
        await fixture.writeProgram({
          name: 'find',
          source: recorder('find', `
const running = path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'find-is-running');
try { fs.mkdirSync(running); }
catch (error) {
  console.error('a second find started while one ran: ' + error.code);
  process.exit(1);
}
const real = require('node:child_process').spawnSync('/usr/bin/find', process.argv.slice(2), { stdio: 'inherit' });
fs.rmdirSync(running);
process.exit(real.status ?? 1);
`,),
        },);
        await fixture.writeProgram({
          name: 'du',
          source: recorder('du', 'process.exit(0);',),
        },);
        const app = join(fixture.checkout, 'package/music-player/desktop-app',);
        const target = join(app, 'target',);
        await mkdir(join(target, 'debug/incremental',), { recursive: true, },);
        await mkdir(join(target, 'debug/deps',), { recursive: true, },);
        await mkdir(join(target, 'debug/.fingerprint/music_player-abc',), { recursive: true, },);
        await mkdir(join(target, 'debug/.fingerprint/search_core-abc',), { recursive: true, },);
        await mkdir(join(target, 'debug/build/search-core-abc',), { recursive: true, },);
        await writeFile(join(target, 'debug/deps/libmusic_player-abc.rlib',), 'x',);
        await writeFile(join(target, 'debug/deps/libpaired_text-abc.rlib',), 'x',);
        await writeFile(join(target, 'debug/deps/libmonochromatic_audio_decode-abc.rlib',), 'x',);
        await writeFile(join(target, 'debug/deps/search_core-abc.rlib',), 'x',);
        await writeFile(join(target, 'debug/deps/libsearch_core-abc.rlib',), 'x',);
        await writeFile(join(target, 'debug/deps/search-core-abc.rlib',), 'x',);
        await writeFile(join(target, 'debug/deps/libmonochromatic_desktop_notification-abc.rlib',), 'x',);
        await writeFile(join(target, 'debug/deps/other.rlib',), 'x',);
        const run = await runWindows({
          fixture,
          step: 'prune',
          extra: { HOME: fixture.root, },
        },);
        expect(run.status,).toBe(0,);
        expect(
          await exists(join(target, 'debug/incremental',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/libmusic_player-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/libpaired_text-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/libmonochromatic_audio_decode-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/libmonochromatic_desktop_notification-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/search_core-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/libsearch_core-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/search-core-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/.fingerprint/music_player-abc',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/.fingerprint/search_core-abc',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/build/search-core-abc',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/other.rlib',),),
        ).toBe(true,);
        expect(await recordsOf(fixture, 'du',),).toEqual([[
          '-sh',
          'target',
          `${fixture.root}/.cargo/registry/index`,
          `${fixture.root}/.cargo/registry/cache`,
          `${fixture.root}/.cargo/git/db`,
        ],],);
      },
    },),
    it({
      name: 'prune in the tests-only path reads the app metadata and removes every repository package artifact, including a new one',
      fn: async function prunesEveryMetadataPackage() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({
          name: 'find',
          source: `const real = require('node:child_process').spawnSync('/usr/bin/find', process.argv.slice(2), { stdio: 'inherit' }); process.exit(real.status ?? 1);`,
        },);
        await fixture.writeProgram({
          name: 'du',
          source: recorder('du', 'process.exit(0);',),
        },);
        await fixture.writeProgram({
          name: 'cargo',
          source: recorder('cargo', `
const root = process.cwd().replaceAll('\\\\', '/');
process.stdout.write(JSON.stringify({
  packages: [
    { id: 'app', name: 'music-player', manifest_path: root + '/package/music-player/desktop-app/Cargo.toml', targets: [{ name: 'music_player' }] },
    { id: 'opened', name: 'monochromatic-opened-files', manifest_path: root + '/package/opened-files/core-rust/Cargo.toml', targets: [{ name: 'monochromatic_opened_files' }] },
    { id: 'search', name: 'search-core', manifest_path: root + '/package/music-player/search-core/Cargo.toml', targets: [{ name: 'search_core' }, { name: 'million_track_index_bytes' }] },
    { id: 'registry', name: 'serde', manifest_path: '/outside/registry/serde/Cargo.toml', targets: [{ name: 'serde' }] },
  ],
  resolve: { root: 'app', nodes: [] },
}));`),
        },);
        const app = join(fixture.checkout, 'package/music-player/desktop-app',);
        const target = join(app, 'target',);
        await mkdir(join(target, 'debug/deps',), { recursive: true, },);
        await mkdir(join(target, 'debug/.fingerprint/monochromatic_opened_files-abc',), { recursive: true, },);
        await writeFile(join(target, 'debug/deps/libmonochromatic_opened_files-abc.rlib',), 'x',);
        await writeFile(join(target, 'debug/deps/libsearch_core-abc.rlib',), 'x',);
        await writeFile(join(target, 'debug/deps/million_track_index_bytes-abc',), 'x',);
        await writeFile(join(target, 'debug/deps/other.rlib',), 'x',);
        const run = await runWindows({
          fixture,
          step: 'prune',
          extra: {
            HOME: fixture.root,
            TARGET: 'x86_64-pc-windows-msvc',
            TESTS_ONLY: 'true',
          },
        },);
        expect(run.status,).toBe(0,);
        expect(
          await exists(join(target, 'debug/deps/libmonochromatic_opened_files-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/.fingerprint/monochromatic_opened_files-abc',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/libsearch_core-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/million_track_index_bytes-abc',),),
        ).toBe(false,);
        expect(
          await exists(join(target, 'debug/deps/other.rlib',),),
        ).toBe(true,);
        expect(await recordsOf(fixture, 'cargo',),).toEqual([[
          'metadata',
          '--format-version',
          '1',
          '--locked',
          '--filter-platform',
          'x86_64-pc-windows-msvc',
          '--manifest-path',
          'package/music-player/desktop-app/Cargo.toml',
        ],],);
      },
    },),
    it({
      name: 'an unknown subcommand ends with status 1',
      fn: async function unknownStep() {
        await using fixture = await createStepFixture();
        const run = await runWindows({ fixture, step: 'nope', },);
        expect(run.status,).toBe(1,);
      },
    },),
  ],
},);
