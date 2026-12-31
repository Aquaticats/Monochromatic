/**
 The archive half of the Git install of the Rust tests prepare-runner: the archive's address and signing key, asking its
 index, downloading the packages into the cache folder with a checksum manifest, and installing
 them without asking a server.

 Imports only `node:` modules and sibling files that do, because the prepare-runner step runs with the runner's Node.

 @module
 */

import {
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  type AptSourceUpdateRetryOptions,
  updatePackageListsOfOneSource,
} from './apt-get-update-of-one-package-source-with-growing-pauses.ts';
import {
  packageArchiveFilesOf,
  prepareEmptyGitPackagesCache,
  removeAptCacheWorkingFiles,
  writeGitPackagesChecksums,
} from './ci-push-checks-rust-tests-git-packages-cache.ts';
import {
  failWith,
  type ProgramResult,
  runProgram,
  runProgramOrEnd,
  StepExitError,
} from './github-actions-step-support.ts';
import { fingerprintsOfKeyFile, } from './music-player-release-public-flatpak-signing-keys.ts';
import { download, } from './repo-tools-setup-release-archive.ts';

//region Constants

/**
 Fingerprint of the key that signs the archive `~git-core/ppa`, as `https://launchpad.net/~git-core/+archive/ubuntu/ppa`
 names it.
 */
export const GIT_SIGNING_KEY_FINGERPRINT = 'F911AB184317630C59970973E363C90F8F1B6217';

/**
 Where Ubuntu's key server gives that key.
 */
export const GIT_SIGNING_KEY_URL: string
  = `https://keyserver.ubuntu.com/pks/lookup?op=get&search=0x${GIT_SIGNING_KEY_FINGERPRINT}`;

/**
 Address of the archive.
 */
export const GIT_APT_REPOSITORY_URL = 'https://ppa.launchpadcontent.net/git-core/ppa/ubuntu';

/**
 Folder that holds APT's repository keyrings.
 */
const APT_KEYRINGS_FOLDER = '/etc/apt/keyrings';

/**
 Where the key is installed.
 */
const GIT_SIGNING_KEY_PATH = '/etc/apt/keyrings/git-core-ppa.asc';

/**
 Where the archive's source is written.
 */
const GIT_APT_SOURCE_PATH = '/etc/apt/sources.list.d/git-core-ppa.sources';

//endregion Constants

//region The key and source

/**
 Downloads the archive's key into a folder and ends the step unless it is the archive's.

 @param work - An empty temporary folder

 @returns Where the key lies

 @throws {@link StepExitError} When the key cannot be downloaded or is another one

 @example
 ```ts
 const keyFile = await checkedKeyIn('/tmp/work');
 ```
 */
async function checkedKeyIn(work: string,): Promise<string> {
  /**
   Where the key is written.
   */
  const keyFile = join(
    work,
    'git-core-ppa.asc',
  );
  await download({
    url: GIT_SIGNING_KEY_URL,
    output: keyFile,
  },);
  /**
   What gpg reads from it.
   */
  const read = await fingerprintsOfKeyFile({
    keyFile,
    cwd: work,
  },);
  if ((read.error !== '') || (!read.fingerprints
    .includes(GIT_SIGNING_KEY_FINGERPRINT,))) {
    failWith({
      message: `::error::The key downloaded from ${GIT_SIGNING_KEY_URL} is not the one that signs Git's Ubuntu packages: gpg read [${read.fingerprints
        .join(', ',)}] ${read.error}, and ${GIT_SIGNING_KEY_FINGERPRINT} was expected. Nothing was installed. https://launchpad.net/~git-core/+archive/ubuntu/ppa names the current key; if it changed, GIT_SIGNING_KEY_FINGERPRINT in package/monorepo-task/core-exec/src/ci-push-checks-rust-tests-install-git.ts has to change with it.`,
      status: 1,
    },);
  }
  return keyFile;
}

/**
 Installs one file with the rights every program may read it with.

 @param from - The file

 @param to - Its place

 @example
 ```ts
 await installFile({ from: '/tmp/work/key.asc', to: '/etc/apt/keyrings/key.asc' });
 ```
 */
async function installFile({
  from,
  to,
}: {
  readonly from: string;
  readonly to: string;
},): Promise<void> {
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'install',
      '-D',
      '--mode=0644',
      from,
      to,
    ],
    cwd: process.cwd(),
  },);
}

//endregion The key and source

//region The package install

