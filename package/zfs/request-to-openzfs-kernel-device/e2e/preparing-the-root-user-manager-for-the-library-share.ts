// Giving root a lingering user manager on the guest that runs the removal-lineage library share.

import {
  RECORD_TIMEOUT_MS,
} from './the-guest-and-openzfs-paths.ts';
import {
  guest,
} from './running-a-command-on-the-guest.ts';
import type {
  Options,
} from './the-options-a-guest-run-names.ts';

//region The root user manager

/**
 Give root a lingering user manager and check its socket, as the workflow's library share does.

 @param options - run options naming the guest

 @example
 ```ts
 await prepareTheRootUserManagerForTheLibraryShare(options);
 ```
 */
export async function prepareTheRootUserManagerForTheLibraryShare(
  options: Options,
): Promise<void> {
  /**
   The script that starts root's user manager and checks its socket.
   */
  const script = [
    'set -eu',
    'loginctl enable-linger root',
    'systemctl start user@0.service',
    'test -S /run/user/0/bus',
  ].join('\n',);
  await guest({
    options,
    script,
    log: 'joined-module-root-manager.log',
    timeout: RECORD_TIMEOUT_MS,
  },);
}

//endregion The root user manager
