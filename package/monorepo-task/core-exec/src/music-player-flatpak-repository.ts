#!/usr/bin/env node

/**
 Release step program publishing the desktop player's Flatpak repository to its
 Cloudflare Worker and R2 bucket.

 It initializes an empty OSTree archive repository, pulls the published ref and
 its history over HTTP when a summary exists, imports the finished single file
 (`FLATPAK_BUNDLE`), signs it with the workflow's GPG key, regenerates the
 summary with static deltas, and uploads exactly the files that are new or
 changed against the pulled tree, in the safe order of
 {@link flatpakRepositoryUploadOrder} with `repo/summary` last.
 Nothing is pruned or deleted in the bucket.
 A rerun of an already published commit uploads nothing; a run cut mid-upload
 leaves the old summary in place and the next run finishes the job.

 When either workflow secret is absent the step says plainly that the update
 was left out and succeeds.

 Environment:
 - `MUSIC_PLAYER_FLATPAK_WRITE_TOKEN` mapped to `FLATPAK_WRITE_TOKEN` (secret)
 - `MUSIC_PLAYER_FLATPAK_GPG_PRIVATE_KEY` mapped to `FLATPAK_GPG_PRIVATE_KEY`
   (secret, armored private key without a passphrase)
 - `VERSION` (product version)
 - `FLATPAK_BUNDLE` (path to the finished `.flatpak` single file)
 - `FLATPAK_REPOSITORY_URL` (optional Worker origin)

 @example
 ```bash
 node package/monorepo-task/core-exec/src/music-player-flatpak-repository.ts
 ```
 */

import {
  mkdir,
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  requiredEnvironment,
  runProgramOrEnd,
  runStep,
  say,
} from './github-actions-step-support.ts';
import {
  changedRepositoryPaths,
  DEFAULT_FLATPAK_REPOSITORY_URL,
  DESCRIPTION_TEMPLATE_DIRECTORY,
  FLATPAKREPO_FILE_NAME,
  FLATPAKREF_FILE_NAME,
  filesByPath,
  type LocalRepositoryFile,
  localRepositoryFiles,
  renderedTemplate,
} from './music-player-flatpak-repository-files.ts';
import {
  importReleaseKeys,
  prepareGnupgHome,
  publicKeyFingerprintsOfFile,
} from './music-player-flatpak-repository-gpg.ts';
import {
  assertReleaseKeysMatchRepositoryPublicKey,
  RELEASE_SIGNING_PUBLIC_KEY_PATH,
} from './music-player-flatpak-repository-signing-key.ts';
import {
  PUBLISHED_FILE_ABSENT,
  pullRepository,
  readPublishedFile,
  repositoryHasSummary,
} from './music-player-flatpak-repository-http.ts';
import { flatpakRepositoryUploadOrder, } from './music-player-flatpak-repository-order.ts';
import {
  uploadLocalFile,
  uploadOne,
} from './music-player-flatpak-repository-upload.ts';
import { cleanupWorkDirectory, } from './music-player-flatpak-repository-work-directory.ts';
import {
  NO_PUBLISHED_COMMIT,
  readPublishedCommit,
  stripTrailingSlashes,
} from './music-player-flatpak-repository-state.ts';

/**
 Branch the Flatpak is published on.
 */
const BRANCH = 'stable';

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
 Prefix mkdtemp adds to its directory name.
 */
const TEMP_DIRECTORY_PREFIX = 'music-player-flatpak-repository-';

/**
 Publish the Flatpak repository, or say why it was left out.

 @example
 ```ts
 await publishFlatpakRepository();
 ```
 */
