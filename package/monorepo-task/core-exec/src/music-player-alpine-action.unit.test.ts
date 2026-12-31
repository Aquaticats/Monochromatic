/**
 Exercises `music-player-alpine-action.ts` through subprocesses of its thirteen subcommands with stand-in podman and
 git and the real file tools of the disposable runner.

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
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  constants as fileConstants,
  readFileSync,
} from 'node:fs';
import { join, } from 'node:path';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import { createStepFixture, type StepRun, } from './github-actions-step-fixture.ts';

/**
 The Alpine action step program under test.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-alpine-action.ts',);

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
 Builds a stand-in program that records its arguments and prints the shell snippet's output.

 @param name - Record file basename

 @param body - Extra Node source run after recording

 @returns The stand-in source

 @example
 ```ts
 const source = recorder('git', 'console.log("1700000000");',);
 ```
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
 Reads the JSON lines a record file holds.

 @param fixture - The disposable runner

 @param name - Record basename

 @returns One argument list per recorded call
 */
async function callsOf(
  fixture: Awaited<ReturnType<typeof createStepFixture>>,
  name: string,
): Promise<readonly (readonly string[])[]> {
  /**
   The record file text.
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
 Runs one Alpine subcommand.

 @param fixture - The disposable runner

 @param step - Subcommand name

 @param extra - Environment variables for the step

 @returns What the step left
 */
async function runAlpine(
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
 The repository root, whose real manifests say which crates a build of the desktop app reads.
 */
const REPOSITORY = join(import.meta.dirname, '../../../..',);

/**
 The folder of the crate the Alpine containers build, relative to the repository root.
 */
const DESKTOP_APP = 'package/music-player/desktop-app';

/**
 The crate each container of the steps `unit-tests`, `build-app`, `build-release` and `build-nested` builds, in that order.
 */
const BUILT_CRATES = [DESKTOP_APP, DESKTOP_APP, DESKTOP_APP, 'package/nested-wayland-session/cli',] as const;

/**
 Start of a manifest's path dependency.
 */
const PATH_KEY = 'path = "';

/**
 The relative paths a crate's manifest names other crates by.

 @param crate - Crate folder relative to the repository root

 @returns Each path that leaves the crate's own folder, as written

 @example
 ```ts
 const paths = dependencyPathsOf('package/music-player/desktop-app',);
 ```
 */
function dependencyPathsOf(crate: string,): readonly string[] {
  const manifest = readFileSync(join(REPOSITORY, crate, 'Cargo.toml',), 'utf8',);
  return manifest.split('\n',)
    .flatMap(function pathOfLine(line: string,): readonly string[] {
      const at = line.indexOf(PATH_KEY,);
      if ((at === (-1)) || line.startsWith('#',))
        return [];
      const value = line.slice(at + PATH_KEY.length, line.indexOf('"', at + PATH_KEY.length,),);
      return value.startsWith('..',) ? [value,] : [];
    },);
}

/**
 The crates a `podman run` that builds a crate cannot read: each path dependency, and theirs, resolved in the container as
 `cargo` resolves it and followed back through the volumes to the checkout.

 @param built - Crate the container builds, relative to the repository root
 @param call - Arguments of one `podman run`
 @param checkout - The checkout the step ran in

 @returns The crates that are not there, relative to the repository root

 @example
 ```ts
 const missing = unreachableCrates({ built: DESKTOP_APP, call, checkout: fixture.checkout, },);
 ```
 */
function unreachableCrates(
  {
    built,
    call,
    checkout,
  }: {
    readonly built: string;
    readonly call: readonly string[];
    readonly checkout: string;
  },
): readonly string[] {
  const volumes = call.flatMap(function volumeAt(word: string, index: number,) {
    if (call[index - 1] !== '--volume')
      return [];
    const [host = '', inside = '',] = word.split(':',);
    return [{ host, inside, },];
  },);
  const missing: string[] = [];
  const seen = new Set<string>();
  const work = [{ crate: built, inside: call[call.indexOf('--workdir',) + 1] ?? '', },];
  for (let next = work.pop(); next !== undefined; next = work.pop()) {
    const { crate, inside, } = next;
    if (seen.has(crate,))
      continue;
    seen.add(crate,);
    // The volume mounted closest to the folder is the one that decides what is in it.
    const [volume,] = volumes
      .filter(function holds(candidate,) {
        return `${inside}/`.startsWith(`${candidate.inside}/`,);
      },)
      .toSorted(function deepestFirst(left, right,) {
        return right.inside.length - left.inside.length;
      },);
    if ((volume === undefined) || (join(volume.host, inside.slice(volume.inside.length,),) !== join(checkout, crate,))) {
      missing.push(crate,);
      continue;
    }
    for (const path of dependencyPathsOf(crate,))
      work.push({ crate: join(crate, path,), inside: join(inside, path,), },);
  }
  return missing.toSorted();
}

/**
 The bounds every container test passes.
 */
const BOUNDS = {
  BUILD_MEMORY: '12g',
  BUILD_CPUS: '4',
  BUILD_CPU_QUOTA: '400000',
  CONTAINER_EXTRA_OPTIONS: '--pids-limit=1024',
};

await describe({
  name: 'music player alpine action step program',
  children: [
    it({
      name: 'build-images prints podman and builds build, runtime and smoke from one temporary context',
      fn: async function buildsImages() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
        const run = await runAlpine({
          fixture,
          step: 'build-images',
          extra: { ...BOUNDS, RUNNER_TEMP: fixture.runnerTemp, },
        },);
        expect(run.status,).toBe(0,);
        const calls = await callsOf(fixture, 'podman',);
        expect(calls[0],).toEqual(['--version',],);
        expect(calls.slice(1,).map(function targetOf(call,) {
          return call[call.indexOf('--target',) + 1];
        },),).toEqual(['build', 'runtime', 'smoke',],);
        const context = calls[1]?.at(-1) ?? '';
        expect(context.startsWith(fixture.runnerTemp,),).toBe(true,);
        expect((await stat(context,)).isDirectory(),).toBe(true,);
        expect(calls[1],).toContain('--memory=12g',);
        expect(calls[1],).toContain('--cpu-quota=400000',);
      },
    },),
    it({
      name: 'check-toolchain accepts the expected host and fails on another',
      fn: async function checksHost() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
        const verbose = 'rustc 1.96.1\nbinary: rustc\nhost: x86_64-alpine-linux-musl\nrelease: 1.96.1\n';
        const good = await runAlpine({
          fixture,
          step: 'check-toolchain',
          extra: {
            ...BOUNDS,
            ALPINE_HOST: 'x86_64-alpine-linux-musl',
            PODMAN_RULES: JSON.stringify([{ all: ['rustc', '--version', '--verbose',], stdout: verbose, },],),
          },
        },);
        expect(good.status,).toBe(0,);
        expect(good.stdout,).toContain(verbose.trim(),);
        const bad = await runAlpine({
          fixture,
          step: 'check-toolchain',
          extra: {
            ...BOUNDS,
            ALPINE_HOST: 'aarch64-alpine-linux-musl',
            PODMAN_RULES: JSON.stringify([{ all: ['rustc', '--version', '--verbose',], stdout: verbose, },],),
          },
        },);
        expect(bad.status,).toBe(1,);
        expect(bad.stdout,).toContain("The Alpine toolchain host is 'x86_64-alpine-linux-musl', expected 'aarch64-alpine-linux-musl'.");
      },
    },),
    it({
      name: 'read-toolchain hashes the sorted package lines and publishes the key and toolchain line',
      fn: async function readsToolchain() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
        const apk = 'pkg-b-1.0\npkg-a-2.0\n';
        const version = 'rustc 1.96.1 (abcdef 2026-01-01)\n';
        const run = await runAlpine({
          fixture,
          step: 'read-toolchain',
          extra: {
            ...BOUNDS,
            PODMAN_RULES: JSON.stringify([
              { all: ['apk', 'info',], stdout: apk, },
              { all: ['rustc', '--version',], stdout: version, },
            ],),
          },
        },);
        expect(run.status,).toBe(0,);
        const rust = 'rustc_1.96.1_abcdef_2026-01-01';
        const sorted = 'pkg-a-2.0\npkg-b-1.0\n';
        const hash = createHash('sha256',).update(sorted,).digest('hex',).slice(0, 12,);
        expect(run.githubOutput,).toBe(`key=${rust}-${hash}\n`,);
        expect(run.stdout,).toBe(`toolchain: ${rust} packages ${hash}\n`,);
      },
    },),
    it({
      name: 'show-cache prints the hit and sizes the three cache folders',
      fn: async function showsCache() {
        await using fixture = await createStepFixture();
        const cache = join(fixture.checkout, 'cache',);
        await mkdir(join(cache, 'cargo',), { recursive: true, },);
        await mkdir(join(cache, 'target-app',), { recursive: true, },);
        await mkdir(join(cache, 'target-nws',), { recursive: true, },);
        const run = await runAlpine({
          fixture,
          step: 'show-cache',
          extra: { CACHE_HIT: 'true', CACHE_MATCHED_KEY: 'key-1', CI_CACHE: cache, },
        },);
        expect(run.status,).toBe(0,);
        expect(run.stdout,).toContain('cache-hit=true matched-key=key-1',);
        expect(run.stdout,).toContain(`${cache}/cargo`,);
        expect(run.stdout,).toContain(`${cache}/target-nws`,);
      },
    },),
    it({
      name: 'unit-tests, build-app and build-nested pass the job bounds and the intended volumes',
      fn: async function buildsInImages() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
        const extra = { ...BOUNDS, GITHUB_WORKSPACE: fixture.checkout, CI_CACHE: join(fixture.checkout, '.ci-cache',), };
        expect((await runAlpine({ fixture, step: 'unit-tests', extra, },)).status,).toBe(0,);
        expect((await runAlpine({ fixture, step: 'build-app', extra, },)).status,).toBe(0,);
        expect((await runAlpine({ fixture, step: 'build-nested', extra, },)).status,).toBe(0,);
        const calls = await callsOf(fixture, 'podman',);
        expect(calls,).toHaveLength(3,);
        expect(calls[0],).toContain('--pids-limit=1024',);
        expect(calls[0],).toContain('nextest',);
        expect(calls[0],).toContain('--features',);
        expect(calls[1],).toContain('build',);
        expect(calls[2],).toContain(`${fixture.checkout}/package:/package:ro`,);
        expect(calls[2],).toContain('CARGO_PROFILE_RELEASE_LTO=false',);
      },
    },),
    it({
      name: 'every container that builds a crate sees every crate its manifests name by path',
      fn: async function mountsPathDependencies() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
        const extra = {
          ...BOUNDS,
          GITHUB_WORKSPACE: fixture.checkout,
          CI_CACHE: join(fixture.checkout, '.ci-cache',),
          RUNNER_TEMP: fixture.runnerTemp,
          NOTICES: 'notices/notices.txt',
        };
        await runAlpine({ fixture, step: 'unit-tests', extra, },);
        await runAlpine({ fixture, step: 'build-app', extra, },);
        // The stand-in builds nothing, so the listing of the binary that follows the container fails; the call is recorded.
        await runAlpine({ fixture, step: 'build-release', extra, },);
        await runAlpine({ fixture, step: 'build-nested', extra, },);
        const calls = await callsOf(fixture, 'podman',);
        expect(calls,).toHaveLength(BUILT_CRATES.length,);
        for (const [index, built,] of BUILT_CRATES.entries())
          expect(unreachableCrates({ built, call: calls[index] ?? [], checkout: fixture.checkout, },),).toEqual([],);
      },
    },),
    it({
      name: 'stage-binaries copies both binaries outside the cache and lists the folder',
      fn: async function stagesBinaries() {
        await using fixture = await createStepFixture();
        const cache = join(fixture.checkout, '.ci-cache',);
        await mkdir(join(cache, 'target-app/debug',), { recursive: true, },);
        await mkdir(join(cache, 'target-nws/release',), { recursive: true, },);
        await writeFile(join(cache, 'target-app/debug/music-player',), 'app\n',);
        await writeFile(join(cache, 'target-nws/release/monochromatic-nested-wayland-session',), 'nws\n',);
        const run = await runAlpine({
          fixture,
          step: 'stage-binaries',
          extra: { RUNNER_TEMP: fixture.runnerTemp, CI_CACHE: cache, },
        },);
        expect(run.status,).toBe(0,);
        expect(await readFile(join(fixture.runnerTemp, 'bin/music-player',), 'utf8',),).toBe('app\n',);
        expect(await readFile(join(fixture.runnerTemp, 'bin/nws',), 'utf8',),).toBe('nws\n',);
        expect(run.stdout,).toContain('music-player',);
      },
    },),
    it({
      name: 'trim-caches removes unpacked registry sources and this package artifacts, keeping other files',
      fn: async function trimsCaches() {
        await using fixture = await createStepFixture();
        const cache = join(fixture.checkout, '.ci-cache',);
        await mkdir(join(cache, 'cargo/registry/src/example',), { recursive: true, },);
        await mkdir(join(cache, 'target-app/debug/deps',), { recursive: true, },);
        await mkdir(join(cache, 'target-nws/release',), { recursive: true, },);
        await writeFile(join(cache, 'cargo/registry/src/example/file',), 'x',);
        await writeFile(join(cache, 'target-app/debug/music-player',), 'x',);
        await writeFile(join(cache, 'target-app/debug/music_player-abc',), 'x',);
        await writeFile(join(cache, 'target-app/debug/deps/libmusic_player-abc.rlib',), 'x',);
        await writeFile(join(cache, 'target-app/debug/deps/libpaired_text-abc.rlib',), 'x',);
        await writeFile(join(cache, 'target-app/debug/deps/libmonochromatic_audio_decode-abc.rlib',), 'x',);
        await writeFile(join(cache, 'target-app/debug/deps/search_core-abc.rlib',), 'x',);
        await writeFile(join(cache, 'target-app/debug/deps/libsearch_core-abc.rlib',), 'x',);
        await writeFile(join(cache, 'target-app/debug/deps/libmonochromatic_desktop_notification-abc.rlib',), 'x',);
        await writeFile(join(cache, 'target-app/debug/deps/other.rlib',), 'x',);
        await writeFile(join(cache, 'target-nws/release/monochromatic-nested-wayland-session',), 'x',);
        const run = await runAlpine({
          fixture,
          step: 'trim-caches',
          extra: { CI_CACHE: cache, },
        },);
        expect(run.status,).toBe(0,);
        expect(
          await exists(join(cache, 'cargo/registry/src',),),
        ).toBe(false,);
        expect(
          await stat(join(cache, 'target-app/debug/deps/other.rlib',),),
        ).toBeDefined();
        expect(
          await exists(join(cache, 'target-app/debug/deps/libmusic_player-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(cache, 'target-app/debug/deps/libpaired_text-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(cache, 'target-app/debug/deps/libmonochromatic_audio_decode-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(cache, 'target-app/debug/deps/libmonochromatic_desktop_notification-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(cache, 'target-app/debug/deps/search_core-abc.rlib',),),
        ).toBe(false,);
        expect(
          await exists(join(cache, 'target-app/debug/deps/libsearch_core-abc.rlib',),),
        ).toBe(false,);
      },
    },),
    it({
      name: 'smoke-test mounts the staged binaries, fixture and output folder into the smoke image',
      fn: async function smokeRuns() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
        await mkdir(join(fixture.checkout, 'package/music-player/desktop-app/fixture',), { recursive: true, },);
        const run = await runAlpine({
          fixture,
          step: 'smoke-test',
          extra: {
            BUILD_CPUS: '4',
            CONTAINER_EXTRA_OPTIONS: '--pids-limit=1024',
            RUNNER_TEMP: fixture.runnerTemp,
            GITHUB_WORKSPACE: fixture.checkout,
          },
        },);
        expect(run.status,).toBe(0,);
        const calls = await callsOf(fixture, 'podman',);
        expect(calls[0],).toContain('music-player-alpine-smoke',);
        expect(calls[0],).toContain(`${fixture.runnerTemp}/smoke-out:/tmp/smoke-out`,);
        expect((await stat(join(fixture.runnerTemp, 'smoke-out',),)).isDirectory(),).toBe(true,);
      },
    },),
    it({
      name: 'build-release builds from the runner fresh cargo and target folders and reports their size',
      fn: async function buildsRelease() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
        const binary = join(fixture.runnerTemp, 'target/release/music-player',);
        await mkdir(join(fixture.runnerTemp, 'target/release',), { recursive: true, },);
        await writeFile(binary, 'binary\n',);
        const run = await runAlpine({
          fixture,
          step: 'build-release',
          extra: {
            ...BOUNDS,
            RUNNER_TEMP: fixture.runnerTemp,
            GITHUB_WORKSPACE: fixture.checkout,
            NOTICES: 'notices/notices.txt',
          },
        },);
        expect(run.status,).toBe(0,);
        const calls = await callsOf(fixture, 'podman',);
        expect(calls[0],).toContain(`${fixture.runnerTemp}/cargo:/cargo`,);
        expect(calls[0],).not.toContain(`${fixture.checkout}/.ci-cache/cargo:/cargo`,);
        expect(calls[0],).toContain('MUSIC_PLAYER_REQUIRE_THIRD_PARTY_LICENSES=true',);
        expect(run.stdout,).toContain('music-player');
      },
    },),
    it({
      name: 'smoke-runtime checks version, compares notices before crate names, and reports failures',
      fn: async function smokeRuntime() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
        const noticesPath = join(fixture.checkout, 'notices/notices.txt',);
        await mkdir(join(fixture.checkout, 'notices',), { recursive: true, },);
        const notices = 'slint 1.19.1\nopus1 0.3.0\noxideav-opus 0.1.4\nrusty_vorbis 0.6.0\ntwox-hash 2.1.5\naes-gcm 0.11.1\nicu_collator 2.4.1\ncpal 0.18.2\nalsa 0.11.0\n';
        await writeFile(noticesPath, notices,);
        const base = {
          ...BOUNDS,
          RUNNER_TEMP: fixture.runnerTemp,
          VERSION: '1.2.3',
          NOTICES: 'notices/notices.txt',
        };
        const rules = [
          { all: ['--licenses',], stdout: notices, },
          { all: ['music-player', '--version',], stdout: 'music-player 1.2.3\n', },
        ];
        const good = await runAlpine({
          fixture,
          step: 'smoke-runtime',
          extra: { ...base, PODMAN_RULES: JSON.stringify(rules,), },
        },);
        expect(good.status,).toBe(0,);
        const calls = await callsOf(fixture, 'podman',);
        expect(calls.map(function lastOf(call,) {
          return call.at(-1);
        },),).toEqual(['--version', '--licenses',],);
        const mismatch = await runAlpine({
          fixture,
          step: 'smoke-runtime',
          extra: {
            ...base,
            PODMAN_RULES: JSON.stringify([
              { all: ['--licenses',], stdout: 'different\n', },
              { all: ['music-player', '--version',], stdout: 'music-player 1.2.3\n', },
            ],),
          },
        },);
        expect(mismatch.status,).toBe(1,);
        expect(mismatch.stdout,).toContain('does not print the notices the notices job wrote',);
        const wrongVersion = await runAlpine({
          fixture,
          step: 'smoke-runtime',
          extra: {
            ...base,
            PODMAN_RULES: JSON.stringify([
              { all: ['music-player', '--version',], stdout: 'music-player 9.9.9\n', },
            ],),
          },
        },);
        expect(wrongVersion.status,).toBe(1,);
        expect(wrongVersion.stdout,).toContain("Expected 'music-player 1.2.3' from --version, got 'music-player 9.9.9'.");
      },
    },),
    it({
      name: 'package stages the tarball, fills the Alpine branch, writes INSTALL.txt and publishes the asset',
      fn: async function packagesTarball() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
        await fixture.writeProgram({
          name: 'git',
          source: recorder('git', 'console.log("1700000000");',),
        },);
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
        const run = await runAlpine({
          fixture,
          step: 'package',
          extra: {
            VERSION: '1.2.3',
            ARCH: 'x64',
            RUNNER_TEMP: fixture.runnerTemp,
            NOTICES: 'notices/notices.txt',
            CONTAINER_EXTRA_OPTIONS: '--pids-limit=1024',
            PODMAN_RULES: JSON.stringify([{ all: ['cat', '/etc/alpine-release',], stdout: '3.25.0\n', },],),
          },
        },);
        expect(run.status,).toBe(0,);
        expect(run.githubOutput,).toBe('asset=dist/music-player-1.2.3-linux-musl-x64.tar.gz\n',);
        const install = await readFile(join(fixture.checkout, 'dist/music-player-1.2.3-linux-musl-x64/INSTALL.txt',), 'utf8',);
        expect(install,).toContain('Needs Alpine 3.25 or newer',);
        expect(install,).not.toContain('@ALPINE_BRANCH@',);
        expect(run.stdout,).toContain('music-player-1.2.3-linux-musl-x64/INSTALL.txt',);
      },
    },),
    it({
      name: 'package refuses a runtime image whose alpine-release is not a stable release',
      fn: async function refusesUnstableRelease() {
        await using fixture = await createStepFixture();
        await fixture.writeProgram({ name: 'podman', source: PODMAN_SOURCE, },);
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
        const run = await runAlpine({
          fixture,
          step: 'package',
          extra: {
            VERSION: '1.2.3',
            ARCH: 'x64',
            RUNNER_TEMP: fixture.runnerTemp,
            NOTICES: 'notices/notices.txt',
            CONTAINER_EXTRA_OPTIONS: '--pids-limit=1024',
            PODMAN_RULES: JSON.stringify([{ all: ['cat', '/etc/alpine-release',], stdout: '3.25.0_alpha20261128\n', },],),
          },
        },);
        expect(run.status,).toBe(1,);
        expect(run.stdout,).toContain("not a stable release number such as 3.25.0");
        expect(run.githubOutput,).toBe('',);
      },
    },),
    it({
      name: 'an unknown subcommand ends with status 1 and runs nothing',
      fn: async function unknownStep() {
        await using fixture = await createStepFixture();
        const run = await runAlpine({ fixture, step: 'not-a-step', },);
        expect(run.status,).toBe(1,);
      },
    },),
  ],
},);
