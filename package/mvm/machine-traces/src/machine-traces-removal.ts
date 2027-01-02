/**
 One POSIX shell script that removes what belongs to one machine or account and
 must not reach a baked image: machine identity, SSH host keys, snakeoil key,
 shell histories, account SSH folders, cloud-init's instance state and, on a
 system with pacman, pacman's keyring with its private key.

 @module
 */

import {
  pacmanKeyringRemovalLinesOf,
  type PacmanKeyringMaker,
} from './pacman-keyring.ts';
import { SHELL_HISTORY_LOCATIONS, } from './shell-history-locations.ts';

//region Constants

/**
 Path the machine-traces removal script is written to inside a bake's guest.
 */
export const DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH =
  '/root/mvm-machine-traces-removal.sh';

//endregion Constants

//region Script

/**
 One POSIX shell script that removes what a bake's first boot left that belongs
 to that machine or account: machine identity, host keys, credential files,
 shell histories and cloud-init's instance state. Image bakers run it right
 before shutdown; `run-commit` leaves it out because its machine keeps running.

 @param pacmanKeyringMadeBy - who makes the next pacman keyring, on a system
 with pacman, whose keyring is then one more trace; absent on a system without

 @returns shell lines, with a shebang and `set -eu`

 @example
 ```ts
 machineTracesRemovalLinesOf({ pacmanKeyringMadeBy: 'boot-service' });
 ```
 */
export function machineTracesRemovalLinesOf({
  pacmanKeyringMadeBy,
}: {
  readonly pacmanKeyringMadeBy?: PacmanKeyringMaker;
} = {},): readonly string[] {
  return [
    '#!/bin/sh',
    'set -eu',
    ': > /etc/machine-id',
    'rm --force /var/lib/dbus/machine-id',
    'rm --force /var/lib/systemd/credential.secret /var/lib/systemd/random-seed',
    'rm --force /etc/ssh/ssh_host_rsa_key /etc/ssh/ssh_host_rsa_key.pub /etc/ssh/ssh_host_ecdsa_key /etc/ssh/ssh_host_ecdsa_key.pub /etc/ssh/ssh_host_ed25519_key /etc/ssh/ssh_host_ed25519_key.pub /etc/ssh/ssh_host_dsa_key /etc/ssh/ssh_host_dsa_key.pub',
    'rm --force /etc/ssl/private/ssl-cert-snakeoil.key /etc/ssl/certs/ssl-cert-snakeoil.pem',
    ...SHELL_HISTORY_LOCATIONS.map(function shellHistoryRemovalLine(location,) {
      return `rm --force /root/${location.accountRelativePath} /home/*/${location.accountRelativePath}`;
    },),
    'rm --recursive --force /root/.ssh /home/*/.ssh',
    'rm --recursive --force /var/lib/cloud/instances /var/lib/cloud/data /var/lib/cloud/sem',
    'rm --force /var/log/cloud-init.log /var/log/cloud-init-output.log',
    ...((pacmanKeyringMadeBy === undefined) ? [] : pacmanKeyringRemovalLinesOf(pacmanKeyringMadeBy,)),
    'sync',
    '',
  ];
}

/**
 One POSIX shell script that removes what belongs to one machine or account and
 must not reach a baked image: machine identity, SSH host keys, snakeoil key,
 shell histories, account SSH folders, cloud-init's instance state and, on a
 system with pacman, pacman's keyring with its private key. Run it
 as root at the end of a bake, right before shutdown, when the bake's machine is
 not one a job goes on using; `run-commit` does not run it.

 @param traces - who makes the next pacman keyring, given for a system with
 pacman and absent for any other; an image specification says it itself

 @returns a POSIX shell script ending nonzero when a removal fails

 @example
 ```ts
 const script = machineTracesRemovalScript({ pacmanKeyringMadeBy: 'boot-service' });
 ```
 */
export function machineTracesRemovalScript(traces: {
  readonly pacmanKeyringMadeBy?: PacmanKeyringMaker;
} = {},): string {
  return machineTracesRemovalLinesOf(traces,)
    .join('\n',);
}

//endregion Script
