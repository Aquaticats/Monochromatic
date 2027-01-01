/**
 Best-effort removal of one intermediate Hetzner snapshot image, logging rather
 than throwing on failure.
 
 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { deleteImage, } from './api-resources.ts';
import type { RunLogger, } from './create-with-fallback.ts';

/**
 Best-effort image deletion that logs rather than throwing.

 @param id - snapshot image id

 @param rl - logger for cleanup-failure messages

 @example
 ```ts
 await safeDeleteImage({ id: 1, rl });
 ```
 */
export async function safeDeleteImage({
  id,
  rl,
}: {
  readonly id: number;
  readonly rl: RunLogger;
},): Promise<void> {
  rl.debug(`deleting intermediate snapshot ${String(id,)}`,);
  try {
    await deleteImage({ id, },);
  }
  catch (error: unknown) {
    rl.info(
      `snapshot ${String(id,)} cleanup failed: ${
        caughtValueText(error,)
      }`,
    );
  }
}
