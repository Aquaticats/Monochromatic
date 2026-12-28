/**
 The archive half of the Git install of the Rust tests prepare-runner: the archive's address and signing key, asking its
 index again with growing pauses, downloading the packages into the cache folder with a checksum manifest, and installing
 them without asking a server.

 Imports only `node:` modules and sibling files that do, because the prepare-runner step runs with the runner's Node.

 @module
 */

import {
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  packageArchiveFilesOf,
  prepareEmptyGitPackagesCache,
  writeGitPackagesChecksums,
} from './ci-push-checks-rust-tests-git-packages-cache.ts';
import {
  failWith,
  type ProgramResult,
  runProgram,
  runProgramOrEnd,
  StepExitError,
} from './github-actions-step-support.ts';
import { loadDownloadRetry, } from './load-download-retry.ts';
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
 Total pause bound of asking the archive's index again, in milliseconds.

 The archive answered 503 for the seconds of APT's three quick tries in run 52330877565 (2026-12-28), and how long the
 outage lasted is unknown. The Rust tests job has a 90-minute time limit and its longest measured leg took about 31
 minutes, so two minutes of pauses with doubling from two seconds leaves well over half the limit for the leg's tests
 while covering an outage far longer than the observed seconds.
 */
export const GIT_APT_UPDATE_RETRY_BOUND_MILLISECONDS = 120_000;

/**
 First pause before asking the archive's index again, in milliseconds. Doubling from two seconds gives pauses of 2, 4,
 8, 16 and 32 seconds inside the two-minute bound.
 */
export const GIT_APT_UPDATE_RETRY_FIRST_WAIT_MILLISECONDS = 2_000;

/**
 Factor every retry pause of the archive's index grows by.
 */
export const GIT_APT_UPDATE_RETRY_GROWTH_FACTOR = 2;

/**
 Milliseconds in one second, for the bound written as seconds in the error message.
 */
const MILLISECONDS_PER_SECOND = 1_000;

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

//region Options

/**
 How long the retry pauses last and how large their total may grow.

 @example
 ```ts
 const retry = { firstWaitMilliseconds: 10, maximumTotalWaitMilliseconds: 100 };
 ```
 */
export type GitUpdateRetryOptions = {
  /**
   Milliseconds the first pause lasts.
   */
  readonly firstWaitMilliseconds: number;
  /**
   Longest total of all pauses together, in milliseconds.
   */
  readonly maximumTotalWaitMilliseconds: number;
  /**
   Factor each pause grows by, {@link GIT_APT_UPDATE_RETRY_GROWTH_FACTOR} by default.
   */
  readonly growthFactor?: number;
};

//endregion Options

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

//region The index retry and package install

/**
 One failed `apt-get update` run, carrying what APT printed.
 */
class AptUpdateFailureError extends Error {
  /**
   What APT left behind.
   */
  readonly result: ProgramResult;

  /**
   Creates the failure.

   @param result - What the `apt-get update` run left
   */
  constructor(result: ProgramResult,) {
    super(`apt-get update ended with status ${String(result.status,)}`,);
    this.name = 'AptUpdateFailureError';
    this.result = result;
  }
}

/**
 What APT printed on one failed `apt-get update`, on one line for the step's error annotation.

 @param result - What the run left

 @returns The combined standard output and error, trimmed and joined with ` | `

 @example
 ```ts
 const answer = aptAnswerOf(result);
 ```
 */
export function aptAnswerOf(result: ProgramResult,): string {
  /**
   Both streams joined, split into lines.
   */
  const lines = [
    result.stdout,
    result.stderr,
  ]
    .join('\n',)
    .split('\n',);
  return lines
    .map(function trimmed(line: string,): string {
      return line.trim();
    },)
    .filter(function nonEmpty(line: string,): boolean {
      return line !== '';
    },)
    .join(' | ',);
}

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

/**
 Asks the archive's package index again with growing pauses, and ends red naming the server and its answer when every
 attempt inside the pause bound fails.

 @param work - Folder to run APT in

 @param repositoryUrl - Archive address for the message

 @param retry - Pause schedule

 @throws {@link StepExitError} When the index still could not be fetched after the retry bound

 @example
 ```ts
 await updateArchiveIndex({ work, repositoryUrl, retry });
 ```
 */
async function updateArchiveIndex({
  work,
  repositoryUrl,
  retry,
}: {
  readonly work: string;
  readonly repositoryUrl: string;
  readonly retry: GitUpdateRetryOptions;
},): Promise<void> {
  /**
   The retry helper from the shared download policy.
   */
  const { retryWithGrowingWaits, } = await loadDownloadRetry();
  /**
   How many `apt-get update` attempts were started.
   */
  const progress = { attempts: 0, };
  try {
    await retryWithGrowingWaits({
      operation: async function ask(attempt: number,) {
        progress.attempts = attempt + 1;
        /**
         What this `apt-get update` run left.
         */
        const result = await runProgram({
          file: 'sudo',
          args: [
            'apt-get',
            '--option',
            `Dir::Etc::sourcelist=${GIT_APT_SOURCE_PATH}`,
            '--option',
            'Dir::Etc::sourceparts=-',
            '--option',
            'APT::Get::List-Cleanup=0',
            '--option',
            'Acquire::Retries=3',
            '--error-on=any',
            'update',
          ],
          captureStdout: true,
          captureStderr: true,
          echoCaptured: true,
          cwd: work,
        },);
        if (result.status !== 0) throw new AptUpdateFailureError(result,);
      },
      firstWaitMilliseconds: retry.firstWaitMilliseconds,
      maximumTotalWaitMilliseconds: retry.maximumTotalWaitMilliseconds,
      growthFactor: retry.growthFactor ?? GIT_APT_UPDATE_RETRY_GROWTH_FACTOR,
    },);
  }
  catch (error) {
    if (!(error instanceof AptUpdateFailureError)) throw error;
    /**
     The pause bound as seconds for the message.
     */
    const seconds = String(retry.maximumTotalWaitMilliseconds / MILLISECONDS_PER_SECOND,);
    /**
     What the last failed attempt left.
     */
    const failed = error.result;
    /**
     What APT printed on the last failed attempt.
     */
    const answer = aptAnswerOf(failed,);
    /**
     The exit status of the last failed attempt.
     */
    const status = String(failed.status,);
    failWith({
      message: `::error::The package index at ${repositoryUrl} could not be fetched after ${String(progress.attempts,)} apt-get update attempts within ${seconds} seconds of retry pauses; apt-get ended with status ${status} and said: ${answer}. This was a failed index fetch, not proof that the server has no newer Git.`,
      status: 1,
    },);
  }
}

//endregion The index retry and package install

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
  readonly retry: GitUpdateRetryOptions;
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
  await updateArchiveIndex({
    work,
    repositoryUrl,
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
  await Promise.all([
    rm(
      join(cacheFolder, 'partial',),
      { recursive: true, force: true, },
    ),
    rm(
      join(cacheFolder, 'lock',),
      { force: true, },
    ),
  ],);
  if (installed.status !== 0) throw new StepExitError(installed.status,);
  return true;
}

//endregion Installing from the archive
