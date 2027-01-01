/**
 Installs Mozilla's current Firefox package with APT for a Rust test leg whose crates need Firefox, when the runner has no
 `firefox` on `PATH`.

 Ubuntu 26.04's own `firefox` package (`1:1snap1-0ubuntu8`, `https://packages.ubuntu.com/resolute/firefox`) says it
 "Installs Firefox snap and provides some system integration" and depends on `snapd`, which a Namespace container without
 systemd cannot run. Mozilla publishes a signed APT repository instead. Its support page
 `https://support.mozilla.org/en-US/kb/manually-install-firefox-linux` (read 2026-12-26), under "Install Firefox DEB
 package for Debian-based and Ubuntu-based distributions (recommended)", gives the steps quoted beside the constants
 below: "Import the Mozilla APT repository signing key: wget -q https://packages.mozilla.org/apt/repo-signing-key.gpg -O-
 | sudo tee /etc/apt/keyrings/packages.mozilla.org.asc > /dev/null", "The fingerprint should be
 35BAA0B33E9EB396F59CA838C0BA5CE6DC6315A3.", and the source entry "Types: deb / URIs: https://packages.mozilla.org/apt /
 Suites: mozilla / Components: main / Signed-By: /etc/apt/keyrings/packages.mozilla.org.asc". The key's fingerprint is
 compared before the repository source is written or APT is asked to update.

 Imports only `node:` modules and sibling files that do, because the prepare-runner step runs with the runner's Node.

 @module
 */

import {
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  aptGetUpdateArgumentsForUbuntuPackageLists,
} from './apt-get-update-arguments-for-ubuntu-package-lists.ts';
import {
  APT_SOURCE_UPDATE_RETRY,
  type AptSourceUpdateRetryOptions,
  updatePackageListsOfOneSource,
} from './apt-get-update-of-one-package-source-with-growing-pauses.ts';
import {
  failWith,
  isExecutable,
  requiredEnvironment,
  runProgramOrEnd,
  say,
  StepExitError,
} from './github-actions-step-support.ts';
import {
  fingerprintsOfKeyFile,
} from './music-player-release-public-flatpak-signing-keys.ts';
import { download, } from './repo-tools-setup-release-archive.ts';

//region Constants quoted from Mozilla's support page

/**
 Address of Mozilla's APT repository, quoted from its support page's source entry: "URIs: https://packages.mozilla.org/apt".
 */
export const FIREFOX_APT_REPOSITORY_URL = 'https://packages.mozilla.org/apt';

/**
 Address of Mozilla's APT repository signing key, quoted from its support page's import step:
 `wget -q https://packages.mozilla.org/apt/repo-signing-key.gpg -O- | sudo tee
 /etc/apt/keyrings/packages.mozilla.org.asc > /dev/null`.
 */
export const FIREFOX_SIGNING_KEY_URL = 'https://packages.mozilla.org/apt/repo-signing-key.gpg';

/**
 Fingerprint of Mozilla's APT repository signing key, quoted from its support page: "The fingerprint should be
 35BAA0B33E9EB396F59CA838C0BA5CE6DC6315A3."
 */
export const FIREFOX_SIGNING_KEY_FINGERPRINT = '35BAA0B33E9EB396F59CA838C0BA5CE6DC6315A3';

/**
 Folder that holds APT's repository keyrings.
 */
const APT_KEYRINGS_FOLDER = '/etc/apt/keyrings';

/**
 Where Mozilla's signing key is installed, as its support page's Signed-By entry names it.
 */
const FIREFOX_SIGNING_KEY_PATH = '/etc/apt/keyrings/packages.mozilla.org.asc';

/**
 Where Mozilla's repository source is written, in the deb822 format its support page gives for Ubuntu Resolute and newer.
 */
export const FIREFOX_APT_SOURCE_PATH = '/etc/apt/sources.list.d/mozilla.sources';

/**
 Where APT preferences are written: the support page pins packages from packages.mozilla.org at 1000 and Ubuntu's own
 firefox at -1.
 */
const FIREFOX_APT_PREFERENCES_PATH = '/etc/apt/preferences.d/mozilla';

//endregion Constants quoted from Mozilla's support page

//region Its written files

/**
 Mozilla's repository source, in the deb822 format its support page gives for "Debian Trixie/Ubuntu Resolute and Newer".
 */