async function publishFlatpakRepository(): Promise<void> {
  /**
   Write secret from the workflow secret mapping.
   */
  const writeToken = (process.env
    .FLATPAK_WRITE_TOKEN
    ?? '').trim();
  /**
   Armored signing key from the workflow secret mapping.
   */
  const armoredKeys = (process.env
    .FLATPAK_GPG_PRIVATE_KEY
    ?? '').trim();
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
    process.env
      .FLATPAK_REPOSITORY_URL
      ?? DEFAULT_FLATPAK_REPOSITORY_URL,
  );
  /**
   Runner temporary directory when the runner sets one.
   */
  const runnerTemp = process.env
    .RUNNER_TEMP
    ?? '';
  /**
   Directory temporary work is created under.
   */
  const tempParent = runnerTemp === ''
    ? join(
      process.cwd(),
      'node_modules',
      '.monochromatic',
      'music-player-flatpak-repository',
    )
    : runnerTemp;
  await mkdir(
    tempParent,
    { recursive: true, },
  );
  /**
   This run's temporary work directory.
   */
  const workDirectory = await mkdtemp(join(
    tempParent,
    TEMP_DIRECTORY_PREFIX,
  ),);
  /**
   Throwaway GnuPG home for this run.
   */
  const gnupgHome = join(
    workDirectory,
    'gnupg',
  );
  /**
   Local OSTree archive repository, empty until pulled.
   */
  const repositoryDirectory = join(
    workDirectory,
    'repo',
  );
  await mkdir(
    repositoryDirectory,
    { recursive: true, },
  );
  try {
    await prepareGnupgHome(gnupgHome,);
    /**
     Imported signing keys.
     */
    const keys = await importReleaseKeys({
      gnupgHome,
      armoredKeys,
    },);
    // The single file embeds the committed public key file as the key its future updates trust. Refuse before any
    // read or upload when the secret's keys are not exactly those public halves.
    assertReleaseKeysMatchRepositoryPublicKey({
      releaseKeyFingerprints: keys.fingerprints,
      repositoryKeyFingerprints: await publicKeyFingerprintsOfFile({
        gnupgHome,
        publicKeyPath: RELEASE_SIGNING_PUBLIC_KEY_PATH,
      },),
    },);
    /**
     One public key file per signing key, for `--gpg-import`.
     */
    const publicKeyFiles = await Promise.all(keys.publicKeys
      .map(async function writeKey(
        publicKey: Buffer,
        index: number,
      ): Promise<string> {
      /**
       Path of this public key file.
       */
        const publicKeyPath = join(
          workDirectory,
          `public-key-${String(index,)}.gpg`,
        );
        await writeFile(
          publicKeyPath,
          publicKey,
        );
        return publicKeyPath;
      },));
    /**
     Base64 of the concatenated binary public keys for the description files.
     */
    const publicKeyBase64 = Buffer.concat(keys.publicKeys,)
      .toString('base64',);
    /**
     Rendered root description files by bucket key.
     */
    const descriptionFiles = new Map<string, Buffer>([
      [
        FLATPAKREPO_FILE_NAME,
        Buffer.from(
          await renderedTemplate({
            templatePath: join(
              DESCRIPTION_TEMPLATE_DIRECTORY,
              FLATPAKREPO_FILE_NAME,
            ),
            publicKeyBase64,
            repositoryUrl: baseUrl,
          },),
          'utf8',
        ),
      ],
      [
        FLATPAKREF_FILE_NAME,
        Buffer.from(
          await renderedTemplate({
            templatePath: join(
              DESCRIPTION_TEMPLATE_DIRECTORY,
              FLATPAKREF_FILE_NAME,
            ),
            publicKeyBase64,
            repositoryUrl: baseUrl,
          },),
          'utf8',
        ),
      ],
    ],);
    await runProgramOrEnd({
      file: 'ostree',
      args: [
        `--repo=${repositoryDirectory}`,
        'init',
        '--mode=archive',
      ],
      cwd: process.cwd(),
    },);
    /**
     Whether the Worker already has a published summary.
     */
    const hasSummary = await repositoryHasSummary(baseUrl,);
    if (hasSummary) {
      await pullRepository({
        baseUrl,
        repositoryDirectory,
      },);
    }
    /**
     Files present in the pulled repository, by bucket key.
     */
    const pulledFiles = hasSummary
      ? await localRepositoryFiles({ repositoryDirectory, },)
      : [];
    /**
     Commit the published ref points at, before importing the new file.
     */
    const publishedCommit = hasSummary
      ? await readPublishedCommit(repositoryDirectory,)
      : NO_PUBLISHED_COMMIT;
    await runProgramOrEnd({
      file: 'flatpak',
      args: [
        'build-import-bundle',
        '--no-update-summary',
        ...keys.fingerprints
          .map(function signWith(fingerprint: string,): string {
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
    if ((commit !== NO_PUBLISHED_COMMIT) && (commit === publishedCommit)) {
      await cleanupWorkDirectory({
        gnupgHome,
        workDirectory,
      },);
      say(`Flatpak repository already holds version ${version} (commit ${commit}); nothing was uploaded.`,);
      return;
    }
    await runProgramOrEnd({
      file: 'flatpak',
      args: [
        'build-update-repo',
        ...keys.fingerprints
          .map(function signWith(fingerprint: string,): string {
            return `--gpg-sign=${fingerprint}`;
          },),
        ...publicKeyFiles.map(function trustKey(publicKeyPath: string,): string {
          return `--gpg-import=${publicKeyPath}`;
        },),
        `--gpg-homedir=${gnupgHome}`,
        '--generate-static-deltas',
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
     Local repository files after the update, hashed and sorted by key.
     */
    const afterFiles = await localRepositoryFiles({ repositoryDirectory, },);
    /**
     Repository keys new or changed against the pulled tree.
     */
    const changed = changedRepositoryPaths({
      pulled: filesByPath(pulledFiles,),
      after: afterFiles,
    },);
    /**
     Absolute local path of each repository file, by bucket key.
     */
    const absoluteByPath = new Map(
      afterFiles.map(function byPath(file: LocalRepositoryFile,): [
        string,
        string
      ] {
        return [
          file.path,
          file.absolutePath,
        ];
      },),
    );
    /**
     Description keys whose stored bytes differ or are absent.
     */
    const changedDescriptions = (await Promise.all([...descriptionFiles.entries(),].map(async function differs(
      [path, bytes,]: readonly [
        string,
        Buffer
      ],
    ): Promise<string | typeof PUBLISHED_FILE_ABSENT> {
      /**
       Copy already stored in the bucket.
       */
      const existing = await readPublishedFile({
        baseUrl,
        path,
      },);
      if ((existing === PUBLISHED_FILE_ABSENT) || (!existing.equals(bytes,))) return path;
      return PUBLISHED_FILE_ABSENT;
    },))).filter(function isChanged(path: string | typeof PUBLISHED_FILE_ABSENT,): path is string {
      return path !== PUBLISHED_FILE_ABSENT;
    },);
    /**
     Every key this run uploads, in safe order with `repo/summary` last.
     */
    const pathsToUpload = flatpakRepositoryUploadOrder([
      ...changed,
      ...changedDescriptions,
    ],);
    /**
     Bytes uploaded by this run.
     */
    let uploadedBytes = 0;
    for (const path of pathsToUpload) {
      /**
       Rendered description file bytes, when this key is one of them.
       */
      const descriptionBytes = descriptionFiles.get(path,);
      if (descriptionBytes !== undefined) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- files upload one at a time in safe order, with repo/summary last.
        uploadedBytes += await uploadOne({
          baseUrl,
          path,
          body: descriptionBytes,
          writeToken,
        },);
        continue;
      }
      /**
       Absolute local path of this repository file.
       */
      const absolutePath = absoluteByPath.get(path,);
      if (absolutePath === undefined) {
        throw new Error(`The release step tried to upload ${path}, which is not in the local repository copy. This is an internal error in the upload order; rerun the step.`,);
      }
      // oxlint-disable-next-line eslint/no-await-in-loop -- files upload one at a time in safe order, with repo/summary last.
      uploadedBytes += await uploadLocalFile({
        baseUrl,
        path,
        absolutePath,
        writeToken,
      },);
    }
    say(`Flatpak repository now serves version ${version} (commit ${String(commit,)}); uploaded ${String(pathsToUpload.length,)} file(s) ${String(uploadedBytes,)} bytes, skipped ${String(afterFiles.length - changed.length,)} unchanged repository file(s).`,);
  }
  catch (error) {
    await cleanupWorkDirectory({
      gnupgHome,
      workDirectory,
    },);
    throw error;
  }
  await cleanupWorkDirectory({
    gnupgHome,
    workDirectory,
  },);
}

await runStep(publishFlatpakRepository,);
