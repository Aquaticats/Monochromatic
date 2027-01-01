/**
 Exercises `music-player-flatpak-job.ts` through subprocesses of its subcommands, with stand-ins for `flatpak`, `weston`,
 `dbus-run-session` and `weston-screenshooter` and the machine's own `tar`, `sha256sum`, `cmp`, `du` and `df`.

 The stand-ins say what a test gives them and record what they were asked, so no test here claims what Flatpak or the
 player print: the job's run on GitHub does that. The manifest the program reads is the repository's own.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  access,
  copyFile,
  mkdir,
  readdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import { FAKE_RECORD_DIRECTORY_VARIABLE, } from './github-actions-step-fixture-fake-tools.ts';
import {
  createStepFixture,
  type StepFixture,
  type StepRun,
} from './github-actions-step-fixture.ts';

//region The program, the repository's own files and the stand-ins

/**
 The step program under test.
 */
const PROGRAM = join(import.meta.dirname, 'music-player-flatpak-job.ts',);

/**
 The repository's root.
 */
const REPOSITORY = join(import.meta.dirname, '..', '..', '..', '..',);

/**
 Folder of the desktop app, from a checkout's root.
 */
const APP = 'package/music-player/desktop-app';

/**
 Load the same release script that Node runs on the checkout.

 @returns the offline manifest generator
 */
async function loadCargoSources(): Promise<(input: { readonly lockText: string; readonly work: string; },) => readonly object[]> {
  const module = await import(
    new URL('../../../music-player/desktop-app/bin/build-flatpak-from-the-commit.ts', import.meta.url,).href,
  ) as {
    readonly cargoSourcesFromLock: (input: { readonly lockText: string; readonly work: string; },) => readonly object[];
  };
  return module.cargoSourcesFromLock;
}

/**
 The application ID.
 */
const ID = 'dev.monochromatic.musicplayer';

/**
 The product version of the run.
 */
const VERSION = '0.1.21';

/**
 The one file a test of the app reads outside its crates.
 */
const THEME_FIXTURE = 'package/music-player/android-app/app/src/test/resources/theme-roles-vector.txt';

/**
 Notices naming the crates the check looks for.
 */
const NOTICES = 'slint 1.0.0\nopus1 1.0.0\noxideav-opus 1.0.0\nrusty_vorbis 1.0.0\ntwox-hash 1.0.0\naes-gcm 1.0.0\nicu_collator 1.0.0\n';

/**
 How long the program may wait for a stand-in, in milliseconds: they answer at once, so a case that waits this long is
 one where nothing will come.
 */
const DEADLINE = '5000';

/**
 What the stand-in player logs when it comes up over a folder of two tracks.
 */
const PLAYER_LOG = 'INFO queue applied; the library rows are projected next names=2\nINFO queue projected\n';

/**
 The first lines of every stand-in: record the call, one JSON line each.
 */
const RECORD = `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
fs.appendFileSync(
  path.join(process.env.${FAKE_RECORD_DIRECTORY_VARIABLE}, path.basename(process.argv[1]) + '.jsonl'),
  JSON.stringify({ args, userDir: process.env.FLATPAK_USER_DIR ?? '', home: process.env.HOME ?? '' }) + '\\n',
);
`;

/**
 The stand-in `flatpak`.
 */
const FLATPAK = `${RECORD}
if (args[0] === 'build-init') fs.mkdirSync(args[1], { recursive: true });
if (args[0] === 'build' && args.includes('run')) process.exit(Number(process.env.FAKE_TEST_STATUS ?? '0'));
if (args[0] === 'run') {
  const last = args.at(-1);
  if (last === '--version') console.log('music-player ' + (process.env.FAKE_VERSION ?? '0.1.21'));
  else if (last === '--licenses') process.stdout.write(process.env.FAKE_LICENSES ?? '');
  else {
    process.stderr.write(process.env.FAKE_PLAYER_LOG ?? '');
    if (process.env.FAKE_PLAYER_ENDS !== 'true') setInterval(() => {}, 1000);
  }
}
`;

