/**
 Bindings and secrets wrangler hands this Worker on every request.

 @module
 */

import type { ObjectStore, } from '@monochromatic-dev/config-r2-bucket-worker-support/ts';

export type {
  ExecutionContextLike,
  ObjectStore,
  StoredObject,
  StoredObjectHead,
} from '@monochromatic-dev/config-r2-bucket-worker-support/ts';

/**
 Environment of one request.
 */
export type WorkerEnv = {
  /**
   R2 bucket binding declared in `wrangler.toml`.
   */
  readonly BUCKET: ObjectStore;
  /**
   Upload secret set with `wrangler secret put FLATPAK_WRITE_TOKEN`.
   An absent or blank secret refuses every write.
   */
  readonly FLATPAK_WRITE_TOKEN?: string;
};
