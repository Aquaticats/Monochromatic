/**
 A refusal to make a new guest depend on an unverified command's lifetime.

 @module
 */

import { SESSION_DAEMON_UNIT, } from './config.ts';

//region Refusing an unverified listener

/**
 Unit started by mvm through the user manager.
 */
const unit = `${SESSION_DAEMON_UNIT}.service`;

/**
 A refusal to make a new guest depend on an unverified command's lifetime.
 */
export class GuestPlacementError extends Error {
  /**
   @param reason - evidence missing or inconsistent for this launch
   */
  constructor(reason: string,) {
    super([
      `Cannot safely start a libvirt guest. ${reason}`,
      `The listener must belong to ${unit}. Another job's limit or cleanup could kill the guest.`,
      'Keep existing guests running. Use mvm --backend libvirt list to inspect them, and destroy only your own guests.',
      `Check systemctl --user status ${unit} and ss --unix --listening --processes.`,
      'Use the account’s normal user session with systemd and iproute2 available.',
      'Let the conflicting daemon exit when its guests finish, then retry. Do not stop another session’s daemon.',
    ].join('\n',),);
    this.name = 'GuestPlacementError';
  }
}

//endregion Refusing an unverified listener
