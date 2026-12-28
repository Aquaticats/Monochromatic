/**
 Installs the current Git with its documentation for a Rust test leg whose crates compare themselves with Git, when the
 runner's own Git is older than the crate asks for or came without the page of its hooks.

 The images of the machines carry different releases of Git: on 2026-12-28 GitHub's `ubuntu-26.04` image had 2.56.1 and
 Namespace's had 2.55.0, with no manual pages, and 14 tests of `package/git-policy/cli` failed there for no other reason
 (run 52217462267). Git's own page `https://git-scm.com/install/linux` (read 2026-12-28) says: "For Ubuntu, this PPA
 provides the latest stable upstream Git version", `add-apt-repository ppa:git-core/ppa`. The archive half in
 `ci-push-checks-rust-tests-install-git-archive.ts` writes that repository's source itself, so that APT asks this one
 list and no other vendor's, compares the signing key's fingerprint with the one Launchpad names for the archive before
 APT trusts it, asks a failed index again with growing pauses, and keeps downloaded packages with a SHA-256 manifest.

 A restored cache is installed only when every package matches its recorded checksum. An image without manual pages also
 tells dpkg to leave documentation out, so the page of the hooks, which a test of the Git wrapper reads, is asked for by
 path.

 Imports only `node:` modules and sibling files that do, because the prepare-runner step runs with the runner's Node.

 @module
 */

import { mkdtemp, } from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import {
  aptAnswerOf,
  GIT_APT_REPOSITORY_URL,
  GIT_APT_UPDATE_RETRY_BOUND_MILLISECONDS,
  GIT_APT_UPDATE_RETRY_FIRST_WAIT_MILLISECONDS,
  GIT_APT_UPDATE_RETRY_GROWTH_FACTOR,
  type GitUpdateRetryOptions,
  installCachedPackages,
  installFromArchive,
} from './ci-push-checks-rust-tests-install-git-archive.ts';
import {
  GIT_PACKAGES_CACHE_FOLDER_VARIABLE,
  ubuntuReleaseCodenameOf,
  verifiedGitPackagesOf,
} from './ci-push-checks-rust-tests-git-packages-cache.ts';
import { isOlderGit, } from './git-releases-compared.ts';
import {
  failWith,
  pathFacts,
  requiredEnvironment,
  runProgram,
  say,
  StepExitError,
} from './github-actions-step-support.ts';

//region Constants

export {
  GIT_APT_REPOSITORY_URL,
  GIT_APT_UPDATE_RETRY_BOUND_MILLISECONDS,
  GIT_APT_UPDATE_RETRY_FIRST_WAIT_MILLISECONDS,
  GIT_APT_UPDATE_RETRY_GROWTH_FACTOR,
  GIT_SIGNING_KEY_FINGERPRINT,
  GIT_SIGNING_KEY_URL,
} from './ci-push-checks-rust-tests-install-git-archive.ts';

/**
 The files that hold the page of Git's hooks, any of which will do: the source of the page in either of the two folders
 distributions use, or the manual page.
 */
export const GIT_HOOKS_PAGES: readonly string[] = [
  '/usr/share/doc/git/githooks.adoc',
  '/usr/share/doc/git-doc/githooks.adoc',
  '/usr/share/man/man5/githooks.5.gz',
];

//endregion Constants

//region Results and helpers

/**
 What installing Git did.

 @example
 ```ts
 const result = await installGitIfNeeded({ wanted: '2.56.0' });
 ```
 */
export type GitInstallResult = {
  /**
   Whether this step installed packages.
   */
  readonly installed: boolean;
  /**
   Whether the packages came from the restored cache folder.
   */
  readonly fromCache: boolean;
  /**
   Whether the step downloaded packages into the cache folder, which the job then saves.
   */
  readonly cacheFilled: boolean;
};

/**
 The text a program prints, or an empty text when it fails or cannot be started.

 @param file - The program

 @param args - Its arguments

 @returns Its standard output without the line break at its end

 @example
 ```ts
 await answerOf({ file: 'git', args: ['--version'] }); // 'git version 2.56.1'
 ```
 */
