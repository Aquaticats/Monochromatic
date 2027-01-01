/**
 Coverage-driver scenario for the retention sweep's fresh-stamp throttle,
 independent of any log directory an earlier run left behind.

 @module
 */

import { mkdtempDisposable, } from 'node:fs/promises';
import { join, } from 'node:path';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  _sweepLogDirectory as sweepLogDirectory,
  DEFAULT_LOG_MAX_AGE_DAYS,
  DEFAULT_LOG_MAX_BYTES,
  DEFAULT_LOG_MAX_FILES,
} from '@monochromatic-dev/logger-core/ts/node.ts';

/**
 Retention policy wide enough that the empty staged destination needs no
 deletion, so only the stamp throttle decides the second sweep's path.
 */
const WIDE_RETENTION_POLICY = {
  maxAgeDays: DEFAULT_LOG_MAX_AGE_DAYS,
  maxBytes: DEFAULT_LOG_MAX_BYTES,
  maxFiles: DEFAULT_LOG_MAX_FILES,
};

/**
 Retention sweep twice in one instant over one staged destination: the first
 sweep writes the stamp and the second sees it fresh, taking the throttle
 return on every run rather than depending on a left-over project log stamp.

 @example
 ```ts
 await exerciseRetentionSweepThrottle();
 ```
 */
export async function exerciseRetentionSweepThrottle(): Promise<void> {
  /**
   Disposable staged destination owned by this scenario.
   */
  await using root = await mkdtempDisposable(join(
    scratchRoot(),
    'logger-retention-throttle-',
  ),);
  /**
   Sweep instant shared by both calls, so the stamp is fresh by construction.
   */
  const now = Date.now();
  await sweepLogDirectory({
    directory: root.path,
    policy: WIDE_RETENTION_POLICY,
    now,
  },);
  await sweepLogDirectory({
    directory: root.path,
    policy: WIDE_RETENTION_POLICY,
    now,
  },);
}
