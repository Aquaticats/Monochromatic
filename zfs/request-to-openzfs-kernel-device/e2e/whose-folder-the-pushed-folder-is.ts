// Whose folder the pushed folder is when the virtual provider lands on a local machine.
//
// What:  gives this check a disposable folder of provider records, points `MVM_PROVIDER_RECORDS_DIR` at it, and holds
//        that a virtual provider machine whose record names libvirt mounts the host's folder while every other
//        provider and a machine with no record does not.
// Why a disposable folder: no record of a real machine is read, and the folder and the variable are put back however
//        the claims end, including when one of them throws in the middle.

import {
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import { homedir, } from 'node:os';
import { join, } from 'node:path';

import {
  GUEST_BACKENDS,
  mountsTheHostsFolder,
} from './guest-backend.ts';
import { hold, } from './the-claims-the-guest-backend-check-holds.ts';

//region The disposable folder of provider records

/**
 The variable `mvm` reads to move the virtual provider's record folder, which this check points at its own folder.
 */
const PROVIDER_RECORDS_DIR_VARIABLE = 'MVM_PROVIDER_RECORDS_DIR';

/**
 The folder this check's own provider records sit in, and the environment it replaces.
 */
type TheChecksOwnProviderRecordsFolder = AsyncDisposable & {
  /**
   The disposable folder holding the records this check writes.
   */
  readonly folder: string;
};

/**
 The word standing for a provider records folder the check inherited none of.
 */
const NO_PROVIDER_RECORDS_FOLDER_BEFORE: unique symbol = Symbol(
  'the check inherited no provider records folder variable',
);

/**
 The concrete providers whose record the check writes, one file each, and whose folder ownership it holds.
 */
const PROVIDERS_THE_CHECK_RECORDS = [
  'libvirt',
  'beam',
  'gcloud',
] as const;

/**
 Make a disposable folder of provider records and point `MVM_PROVIDER_RECORDS_DIR` at it.

 @returns the folder and the clean-up that restores the variable and removes the folder

 @example
 ```ts
 await using records = await theChecksOwnProviderRecordsFolder();
 await writeFile(join(records.folder, 'on-libvirt.json'), '{"provider":"libvirt"}');
 ```
 */
export async function theChecksOwnProviderRecordsFolder(): Promise<TheChecksOwnProviderRecordsFolder> {
  /**
   The disposable folder this check writes its provider records into.
   */
  const folder = await mkdtemp(
    join(
      homedir(),
      'provider-records-',
    ),
  );
  /**
   The records folder this process named before the check, or the no-folder word when it named none.
   */
  const before = process.env[PROVIDER_RECORDS_DIR_VARIABLE]
    ?? NO_PROVIDER_RECORDS_FOLDER_BEFORE;
  process.env[PROVIDER_RECORDS_DIR_VARIABLE] = folder;
  return {
    folder,
    async [Symbol.asyncDispose](): Promise<void> {
      if ((typeof before) === 'symbol')
        Reflect.deleteProperty(
          process.env,
          PROVIDER_RECORDS_DIR_VARIABLE
        );
      else
        process.env[PROVIDER_RECORDS_DIR_VARIABLE] = before;
      await rm(
        folder,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Hold whose folder the pushed folder is, for every provider the virtual provider's record can name and for no record.

 @example
 ```ts
 await holdWhoseFolderThePushedFolderIs();
 ```
 */
export async function holdWhoseFolderThePushedFolderIs(): Promise<void> {
  /**
   The disposable folder of provider records this check writes and removes when its scope ends.
   */
  await using records = await theChecksOwnProviderRecordsFolder();
  await Promise.all(PROVIDERS_THE_CHECK_RECORDS.map(async function writesTheRecord(provider): Promise<void> {
    await writeFile(
      join(
        records.folder,
        `on-${provider}.json`,
      ),
      JSON.stringify({ provider, },),
    );
  },));
  for (const provider of PROVIDERS_THE_CHECK_RECORDS) {
    hold({
      claim: `a machine the virtual provider put on ${provider} ${provider === 'libvirt' ? 'mounts' : 'does not mount'} the host's folder`,
      holds: mountsTheHostsFolder({
        backend: GUEST_BACKENDS.auto,
        name: `on-${provider}`,
      },) === (provider === 'libvirt'),
    },);
  }
  hold({
    claim: 'a machine with no record is not taken for a local one',
    holds: !mountsTheHostsFolder({
      backend: GUEST_BACKENDS.auto,
      name: 'no-record',
    },),
  },);
}

//endregion The disposable folder of provider records