/**
 The stand-in `weston`: makes the socket it was asked for and stays up.
 */
const WESTON = `${RECORD}
const socket = args.find((arg) => arg.startsWith('--socket=')).slice('--socket='.length);
fs.writeFileSync(path.join(process.env.XDG_RUNTIME_DIR, socket), '');
setInterval(() => {}, 1000);
`;

/**
 The stand-in `dbus-run-session`: runs what follows `--` in its own process group.
 */
const DBUS_RUN_SESSION = `${RECORD}
const { spawnSync } = require('node:child_process');
process.exit(spawnSync(args[1], args.slice(2), { stdio: 'inherit' }).status ?? 1);
`;

/**
 The stand-in `weston-screenshooter`.
 */
const SCREENSHOOTER = `${RECORD}
fs.writeFileSync('wayland-screenshot-test.png', 'picture');
`;

/**
 One recorded call of a stand-in.
 */
type Call = {
  readonly args: readonly string[];
  readonly userDir: string;
  readonly home: string;
};

/**
 Reads the calls a stand-in recorded.

 @param fixture - The disposable runner
 @param program - Name of the stand-in

 @returns the calls in order, none when it was never run

 @example
 ```ts
 const calls = await callsOf({ fixture, program: 'flatpak', },);
 ```
 */
async function callsOf(
  {
    fixture,
    program,
  }: {
    readonly fixture: StepFixture;
    readonly program: string;
  },
): Promise<readonly Call[]> {
  if (!(await readdir(fixture.records,)).includes(`${program}.jsonl`,))
    return [];
  const text = await readFile(join(fixture.records, `${program}.jsonl`,), 'utf8',);
  return text.split('\n',)
    .filter(function isLine(line: string,): boolean {
      return line !== '';
    },)
    .map(function parsed(line: string,): Call {
      return JSON.parse(line,) as Call;
    },);
}

/**
 Writes a file of the fixture's checkout, making its folder.

 @param fixture - The disposable runner
 @param path - Path under the checkout
 @param text - Contents

 @example
 ```ts
 await put({ fixture, path: 'a/b', text: 'c', },);
 ```
 */
async function put(
  {
    fixture,
    path,
    text,
  }: {
    readonly fixture: StepFixture;
    readonly path: string;
    readonly text: string;
  },
): Promise<void> {
  const full = join(fixture.checkout, path,);
  await mkdir(dirname(full,), { recursive: true, },);
  await writeFile(full, text,);
}

/**
 A disposable runner with the stand-ins and the repository's own manifest.

 @returns the runner

 @example
 ```ts
 await using fixture = await flatpakFixture();
 ```
 */
async function flatpakFixture(): Promise<StepFixture> {
  const fixture = await createStepFixture();
  await Promise.all([
    ['flatpak', FLATPAK,],
    ['weston', WESTON,],
    ['dbus-run-session', DBUS_RUN_SESSION,],
    ['weston-screenshooter', SCREENSHOOTER,],
  ].map(async function write([name, source,]: readonly string[]) {
    await fixture.writeProgram({ name: name ?? '', source: source ?? '', },);
  },),);
  const manifest = `${APP}/flatpak/${ID}.yml`;
  await mkdir(dirname(join(fixture.checkout, manifest,),), { recursive: true, },);
  await copyFile(join(REPOSITORY, manifest,), join(fixture.checkout, manifest,),);
  return fixture;
}

/**
 Runs one subcommand.

 @param fixture - The disposable runner
 @param step - Subcommand name
 @param env - Variables of the step

 @returns what it left

 @example
 ```ts
 const run = await runStepOf({ fixture, step: 'package', },);
 ```
 */
