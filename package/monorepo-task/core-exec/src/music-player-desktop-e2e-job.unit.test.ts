/**
 Exercises `music-player-desktop-e2e-job.ts`: the compositor row read from `chromapm.lock.json`, the verdict lines
 read from a suite run, and the step program's own exit and last lines with stand-ins for apt, systemd, PipeWire and
 the desktop end-to-end command.

 No test here starts a real systemd unit, sound server or player, or asks for root: every fixture begins with stand-ins for
 the commands that reach the system, which answer from the environment, and the packed archive is a temporary file.

 @module
 */

import {
  chmod,
  copyFile,
  mkdir,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  FAKE_RECORD_DIRECTORY_VARIABLE,
} from './github-actions-step-fixture-fake-tools.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';
import {
  archiveNameOf,
  compositorRowOf,
  failedCheckLines,
  programPathOf,
  summaryLineOf,
  verdictOf,
} from '../dist/final/node/testing-music-player-release.mjs';

/**
 The step program under test.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-desktop-e2e-job.ts',);

/**
 The push check program under test, which runs the step in its Pants-task mode.
 */
const PUSH_CHECK_PROGRAM = join(import.meta.dirname, 'music-player-desktop-e2e-push-check.ts',);

/**
 The product version the packed file carries in these tests.
 */
const VERSION = '0.2.0';

/**
 The compositor version the fake lock row names.
 */
const COMPOSITOR_VERSION = '0.9.9';

/**
 The compositor archive's release file name.
 */
const COMPOSITOR_ARCHIVE_NAME = `monochromatic-nested-wayland-session-${COMPOSITOR_VERSION}-x86_64-unknown-linux-gnu.tar.gz`;

/**
 The compositor archive's lock row.
 */
type LockRow = {
  readonly tools: {
    readonly 'cargo:monochromatic-nested-wayland-session': {
      readonly version: string;
      readonly artifacts: {
        readonly 'linux-x64': {
          readonly url: string;
          readonly sha256: string;
        };
      };
    };
  };
};

/**
 A lock holding one compositor row.

 @param sha256 - Checksum the row records

 @returns The parsed lock shape

 @example
 ```ts
 const lock = lockWith('0'.repeat(64),);
 ```
 */
function lockWith(sha256: string,): LockRow {
  return {
    tools: {
      'cargo:monochromatic-nested-wayland-session': {
        version: COMPOSITOR_VERSION,
        artifacts: {
          'linux-x64': {
            url: `https://example.invalid/${COMPOSITOR_ARCHIVE_NAME}`,
            sha256,
          },
        },
      },
    },
  };
}

/**
 The stand-in desktop end-to-end command: it records its arguments and environment, prints a summary, and prints
 two `FAILED` lines and exits 1 when `FAKE_E2E_EXIT` is 1.
 */
const FAKE_E2E_CLI = `
import { appendFileSync } from 'node:fs';
import { join } from 'node:path';
appendFileSync(
  join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'e2e-run.json'),
  JSON.stringify({
    argv: process.argv.slice(2),
    gpu: process.env.E2E_GPU ?? '',
    compositor: process.env.E2E_COMPOSITOR ?? '',
    out: process.env.E2E_OUT ?? '',
    runtime: process.env.XDG_RUNTIME_DIR ?? '',
    bus: process.env.DBUS_SESSION_BUS_ADDRESS ?? '',
    path: process.env.PATH ?? '',
  }) + '\\n',
);
if (process.env.FAKE_E2E_EXIT === '1') {
  process.stderr.write('FAILED start/page: the window did not open\\n');
  process.stderr.write('FAILED seek/left: the song jumped back\\n');
  process.stdout.write('150 passed, 2 failed, 1 not injectable; 299.0 s\\n');
  process.exit(1);
}
process.stdout.write('152 passed, 0 failed, 1 not injectable; 298.0 s\\n');
`;

/**
 File among a fixture's records that names every command asked of `sudo`.
 */
const SUDO_RECORD = 'sudo.txt';

/**
 The stand-in `sudo`: it records what was asked of it, apt calls succeed, loginctl follows `FAKE_LINGER_EXIT`.
 */
