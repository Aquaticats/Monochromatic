/**
 The imitated storages: builds one of the list inside the guest.

 @packageDocumentation
 */

import { mountBlock, } from './mount-block.ts';
import { mountNetwork, } from './mount-network.ts';
import type { Mounted, } from './mounted.ts';
import type { Storage, } from './storage-list.ts';

/**
 Builds a storage and puts the library on it.

 @param storage - which storage
 
 @param library - folder holding the library to copy
 
 @param serverScript - the block server's script
 
 @returns the mounted storage

 @example
 ```ts
 await mountStorage({
   storage: { family: 'block', model: 'unslowed', mkfs: ['mkfs.ext4',], },
   library: '/root/library',
   serverScript: './block-server.ts',
 },);
 ```
 */
export async function mountStorage(
  {
    storage,
    library,
    serverScript,
  }: {
    readonly storage: Storage;
    readonly library: string;
    readonly serverScript: string;
  },
): Promise<Mounted> {
  return storage.family === 'block'
    ? await mountBlock({
      storage,
      library,
      serverScript,
    },)
    : await mountNetwork({
      storage,
      library,
    },);
}
