/**
 Exercises `ci-push-checks-system-libraries-install.ts` through subprocesses with a stand-in `sudo` and `apt-get` and a
 disposable mirror list.

 The mirror list's text is built the way the runner image's `configure-apt-sources.sh` builds it
 (`actions/runner-images/images/ubuntu/scripts/build/configure-apt-sources.sh:19`, `:24` and `:25`, read 2026-12-23),
 with the cloud mirror first, `archive.ubuntu.com` second and `security.ubuntu.com` third.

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
  stat,
  utimes,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  FAKE_RECORD_DIRECTORY_VARIABLE,
} from './github-actions-step-fixture-fake-tools.ts';
import { aptGetUpdateArgumentsForUbuntuPackageLists, } from '../dist/final/node/ci-push-checks-testing.mjs';
import { readIfPresent, } from './github-actions-step-fixture-process.ts';
import { createStepFixture, type StepRun, } from './github-actions-step-fixture.ts';

/**
 The step program under test, which the workflow runs from source.
 */
const PROGRAM = join(
  import.meta.dirname,
  'ci-push-checks-system-libraries-install.ts',
);

/**
 The mirror list the Ubuntu runner image writes, from `configure-apt-sources.sh:19`, `:24` and `:25`.
 */
const RUNNER_MIRRORS_TEXT = 'http://azure.archive.ubuntu.com/ubuntu/\tpriority:1\n'
  + 'https://archive.ubuntu.com/ubuntu/\tpriority:2\n'
  + 'https://security.ubuntu.com/ubuntu/\tpriority:3\n';

/**
 The mirror list after the second mirror is moved first, which is what the step writes when the first reaches its bound.
 */
const SWITCHED_MIRRORS_TEXT = 'https://archive.ubuntu.com/ubuntu/\tpriority:1\n'
  + 'http://azure.archive.ubuntu.com/ubuntu/\tpriority:2\n'
  + 'https://security.ubuntu.com/ubuntu/\tpriority:3\n';

/**
 The bound the stand-ins run under; the production bound is 300 seconds.

 Every stand-in has to start and record its call within it, also on a busy computer: with a quarter of a second all three
 cases of a hanging mirror failed there.
 */
const BOUND_MILLISECONDS = 5_000;

/**
 The bound as the error sentence prints it, in seconds.
 */
const BOUND_SECONDS_TEXT = String(BOUND_MILLISECONDS / 1_000,);

/**
 The Ubuntu package names the tests pass in `LIBRARIES`.
 */
const LIBRARIES = 'cmake libqt6-dev';

/**
 Source of the stand-in `sudo`: it records its arguments and runs the program it was given with the same standard
 streams, so `sudo apt-get` reaches the stand-in `apt-get` and `sudo tee` writes the disposable mirror list.

 The program gets a process group of its own, so a signal to the group of this stand-in does not end it. The real one
 behaves so for another reason: the program belongs to root, and the step may not signal it.
 */
const FAKE_SUDO_SOURCE = `
const { spawn } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(
  path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, 'sudo-calls.jsonl'),
  JSON.stringify(args) + '\\n',
);
const child = spawn(args[0], args.slice(1), { stdio: 'inherit', detached: true });
child.on('close', function endLikeIt(status) {
  process.exit(status ?? 1);
});
`;

/**
 Source of the stand-in `apt-get`.

 It records its arguments and chooses its answer from `FAKE_APT_MODE`:
 `succeed` ends 0 at once,
 `never` never ends,
 `download-never` never ends for a command holding `--download-only`,
 and `download-hangs-first` never ends for the first `--download-only` command and ends 0 afterwards.

 A call that never ends holds a lock, and any call made while that process lives fails with apt's own words and status.
 */
