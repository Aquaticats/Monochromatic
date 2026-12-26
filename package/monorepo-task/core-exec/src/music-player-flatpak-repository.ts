#!/usr/bin/env node

/**
 The release step program that publishes the desktop player's Flatpak
 repository to its Cloudflare Worker and R2 bucket.

 It takes the finished single file (`FLATPAK_BUNDLE`),
 imports the new version into a local copy of the published OSTree repository,
 signs it with the workflow's GPG key,
 generates static deltas,
 keeps the latest two versions,
 and uploads changed files in the safe order from
 {@link flatpakRepositoryUploadOrder}:
 everything new first,
 `repo/summary.idx` last among repository files,
 and `repository-index.json` after all of it.
 A run interrupted mid-upload leaves the old summary in place, so the old
 version keeps working.
 A rerun of an already published version uploads nothing.

 When either workflow secret is absent,
 the step prints that the Flatpak repository update was left out and succeeds.

 Environment:
 - `MUSIC_PLAYER_FLATPAK_WRITE_TOKEN` mapped to `FLATPAK_WRITE_TOKEN` (secret)
 - `MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY` mapped to `FLATPAK_GPG_PRIVATE_KEY`
   (secret, armored private key without a passphrase)
 - `VERSION` (product version)
 - `FLATPAK_BUNDLE` (path to the finished `.flatpak` single file)
 - `FLATPAK_REPOSITORY_URL` (optional Worker origin; defaults to the deployed
   Worker)

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-flatpak-repository.ts
 ```
 */

import { existsSync, } from 'node:fs';
import { mkdir, mkdtemp, readFile, rm, writeFile, } from 'node:fs/promises';
import { tmpdir, } from 'node:os';
import { join, } from 'node:path';