async function runStepOf(
  {
    fixture,
    step,
    env = {},
  }: {
    readonly fixture: StepFixture;
    readonly step: string;
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<StepRun> {
  return await fixture.run({
    command: [process.execPath, PROGRAM, step,],
    env: { VERSION, ...env, },
  },);
}

/**
 Runs the start step in a checkout with the bundle, two tracks and the notices, with the stand-ins answering as a
 working bundle would except for what a case changes.

 @param env - What the case changes

 @returns what the step left and the runner, which the caller disposes

 @example
 ```ts
 const { run, fixture, } = await startCase({ FAKE_VERSION: '0.0.0', },);
 ```
 */
async function startCase(env: Readonly<Record<string, string>> = {},): Promise<{
  readonly run: StepRun;
  readonly fixture: StepFixture;
}> {
  const fixture = await flatpakFixture();
  await Promise.all([
    put({ fixture, path: `${APP}/dist/flatpak/${ID}.flatpak`, text: 'bundle', },),
    put({ fixture, path: `${APP}/fixture/one.flac`, text: 'one', },),
    put({ fixture, path: `${APP}/fixture/two.mp3`, text: 'two', },),
    put({ fixture, path: `notices/music-player-${VERSION}-desktop-third-party-licenses.txt`, text: NOTICES, },),
  ],);
  const run = await runStepOf({
    fixture,
    step: 'start-bundle',
    env: {
      FAKE_LICENSES: NOTICES,
      FAKE_PLAYER_LOG: PLAYER_LOG,
      FLATPAK_START_DEADLINE_MILLISECONDS: DEADLINE,
      ...env,
    },
  },);
  return { run, fixture, };
}

/**
 Runs the test step over a kept build folder, with a nextest archive the stand-in `curl` serves.

 @param recordedDigest - SHA-256 the workflow would record; the archive's own when left out
 @param env - What the case changes

 @returns what the step left and the runner, which the caller disposes

 @example
 ```ts
 const { run, fixture, } = await testCase({},);
 ```
 */
async function testCase(
  {
    recordedDigest,
    env = {},
  }: {
    readonly recordedDigest?: string;
    readonly env?: Readonly<Record<string, string>>;
  },
): Promise<{
  readonly run: StepRun;
  readonly fixture: StepFixture;
}> {
  const fixture = await flatpakFixture();
  const kept = `${APP}/target/flatpak/state/build/music-player`;
  await Promise.all([
    put({ fixture, path: `${kept}/${APP}/target/release/music-player`, text: 'release build', },),
    put({ fixture, path: THEME_FIXTURE, text: 'theme', },),
  ],);
  const version = '9.9.9';
  const target = 'x86_64-unknown-linux-gnu';
  const releaseName = `cargo-nextest-${version}-${target}`;
  await fixture.writeLock({ tools: { 'cargo:cargo-nextest': { version, }, }, },);
  const archive = await fixture.makeArchive({
    name: 'cargo-nextest.tar.gz',
    top: '',
    members: { 'cargo-nextest': 'console.log("nextest");', },
  },);
  const release = `https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-${version}/`;
  await fixture.answerCurl([
    {
      urlIncludes: `${release}${releaseName}.sha256`,
      status: 200,
      body: `${recordedDigest ?? archive.sha256} *${releaseName}.tar.gz\n`,
    },
    { urlIncludes: `${release}${releaseName}.tar.gz`, status: 200, bodyFile: archive.path, },
  ],);
  const run = await runStepOf({
    fixture,
    step: 'test',
    env,
  },);
  return { run, fixture, };
}

/**
 Whether a path of the checkout exists.

 @param fixture - The disposable runner
 @param path - Path under the checkout

 @returns true when it does

 @example
 ```ts
 const there = await exists({ fixture, path: 'dist', },);
 ```
 */
async function exists(
  {
    fixture,
    path,
  }: {
    readonly fixture: StepFixture;
    readonly path: string;
  },
): Promise<boolean> {
  try {
    await access(join(fixture.checkout, path,),);
    return true;
  }
  catch (error) {
    if (!(Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT')))
      throw error;
    return false;
  }
}

//endregion The program, the repository's own files and the stand-ins

await describe({
  name: 'music-player Flatpak job',
  children: [
    //region Building and packaging

    it({
      name: 'build runs the build script with the shared notices and keeps the build folder for the tests',
      fn: async function builds() {
        await using fixture = await flatpakFixture();
        await put({
          fixture,
          path: `${APP}/bin/build-flatpak-from-the-commit.ts`,
          text: "import { writeFileSync, mkdirSync, } from 'node:fs';\n"
            + "writeFileSync('built-with.json', JSON.stringify(process.argv.slice(2),),);\n"
            + `mkdirSync('${APP}/target/flatpak/installation', { recursive: true, },);\n`
            + `mkdirSync('${APP}/target/flatpak/state/downloads', { recursive: true, },);\n`,
        },);
        const run = await runStepOf({ fixture, step: 'build', },);
        expect(run.status,).toBe(0,);
        const given = await readFile(
          join(fixture.checkout, 'built-with.json',),
          'utf8',
        );
        expect(JSON.parse(given,),).toEqual([
          '--notices',
          `notices/music-player-${VERSION}-desktop-third-party-licenses.txt`,
          '--keep-build-dirs',
        ],);
      },
    },),
    it({
      name: 'package puts the single file under dist and names it as the step output',
      fn: async function packages() {
        await using fixture = await flatpakFixture();
        await put({ fixture, path: `${APP}/dist/flatpak/${ID}.flatpak`, text: 'bundle', },);
        const run = await runStepOf({ fixture, step: 'package', },);
        expect(run.status,).toBe(0,);
        expect(run.githubOutput,).toBe(`asset=dist/${ID}.flatpak\n`,);
        expect(await readFile(join(fixture.checkout, 'dist', `${ID}.flatpak`,), 'utf8',),).toBe('bundle',);
      },
    },),

    //endregion Building and packaging

    //region Tests inside the runtime

    describe({
      name: 'test',
      children: [
        it({
          name: 'compiles on the SDK and runs on the runtime, from the kept build folder',
          fn: async function compilesThenRuns() {
            const { run, fixture, } = await testCase({},);
            await using disposable = fixture;
            expect(run.status,).toBe(0,);
            expect(run.stdout,).toContain('installed cargo-nextest 9.9.9 for x86_64-unknown-linux-gnu');
            const calls = await callsOf({ fixture: disposable, program: 'flatpak', },);
            expect(calls[0]?.args.slice(2,),).toEqual([
              `${ID}.Tests`,
              'org.freedesktop.Sdk',
              'org.freedesktop.Platform',
              '26.08',
            ],);
            const builds = calls.slice(1,);
            const compile = builds.find(function isArchive(call: Call,): boolean {
              return call.args.includes('archive',);
            },);
            const tests = builds.find(function isRun(call: Call,): boolean {
              return call.args.includes('run',);
            },);
            expect(compile?.args.includes('--runtime',),).toBe(false,);
            expect(tests?.args.includes('--runtime',),).toBe(true,);
            expect(tests?.args.includes('--no-fail-fast',),).toBe(true,);
            // The bus daemon the notification tests start is tried on the runtime before the compile.
            const tried = builds.at(0,);
            expect(tried?.args.slice(-2,),).toEqual(['dbus-daemon', '--version',],);
            expect(tried?.args.includes('--runtime',),).toBe(true,);
            // The kept folder is in the sandbox under one name, and nothing else of the runner's files but its programs.
            expect(tests?.args.filter(function grants(arg: string,): boolean {
              return arg.startsWith('--filesystem=',);
            },),).toEqual(['--filesystem=host-os:ro',],);
            const keptHere = join(
              disposable.checkout,
              APP,
              'target/flatpak/state/build/music-player',
            );
            expect(tests?.args.includes(`--bind-mount=/run/build/music-player=${keptHere}`,),).toBe(true,);
            expect(tests?.args.includes('--env=LIBCLANG_PATH=/usr/lib/sdk/llvm22/lib',),).toBe(true,);
            expect(tests?.userDir,).toBe(join(disposable.checkout, APP, 'target/flatpak/installation',),);
            const kept = `${APP}/target/flatpak/state/build/music-player`;
            // nextest refuses to unpack into a folder that is not there.
            expect(tests?.args.includes('--extract-to=/run/build/music-player/tests-extracted',),).toBe(true,);
            expect(await exists({ fixture: disposable, path: `${kept}/tests-extracted`, },),).toBe(true,);
            expect(await exists({ fixture: disposable, path: `${kept}/test-tools/cargo-nextest`, },),).toBe(true,);
            expect(await exists({ fixture: disposable, path: `${kept}/test-tools/node`, },),).toBe(true,);
            const starter = await readFile(
              join(disposable.checkout, kept, 'test-tools/dbus-daemon',),
              'utf8',
            );
            expect(starter,).toContain('/run/host/usr/bin/dbus-daemon "$@"',);
            expect(await exists({ fixture: disposable, path: `${kept}/${THEME_FIXTURE}`, },),).toBe(true,);
            expect(await exists({ fixture: disposable, path: `${kept}/${APP}/target/release`, },),).toBe(false,);
          },
        },),
        it({
          name: 'ends with nextest\'s status when a test fails',
          fn: async function failingTest() {
            const { run, fixture, } = await testCase({ env: { FAKE_TEST_STATUS: '100', }, },);
            await using disposable = fixture;
            expect(run.status,).toBe(100,);
          },
        },),
        it({
          name: 'starts no sandbox when the nextest archive is not the recorded one',
          fn: async function wrongArchive() {
            const { run, fixture, } = await testCase({ recordedDigest: '0'.repeat(64,), },);
            await using disposable = fixture;
            expect(run.status,).toBe(1,);
            expect(await callsOf({ fixture: disposable, program: 'flatpak', },),).toEqual([],);
          },
        },),
      ],
    },),

    //endregion Tests inside the runtime

    //region Starting the built bundle

    describe({
      name: 'start-bundle',
      children: [
        it({
          name: 'installs the single file into an installation and a home of its own, and keeps a picture',
          fn: async function starts() {
            const { run, fixture, } = await startCase();
            await using disposable = fixture;
            expect(run.stderr,).toBe('',);
            expect(run.status,).toBe(0,);
            const [install,] = await callsOf({ fixture: disposable, program: 'flatpak', },);
            expect(install?.args,).toEqual([
              'install',
              '--user',
              '--noninteractive',
              join(disposable.checkout, APP, 'dist/flatpak', `${ID}.flatpak`,),
            ],);
            const throwaway = join(disposable.runnerTemp, 'flatpak-start',);
            expect(install?.userDir,).toBe(join(throwaway, 'installation',),);
            expect(install?.home,).toBe(join(throwaway, 'home',),);
            const musicFolder = join(throwaway, 'home', 'Music',);
            const keptFolder = join(disposable.runnerTemp, 'flatpak-start-out',);
            const music = await readdir(musicFolder,);
            const kept = await readdir(keptFolder,);
            expect(music,).toEqual(['one.flac', 'two.mp3',],);
            expect(kept,).toContain('wayland-screenshot-test.png',);
          },
        },),
        ...([
          ['the program prints another version', { FAKE_VERSION: '0.1.20', }, 'from --version inside the Flatpak',],
          ['the notices it prints differ', { FAKE_LICENSES: `${NOTICES}extra\n`, }, 'does not print the notices',],
          ['the window never shows its list', { FAKE_PLAYER_LOG: 'INFO started\n', FAKE_PLAYER_ENDS: 'true', }, 'never showed its list',],
          ['the program panics after its list', { FAKE_PLAYER_LOG: `${PLAYER_LOG}thread main panicked at x\n`, }, 'it panicked or ended',],
          ['the program ends after its list', { FAKE_PLAYER_ENDS: 'true', }, 'it panicked or ended',],
          ['the list is not the folder\'s', { FAKE_PLAYER_LOG: PLAYER_LOG.replace('names=2', 'names=0',), }, 'did not list the 2 tracks',],
        ] as const).map(function refused([name, env, message,]) {
          return it({
            name: `fails when ${name}`,
            fn: async function fails() {
              const { run, fixture, } = await startCase(env,);
              await using disposable = fixture;
              expect(run.status,).toBe(1,);
              expect(run.stderr,).toContain(message,);
            },
          },);
        },),
      ],
    },),

    //endregion Starting the built bundle

    //region Offline Cargo sources

    it({
      name: 'vendors checksummed crates.io archives and leaves path decoders in the commit archive',
      fn: async function offlineSources() {
        const cargoSourcesFromLock = await loadCargoSources();
        const checksum = 'a'.repeat(64,);
        const lock = [
          '[[package]]',
          'name = "monochromatic-audio-decode-aac"',
          'version = "1.0.0"',
          '[[package]]',
          'name = "monochromatic-audio-decode-mp3"',
          'version = "1.0.0"',
          '[[package]]',
          'name = "opus1"',
          'version = "1.0.0"',
          'source = "registry+https://github.com/rust-lang/crates.io-index"',
          `checksum = "${checksum}"`,
        ].join('\n',);
        const dest = 'cargo/vendor/opus1-1.0.0';
        expect(cargoSourcesFromLock({ lockText: lock, work: '/unused', },),).toEqual([
          {
            type: 'archive',
            'archive-type': 'tar-gzip',
            url: 'https://static.crates.io/crates/opus1/opus1-1.0.0.crate',
            sha256: checksum,
            dest,
          },
          {
            type: 'inline',
            contents: JSON.stringify({ package: checksum, files: {}, },),
            dest,
            'dest-filename': '.cargo-checksum.json',
          },
          {
            type: 'inline',
            contents: [
              '[source.crates-io]',
              'replace-with = "vendored-sources"',
              '[source.vendored-sources]',
              'directory = "/run/build/music-player/cargo/vendor"',
              '',
            ].join('\n',),
            dest: 'cargo',
            'dest-filename': 'config.toml',
          },
        ],);
      },
    },),
    it({
      name: 'vendors the locked Slint, glutin and accesskit Git revisions with Cargo-resolved manifests',
      fn: async function gitSources() {
        await using fixture = await createStepFixture();
        const work = join(
          fixture.checkout,
          'package/music-player/desktop-app/target/flatpak',
        );
        await mkdir(work, { recursive: true, },);
        const slintRevision = 'a'.repeat(40,);
        const glutinRevision = 'b'.repeat(40,);
        const accesskitRevision = 'c'.repeat(40,);
        const lockText = [
          '[[package]]',
          'name = "slint"',
          'version = "1.20.0"',
          `source = "git+https://github.com/Aquaticat/slint?rev=${slintRevision}#${slintRevision}"`,
          '[[package]]',
          'name = "glutin"',
          'version = "0.32.3"',
          `source = "git+https://github.com/slint-ui/glutin?rev=${glutinRevision}#${glutinRevision}"`,
          '[[package]]',
          'name = "accesskit"',
          'version = "0.25.2"',
          `source = "git+https://github.com/Aquaticat/accesskit?branch=winit-0.31#${accesskitRevision}"`,
          '',
        ].join('\n',);
        await fixture.writeProgram({
          name: 'cargo',
          source: `
const fs = require('node:fs');
const path = require('node:path');
const args = process.argv.slice(2);
if (args[0] === 'vendor') {
  const manifestPath = args[args.indexOf('--manifest-path') + 1];
  const vendor = args[args.indexOf('--versioned-dirs') + 1];
  const manifest = fs.readFileSync(manifestPath, 'utf8');
  fs.writeFileSync(path.join(process.env.RECORD, 'cargo-manifest.txt'), manifest);
  if (!manifest.includes('[workspace]')) {
    console.error("error: current package believes it's in a workspace when it's not");
    process.exit(101);
  }
  for (const [name, version] of [['slint', '1.20.0'], ['glutin', '0.32.3'], ['accesskit', '0.25.2']]) {
    const crate = path.join(vendor, name + '-' + version);
    fs.mkdirSync(crate, { recursive: true });
    fs.writeFileSync(path.join(crate, 'Cargo.toml'), '[package]\\nname = "' + name + '"\\nversion = "' + version + '"\\n');
  }
}
else if (args[0] === 'metadata') {
  console.log(JSON.stringify({ packages: [
    {
      name: 'slint',
      version: '1.20.0',
      source: 'git+https://github.com/Aquaticat/slint?rev=${slintRevision}#${slintRevision}',
      manifest_path: '/fake-cargo/checkouts/slint-abc/${slintRevision.slice(0, 7,)}/api/rs/slint/Cargo.toml',
    },
    {
      name: 'glutin',
      version: '0.32.3',
      source: 'git+https://github.com/slint-ui/glutin?rev=${glutinRevision}#${glutinRevision}',
      manifest_path: '/fake-cargo/checkouts/glutin-abc/${glutinRevision.slice(0, 7,)}/glutin/Cargo.toml',
    },
    {
      name: 'accesskit',
      version: '0.25.2',
      source: 'git+https://github.com/Aquaticat/accesskit?branch=winit-0.31#${accesskitRevision}',
      manifest_path: '/fake-cargo/checkouts/accesskit-abc/${accesskitRevision.slice(0, 7,)}/accesskit/Cargo.toml',
    },
  ] }));
}
`,
        },);
        const run = await fixture.run({
          command: [
            process.execPath,
            '--input-type=module-typescript',
            '-e',
            `const { pathToFileURL } = await import('node:url');
const { cargoSourcesFromLock } = await import(pathToFileURL(process.env.BUILD_SCRIPT).href);
console.log(JSON.stringify(cargoSourcesFromLock({ lockText: process.env.LOCK_TEXT, work: process.env.WORK })));`,
          ],
          env: {
            BUILD_SCRIPT: join(
              REPOSITORY,
              'package/music-player/desktop-app/bin/build-flatpak-from-the-commit.ts',
            ),
            LOCK_TEXT: lockText,
            WORK: work,
            RECORD: fixture.records,
          },
        },);
        expect(run.status,).toBe(0,);
        expect(await readFile(
          join(fixture.records, 'cargo-manifest.txt',),
          'utf8',
        ),).toContain('[workspace]',);
        const sources = JSON.parse(run.stdout,) as readonly {
          readonly type?: string;
          readonly url?: string;
          readonly commit?: string;
          readonly contents?: string;
          readonly dest?: string;
          readonly 'dest-filename'?: string;
          readonly commands?: readonly string[];
        }[];
        expect(sources,).toContainEqual({
          type: 'git',
          url: 'https://github.com/Aquaticat/slint',
          commit: slintRevision,
          dest: 'cargo/git-sources/0',
        },);
        expect(sources,).toContainEqual({
          type: 'git',
          url: 'https://github.com/slint-ui/glutin',
          commit: glutinRevision,
          dest: 'cargo/git-sources/1',
        },);
        expect(sources,).toContainEqual({
          type: 'git',
          url: 'https://github.com/Aquaticat/accesskit',
          commit: accesskitRevision,
          dest: 'cargo/git-sources/2',
        },);
        const shellCommands = sources.flatMap(function commandsOf(source,) {
          return source.type === 'shell' ? source.commands ?? [] : [];
        },);
        expect(shellCommands,).toContain(
          'cp --recursive --dereference "cargo/git-sources/0/api/rs/slint" "cargo/vendor/slint-1.20.0"',
        );
        expect(shellCommands,).toContain(
          'cp --recursive --dereference "cargo/git-sources/1/glutin" "cargo/vendor/glutin-0.32.3"',
        );
        expect(shellCommands,).toContain(
          'cp --recursive --dereference "cargo/git-sources/2/accesskit" "cargo/vendor/accesskit-0.25.2"',
        );
        const manifests = sources
          .filter(function inlineManifest(source,) {
            return (source.type === 'inline') && (source['dest-filename'] === 'Cargo.toml');
          },)
          .map(function contentsOf(source,) {
            return source.contents ?? '';
          },);
        expect(manifests.some(function slintManifest(text,) {
          return text.includes('name = "slint"');
        },),).toBe(true,);
        expect(manifests.some(function glutinManifest(text,) {
          return text.includes('name = "glutin"');
        },),).toBe(true,);
        const config = sources.find(function configSource(source,) {
          return (source.type === 'inline') && (source.dest === 'cargo')
            && ((source.contents ?? '').includes('vendored-sources'));
        },)?.contents ?? '';
        expect(config,).toContain(`[source."git+https://github.com/Aquaticat/slint?rev=${slintRevision}"]`);
        expect(config,).toContain(`[source."git+https://github.com/slint-ui/glutin?rev=${glutinRevision}"]`);
        expect(config,).toContain(`[source."git+https://github.com/Aquaticat/accesskit?branch=winit-0.31"]`);
        expect(config,).toContain('branch = "winit-0.31"');
      },
    },),
    it({
      name: 'rejects a Git source outside the Slint, glutin and accesskit forks and names the allowed repositories',
      fn: async function unsupportedGitDependency() {
        const cargoSourcesFromLock = await loadCargoSources();
        const revision = 'a'.repeat(40,);
        const source = `git+https://github.com/Aquaticat/Symphonia?rev=${revision}#${revision}`;
        const lock = `[[package]]\nname = "decoder"\nversion = "1.0.0"\nsource = "${source}"\n`;
        expect(function unsupported() {
          cargoSourcesFromLock({ lockText: lock, work: '/unused', },);
        },).toThrow(`Cargo.lock takes decoder 1.0.0 from ${source}; only crates.io crates with a checksum and the Slint, glutin and accesskit Git repositories (https://github.com/Aquaticat/slint, https://github.com/slint-ui/glutin, https://github.com/Aquaticat/accesskit) can be vendored`,);
      },
    },),
    it({
      name: 'identifies a crates.io release with no checksum before downloading it',
      fn: async function missingChecksum() {
        const cargoSourcesFromLock = await loadCargoSources();
        const lock = '[[package]]\nname = "opus1"\nversion = "1.0.0"\nsource = "registry+https://github.com/rust-lang/crates.io-index"\n';
        expect(function incomplete() {
          cargoSourcesFromLock({ lockText: lock, work: '/unused', },);
        },).toThrow('Cargo.lock has no crates.io checksum for opus1 1.0.0.',);
      },
    },),

    //endregion Offline Cargo sources

    it({
      name: 'writes the MetaInfo release version with a tilde for an alpha, and the whole version for the release tag',
      fn: async function metaInfoAlpha() {
        const module = await import(new URL('../../../music-player/desktop-app/bin/release-version-fields.ts', import.meta.url,).href,) as {
          readonly metainfoReleaseVersion?: (version: string,) => string;
        };
        const { metainfoReleaseVersion, } = module;
        if (metainfoReleaseVersion === undefined)
          throw new Error('metainfoReleaseVersion is not exported',);
        expect(metainfoReleaseVersion('0.2.1-alpha.1',),).toBe('0.2.1~alpha.1',);
        expect(metainfoReleaseVersion('0.2.1',),).toBe('0.2.1',);
        const buildScript = await readFile(new URL('../../../music-player/desktop-app/bin/build-flatpak-from-the-commit.ts', import.meta.url,), 'utf8',);
        expect(buildScript,).toContain('metainfoReleaseVersion(version,',);
      },
    },),
    it({
      name: 'refuses a step it does not know, naming the ones it does',
      fn: async function unknownStep() {
        await using fixture = await createStepFixture();
        const run = await runStepOf({ fixture, step: 'publish', },);
        expect(run.status,).toBe(1,);
        expect(run.stderr,).toContain('Unknown step "publish". This program runs one of: build, test, start-bundle, package.',);
      },
    },),
  ],
},);
