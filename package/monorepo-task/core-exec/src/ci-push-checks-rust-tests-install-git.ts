/**
 Installs the current Git with its documentation for a Rust test leg whose crates compare themselves with Git, when the
 runner's own Git is older than the crate asks for or came without the page of its hooks.

 The images of the machines carry different releases of Git: on 2026-12-28 GitHub's `ubuntu-26.04` image had 2.56.1 and
 Namespace's had 2.55.0, with no manual pages, and 14 tests of `package/git-policy/cli` failed there for no other reason
 (run 52217462267). Git's own page `https://git-scm.com/install/linux` (read 2026-12-28) says: "For Ubuntu, this PPA
 provides the latest stable upstream Git version", `add-apt-repository ppa:git-core/ppa`. This step writes that
 repository's source itself, so that APT asks this one list and no other vendor's, and compares the signing key's
 fingerprint with the one Launchpad names for the archive before APT trusts it.

 An image without manual pages also tells dpkg to leave documentation out, so the page of the hooks, which a test of the
 Git wrapper reads, is asked for by path.

 Imports only `node:` modules and sibling files that do, because the prepare-runner step runs with the runner's Node.

 @module
 */

import {
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { isOlderGit, } from './git-releases-compared.ts';
import {
  failWith,
  pathFacts,
  requiredEnvironment,
  runProgram,
  runProgramOrEnd,
  say,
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

//region Installing

/**
 The text a program prints, or an empty text when it fails or cannot be started.

 @param file - the program

 @param args - its arguments

 @returns its standard output without the line break at its end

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
 Downloads the archive's key into a folder and ends the step unless it is the archive's.

 @param work - an empty temporary folder

 @returns where the key lies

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

 @param from - the file

 @param to - its place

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

/**
 Installs the current Git and its documentation when the runner's Git is older than `wanted`, or when no page of its
 hooks is on the machine.

 @param wanted - the oldest release that will do

 @param hooksPages - the files any of which holds the page of the hooks

 @throws {@link StepExitError} When the key is not the archive's, a program fails, or Git is still older afterwards

 @example
 ```ts
 await installGitIfNeeded({ wanted: '2.56.0' });
 ```
 */
export async function installGitIfNeeded({
  wanted,
  hooksPages = GIT_HOOKS_PAGES,
}: {
  readonly wanted: string;
  readonly hooksPages?: readonly string[];
},): Promise<void> {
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
    return;
  }
  say(`The runner has [${before}] and ${pages.includes(true,) ? 'the' : 'no'} page of its hooks; the crates of this leg need Git ${wanted} with it, so Git comes from ${GIT_APT_REPOSITORY_URL}`,);
  /**
   Ubuntu's name for its release, which names the archive's suite too.
   */
  const suite = await answerOf({
    file: 'lsb_release',
    args: [
      '--codename',
      '--short',
    ],
  },);
  if (suite === '') failWith({
    message: '::error::lsb_release named no Ubuntu release, so the suite of Git\'s Ubuntu packages is not known. This step is for the Ubuntu images of the push checks.',
    status: 1,
  },);
  /**
   Empty folder for the key and the source.
   */
  const work = await mkdtemp(join(
    requiredEnvironment('RUNNER_TEMP',),
    'git-',
  ),);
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
      `URIs: ${GIT_APT_REPOSITORY_URL}`,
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
  await runProgramOrEnd({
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
      'update',
    ],
    cwd: work,
  },);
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
  },)) failWith({
    message: `::error::Git is [${after}] after the install from ${GIT_APT_REPOSITORY_URL}, and the crates of this leg need ${wanted}.`,
    status: 1,
  },);
  say(`Installed ${after} and its documentation`,);
}

//endregion Installing
