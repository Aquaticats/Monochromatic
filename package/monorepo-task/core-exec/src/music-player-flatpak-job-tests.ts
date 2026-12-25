/**
 The "Run the package's tests inside the Flatpak runtime" step of the Flatpak job: the desktop app's Rust tests, compiled
 in the freedesktop SDK from the very sources the Flatpak was just built from (its crates vendored, and patched where the
 manifest patches one) and run on the runtime the installed app runs on, `org.freedesktop.Platform`.

 The runtime lacks two programs tests start. `node` is copied beside nextest and runs on the runtime's libraries;
 `dbus-daemon` is the runner's own, on the runner's libraries. The code under test runs on the runtime's alone.

 Needs the build step to have run with `--keep-build-dirs`, which keeps those sources.

 @module
 */

import {
  chmod,
  copyFile,
  mkdir,
  realpath,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  dirname,
  join,
  resolve,
} from 'node:path';

import {
  requiredEnvironment,
  runProgramOrEnd,
  say,
} from './github-actions-step-support.ts';
import {
  APP_FOLDER,
  BUILD_INSTALLATION,
  manifestValue,
  readManifest,
  WORK_FOLDER,
} from './music-player-flatpak-job-manifest.ts';
import { downloadNextestArchive, } from './music-player-nextest-download.ts';
import { FLATPAK_APPLICATION_ID, } from './music-player-release-platforms.ts';

/**
 The one file a test reads that lies outside every crate the build compiles, so the kept sources do not hold it: the
 theme roles the Android app's tests hold, which `src/theme_roles_fixture_tests.rs` compares with the desktop's.
 */
const THEME_FIXTURE = 'package/music-player/android-app/app/src/test/resources/theme-roles-vector.txt';

/**
 Mode of a program its owner writes and everyone runs.
 */
const PROGRAM_MODE = 0o755;

/**
 Where a sandbox granted `host-os` sees the runner's `/usr`.
 */
const RUNNER_USR = '/run/host/usr';

/**
 The `dbus-daemon` the notification tests find on `PATH`: the runner's own, started with the runner's loader and
 libraries. Neither the SDK nor the runtime has one (run 51715586215), and it is only the bus those tests talk to, not
 the code they test.
 */
const DBUS_DAEMON_STARTER = [
  '#!/bin/sh',
  `exec ${RUNNER_USR}/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2 --library-path ${RUNNER_USR}/lib/x86_64-linux-gnu ${RUNNER_USR}/bin/dbus-daemon "$@"`,
  '',
].join('\n',);

/**
 What one test run in the sandbox is started with: the options every `flatpak build` call of this step shares, and the
 folders inside the sandbox.
 */
type Sandbox = {
  /**
   Options of `flatpak build`, ahead of the directory.
   */
  readonly options: readonly string[];
  /**
   The `flatpak build-init` directory.
   */
  readonly directory: string;
  /**
   Where the kept build folder is mounted inside the sandbox.
   */
  readonly moduleFolder: string;
  /**
   Environment of the `flatpak` program itself.
   */
  readonly env: Readonly<Record<string, string>>;
};

/**
 The kept build folder of the player's module, and the sandbox directory that mounts it.

 @returns the sandbox, with its `flatpak build-init` already run

 @throws {@link StepExitError} With the failing command's status

 @example
 ```ts
 const sandbox = await prepareSandbox();
 ```
 */
