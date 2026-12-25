#!/usr/bin/env node

/**
 Installs Orca 51 on a GitHub runner, for the tests of `package/nested-wayland-session/cli`. The Rust tests check runs it
 as the `task:` need of that crate, through the `ci.install-orca` target of this package.

 The compositor's `orca` control commands speak Orca 51's D-Bus interface, `org.gnome.Orca1.Service`, and its real-Orca
 tests expect Orca 51's utterances, in which a control's name and role are one. Ubuntu 26.04 ships Orca 50, which
 publishes `org.gnome.Orca.Service` (`src/orca/dbus_service.py` of tag 50.3) and speaks the two apart
 (`_speak_list` in `src/orca/speech.py` of tag 50.3, against `src/orca/speech_presenter.py` of tag 51.2). So the released
 source of Orca 51 is built with meson, as its `README.md` says, against the runner's own libraries, and installed under
 `/usr/local`, whose `bin` comes before `/usr/bin` on `PATH` and which the sandbox Orca runs in can read. The archive is
 checked against the checksums file GNOME publishes beside it.

 A runner or a developer machine whose Orca is already 51 or newer gets nothing built. Outside GitHub Actions the program
 refuses to build, because the install writes system folders with `sudo`.

 Imports only `node:` modules and sibling files that do, because the job runs it with no dependencies of its own.

 @module
 */

import {
  mkdtemp,
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  failWith,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';
import {
  checkSha256,
  download,
} from './repo-tools-setup-release-archive.ts';

//region Constants

/**
 The oldest Orca the compositor's control commands and tests work with.
 */
const ORCA_MAJOR = 51;

/**
 The release that is built: the version the package is developed and tested with (`orca --version` on the developer
 machine). Move it when that machine's Orca moves.
 */
const ORCA_VERSION = '51.2';

/**
 Where GNOME publishes the releases of Orca 51.
 */
const ORCA_RELEASES = `https://download.gnome.org/sources/orca/${String(ORCA_MAJOR,)}`;

/**
 Folder the built Orca is installed under.
 */
const INSTALL_PREFIX = '/usr/local';

/**
 Words `orca --version` starts its line with, before the version.
 */
const VERSION_LINE_START = 'Orca version ';

//endregion Constants

//region Reading the installed Orca

/**
 The major version of the `orca` on `PATH`, or 0 when there is none that says one.

 @returns the major version

 @example
 ```ts
 const major = await installedOrcaMajor();
 ```
 */
async function installedOrcaMajor(): Promise<number> {
  /**
   What `orca --version` left; a missing program is a status, not an error here.
   */
  const answer = await runProgram({
    file: 'orca',
    args: ['--version',],
    cwd: process.cwd(),
    captureStdout: true,
    discardStderr: true,
    reportStartFailure: false,
  },);
  /**
   The line that names the version, when one does.
   */
  const line = answer.stdout
    .split('\n',)
    .find(function namesVersion(text: string,): boolean {
      return text.startsWith(VERSION_LINE_START,);
    },);
  if ((answer.status !== 0) || (line === undefined)) return 0;
  /**
   What stands before the version's first dot.
   */
  const [major,] = line.slice(VERSION_LINE_START.length,)
    .split('.',);
  /**
   The same as a number.
   */
  const value = Number(major,);
  return Number.isSafeInteger(value,) ? value : 0;
}

/**
 What a reading of the installed Orca says, in words.

 @param major - Major version read, or 0 when no orca said one

 @returns the clause a message puts after its colon or its "and"

 @example
 ```ts
 whatIsInstalled(50,); // 'the orca on PATH has major version 50'
 ```
 */
function whatIsInstalled(major: number,): string {
  if (major === 0)
    return 'no orca on PATH says its version';
  return `the orca on PATH has major version ${String(major,)}`;
}

//endregion Reading the installed Orca

//region Building and installing

/**
 Downloads, checks, builds and installs Orca, then proves the `orca` on `PATH` is the built one's version.

 @throws {@link StepExitError} With the status of the failing download, check, build or install

 @example
 ```ts
 await buildAndInstall();
 ```
 */
async function buildAndInstall(): Promise<void> {
  /**
   Empty folder everything is downloaded and built in.
   */
  const work = await mkdtemp(join(
    requiredEnvironment('RUNNER_TEMP',),
    'orca-',
  ),);
  /**
   Name of the release's archive.
   */
  const archive = `orca-${ORCA_VERSION}.tar.xz`;
  /**
   Name of the release's checksums file.
   */
  const sums = `orca-${ORCA_VERSION}.sha256sum`;
  await download({
    url: `${ORCA_RELEASES}/${archive}`,
    output: join(
      work,
      archive,
    ),
  },);
  await download({
    url: `${ORCA_RELEASES}/${sums}`,
    output: join(
      work,
      sums,
    ),
  },);
  /**
   The text of the checksums file.
   */
  const sumsText = await readFile(
    join(
      work,
      sums,
    ),
    'utf8',
  );
  // An empty list makes `sha256sum` fail, so a checksums file that does not name the archive stops the step.
  await checkSha256({
    lines: sumsText.split('\n',)
      .filter(function namesArchive(line: string,): boolean {
        return line.endsWith(`  ${archive}`,);
      },),
    cwd: work,
  },);
  await runProgramOrEnd({
    file: 'tar',
    args: [
      '--extract',
      '--xz',
      '--file',
      archive,
    ],
    cwd: work,
  },);
  /**
   Folder meson builds in.
   */
  const build = join(
    work,
    'build',
  );
  // MathCAT is math speech, built from Rust, which no test reads.
  await runProgramOrEnd({
    file: 'meson',
    args: [
      'setup',
      build,
      join(
        work,
        `orca-${ORCA_VERSION}`,
      ),
      `--prefix=${INSTALL_PREFIX}`,
      '-Dmathcat=false',
    ],
    cwd: work,
  },);
  await runProgramOrEnd({
    file: 'meson',
    args: [
      'compile',
      '-C',
      build,
    ],
    cwd: work,
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'meson',
      'install',
      '--no-rebuild',
      '-C',
      build,
    ],
    cwd: work,
  },);
  /**
   The version the `orca` on `PATH` reports after the install.
   */
  const installed = await installedOrcaMajor();
  if (installed < ORCA_MAJOR) {
    failWith({
      message: `::error::Orca ${ORCA_VERSION} was installed under ${INSTALL_PREFIX}, and still ${whatIsInstalled(installed,)}. Put ${INSTALL_PREFIX}/bin before every other folder that holds an orca.`,
      status: 1,
    },);
  }
}

/**
 Builds Orca unless the machine already has a new enough one.

 @throws {@link StepExitError} With status 1 outside GitHub Actions, or with the status of a failing step

 @example
 ```ts
 await installOrca();
 ```
 */
async function installOrca(): Promise<void> {
  /**
   What the machine has before anything is built.
   */
  const major = await installedOrcaMajor();
  if (major >= ORCA_MAJOR) {
    say(`Orca ${String(major,)} is on PATH, so nothing is built.`,);
    return;
  }
  /**
   What GitHub Actions says about itself.
   */
  const { GITHUB_ACTIONS: actions, } = process.env;
  if (actions !== 'true') {
    failWith({
      message: `::error::This installs Orca into ${INSTALL_PREFIX} with sudo, which it does on a GitHub runner only. On another machine install Orca ${String(ORCA_MAJOR,)} or newer with its package manager.`,
      status: 1,
    },);
  }
  say(`Building Orca ${ORCA_VERSION}: ${whatIsInstalled(major,)}.`,);
  await buildAndInstall();
}

//endregion Building and installing

await runStep(installOrca,);