async function answerOf({
  file,
  args,
}: {
  readonly file: string;
  readonly args: readonly string[];
},): Promise<string> {
  /**
   What the program answered.
   */
  const answer = await runProgram({
    file,
    args,
    captureStdout: true,
    captureStderr: true,
    cwd: process.cwd(),
  },);
  return answer.status === 0 ? answer.stdout
    .trim() : '';
}

/**
 A verified cache's packages installed, or nothing when no usable cache exists.

 @param cacheFolder - Absolute cache folder, when the job restored one

 @param cache - What the cache check found

 @param suite - Ubuntu release codename

 @param work - Empty temporary folder for the key and source

 @param repositoryUrl - Archive address

 @param retry - Pause schedule of the index retries

 @returns Whether the verified cache or the archive supplied the packages, and whether the archive filled the cache

 @example
 ```ts
 await installPackages({ cacheFolder, cache, suite, work, repositoryUrl, retry });
 ```
 */
async function installPackages({
  cacheFolder,
  cache,
  suite,
  work,
  repositoryUrl,
  retry,
}: {
  readonly cacheFolder?: string;
  readonly cache: {
    readonly kind: 'absent' | 'invalid' | 'valid';
    readonly files: readonly string[];
  };
  readonly suite: string;
  readonly work: string;
  readonly repositoryUrl: string;
  readonly retry: GitUpdateRetryOptions;
},): Promise<{
  readonly fromCache: boolean;
  readonly cacheFilled: boolean;
}> {
  if ((cacheFolder !== undefined) && (cache.kind === 'valid')) {
    /**
     What installing the verified cached packages left.
     */
    const cached = await installCachedPackages({
      cacheFolder,
      fileNames: cache.files,
      cwd: work,
    },);
    if (cached.status === 0) return {
      fromCache: true,
      cacheFilled: false,
    };
    /**
     What APT said when the verified set did not install.
     */
    const cachedWords = aptAnswerOf(cached,);
    /**
     The one line naming why the kept set was not used.
     */
    const why = `The verified cache at ${cacheFolder} did not install because the runner image changed the packages it depends on, so the packages come from ${repositoryUrl} instead: apt-get ended with status ${String(cached.status,)} and said: ${cachedWords}`;
    say(why,);
    try {
      /**
       Whether the archive filled the cache folder with the renewed set.
       */
      const cacheFilled = await installFromArchive({
        suite,
        work,
        repositoryUrl,
        retry,
        cacheFolder,
      },);
      return {
        fromCache: false,
        cacheFilled,
      };
    }
    catch (error) {
      if (!(error instanceof StepExitError)) throw error;
      failWith({
        message: `::error::Git's packages could not be installed from the verified cache at ${cacheFolder} (apt-get ended with status ${String(cached.status,)} and said: ${cachedWords}), nor given by the server at ${repositoryUrl} (that side ended with status ${String(error.status,)}).`,
        status: error.status,
      },);
    }
  }
  /**
   Whether the archive filled the cache folder.
   */
  const cacheFilled = await installFromArchive({
    suite,
    work,
    repositoryUrl,
    retry,
    ...(cacheFolder === undefined ? {} : { cacheFolder, }),
  },);
  return {
    fromCache: false,
    cacheFilled,
  };
}

//endregion Results and helpers

//region Installing

/**
 Installs the current Git and its documentation when the runner's Git is older than `wanted`, or when no page of its
 hooks is on the machine.

 @param wanted - The oldest release that will do

 @param hooksPages - The files any of which holds the page of the hooks

 @param repositoryUrl - The archive to ask

 @param cacheFolder - Folder the job restored and saves the packages in

 @param updateRetry - Pause schedule of asking the archive's index again

 @returns What installing Git did

 @throws {@link StepExitError} When the key is not the archive's, a program fails, the index fails, or Git is still older afterwards

 @example
 ```ts
 await installGitIfNeeded({ wanted: '2.56.0' });
 ```
 */