async function prepareSandbox(): Promise<Sandbox> {
  /**
   The manifest, which states the runtime, the toolchain folders and the build's environment.
   */
  const manifest = await readManifest();
  /**
   Where flatpak-builder mounted the module while it built: the folder that holds Cargo's home.
   */
  const moduleFolder = dirname(manifestValue({
    text: manifest,
    key: 'CARGO_HOME',
  },),);
  /**
   The kept folder on the runner, which flatpak-builder names after the module, behind a link to its newest.
   */
  const kept = await realpath(join(
    WORK_FOLDER,
    'state',
    'build',
    basename(moduleFolder,),
  ),);
  /**
   Where the test tools are put, seen from inside the sandbox.
   */
  const tools = join(
    moduleFolder,
    'test-tools',
  );
  await mkdir(
    join(
      kept,
      'test-tools',
    ),
    { recursive: true, },
  );
  // nextest unpacks the tests here, on the runner's disk, and refuses a folder that is not there (run 51708780154).
  await mkdir(
    join(
      kept,
      'tests-extracted',
    ),
    { recursive: true, },
  );
  await downloadNextestArchive({
    version: requiredEnvironment('NEXTEST_VERSION',),
    archive: `cargo-nextest-${requiredEnvironment('NEXTEST_VERSION',)}-x86_64-unknown-linux-gnu.tar.gz`,
    sha256: requiredEnvironment('NEXTEST_SHA256',),
    destination: join(
      kept,
      'test-tools',
    ),
    checksumProgram: 'sha256sum',
    checksumArguments: [
      '--check',
      '--strict',
    ],
  },);
  // Tests of the license notices run `node`, which the runtime does not carry: the job's own Node goes in beside nextest.
  await copyFile(
    process.execPath,
    join(
      kept,
      'test-tools',
      'node',
    ),
  );
  await chmod(
    join(
      kept,
      'test-tools',
      'node',
    ),
    PROGRAM_MODE,
  );
  await writeFile(
    join(
      kept,
      'test-tools',
      'dbus-daemon',
    ),
    DBUS_DAEMON_STARTER,
    'utf8',
  );
  await chmod(
    join(
      kept,
      'test-tools',
      'dbus-daemon',
    ),
    PROGRAM_MODE,
  );
  await mkdir(
    join(
      kept,
      dirname(THEME_FIXTURE,),
    ),
    { recursive: true, },
  );
  await copyFile(
    THEME_FIXTURE,
    join(
      kept,
      THEME_FIXTURE,
    ),
  );
  // The release build's target folder is some gigabytes the runner's disk does not need twice; the bundle is exported.
  await rm(
    join(
      kept,
      APP_FOLDER,
      'target',
      'release',
    ),
    {
      recursive: true,
      force: true,
    },
  );
  /**
   The directory `flatpak build` runs in: an empty application that names the SDK and the runtime of the manifest.
   */
  const directory = resolve(
    WORK_FOLDER,
    'test-sandbox',
  );
  /**
   The installation the build step put the SDK and the runtime into, chosen as the build script chooses it.
   */
  const env = { FLATPAK_USER_DIR: process.env
    .FLATPAK_USER_DIR
    ?? resolve(BUILD_INSTALLATION,), };
  await rm(
    directory,
    {
      recursive: true,
      force: true,
    },
  );
  await runProgramOrEnd({
    file: 'flatpak',
    args: [
      'build-init',
      directory,
      `${FLATPAK_APPLICATION_ID}.Tests`,
      manifestValue({
        text: manifest,
        key: 'sdk',
      },),
      manifestValue({
        text: manifest,
        key: 'runtime',
      },),
      manifestValue({
        text: manifest,
        key: 'runtime-version',
      },),
    ],
    cwd: process.cwd(),
    env,
  },);
  /**
   What the sandbox's programs see, the manifest's own build environment and what the tests of this package need.
   */
  const variables = [
    `PATH=${tools}:${manifestValue({
      text: manifest,
      key: 'append-path',
    },)}:/usr/bin`,
    `CARGO_HOME=${manifestValue({
      text: manifest,
      key: 'CARGO_HOME',
    },)}`,
    'CARGO_NET_OFFLINE=true',
    `LIBCLANG_PATH=${manifestValue({
      text: manifest,
      key: 'LIBCLANG_PATH',
    },)}`,
    `SLINT_ENABLE_EXPERIMENTAL_FEATURES=${manifestValue({
      text: manifest,
      key: 'SLINT_ENABLE_EXPERIMENTAL_FEATURES',
    },)}`,
    // The UI tests find elements through the debug information Slint emits only when asked, as on the other desktops.
    'SLINT_EMIT_DEBUG_INFO=1',
    'CARGO_INCREMENTAL=0',
    'CARGO_PROFILE_DEV_DEBUG=0',
    'CARGO_TERM_COLOR=always',
  ];
  return {
    directory,
    moduleFolder,
    env,
    options: [
      '--die-with-parent',
      // Nothing of the runner's files but the kept build folder, and that under one name alone: with its own path
      // granted as well, the player found a moved music folder under the other name (run 51711786408).
      '--nofilesystem=host:reset',
      `--bind-mount=${moduleFolder}=${kept}`,
      // For `dbus-daemon` alone: see its starter.
      '--filesystem=host-os:ro',
      `--build-dir=${moduleFolder}/${APP_FOLDER}`,
      ...variables.map(function asOption(variable: string,): string {
        return `--env=${variable}`;
      },),
    ],
  };
}

/**
 Runs one command in the sandbox, on the SDK or on the runtime.

 @param sandbox - The prepared sandbox

 @param onRuntime - Whether the sandbox's system is the runtime the installed app gets rather than the SDK

 @param command - The command and its arguments

 @throws {@link StepExitError} With the command's status

 @example
 ```ts
 await inSandbox({ sandbox, onRuntime: true, command: ['cat', '/.flatpak-info',], },);
 ```
 */
async function inSandbox(
  {
    sandbox,
    onRuntime,
    command,
  }: {
    readonly sandbox: Sandbox;
    readonly onRuntime: boolean;
    readonly command: readonly string[];
  },
): Promise<void> {
  await runProgramOrEnd({
    file: 'flatpak',
    args: [
      'build',
      ...(onRuntime ? ['--runtime',] : []),
      ...sandbox.options,
      sandbox.directory,
      ...command,
    ],
    cwd: process.cwd(),
    env: sandbox.env,
  },);
}

/**
 Compiles the tests in the SDK and runs them on the runtime.

 @throws {@link StepExitError} With the failing command's status, which is nextest's when a test fails

 @example
 ```ts
 await testInsideRuntime();
 ```
 */
export async function testInsideRuntime(): Promise<void> {
  /**
   The sandbox the compile and the run share.
   */
  const sandbox = await prepareSandbox();
  /**
   The archive of the compiled tests, which carries them from the SDK to the runtime.
   */
  const archive = `${sandbox.moduleFolder}/tests.tar.zst`;
  /**
   nextest inside the sandbox, started by its own name so that running an archive asks for no Cargo.
   */
  const nextest = [
    'cargo-nextest',
    'nextest',
  ];
  // Before the long compile: a bus daemon that will not start on the runtime ends the step here.
  await inSandbox({
    sandbox,
    onRuntime: true,
    command: [
      'dbus-daemon',
      '--version',
    ],
  },);
  await inSandbox({
    sandbox,
    onRuntime: false,
    command: [
      ...nextest,
      'archive',
      '--locked',
      `--archive-file=${archive}`,
    ],
  },);
  say('The tests run on this system:',);
  await inSandbox({
    sandbox,
    onRuntime: true,
    command: [
      'cat',
      '/.flatpak-info',
    ],
  },);
  await inSandbox({
    sandbox,
    onRuntime: true,
    command: [
      ...nextest,
      'run',
      `--archive-file=${archive}`,
      `--extract-to=${sandbox.moduleFolder}/tests-extracted`,
      '--no-fail-fast',
    ],
  },);
}