const FIREFOX_APT_SOURCE_TEXT = [
  'Types: deb',
  `URIs: ${FIREFOX_APT_REPOSITORY_URL}`,
  'Suites: mozilla',
  'Components: main',
  `Signed-By: ${FIREFOX_SIGNING_KEY_PATH}`,
  '',
].join('\n',);

/**
 APT preferences that prefer Mozilla's packages and keep Ubuntu's snap transitional firefox package from being chosen. The
 support page writes both blocks into this file, so both stanzas live here together.
 */
const FIREFOX_APT_PREFERENCES_TEXT = [
  'Package: *',
  'Pin: origin packages.mozilla.org',
  'Pin-Priority: 1000',
  '',
  'Package: firefox',
  'Pin: release o=Ubuntu',
  'Pin-Priority: -1',
  '',
].join('\n',);

//endregion Its written files

//region Checking the runner and the key

/**
 Whether one program name is an executable in a folder of `PATH`.

 @param name - Program name to look for

 @returns Whether `PATH` holds an executable of that name

 @example
 ```ts
 const present = await programOnPath('firefox',);
 ```
 */
async function programOnPath(name: string,): Promise<boolean> {
  /**
   This process's raw `PATH`, empty when unset.
   */
  const pathText = process.env
    .PATH
    ?? '';
  /**
   The folders `PATH` lists, in search order.
   */
  const folders = pathText
    .split(':',)
    .filter(function nonEmpty(folder: string,): boolean {
      return folder !== '';
    },);
  /**
   Which of those folders hold an executable of that name.
   */
  const found = await Promise.all(folders.map(function check(folder: string,): Promise<boolean> {
    return isExecutable(join(
      folder,
      name,
    ),);
  },),);
  return found.includes(true,);
}

/**
 Downloads Mozilla's signing key, checks its fingerprint and installs Mozilla's repository and Firefox.

 @param keyFile - Where the downloaded key is written, inside the step's temporary folder

 @param work - Empty temporary folder for the download and the written files

 @param updateRetry - Pause schedule of asking Mozilla's package list again

 @throws {@link StepExitError} With status 1 when the key cannot be downloaded or does not match Mozilla's documented
   fingerprint, or with the failing program's own status

 @example
 ```ts
 await downloadAndInstall({ keyFile, work, updateRetry },);
 ```
 */