import {
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';
import {
  changedRepositoryPaths,
  DESCRIPTION_TEMPLATE_DIRECTORY,
  FLATPAKREPO_FILE_NAME,
  FLATPAKREF_FILE_NAME,
  type LocalRepositoryFile,
  localRepositoryFiles,
  type RepositoryFileEntry,
  repositoryIndexText,
  renderedTemplate,
  sha256OfBytes,
} from './music-player-flatpak-repository-files.ts';
import {
  importReleaseKeys,
  prepareGnupgHome,
  stopGnupgAgent,
} from './music-player-flatpak-repository-gpg.ts';
import {
  downloadRepositoryFiles,
  fetchRepositoryIndex,
  uploadRepositoryFile,
} from './music-player-flatpak-repository-http.ts';
import {
  flatpakRepositoryUploadOrder,
  REPOSITORY_INDEX_PATH,
} from './music-player-flatpak-repository-order.ts';

/**
 Application id the single file and ref use.
 */
const APP_ID = 'dev.monochromatic.musicplayer';

/**
 Architecture of the published Flatpak.
 */
const ARCHITECTURE = 'x86_64';

/**
 Branch the Flatpak is published on.
 */
const BRANCH = 'stable';

/**
 Worker origin of the deployed Flatpak repository.
 */
const DEFAULT_REPOSITORY_URL = 'https://music-player-flatpak.aquaticat.workers.dev';

/**
 Repository title written into the summary.
 */
const REPOSITORY_TITLE = 'Music Player';

/**
 Repository comment written into the summary.
 */
const REPOSITORY_COMMENT = 'Desktop music player';

/**
 Repository description written into the summary.
 */
const REPOSITORY_DESCRIPTION = 'Updates for the desktop music player';

/**
 Project homepage written into the summary.
 */
const REPOSITORY_HOMEPAGE = 'https://aquati.cat';

/**
 Number of previous versions kept beside the latest one.

 The trial on the planning page measured that `--prune-depth=1` keeps both
 versions on a two-version repository while `--prune-depth=0` keeps only the
 latest; keeping one previous version lets a client that already has the
 previous version update through a small delta.
 */
const REPOSITORY_PRUNE_DEPTH = 1;

/**
 Prefix mkdtemp adds to its directory name.
 */
const TEMP_DIRECTORY_PREFIX = 'music-player-flatpak-repository-';

/**
 Remove trailing slashes from a base URL without a regular expression.

 @param url - base URL as given

 @returns URL with no trailing slash

 @example
 ```ts
 stripTrailingSlashes('https://example.workers.dev/'); // 'https://example.workers.dev'
 ```
 */
function stripTrailingSlashes(url: string,): string {
  /**
   URL with trailing slashes removed so far.
   */
  let trimmed = url;
  while (trimmed.endsWith('/',)) trimmed = trimmed.slice(0, -1,);
  return trimmed;
}

/**
 Read the commit id of the app's published ref in a local repository.

 @param repositoryDirectory - local repository directory

 @returns commit id text

 @throws {@link Error} When the ref file is missing or blank

 @example
 ```ts
 const commit = await readPublishedCommit('/tmp/work/repo');
 ```
 */
async function readPublishedCommit(repositoryDirectory: string,): Promise<string> {
  /**
   Path of the ref file OSTree writes for the app branch.
   */
  const refPath = join(
    repositoryDirectory,
    'refs/heads/app',
    APP_ID,
    ARCHITECTURE,
    BRANCH,
  );
  /**
   Ref file text.
   */
  const commit = (await readFile(
    refPath,
    'utf8',
  )).trim();
  if (commit === '') {
    throw new Error(`${refPath} is empty after importing the Flatpak single file, so the commit id cannot be read. Rebuild the single file and rerun the release step.`,);
  }
  return commit;
}

/**
 Publish the Flatpak repository, or say why it was left out.

 @returns nothing

 @example
 ```ts
 await publishFlatpakRepository();
 ```
 */
async function publishFlatpakRepository(): Promise<void> {
  /**
   Write secret from the workflow secret mapping.
   */
  const writeToken = (process.env.FLATPAK_WRITE_TOKEN ?? '').trim();
  /**
   Armored signing key from the workflow secret mapping.
   */
  const armoredKeys = (process.env.FLATPAK_GPG_PRIVATE_KEY ?? '').trim();
  if ((writeToken === '') || (armoredKeys === '')) {
    say('Flatpak repository update was left out: the workflow secrets MUSIC_PLAYER_FLATPAK_WRITE_TOKEN and MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY are not both set. The release itself is unaffected; the repository runbook creates the secrets when the repository is set up.',);
    return;
  }
  /**
   Product version being published.
   */
  const version = requiredEnvironment('VERSION',);
  /**
   Path of the finished Flatpak single file.
   */
  const bundlePath = requiredEnvironment('FLATPAK_BUNDLE',);
  /**
   Worker origin the repository is read from and written to.
   */
  const baseUrl = stripTrailingSlashes(
    process.env.FLATPAK_REPOSITORY_URL ?? DEFAULT_REPOSITORY_URL,
  );
  /**
   Directory temporary work is created under.
   */
  const tempParent = process.env.RUNNER_TEMP ?? tmpdir();
  await mkdir(
    tempParent,
    { recursive: true, },
  );
  /**
   This run's temporary work directory.
   */
  const workDirectory = await mkdtemp(join(tempParent, TEMP_DIRECTORY_PREFIX,),);
  /**
   Throwaway GnuPG home for this run.
   */
  const gnupgHome = join(workDirectory, 'gnupg',);
  /**
   Local copy of the published OSTree repository.
   */
  const repositoryDirectory = join(workDirectory, 'repo',);
  await mkdir(
    repositoryDirectory,
    { recursive: true, },
  );
  try {
    await prepareGnupgHome(gnupgHome,);
    /**
     Imported signing keys.
     */
    const keys = await importReleaseKeys({ gnupgHome, armoredKeys, },);
    /**
     One public key file per signing key, for `--gpg-import`.
     */
    const publicKeyFiles: string[] = [];
    for (const [index, publicKey] of keys.publicKeys.entries()) {
      /**
       Path of this public key file.
       */
      const publicKeyPath = join(workDirectory, `public-key-${String(index,)}.gpg`,);
      await writeFile(publicKeyPath, publicKey,);
      publicKeyFiles.push(publicKeyPath,);
    }
    /**
     Base64 of the concatenated binary public keys, as the description files
     carry it.
     */
    const publicKeyBase64 = Buffer.concat(keys.publicKeys,).toString('base64',);
    /**
     Rendered root description files by bucket key.
     */
    const descriptionFiles = new Map<string, Buffer>([
      [
        FLATPAKREPO_FILE_NAME,
        Buffer.from(
          await renderedTemplate({
            templatePath: join(DESCRIPTION_TEMPLATE_DIRECTORY, FLATPAKREPO_FILE_NAME,),
            publicKeyBase64,
          },),
          'utf8',
        ),
      ],
      [
        FLATPAKREF_FILE_NAME,
        Buffer.from(
          await renderedTemplate({
            templatePath: join(DESCRIPTION_TEMPLATE_DIRECTORY, FLATPAKREF_FILE_NAME,),
            publicKeyBase64,
          },),
          'utf8',
        ),
      ],
    ],);
    /**
     Index published before this run, or `null` on the first publish.
     */
    const fetched = await fetchRepositoryIndex(baseUrl,);
    if (fetched !== null) {
      await downloadRepositoryFiles({
        baseUrl,
        index: fetched.index,
        repositoryDirectory,
      },);
    }
    if (!existsSync(join(repositoryDirectory, 'config',))) {
      await runProgramOrEnd({
        file: 'ostree',
        args: ['--repo', repositoryDirectory, 'init', '--mode=archive',],
        cwd: process.cwd(),
      },);
    }
    await runProgramOrEnd({
      file: 'flatpak',
      args: [
        'build-import-bundle',
        '--no-update-summary',
        ...keys.fingerprints.map(function signWith(fingerprint: string,): string {
          return `--gpg-sign=${fingerprint}`;
        },),
        `--gpg-homedir=${gnupgHome}`,
        repositoryDirectory,
        bundlePath,
      ],
      cwd: process.cwd(),
    },);
    /**
     Commit id of the imported version.
     */
    const commit = await readPublishedCommit(repositoryDirectory,);
    if (
      (fetched !== null)
      && (fetched.index.commit === commit)
      && (fetched.index.version === version)
    ) {
      say(`Flatpak repository already holds version ${version} (commit ${commit}); nothing was uploaded.`,);
      return;
    }
    await runProgramOrEnd({
      file: 'flatpak',
      args: [
        'build-update-repo',
        ...keys.fingerprints.map(function signWith(fingerprint: string,): string {
          return `--gpg-sign=${fingerprint}`;
        },),
        ...publicKeyFiles.map(function trustKey(publicKeyPath: string,): string {
          return `--gpg-import=${publicKeyPath}`;
        },),
        `--gpg-homedir=${gnupgHome}`,
        '--generate-static-deltas',
        '--prune',
        `--prune-depth=${String(REPOSITORY_PRUNE_DEPTH,)}`,
        `--title=${REPOSITORY_TITLE}`,
        `--comment=${REPOSITORY_COMMENT}`,
        `--description=${REPOSITORY_DESCRIPTION}`,
        `--homepage=${REPOSITORY_HOMEPAGE}`,
        `--default-branch=${BRANCH}`,
        repositoryDirectory,
      ],
      cwd: process.cwd(),
    },);
    /**
     Local repository files, hashed and sorted by key.
     */
    const repositoryFiles = await localRepositoryFiles({ repositoryDirectory, },);
    /**
     New index entries: repository files plus the two description files.
     */
    const nextEntries: readonly RepositoryFileEntry[] = [
      ...repositoryFiles.map(function toEntry(file: LocalRepositoryFile,): RepositoryFileEntry {
        return { path: file.path, sha256: file.sha256, size: file.size, };
      },),
      ...[...descriptionFiles.entries()].map(function toEntry(
        [path, bytes,]: [string, Buffer,],
      ): RepositoryFileEntry {
        return { path, sha256: sha256OfBytes(bytes,), size: bytes.byteLength, };
      },),
    ].toSorted(function byPath(left: RepositoryFileEntry, right: RepositoryFileEntry,): number {
      return left.path < right.path ? -1 : (left.path > right.path ? 1 : 0);
    },);
    /**
     Bucket keys whose bytes changed since the previous index.
     */
    const changed = changedRepositoryPaths({
      previous: fetched?.index,
      next: nextEntries,
    },);
    /**
     Absolute local path of each repository file, by bucket key.
     */
    const absoluteByPath = new Map(
      repositoryFiles.map(function byPath(file: LocalRepositoryFile,): [string, string] {
        return [file.path, file.absolutePath,];
      },),
    );
    /**
     Text of the index this run publishes.
     */
    const indexText = repositoryIndexText({ version, commit, files: nextEntries, },);
    /**
     Every key this run uploads: changed files plus the index.
     */
    const pathsToUpload = flatpakRepositoryUploadOrder([
      ...changed,
      REPOSITORY_INDEX_PATH,
    ],);
    for (const path of pathsToUpload) {
      /**
       Bytes to upload for this key.
       */
      let body: Buffer;
      if (path === REPOSITORY_INDEX_PATH) {
        body = Buffer.from(indexText, 'utf8',);
      }
      else {
        /**
         Rendered description file bytes, when this key is one of them.
         */
        const descriptionBytes = descriptionFiles.get(path,);
        if (descriptionBytes !== undefined) {
          body = descriptionBytes;
        }
        else {
          /**
           Local path of this repository file.
           */
          const absolutePath = absoluteByPath.get(path,);
          if (absolutePath === undefined) {
            throw new Error(`The release step tried to upload ${path}, which is neither in the repository copy nor one of the description files. This is an internal error in the upload order; rerun the step.`,);
          }
          body = await readFile(absolutePath,);
        }
      }
      await uploadRepositoryFile({ baseUrl, path, body, writeToken, },);
    }
    say(`Flatpak repository now serves version ${version} (commit ${commit}); uploaded ${String(pathsToUpload.length,)} file(s), skipped ${String(nextEntries.length - changed.length,)} unchanged.`,);
  }
  finally {
    await stopGnupgAgent(gnupgHome,);
    await rm(
      workDirectory,
      { recursive: true, force: true, },
    );
  }
}

await runStep(publishFlatpakRepository,);