const FAKE_APT_GET_SOURCE = `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
const records = process.env.${FAKE_RECORD_DIRECTORY_VARIABLE};
fs.appendFileSync(path.join(records, 'apt-get-calls.jsonl'), JSON.stringify(args) + '\\n');
const mode = process.env.FAKE_APT_MODE ?? 'succeed';
const downloadOnly = args.includes('--download-only');
const lock = path.join(records, 'apt-get-lock');
function lives(pid) {
  try {
    process.kill(pid, 0);
    return true;
  } catch {
    return false;
  }
}
if (fs.existsSync(lock)) {
  const holder = Number(fs.readFileSync(lock, 'utf8'));
  if (lives(holder)) {
    console.error('E: Could not get lock /var/cache/apt/archives/lock. It is held by process ' + String(holder) + ' (apt-get)');
    process.exit(100);
  }
}
function hang() {
  fs.writeFileSync(lock, String(process.pid));
  setInterval(function stayAwake() {}, 1000);
}
if (mode === 'never') {
  hang();
} else if ((mode === 'download-never') && downloadOnly) {
  hang();
} else if ((mode === 'download-hangs-first') && downloadOnly) {
  const marker = path.join(records, 'download-hung-once');
  if (!fs.existsSync(marker)) {
    fs.writeFileSync(marker, '1');
    hang();
  } else {
    process.exit(0);
  }
} else {
  process.exit(0);
}
`;

/**
 One test's disposable runner with the stand-in programs written.

 @returns the fixture

 @example
 ```ts
 await using fixture = await prepareFixture();
 ```
 */
async function prepareFixture(): Promise<Awaited<ReturnType<typeof createStepFixture>>> {
  /**
   The disposable runner.
   */
  const fixture = await createStepFixture();
  await fixture.writeProgram({
    name: 'sudo',
    source: FAKE_SUDO_SOURCE,
  },);
  await fixture.writeProgram({
    name: 'apt-get',
    source: FAKE_APT_GET_SOURCE,
  },);
  return fixture;
}

/**
 Reads the JSON lines a stand-in recorded.

 @param fixture - the disposable runner

 @param name - record basename

 @returns one parsed value per recorded call

 @throws When a recorded line is not JSON
 */
async function recordedCallsOf(
  fixture: Awaited<ReturnType<typeof createStepFixture>>,
  name: string,
): Promise<readonly unknown[]> {
  /**
   The record text, empty when the program was never called.
   */
  const text = await readIfPresent(join(
    fixture.records,
    `${name}.jsonl`,
  ),);
  return text.split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parse(line: string,): unknown {
      return JSON.parse(line,) as unknown;
    },);
}

/**
 Environment variable a test sets to point the watched system folder at a disposable directory.
 */
const WATCHED_SYSTEM_FOLDER_VARIABLE = 'NAMESPACE_WATCHED_SYSTEM_FOLDER';

/**
 Path of the content-time list below a fixture's home folder.

 @param fixture - the disposable runner

 @returns the list file path
 */
function fileTimesPathIn(fixture: Awaited<ReturnType<typeof createStepFixture>>,): string {
  return join(
    fixture.root,
    '.cargo',
    'file-times.json',
  );
}

/**
 Writes the content-time list below a fixture's home folder.

 @param fixture - the disposable runner

 @param entries - path to content id and first-seen time
 */
async function writeFileTimesList(
  fixture: Awaited<ReturnType<typeof createStepFixture>>,
  entries: Readonly<Record<string, { readonly id: string; readonly time: number }>>,
): Promise<void> {
  await mkdir(dirname(fileTimesPathIn(fixture,),), { recursive: true, },);
  await writeFile(fileTimesPathIn(fixture,), JSON.stringify(entries,), 'utf8',);
}

/**
 Reads the content-time list below a fixture's home folder.

 @param fixture - the disposable runner

 @returns path to content id and first-seen time
 */
async function readFileTimesList(
  fixture: Awaited<ReturnType<typeof createStepFixture>>,
): Promise<Record<string, { readonly id: string; readonly time: number }>> {
  return JSON.parse(await readFile(fileTimesPathIn(fixture,), 'utf8',),) as Record<string, { readonly id: string; readonly time: number }>;
}