const FAKE_SUDO = `
import { appendFileSync } from 'node:fs';
import { join } from 'node:path';
const args = process.argv.slice(2);
appendFileSync(join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, '${SUDO_RECORD}'), args.join(' ') + '\\n');
if (args[0] === 'loginctl') process.exit(Number(process.env.FAKE_LINGER_EXIT ?? '0'));
process.exit(0);
`;

/**
 The stand-in `systemd-run`: answers from `FAKE_SYSTEMD_RUN_EXIT`.
 */
const FAKE_SYSTEMD_RUN = `
process.exit(Number(process.env.FAKE_SYSTEMD_RUN_EXIT ?? '0'));
`;

/**
 A stand-in PipeWire daemon that stays up until its process group is ended.
 */
const FAKE_DAEMON = `
setInterval(function stay() {}, 1000);
`;

/**
 The stand-in `pactl`: answers the reads back the step makes.
 */
const FAKE_PACTL = `
const args = process.argv.slice(2);
if (args[0] === 'info') process.exit(0);
if (args[0] === 'load-module') { process.stdout.write('1\\n'); process.exit(0); }
if (args[0] === 'set-default-sink') process.exit(0);
if (args[0] === 'list' && args.includes('sinks')) {
  process.stdout.write('1\\tmusic_player_e2e_release\\tPipeWire\\ts16le 2ch 44100Hz\\tSUSPENDED\\n');
  process.exit(0);
}
process.exit(0);
`;

/**
 The stand-in `pants`: it records what the Pants-task mode asked and passed, prints a summary, and exits 1 when
 `FAKE_PANTS_EXIT` is 1.
 */
const FAKE_PANTS = `
import { appendFileSync } from 'node:fs';
import { join } from 'node:path';
appendFileSync(
  join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'pants-run.json'),
  JSON.stringify({
    argv: process.argv.slice(2),
    gpu: process.env.E2E_GPU ?? '',
    compositor: process.env.E2E_COMPOSITOR ?? '',
    out: process.env.E2E_OUT ?? '',
    tmp: process.env.E2E_TMP ?? '',
    runtime: process.env.XDG_RUNTIME_DIR ?? '',
    bus: process.env.DBUS_SESSION_BUS_ADDRESS ?? '',
    path: process.env.PATH ?? '',
  }) + '\\n',
);
if (process.env.FAKE_PANTS_EXIT === '1') {
  process.stderr.write('FAILED seek/left: the song jumped back\\n');
  process.stdout.write('151 passed, 1 failed, 1 not injectable; 299.0 s\\n');
  process.exit(1);
}
process.stdout.write('152 passed, 0 failed, 1 not injectable; 298.0 s\\n');
`;

/**
 Makes a fixture whose search path begins with stand-ins for every command of the step that reaches the system, so no
 test can ask the real computer for root, a unit or a sound server, whatever it leaves out.

 @returns The fixture with its stand-ins

 @example
 ```ts
 await using fixture = await createJobFixture();
 ```
 */
async function createJobFixture(): Promise<StepFixture> {
  const fixture = await createStepFixture();
  await fixture.writeProgram({
    name: 'sudo',
    source: FAKE_SUDO,
  },);
  await fixture.writeProgram({
    name: 'systemd-run',
    source: FAKE_SYSTEMD_RUN,
  },);
  await fixture.writeProgram({
    name: 'pactl',
    source: FAKE_PACTL,
  },);
  await fixture.writeProgram({
    name: 'pants',
    source: FAKE_PANTS,
  },);
  await Promise.all(['pipewire', 'pipewire-pulse', 'wireplumber',].map(async function startStandIn(daemon: string,): Promise<void> {
    await fixture.writeProgram({
      name: daemon,
      source: FAKE_DAEMON,
    },);
  },),);
  return fixture;
}

/**
 Sets up a fixture with the packed file, the fake compositor archive and the fake end-to-end command.

 @param fixture - The disposable fixture
 @param options - Checksum override and environment for the run

 @returns The compositor archive name the lock row names

 @example
 ```ts
 const name = await prepareFixture(fixture);
 ```
 */
