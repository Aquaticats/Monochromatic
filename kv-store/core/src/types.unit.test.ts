/**
 Tests for the backend contracts the stores consume.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type {
  StorageBackend,
  SyncStorageBackend,
} from '../dist/final/node/index.mjs';

await describe({
  name: 'backend contracts',
  children: [
    it({
      name: 'StorageBackend accepts an optional clear member',
      fn: async () => {
        const backend: StorageBackend = {
          get: () => undefined,
          set: () => undefined,
          delete: () => undefined,
          clear: () => Promise.resolve(),
        };
        expect(backend.clear,).toBeTypeOf('function',);
      },
    },),
    it({
      name: 'SyncStorageBackend accepts optional clear and size members',
      fn: async () => {
        const backend: SyncStorageBackend = {
          get: () => undefined,
          set: () => undefined,
          delete: () => undefined,
          clear: () => undefined,
          size: 3,
        };
        expect(backend.clear,).toBeTypeOf('function',);
        expect(backend.size,).toBe(3,);
      },
    },),
  ],
},);
