// Installing the prebuilt add tests build into a guest.
//
// What:  pushes the archive, nextest runner and remapped workspace files into the guest unless it already holds
//        this exact archive, verifies the archive's digest there and leaves it under /opt/zfs-add-tests-build.

import {
  copyFile,
  mkdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  requireCompleteZfsAddTestsBuild,
  sha256OfFile,
  ZFS_ADD_TESTS_ARCHIVE_NAME,
  ZFS_ADD_TESTS_PUSH_TIMEOUT_MS,
  zfsAddTestsBuildFiles,
  zfsAddTestsGuestInstallLines,
  zfsAddTestsGuestInstalledDigestScript,
} from './fixture.build-the-zfs-add-tests-outside-the-guest.ts';
import type {
  GuestCaptureRunner,
  GuestRunner,
} from './the-command-a-guest-is-sent.ts';
import { RECORD_TIMEOUT_MS, } from './the-guest-and-openzfs-paths.ts';
import { host, } from './host-commands.ts';
import {
  oneAfterAnother,
} from './one-after-another.ts';
import type { Options, } from './the-options-a-guest-run-names.ts';

//region The add tests build a guest holds

/**
 Push the prebuilt add tests build into this guest unless it already holds this exact archive, verify its digest there
 and leave it under `/opt/zfs-add-tests-build` for every arm step that follows.

 @param options - guest, backend and the prebuilt build folder

 @param guest - the guest runner the install script is sent through

 @param guestCapture - the guest capture the installed digest is read with

 @param logPrefix - the prefix of the three install logs this step writes

 @throws Error when the build folder is incomplete or the guest install fails

 @example
 ```ts
 installZfsAddTestsBuild({ options, guest, guestCapture, });
 ```
 */
export async function installZfsAddTestsBuild({
  options,
  guest,
  guestCapture,
  logPrefix = 'step10',
}: {
  readonly options: Options;
  readonly guest: GuestRunner;
  readonly guestCapture: GuestCaptureRunner;
  readonly logPrefix?: string;
},): Promise<void> {
  /**
   The host build folder named on the command line.
   */
  const buildDirectory = options.addTestsBuildDir;
  if (buildDirectory === undefined)
    throw new Error('the add tests install needs --add-tests-build-dir <directory>');
  await requireCompleteZfsAddTestsBuild(buildDirectory,);
  /**
   This archive's digest, which the guest marker must match before a push is skipped.
   */
  const digest = await sha256OfFile(join(
    buildDirectory,
    ZFS_ADD_TESTS_ARCHIVE_NAME,
  ),);
  if (options.backend
    .local
    === true) {
    /**
     The same-machine copy of the archive, removed after install so the checkout keeps no build folder.
     */
    const stagingFolder = join(
      options.logDir,
      'add-tests-shared',
    );
    await mkdir(
      stagingFolder,
      { recursive: true, },
    );
    await Promise.all(zfsAddTestsBuildFiles({ buildDirectory, },)
      .map(
      async function copyOne(file: {
        readonly localPath: string;
        readonly sharedName: string;
      },): Promise<void> {
        await copyFile(
          file.localPath,
          join(
            stagingFolder,
            file.sharedName,
          ),
        );
      },
      ));
    await guest({
      options,
      script: zfsAddTestsGuestInstallLines({
        pushedFolder: stagingFolder,
        digest,
      },)
        .join('\n',),
      log: `${logPrefix}-add-tests-install.log`,
      timeout: RECORD_TIMEOUT_MS,
    },);
    await rm(
      stagingFolder,
      {
        recursive: true,
        force: true,
      },
    );
    return;
  }
  /**
   What the guest already holds: the digest marker or nothing.
   */
  const installed = (await guestCapture({
    options,
    script: zfsAddTestsGuestInstalledDigestScript(),
    log: `${logPrefix}-add-tests-check.log`,
    timeout: RECORD_TIMEOUT_MS,
  },))
    .trim();
  if (installed === digest)
    return;
  await oneAfterAnother({
    items: zfsAddTestsBuildFiles({ buildDirectory, },),
    run: function pushOne(file: {
      readonly localPath: string;
      readonly sharedName: string;
    },): Promise<void> {
      return host({
        options,
        command: 'mvm',
        args: [
          ...options.backend
            .mvmArgumentWords,
          'push',
          options.name,
          file.localPath,
          options.backend
            .pushDestinationOf(file.sharedName),
        ],
        log: `${logPrefix}-add-tests-push-${file.sharedName
          .replaceAll(
            '.',
            '-'
          )}.log`,
        timeoutMs: ZFS_ADD_TESTS_PUSH_TIMEOUT_MS,
      },);
    },
  },);
  await guest({
    options,
    script: zfsAddTestsGuestInstallLines({
      pushedFolder: options.backend
        .pushedFolder,
      digest,
    },)
      .join('\n',),
    log: `${logPrefix}-add-tests-install.log`,
    timeout: RECORD_TIMEOUT_MS,
  },);
}

//endregion The add tests build a guest holds