async function prepareFixture(
  fixture: StepFixture,
  {
    lockSha256,
  }: {
    readonly lockSha256?: string;
  } = {},
): Promise<string> {
  /**
   The packed release archive with a stand-in program that prints the version.
   */
  const release = await fixture.makeArchive({
    name: archiveNameOf(VERSION,),
    top: `music-player-${VERSION}-linux-x64`,
    members: {
      'bin/music-player': `console.log('music-player ${VERSION}');`,
    },
  },);
  await mkdir(join(fixture.checkout, 'dist',), { recursive: true, },);
  await copyFile(
    release.path,
    join(fixture.checkout, 'dist', archiveNameOf(VERSION,),),
  );
  /**
   The compositor archive with a stand-in program that prints the locked version.
   */
  const compositor = await fixture.makeArchive({
    name: COMPOSITOR_ARCHIVE_NAME,
    top: `monochromatic-nested-wayland-session-${COMPOSITOR_VERSION}-x86_64-unknown-linux-gnu`,
    members: {
      'monochromatic-nested-wayland-session':
        `console.log('monochromatic-nested-wayland-session ${COMPOSITOR_VERSION}');`,
    },
  },);
  await fixture.writeLock(lockWith(lockSha256 ?? compositor.sha256,),);
  await fixture.answerCurl([
    {
      urlIncludes: COMPOSITOR_ARCHIVE_NAME,
      status: 200,
      bodyFile: compositor.path,
    },
  ],);
  /**
   The fake end-to-end command the step program starts.
   */
  const cli = join(
    fixture.checkout,
    'package',
    'music-player',
    'desktop-e2e',
    'src',
    'cli.ts',
  );
  await mkdir(join(cli, '..',), { recursive: true, },);
  await writeFile(cli, FAKE_E2E_CLI, 'utf8',);
  await chmod(cli, 0o755,);
  return basename(compositor.path,);
}

/**
 Runs the step program in a fixture.

 @param fixture - The disposable fixture
 @param env - Extra environment for the run

 @returns What the program left behind

 @example
 ```ts
 const run = await runProgramIn(fixture, {});
 ```
 */
async function runProgramIn(
  fixture: StepFixture,
  env: Readonly<Record<string, string>> = {},
  { pantsTask = false, }: { readonly pantsTask?: boolean; } = {},
): Promise<StepRun> {
  return await fixture.run({
    command: [
      process.execPath,
      pantsTask ? PUSH_CHECK_PROGRAM : PROGRAM,
    ],
    env: {
      VERSION,
      RUNNER_TEMP: fixture.runnerTemp,
      ...env,
    },
  },);
}