async function downloadAndInstall({
  keyFile,
  work,
  updateRetry,
}: {
  readonly keyFile: string;
  readonly work: string;
  readonly updateRetry: AptSourceUpdateRetryOptions;
},): Promise<void> {
  try {
    await download({
      url: FIREFOX_SIGNING_KEY_URL,
      output: keyFile,
    },);
  }
  catch (error) {
    if (!(error instanceof StepExitError)) throw error;
    failWith({
      message: `::error::The Firefox repository signing key could not be downloaded from ${FIREFOX_SIGNING_KEY_URL}. Check that the runner can reach packages.mozilla.org, then re-run the job; Mozilla's installation page is https://support.mozilla.org/en-US/kb/manually-install-firefox-linux.`,
      status: 1,
    },);
  }
  /**
   What gpg read from the downloaded key.
   */
  const read = await fingerprintsOfKeyFile({
    keyFile,
    cwd: work,
  },);
  /**
   Whether gpg read the key and named Mozilla's documented fingerprint.
   */
  const matches = (read.error === '')
    && read.fingerprints
      .includes(FIREFOX_SIGNING_KEY_FINGERPRINT,);
  if (!matches) {
    /**
     The primary key fingerprints gpg reported.
     */
    const { fingerprints, } = read;
    /**
     What the downloaded key holds, in words.
     */
    const found = read.error !== ''
      ? `could not be read by gpg (${read.error})`
      : fingerprints.length === 0
        ? 'names no primary key fingerprint'
        : `has fingerprint ${fingerprints.join(', ',)}`;
    failWith({
      message: `::error::The Firefox repository signing key downloaded from ${FIREFOX_SIGNING_KEY_URL} ${found}, not Mozilla's documented ${FIREFOX_SIGNING_KEY_FINGERPRINT}. Do not trust the repository or install Firefox from it; check https://support.mozilla.org/en-US/kb/manually-install-firefox-linux for Mozilla's current key and fingerprint, then update FIREFOX_SIGNING_KEY_FINGERPRINT in package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-install-firefox.ts if Mozilla replaced the key.`,
      status: 1,
    },);
  }
  /**
   Mozilla's repository source file to install.
   */
  const sourceFile = join(
    work,
    'mozilla.sources',
  );
  /**
   APT's preferences file to install.
   */
  const preferencesFile = join(
    work,
    'mozilla.preferences',
  );
  await Promise.all([
    writeFile(
      sourceFile,
      FIREFOX_APT_SOURCE_TEXT,
      'utf8',
    ),
    writeFile(
      preferencesFile,
      FIREFOX_APT_PREFERENCES_TEXT,
      'utf8',
    ),
  ],);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'install',
      '--directory',
      '--mode=0755',
      APT_KEYRINGS_FOLDER,
    ],
    cwd: work,
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'install',
      '--mode=0644',
      keyFile,
      FIREFOX_SIGNING_KEY_PATH,
    ],
    cwd: work,
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'install',
      '--mode=0644',
      sourceFile,
      FIREFOX_APT_SOURCE_PATH,
    ],
    cwd: work,
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'install',
      '--mode=0644',
      preferencesFile,
      FIREFOX_APT_PREFERENCES_PATH,
    ],
    cwd: work,
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      ...aptGetUpdateArgumentsForUbuntuPackageLists(),
    ],
    cwd: work,
  },);
  await updatePackageListsOfOneSource({
    work,
    sourceFile: FIREFOX_APT_SOURCE_PATH,
    repositoryUrl: FIREFOX_APT_REPOSITORY_URL,
    whatItDoesNotProve: 'that Mozilla no longer publishes Firefox there',
    retry: updateRetry,
  },);
  // --allow-downgrades lets APT replace Ubuntu's 1:1snap1 firefox stub when one is installed, as Mozilla's support page
  // notes for Ubuntu.
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      'install',
      '--yes',
      '--no-install-recommends',
      '--allow-downgrades',
      'firefox',
    ],
    cwd: work,
  },);
  say('Installed Mozilla\'s Firefox package from packages.mozilla.org',);
}

//endregion Checking the runner and the key

/**
 Installs Mozilla's current Firefox package when `firefox` is absent from `PATH`.

 @param updateRetry - Pause schedule of asking Mozilla's package list again

 @throws {@link StepExitError} With status 1 or the failing program's own status when the download, fingerprint check,
   install or APT commands fail

 @example
 ```ts
 await installFirefoxIfNeeded({ updateRetry },);
 ```
 */
async function installFirefoxIfNeeded({
  updateRetry,
}: {
  readonly updateRetry: AptSourceUpdateRetryOptions;
},): Promise<void> {
  if (await programOnPath('firefox',)) {
    say('Firefox is already on PATH, so Mozilla\'s package is not installed',);
    return;
  }
  /**
   Empty folder for the downloaded key and the written files.
   */
  const work = await mkdtemp(join(
    requiredEnvironment('RUNNER_TEMP',),
    'firefox-',
  ),);
  await downloadAndInstall({
    keyFile: join(
      work,
      'packages.mozilla.org.asc',
    ),
    work,
    updateRetry,
  },);
}

/**
 Installs Firefox for the crates of a leg that need it, and stops no other crate when that does not work.

 One crate of a leg tests with Firefox, and its test fails by itself when there is none. Ending the step instead left
 every crate of the leg untested in run 52993568056, because Mozilla's server was taking a release in.

 @param updateRetry - Pause schedule of asking Mozilla's package list again

 @throws What went wrong when it is no step ending, since that is a fault of this program

 @example
 ```ts
 await installFirefoxWithoutStoppingOtherCrates();
 ```
 */
export async function installFirefoxWithoutStoppingOtherCrates({
  updateRetry = APT_SOURCE_UPDATE_RETRY,
}: {
  readonly updateRetry?: AptSourceUpdateRetryOptions;
} = {},): Promise<void> {
  try {
    await installFirefoxIfNeeded({ updateRetry, },);
  }
  catch (error) {
    if (!(error instanceof StepExitError)) throw error;
    say(`::warning::Firefox was not installed (status ${String(error.status,)}; the lines before this one say why). The crates of this leg are tested all the same, and the test that needs Firefox fails by itself.`,);
  }
}
