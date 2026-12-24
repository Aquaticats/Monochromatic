/**
 A network folder that cannot be written: a storage named with an ending that asks for a read-only mount.

 This file imports nothing but the storages package: the guest of the imitated storage run gets this folder alone.

 @packageDocumentation
 */

import { runHoldingEventLoop, } from '@monochromatic-dev/imitated-storage-core/ts';

/**
 Ending of a storage's name that asks for a read-only mount; only for the network storages.
 */
const READ_ONLY = '-read-only';

/**
 Where the storages package mounts a network folder.
 */
const NETWORK_MOUNT = '/mnt/n';

/**
 Takes a name given to the bench apart.

 @param name - a storage's name, with or without the read-only ending

 @returns the storage's own name, and whether the folder is to be read-only

 @example
 ```ts
 storageAsked('nfs-wifi-read-only',);
 ```
 */
export function storageAsked(name: string,): {
  readonly storageName: string;
  readonly readOnly: boolean;
} {
  /**
   Whether the ending is there.
   */
  const readOnly = name.endsWith(READ_ONLY,);
  return {
    storageName: readOnly ? name.slice(
      0,
      -READ_ONLY.length,
    ) : name,
    readOnly,
  };
}

/**
 Mounts the network folder again, without the right to write.

 @example
 ```ts
 remountReadOnly();
 ```
 */
export function remountReadOnly(): void {
  runHoldingEventLoop({
    command: 'mount',
    args: [
      '-o',
      'remount,ro',
      NETWORK_MOUNT,
    ],
  },);
}