/**
 Installs the cached packages after their checksums were verified, without asking any server.

 @param cacheFolder - Absolute folder holding the `.deb` files

 @param fileNames - The verified `.deb` file names

 @param cwd - Folder to run APT in

 @returns What APT left, so the caller can fall back to the archive when the set no longer installs

 @example
 ```ts
 const result = await installCachedPackages({ cacheFolder, fileNames, cwd });
 ```
 */
export async function installCachedPackages({
  cacheFolder,
  fileNames,
  cwd,
}: {
  readonly cacheFolder: string;
  readonly fileNames: readonly string[];
  readonly cwd: string;
},): Promise<ProgramResult> {
  return await runProgram({
    file: 'sudo',
    args: [
      'apt-get',
      '--option',
      `Dir::Cache::archives=${cacheFolder}`,
      '--option',
      'Dpkg::Options::=--path-include=/usr/share/doc/git-doc/*',
      '--no-download',
      'install',
      '--yes',
      '--no-install-recommends',
      ...fileNames.map(function pathOf(name: string,): string {
        return join(
          cacheFolder,
          name,
        );
      },),
    ],
    cwd,
    captureStdout: true,
    captureStderr: true,
    echoCaptured: true,
  },);
}

//endregion The package install

//region Installing from the archive

/**
 Downloads Git's packages from the archive, records the cache folder's checksum manifest, and installs them.

 @param suite - Ubuntu release codename

 @param work - Empty temporary folder for the key and source

 @param repositoryUrl - Archive address

 @param cacheFolder - Absolute cache folder, when the job keeps one

 @param retry - Pause schedule of the index retries

 @returns Whether packages were downloaded into the cache folder

 @throws {@link StepExitError} When the key, index, download, or install fails

 @example
 ```ts
 await installFromArchive({ suite, work, repositoryUrl, retry });
 ```
 */
export async function installFromArchive({
  suite,
  work,
  repositoryUrl,
  cacheFolder,
  retry,
}: {
  readonly suite: string;
  readonly work: string;
  readonly repositoryUrl: string;
  readonly cacheFolder?: string;
  readonly retry: AptSourceUpdateRetryOptions;
},): Promise<boolean> {
  /**
   The key, once it is known to be the archive's.
   */
  const keyFile = await checkedKeyIn(work,);
  /**
   The archive's source file.
   */
  const sourceFile = join(
    work,
    'git-core-ppa.sources',
  );
  await writeFile(
    sourceFile,
    [
      'Types: deb',
      `URIs: ${repositoryUrl}`,
      `Suites: ${suite}`,
      'Components: main',
      `Signed-By: ${GIT_SIGNING_KEY_PATH}`,
      '',
    ].join('\n',),
    'utf8',
  );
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
  await installFile({
    from: keyFile,
    to: GIT_SIGNING_KEY_PATH,
  },);
  await installFile({
    from: sourceFile,
    to: GIT_APT_SOURCE_PATH,
  },);
  await updatePackageListsOfOneSource({
    work,
    sourceFile: GIT_APT_SOURCE_PATH,
    repositoryUrl,
    whatItDoesNotProve: 'that the server has no newer Git',
    retry,
  },);
  if (cacheFolder === undefined) {
    await runProgramOrEnd({
      file: 'sudo',
      args: [
        'apt-get',
        '--option',
        'Dpkg::Options::=--path-include=/usr/share/doc/git-doc/*',
        '--option',
        'Acquire::Retries=3',
        'install',
        '--yes',
        '--no-install-recommends',
        'git',
        'git-doc',
      ],
      cwd: work,
    },);
    return false;
  }
  await prepareEmptyGitPackagesCache({ folder: cacheFolder, },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'apt-get',
      '--option',
      `Dir::Cache::archives=${cacheFolder}`,
      '--option',
      'Acquire::Retries=3',
      'install',
      '--yes',
      '--no-install-recommends',
      '--download-only',
      'git',
      'git-doc',
    ],
    cwd: work,
  },);
  /**
   The `.deb` files APT downloaded into the cache folder.
   */
  const fileNames = await packageArchiveFilesOf({ folder: cacheFolder, },);
  await writeGitPackagesChecksums({
    folder: cacheFolder,
    fileNames,
  },);
  /**
   What installing the downloaded packages left.
   */
  const installed = await installCachedPackages({
    cacheFolder,
    fileNames,
    cwd: work,
  },);
  // APT creates `partial` and `lock` as root with modes the job's cache tar cannot read, which fails the save step.
  await removeAptCacheWorkingFiles({ folder: cacheFolder, },);
  if (installed.status !== 0) throw new StepExitError(installed.status,);
  return true;
}

//endregion Installing from the archive