export async function installGitIfNeeded({
  wanted,
  hooksPages = GIT_HOOKS_PAGES,
  repositoryUrl = GIT_APT_REPOSITORY_URL,
  cacheFolder: cacheFolderOption,
  updateRetry = {
    firstWaitMilliseconds: GIT_APT_UPDATE_RETRY_FIRST_WAIT_MILLISECONDS,
    maximumTotalWaitMilliseconds: GIT_APT_UPDATE_RETRY_BOUND_MILLISECONDS,
  },
}: {
  readonly wanted: string;
  readonly hooksPages?: readonly string[];
  readonly repositoryUrl?: string;
  readonly cacheFolder?: string;
  readonly updateRetry?: GitUpdateRetryOptions;
},): Promise<GitInstallResult> {
  /**
   What the runner's Git says it is.
   */
  const before = await answerOf({
    file: 'git',
    args: ['--version',],
  },);
  /**
   Whether each page is on the machine.
   */
  const pages = await Promise.all(hooksPages.map(async function stands(page: string,): Promise<boolean> {
    return (await pathFacts(page,)).isFile;
  },),);
  if ((!isOlderGit({
    release: before,
    than: wanted,
  },)) && pages.includes(true,)) {
    say(`The runner has ${before} and the page of its hooks, which is what the crates of this leg need`,);
    return {
      installed: false,
      fromCache: false,
      cacheFilled: false,
    };
  }
  /**
   Ubuntu's name for its release, which names the archive's suite too.
   */
  const suite = await ubuntuReleaseCodenameOf({ cwd: process.cwd(), },);
  /**
   The cache folder name the options or environment give, when any.
   */
  const rawCacheFolder = cacheFolderOption ?? process.env[GIT_PACKAGES_CACHE_FOLDER_VARIABLE];
  /**
   Whether a cache folder was named.
   */
  const hasCacheFolder = (rawCacheFolder !== undefined) && (rawCacheFolder !== '');
  /**
   The cache folder this job restored, absolute, or nothing when the job keeps none.
   */
  const cacheFolder = hasCacheFolder ? resolve(
    process.cwd(),
    rawCacheFolder,
  ) : undefined;
  /**
   The verified cache, when one is present.
   */
  const cache = cacheFolder === undefined
    ? {
      kind: 'absent' as const,
      reason: '',
      files: [],
    }
    : await verifiedGitPackagesOf({ folder: cacheFolder, },);
  /**
   Why a present cache is not used, empty when none is present or it is usable.
   */
  const cacheNote = cache.kind === 'absent' ? '' : `; the cache at ${String(cacheFolder,)} is not usable: ${cache.reason}`;
  /**
   Where Git comes from, for the log.
   */
  const source = cache.kind === 'valid'
    ? `the cache at ${String(cacheFolder,)}`
    : `${repositoryUrl}${cacheNote}`;
  say(`The runner has [${before}] and ${pages.includes(true,) ? 'the' : 'no'} page of its hooks; the crates of this leg need Git ${wanted} with it, so Git comes from ${source}`,);
  /**
   Empty folder for the key and the source.
   */
  const work = await mkdtemp(join(
    requiredEnvironment('RUNNER_TEMP',),
    'git-',
  ),);
  /**
   What installing the packages did.
   */
  const {
    fromCache,
    cacheFilled,
  } = await installPackages({
    ...(cacheFolder === undefined ? {} : { cacheFolder, }),
    cache,
    suite,
    work,
    repositoryUrl,
    retry: updateRetry,
  },);
  /**
   What Git says it is now.
   */
  const after = await answerOf({
    file: 'git',
    args: ['--version',],
  },);
  if (isOlderGit({
    release: after,
    than: wanted,
  },)) {
    failWith({
      message: fromCache
        ? `::error::Git is [${after}] after installing the verified cache at ${String(cacheFolder,)}, and the crates of this leg need ${wanted}.`
        : `::error::Git is [${after}] after the install from ${repositoryUrl}, and the crates of this leg need ${wanted}. The server answered its package index for Ubuntu ${suite} but has no newer Git package for this runner.`,
      status: 1,
    },);
  }
  say(`Installed ${after} and its documentation`,);
  return {
    installed: true,
    fromCache,
    cacheFilled,
  };
}

//endregion Installing
