/**
 pacman's keyring as a machine's own trace. `/etc/pacman.d/gnupg` holds the
 private master key `pacman-key --init` makes on the machine itself, so an image
 that kept it would give one key to every machine made from it. This module says
 how a bake clears it:

 - A machine that boots gets its own keyring from CachyOS's
   `cachyos-pacman-init.service`, which runs when `trustdb.gpg` is missing.
 - A container has no boot and no such service (CachyOS's published container
   image ships a keyring, private key included), so the image build makes a new
   keyring and deletes its private half. Containers then verify packages with it
   and hold no secret key; `pacman-key --init` makes a container's own.

 @module
 */

//region Names

/**
 How a bake replaces the pacman keyring its machine holds: the next boot's
 service makes one, or the image build makes one without its private half.

 @example
 ```ts
 const maker: PacmanKeyringMaker = 'boot-service';
 ```
 */
export type PacmanKeyringMaker = 'boot-service' | 'image-build';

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
 Parts of a keyring only the owner of its private key needs: the secret keys and
 the certificates that revoke them.
 */
const PRIVATE_HALF_FOLDERS: readonly string[] = [
  `${PACMAN_KEYRING_FOLDER}/private-keys-v1.d`,
  `${PACMAN_KEYRING_FOLDER}/openpgp-revocs.d`,
];

/**
 Command that removes the keyring.
 */
const KEYRING_REMOVAL_LINE: string = `rm --recursive --force ${PACMAN_KEYRING_FOLDER}`;

//endregion Names

//region Scripts

/**
 Lines of a bake's machine trace removal that clear pacman's keyring.

 For a container image, the lines make a new keyring, populate it as
 `cachyos-pacman-init.service` does, end the programs gpg left running and
 delete the private half.

 For a machine that boots, the script first fails, so no image is made, unless
 the service that makes the next keyring is enabled. It also orders the guest
 agent after that service: without the order, the agent may answer a first
 command while the keyring is still being made.

 @param maker - who makes the next keyring

 @returns shell lines

 @example
 ```ts
 pacmanKeyringRemovalLinesOf('image-build');
 ```
 */
export function pacmanKeyringRemovalLinesOf(maker: PacmanKeyringMaker,): readonly string[] {
  if (maker === 'image-build') {
    return [
      KEYRING_REMOVAL_LINE,
      'pacman-key --init',
      'pacman-key --populate archlinux cachyos',
      `gpgconf --homedir ${PACMAN_KEYRING_FOLDER} --kill all`,
      `rm --recursive --force ${PRIVATE_HALF_FOLDERS.join(' ',)}`,
    ];
  }
  return [
    `systemctl is-enabled --quiet ${KEYRING_SERVICE}`,
    `mkdir --parents ${GUEST_AGENT_DROP_IN_FOLDER}`,
    String.raw`printf '%s\n' '[Unit]' 'After=${KEYRING_SERVICE}' > ${GUEST_AGENT_DROP_IN_FOLDER}/mvm-pacman-keyring.conf`,
    KEYRING_REMOVAL_LINE,
  ];
}

//endregion Scripts