await describe({
  name: 'music-player desktop end to end release job',
  children: [
    describe({
      name: 'the compositor lock row',
      children: [
        it({
          name: 'reads the version, address and checksum from the row of the lock',
          fn: async () => {
            /**
             A lock row to read.
             */
            const lock = lockWith('a'.repeat(64,),);
            const row = compositorRowOf(lock,);
            expect(row,).toEqual({
              version: COMPOSITOR_VERSION,
              url: `https://example.invalid/${COMPOSITOR_ARCHIVE_NAME}`,
              sha256: 'a'.repeat(64,),
            },);
          },
        },),
        it({
          name: 'refuses a lock with no row or no Linux x64 archive, naming the update command',
          fn: async () => {
            expect(() => compositorRowOf({ tools: {}, },),).toThrow('chromapm update cargo:monochromatic-nested-wayland-session',);
            const noArchive: LockRow = {
              tools: {
                'cargo:monochromatic-nested-wayland-session': {
                  version: COMPOSITOR_VERSION,
                  artifacts: {} as never,
                },
              },
            };
            expect(() => compositorRowOf(noArchive,),).toThrow('no complete cargo:monochromatic-nested-wayland-session row',);
          },
        },),
      ],
    },),
    describe({
      name: 'the suite verdict',
      children: [
        it({
          name: 'reads the summary line and the FAILED lines from a suite output',
          fn: async () => {
            const output = 'FAILED focus/tab: wrong order\n150 passed, 2 failed, 1 not injectable; 299.0 s\n';
            expect(failedCheckLines(output,),).toEqual(['FAILED focus/tab: wrong order',],);
            expect(summaryLineOf(output,),).toBe('150 passed, 2 failed, 1 not injectable; 299.0 s',);
          },
        },),
        it({
          name: 'passes only a zero run with a summary and no FAILED lines, and prints the red checks last',
          fn: async () => {
            const green = verdictOf({
              status: 0,
              output: '152 passed, 0 failed, 1 not injectable; 298.0 s\n',
            },);
            expect(green,).toEqual({
              ok: true,
              setupFailed: false,
              lines: ['152 passed, 0 failed, 1 not injectable; 298.0 s',],
            },);
            const red = verdictOf({
              status: 1,
              output: '150 passed, 2 failed, 0 not injectable; 10.0 s\nFAILED a/b: no\nFAILED c/d: yes\n',
            },);
            expect(red.ok,).toBe(false,);
            expect(red.setupFailed,).toBe(false,);
            expect(red.lines,).toEqual(['FAILED a/b: no', 'FAILED c/d: yes',],);
          },
        },),
        it({
          name: 'tells a run with no summary as a setup that did not come up, never as skipped or passed',
          fn: async () => {
            const failed = verdictOf({
              status: 1,
              output: 'PipeWire is not reachable\n',
            },);
            expect(failed.ok,).toBe(false,);
            expect(failed.setupFailed,).toBe(true,);
            expect(failed.lines[0],).toContain('SETUP FAILED: the desktop-e2e run did not come up (exit 1)');
            expect(failed.lines[0],).toContain('PipeWire is not reachable');
            const empty = verdictOf({ status: 0, output: '', },);
            expect(empty.ok,).toBe(false,);
            expect(empty.setupFailed,).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: 'the step program',
      children: [
        it({
          name: 'fails red before anything is installed when the packed release file is missing',
          fn: async () => {
            await using fixture = await createJobFixture();
            const run = await runProgramIn(fixture,);
            expect(run.status,).toBe(1,);
            const last = run.stdout.trim().split('\n',)
              .at(-1,) ?? '';
            expect(last,).toContain('SETUP FAILED: the packed Linux x64 file:');
            expect(last,).toContain(archiveNameOf(VERSION,),);
            expect(await readdir(fixture.records,),).not.toContain(SUDO_RECORD,);
          },
        },),
        it({
          name: 'fails red as a setup that did not come up when the compositor archive does not match its lock checksum',
          fn: async () => {
            await using fixture = await createJobFixture();
            await prepareFixture(fixture, { lockSha256: '0'.repeat(64,), },);
            const run = await runProgramIn(fixture,);
            expect(run.status,).toBe(1,);
            const last = run.stdout.trim().split('\n',)
              .at(-1,) ?? '';
            expect(last,).toContain('SETUP FAILED: the nested compositor checksum:');
            expect(last,).toContain('0'.repeat(64,),);
          },
        },),
        it({
          name: 'fails red as a setup that did not come up when the systemd user session does not answer',
          fn: async () => {
            await using fixture = await createJobFixture();
            await prepareFixture(fixture,);
            const run = await runProgramIn(fixture, {
              FAKE_SYSTEMD_RUN_EXIT: '1',
              FAKE_LINGER_EXIT: '1',
            },);
            expect(run.status,).toBe(1,);
            const last = run.stdout.trim().split('\n',)
              .at(-1,) ?? '';
            expect(last,).toContain('SETUP FAILED: the systemd user session:');
          },
        },),
        it({
          name: 'unpacks the packed file, brings up the job user session and PipeWire, and passes a green suite with the summary last',
          fn: async () => {
            await using fixture = await createJobFixture();
            await prepareFixture(fixture,);
            const run = await runProgramIn(fixture,);
            expect(run.status,).toBe(0,);
            expect(await readFile(join(fixture.records, SUDO_RECORD,), 'utf8',),).toContain('apt-get install',);
            const lines = run.stdout.trim().split('\n',);
            expect(lines.at(-1,),).toBe('152 passed, 0 failed, 1 not injectable; 298.0 s',);
            const recorded = JSON.parse((await readFile(join(fixture.records, 'e2e-run.json',), 'utf8')).trim(),) as {
              readonly argv: readonly string[];
              readonly gpu: string;
              readonly compositor: string;
              readonly out: string;
              readonly path: string;
            };
            const programAt = recorded.argv.indexOf('--program',);
            expect(programAt,).toBeGreaterThan(-1,);
            expect(recorded.argv[programAt + 1],).toContain(join('desktop-e2e-unpacked', `music-player-${VERSION}-linux-x64`, 'bin', 'music-player'));
            expect(programPathOf({ extracted: fixture.runnerTemp, version: VERSION, },),).toContain(join('bin', 'music-player'));
            expect(recorded.gpu,).toBe('software',);
            expect(recorded.compositor,).toContain('monochromatic-nested-wayland-session');
            expect(recorded.out,).toContain('desktop-e2e-out');
          },
        },),
        it({
          name: 'ends with the red checks as the last lines and writes them into the step summary',
          fn: async () => {
            await using fixture = await createJobFixture();
            await prepareFixture(fixture,);
            const run = await runProgramIn(fixture, { FAKE_E2E_EXIT: '1', },);
            expect(run.status,).toBe(1,);
            const lines = run.stdout.trim().split('\n',);
            expect(lines.slice(-2,),).toEqual([
              'FAILED start/page: the window did not open',
              'FAILED seek/left: the song jumped back',
            ],);
            expect(run.githubSummary,).toContain('FAILED start/page: the window did not open');
            expect(run.githubSummary,).toContain('FAILED seek/left: the song jumped back');
          },
        },),
        it({
          name: 'runs the checkout task through Pants without the packed release file, passing the session and suite environment through',
          fn: async () => {
            await using fixture = await createJobFixture();
            await prepareFixture(fixture,);
            await rm(join(fixture.checkout, 'dist', archiveNameOf(VERSION,),),);
            const run = await runProgramIn(fixture, {}, { pantsTask: true, },);
            expect(run.status,).toBe(0,);
            expect(await readFile(join(fixture.records, SUDO_RECORD,), 'utf8',),).toContain('apt-get install');
            expect(await readFile(join(fixture.records, SUDO_RECORD,), 'utf8',),).toContain('libpipewire-0.3-dev');
            const lines = run.stdout.trim().split('\n',);
            expect(lines.at(-1,),).toBe('152 passed, 0 failed, 1 not injectable; 298.0 s',);
            const recorded = JSON.parse((await readFile(join(fixture.records, 'pants-run.json',), 'utf8')).trim(),) as {
              readonly argv: readonly string[];
              readonly gpu: string;
              readonly compositor: string;
              readonly out: string;
              readonly tmp: string;
              readonly runtime: string;
              readonly bus: string;
              readonly path: string;
            };
            expect(recorded.argv,).toEqual([
              '--no-pantsd',
              'export-codegen',
              '//package/music-player/desktop-app:test.e2e',
            ],);
            expect(recorded.gpu,).toBe('software',);
            expect(recorded.compositor,).toContain('monochromatic-nested-wayland-session');
            expect(recorded.out,).toContain('desktop-e2e-out');
            expect(recorded.tmp,).toContain('desktop-e2e-tmp');
            expect(recorded.runtime,).not.toBe('',);
            expect(recorded.bus,).not.toBe('',);
          },
        },),
        it({
          name: 'reports a red Pants-task suite with its FAILED lines last',
          fn: async () => {
            await using fixture = await createJobFixture();
            await prepareFixture(fixture,);
            const run = await runProgramIn(fixture, { FAKE_PANTS_EXIT: '1', }, { pantsTask: true, },);
            expect(run.status,).toBe(1,);
            const lines = run.stdout.trim().split('\n',);
            expect(lines.at(-1,),).toBe('FAILED seek/left: the song jumped back',);
          },
        },),
      ],
    },),
  ],
},);
