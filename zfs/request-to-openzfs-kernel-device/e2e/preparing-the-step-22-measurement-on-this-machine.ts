// Preparing the file-backed pool and checkout folder the step 22 measurement module reads.

import {
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  guest,
} from './running-a-command-on-the-guest.ts';
import {
  step10OpenZfsOf,
} from './the-step-10-arm-paths.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

/**
 Make the file-backed zfsstep22 pool and the checkout folder the step 22 measurement module mounts at.

 @param options - run options

 @example
 ```ts
 await prepareStep22OnThisMachine(options);
 ```
 */
export async function prepareStep22OnThisMachine(options: Options,): Promise<void> {
  /**
   The script that makes the measurement's two-gibibyte pool image and checkout folder.
   */
  const script = [
    'set -eu',
    `export ${step10OpenZfsOf(options,)}`,
    'mkdir --parents /var/lib/step22-fixture',
    'mkdir --parents /root/step22-checkout',
    'if ! zpool list -H -o name zfsstep22 > /dev/null 2>&1; then truncate --size 2G /var/lib/step22-fixture/pool.img; zpool create -f -O mountpoint=none zfsstep22 /var/lib/step22-fixture/pool.img; fi',
    'zpool list -H -o name,size zfsstep22',
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-step22-pool.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}
