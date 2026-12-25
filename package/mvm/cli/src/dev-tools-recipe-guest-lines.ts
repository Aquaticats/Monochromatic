/**
 The recipe's guest account, machine-trace removal and manifest shell lines.

 @module
 */

import {
  DEV_TOOLS_DIGEST_PLACEHOLDER,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_ROOT,
} from './dev-tools-recipe-paths.ts';
import type { DevToolsRecipePins, } from './dev-tools-recipe-pins.ts';
import {
  devToolsPackagesOf,
  type DevToolsSystem,
} from './dev-tools-recipe-systems.ts';
import {
  pacmanKeyringRemovalLinesOf,
  type PacmanKeyringMaker,
} from './pacman-keyring.ts';
import { quotedWord, } from './dev-tools-recipe-tool-lines.ts';

//region Helpers

/**
 Lines that let the image's login account run rootless Podman and make the
 shared tools readable by every account.

 @returns shell lines

 @example
 ```ts
 guestAccountLinesOf();
 ```
 */
export function guestAccountLinesOf(): readonly string[] {
  return [
    'if id ubuntu >/dev/null 2>&1; then',
    '  for subid_file in /etc/subuid /etc/subgid; do',
    String.raw`    if ! grep --quiet '^ubuntu:' "$subid_file" 2>/dev/null; then`,
    String.raw`      printf '%s\n' 'ubuntu:100000:65536' >> "$subid_file"`,
    '    fi',
    '  done',
    'fi',
    String.raw`printf '%s\n' 'kernel.apparmor_restrict_unprivileged_userns=0' > /etc/sysctl.d/99-mvm-dev-tools.conf`,
    'sysctl --quiet --write kernel.apparmor_restrict_unprivileged_userns=0 >/dev/null 2>&1 || true',
    `chmod --recursive a+rX ${DEV_TOOLS_ROOT}`,
  ];
}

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
    'rm --force /root/.bash_history /home/*/.bash_history',
    'rm --recursive --force /root/.ssh /home/*/.ssh',
    'rm --recursive --force /var/lib/cloud/instances /var/lib/cloud/data /var/lib/cloud/sem',
    'rm --force /var/log/cloud-init.log /var/log/cloud-init-output.log',
    ...((pacmanKeyringMadeBy === undefined) ? [] : pacmanKeyringRemovalLinesOf(pacmanKeyringMadeBy,)),
    'sync',
    '',
  ];
}

/**
 Lines that write the manifest naming the digest and every release held, after
 every install step succeeded.

 @param pins - recipe pins

 @param system - system whose package list the marker names

 @param componentValues - manifest values of components whose install lines carry a digest, by manifest key

 @returns shell lines

 @example
 ```ts
 manifestLinesOf({ componentValues: {}, pins, system: 'ubuntu' });
 ```
 */
export function manifestLinesOf({
  componentValues = {},
  pins,
  system = 'ubuntu',
}: {
  readonly componentValues?: Readonly<Record<string, string>>;
  readonly pins: DevToolsRecipePins;
  readonly system?: DevToolsSystem;
},): readonly string[] {
  /**
   Manifest value of one component: its recorded value when the recipe gave
   one, else its release or package list, which an older image names without
   install-line digest and so installs that component once again.
   */
  function valueOf({
    key,
    release,
  }: {
    readonly key: string;
    readonly release: string;
  },): string {
    /**
     Value the recipe recorded for this component, when it recorded one.
     */
    const recorded = componentValues[key];
    return (recorded === undefined) ? `${key}=${release}` : `${key}=${recorded}`;
  }
  return [
    '{',
    String.raw`  printf '%s\n' 'digest=${DEV_TOOLS_DIGEST_PLACEHOLDER}'`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'node', release: pins.node.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'pnpm', release: pins.pnpm.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'pants', release: pins.pants.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'monochromatic-lint', release: pins.linter.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'cargo-nextest', release: pins.nextest.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'cargo-shadow', release: pins.cargoShadow.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'rust', release: pins.rust.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'rustup-init', release: pins.rustupInit.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'podman', release: pins.podman.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'git', release: pins.git.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'git-lfs', release: pins.gitLfs.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'openssh', release: pins.openssh.release, },),)}`,
    String.raw`  printf '%s\n' ${quotedWord(valueOf({ key: 'packages', release: devToolsPackagesOf(system,).join(' ',), },),)}`,
    `} > ${DEV_TOOLS_MANIFEST_PATH}`,
    `chmod 0644 ${DEV_TOOLS_MANIFEST_PATH}`,
  ];
}

//endregion Helpers