/**
 Runs the install step with one stand-in mode.

 @param request - the fixture, the `FAKE_APT_MODE` value, the mirror list text and the bound, which is omitted for the step's own bound

 @returns what the step left, and the mirror list path

 @example
 ```ts
 const run = await runInstall({ fixture, mode: 'succeed', mirrorsText: RUNNER_MIRRORS_TEXT });
 ```
 */
async function runInstall({
  fixture,
  mode,
  mirrorsText,
  boundMilliseconds,
  extraEnvironment = {},
}: {
  readonly fixture: Awaited<ReturnType<typeof createStepFixture>>;
  readonly mode: string;
  readonly mirrorsText?: string;
  readonly boundMilliseconds?: number;
  readonly extraEnvironment?: Readonly<Record<string, string>>;
}): Promise<{ readonly run: StepRun; readonly mirrorsFile: string }> {
  /**
   The disposable mirror-list path.
   */
  const mirrorsFile = join(
    fixture.root,
    'apt-mirrors.txt',
  );
  if (mirrorsText !== undefined) await writeFile(
    mirrorsFile,
    mirrorsText,
  );
  /**
   The environment variables the step reads, beyond the fixture's own.
   */
  const environment: Record<string, string> = {
    LIBRARIES,
    FAKE_APT_MODE: mode,
    APT_MIRRORS_FILE: mirrorsFile,
    ...extraEnvironment,
  };
  if (boundMilliseconds !== undefined) environment.APT_DOWNLOAD_BOUND_MILLISECONDS = String(boundMilliseconds,);
  /**
   What the step printed and its status.
   */
  const run = await fixture.run({
    command: [process.execPath, PROGRAM,],
    env: environment,
  },);
  return {
    run,
    mirrorsFile,
  };
}

