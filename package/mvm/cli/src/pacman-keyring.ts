/**
 pacman's keyring as a machine's own trace. `/etc/pacman.d/gnupg` holds the
 private master key `pacman-key --init` makes on the machine itself, so an image
 that kept it would give one key to every machine made from it. This module says
 how a bake clears it and who then makes the next one:

 - A machine that boots makes it with CachyOS's `cachyos-pacman-init.service`,
   which runs when `trustdb.gpg` is missing.
 - A container has no boot and no such service (CachyOS's published container
   image ships a keyring, private key included), so `mvm create` makes one in
   each new container.

 @module
 */

//region Names

/**
 Who makes the next pacman keyring once a bake has cleared the image's.

 @example
 ```ts
 const maker: PacmanKeyringMaker = 'boot-service';
 ```
 */
export type PacmanKeyringMaker = 'boot-service' | 'mvm-create';

/**
 Folder holding pacman's keyring.
 */
const PACMAN_KEYRING_FOLDER = '/etc/pacman.d/gnupg';

/**
 Unit that makes the keyring at a boot that finds none.
 */
const KEYRING_SERVICE = 'cachyos-pacman-init.service';

/**
 Folder of the drop-ins of the unit of the agent `mvm exec` reaches a libvirt
 guest through.
 */
const GUEST_AGENT_DROP_IN_FOLDER = '/etc/systemd/system/qemu-guest-agent.service.d';

/**
 Command that removes the keyring.
 */
const KEYRING_REMOVAL_LINE: string = `rm --recursive --force ${PACMAN_KEYRING_FOLDER}`;

//endregion Names

//region Scripts

/**
 Lines of a bake's machine trace removal that clear pacman's keyring.

 For a machine that boots, the script first fails, so no image is made, unless
 the service that makes the next keyring is enabled. It also orders the guest
 agent after that service: without the order, the agent may answer a first
 command while the keyring is still being made.

 @param maker - who makes the next keyring

 @returns shell lines

 @example
 ```ts
 pacmanKeyringRemovalLinesOf('mvm-create');
 ```
 */
export function pacmanKeyringRemovalLinesOf(maker: PacmanKeyringMaker,): readonly string[] {
  if (maker === 'mvm-create')
    return [KEYRING_REMOVAL_LINE,];
  return [
    `systemctl is-enabled --quiet ${KEYRING_SERVICE}`,
    `mkdir --parents ${GUEST_AGENT_DROP_IN_FOLDER}`,
    String.raw`printf '%s\n' '[Unit]' 'After=${KEYRING_SERVICE}' > ${GUEST_AGENT_DROP_IN_FOLDER}/mvm-pacman-keyring.conf`,
    KEYRING_REMOVAL_LINE,
  ];
}

/**
 Shell script run as root in a new CachyOS container: it replaces whatever
 keyring the image holds with one made now, so no two containers share a private
 key, also when the image was baked before bakes removed the keyring. The last
 command populates it as `cachyos-pacman-init.service` does.
 */
export const CONTAINER_PACMAN_KEYRING_SCRIPT: string = [
  'set -eu',
  KEYRING_REMOVAL_LINE,
  'pacman-key --init',
  'pacman-key --populate archlinux cachyos',
].join('\n',);

//endregion Scripts
