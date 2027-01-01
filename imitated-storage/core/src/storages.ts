/**
 The imitated storages: builds one of the list inside the guest.

 @packageDocumentation
 */

import { mountBlock, } from './mount-block.ts';
import { mountNetwork, } from './mount-network.ts';
import type { Mounted, } from './mounted.ts';
import type { Storage, } from './storage-list.ts';

/**
 Programs in the guest that a storage runs. They are named because a guest may start them through a wrapper of its own.
 */
export type GuestPrograms = {
  /**
   Node, which runs the block server.
   */
  readonly node: string;
  /**
   rclone, which serves and mounts the cloud folders.
   */
  readonly rclone: string;
};

/**
 Builds a storage and puts the library on it. It runs as root in a throwaway guest: it formats, mounts and slows.

 @param storage - which storage

 @param library - folder holding the library to copy

 @param programs - programs of the guest the storage runs

 @returns the mounted storage

 @example
 ```ts
 await mountStorage({
   storage: { family: 'block', model: 'unslowed', mkfs: ['mkfs.ext4',], },
   library: '/var/tmp/library',
   programs: { node: '/usr/bin/node', rclone: '/usr/bin/rclone', },
 },);
 ```
 */
export async function mountStorage(
  {
    storage,
    library,
    programs,
  }: {
    readonly storage: Storage;
    readonly library: string;
    readonly programs: GuestPrograms;
  },
): Promise<Mounted> {
  return storage.family === 'block'
    ? await mountBlock({
      storage,
      library,
      node: programs.node,
    },)
    : await mountNetwork({
      storage,
      library,
      rclone: programs.rclone,
    },);
}