await describe({
  name: 'the Ubuntu library install step of a Rust job',
  children: [
    describe({
      name: 'a working mirror',
      children: [
        it({
          name: 'updates, downloads with --download-only under the default bound, then installs the same archives',
          fn: async function installsFromWorkingMirror() {
            await using fixture = await prepareFixture();
            const { run, mirrorsFile, } = await runInstall({
              fixture,
              mode: 'succeed',
              mirrorsText: RUNNER_MIRRORS_TEXT,
            },);
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toBe('',);
            expect(run.stdout,).toContain(`Installed the Ubuntu packages pkg-config ${LIBRARIES}`,);
            expect(await recordedCallsOf(fixture, 'apt-get-calls',),).toStrictEqual([
              [...aptGetUpdateArgumentsForUbuntuPackageLists(),],
              ['install', '-y', '--no-install-recommends', '--download-only', 'pkg-config', ...LIBRARIES.split(' ',),],
              ['install', '-y', '--no-install-recommends', 'pkg-config', ...LIBRARIES.split(' ',),],
            ],);
            expect(await readFile(mirrorsFile, 'utf8',),).toBe(RUNNER_MIRRORS_TEXT,);
          },
        },),
        it({
          name: 'installs when the runner has no mirror list to read',
          fn: async function installsWithoutMirrorList() {
            await using fixture = await prepareFixture();
            /**
             The install run, whose mirror-list path does not exist.
             */
            const { run, } = await runInstall({ fixture, mode: 'succeed', },);
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toBe('',);
            expect(await recordedCallsOf(fixture, 'apt-get-calls',),).toHaveLength(3,);
          },
        },),
        it({
          name: 'gives the watched system folder and everything newer below it the listed time when its entries and sizes are unchanged, and the present time when one changes',
          fn: async function watchedSystemFolderGetsListedTime() {
            await using fixture = await prepareFixture();
            /**
             A disposable system library folder whose entries stand in for the watched folder.
             */
            const watched = join(fixture.root, 'watched-system-libraries',);
            await mkdir(watched, { recursive: true, },);
            await writeFile(join(watched, 'liba.so',), 'aaaa',);
            await writeFile(join(watched, 'libb.so',), 'bb',);
            /**
             A cache a package install writes again in a folder below, which Cargo looks at too.
             */
            const cacheBelow = join(watched, 'modules', 'loaders.cache',);
            /**
             A library below that no install touches, older than any listed time.
             */
            const oldBelow = join(watched, 'modules', 'libold.so',);
            /**
             The time that library keeps.
             */
            const oldTime = 1_500_000_000_000;
            await mkdir(dirname(cacheBelow,),);
            await writeFile(cacheBelow, 'cache',);
            await writeFile(oldBelow, 'old',);
            await utimes(oldBelow, new Date(oldTime,), new Date(oldTime,),);
            await writeFileTimesList(fixture, {},);
            const extraEnvironment = { [WATCHED_SYSTEM_FOLDER_VARIABLE]: watched, };
            const first = await runInstall({
              fixture,
              mode: 'succeed',
              mirrorsText: RUNNER_MIRRORS_TEXT,
              extraEnvironment,
            },);
            expect(first.run.status,).toBe(0,);
            const installed = (await readFileTimesList(fixture,))[watched];
            expect(installed?.id,).toBeTypeOf('string',);
            /**
             A time older than the current clock, listed for the same content.
             */
            const listedTime = 1_600_000_000_000;
            await writeFileTimesList(
              fixture,
              { [watched]: { id: installed?.id ?? '', time: listedTime, }, },
            );
            // The next job's package install changes the times of the folder and of the cache below it, and no content.
            await utimes(watched, new Date(), new Date(),);
            await writeFile(cacheBelow, 'cache',);
            const second = await runInstall({
              fixture,
              mode: 'succeed',
              mirrorsText: RUNNER_MIRRORS_TEXT,
              extraEnvironment,
            },);
            expect(second.run.status,).toBe(0,);
            const kept = (await readFileTimesList(fixture,))[watched];
            expect(kept?.id,).toBe(installed?.id,);
            expect(kept?.time,).toBe(listedTime,);
            expect((await stat(watched,)).mtimeMs,).toBeCloseTo(listedTime, 0,);
            expect((await stat(cacheBelow,)).mtimeMs,).toBeCloseTo(listedTime, 0,);
            expect((await stat(dirname(cacheBelow,),)).mtimeMs,).toBeCloseTo(listedTime, 0,);
            expect((await stat(oldBelow,)).mtimeMs,).toBeCloseTo(oldTime, 0,);
            /**
             Calls to the stand-in `sudo` that ran touch on the folder itself.
             */
            const touches = (await recordedCallsOf(fixture, 'sudo-calls',))
              .filter(function isTouch(call: unknown,): boolean {
                return Array.isArray(call,) && (call[0] === 'touch');
              },);
            expect(touches.at(-1,),).toStrictEqual([
              'touch',
              '--no-dereference',
              `--date=@${(listedTime / 1_000).toFixed(3,)}`,
              watched,
            ],);
            await writeFile(join(watched, 'libc.so',), 'c',);
            const started = Date.now();
            const third = await runInstall({
              fixture,
              mode: 'succeed',
              mirrorsText: RUNNER_MIRRORS_TEXT,
              extraEnvironment,
            },);
            expect(third.run.status,).toBe(0,);
            const changed = (await readFileTimesList(fixture,))[watched];
            expect(changed?.id,).not.toBe(installed?.id,);
            expect(changed?.time,).toBeGreaterThanOrEqual(started,);
            expect((await stat(watched,)).mtimeMs,).toBeCloseTo(changed?.time ?? 0, 0,);
          },
        },),
      ],
    },),
    describe({
      name: 'a mirror that reaches the bound',
      children: [
        it({
          name: 'stops a download that never ends at the bound, rewrites the mirror list to the second mirror, keeps the download step separate, and ends red with a clear sentence when the second hangs too',
          fn: async function downloadNeverEnds() {
            await using fixture = await prepareFixture();
            /**
             What the step left.
             */
            const { run, mirrorsFile, } = await runInstall({
              fixture,
              mode: 'download-never',
              mirrorsText: RUNNER_MIRRORS_TEXT,
              boundMilliseconds: BOUND_MILLISECONDS,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(
              `::error::Downloading the Ubuntu packages pkg-config ${LIBRARIES} did not finish within ${BOUND_SECONDS_TEXT} seconds from http://azure.archive.ubuntu.com/ubuntu/ nor from https://archive.ubuntu.com/ubuntu/, both listed in ${mirrorsFile}.`,
            );
            expect(run.stderr,).toContain('The archives already downloaded stay in /var/cache/apt/archives.',);
            expect(await readFile(mirrorsFile, 'utf8',),).toBe(SWITCHED_MIRRORS_TEXT,);
            /**
             Calls to the stand-in apt-get: update, then the two bounded downloads, and no final install.
             */
            const calls = await recordedCallsOf(fixture, 'apt-get-calls',);
            expect(calls,).toHaveLength(3,);
            expect(calls[0],).toStrictEqual([...aptGetUpdateArgumentsForUbuntuPackageLists(),],);
            expect(calls[1],).toStrictEqual([
              'install',
              '-y',
              '--no-install-recommends',
              '--download-only',
              'pkg-config',
              ...LIBRARIES.split(' ',),
            ],);
            expect(calls[2],).toStrictEqual(calls[1],);
          },
          timeout: 60_000,
        },),
        it({
          name: 'stops an update that never ends at the bound, switches to the second mirror, and ends red with a clear sentence when that one hangs too',
          fn: async function updateNeverEnds() {
            await using fixture = await prepareFixture();
            /**
             What the step left.
             */
            const { run, mirrorsFile, } = await runInstall({
              fixture,
              mode: 'never',
              mirrorsText: RUNNER_MIRRORS_TEXT,
              boundMilliseconds: BOUND_MILLISECONDS,
            },);
            expect(run.status,).toBe(1,);
            expect(run.stderr,).toContain(
              `::error::Updating the Ubuntu package lists for pkg-config ${LIBRARIES} did not finish within ${BOUND_SECONDS_TEXT} seconds from http://azure.archive.ubuntu.com/ubuntu/ nor from https://archive.ubuntu.com/ubuntu/, both listed in ${mirrorsFile}.`,
            );
            expect(run.stdout,).toContain('puts https://archive.ubuntu.com/ubuntu/ first',);
            expect(await readFile(mirrorsFile, 'utf8',),).toBe(SWITCHED_MIRRORS_TEXT,);
            expect(await recordedCallsOf(fixture, 'apt-get-calls',),).toStrictEqual([
              [...aptGetUpdateArgumentsForUbuntuPackageLists(),],
              [...aptGetUpdateArgumentsForUbuntuPackageLists(),],
            ],);
          },
          timeout: 60_000,
        },),
        it({
          name: 'finishes green when the second mirror carries the download after the first reached the bound',
          fn: async function secondMirrorCarriesDownload() {
            await using fixture = await prepareFixture();
            /**
             What the step left.
             */
            const { run, mirrorsFile, } = await runInstall({
              fixture,
              mode: 'download-hangs-first',
              mirrorsText: RUNNER_MIRRORS_TEXT,
              boundMilliseconds: BOUND_MILLISECONDS,
            },);
            expect(run.status,).toBe(0,);
            expect(run.stderr,).toBe('',);
            expect(run.stdout,).toContain('puts https://archive.ubuntu.com/ubuntu/ first',);
            expect(await readFile(mirrorsFile, 'utf8',),).toBe(SWITCHED_MIRRORS_TEXT,);
            expect(await recordedCallsOf(fixture, 'apt-get-calls',),).toHaveLength(4,);
          },
          timeout: 60_000,
        },),
      ],
    },),
  ],
},);
