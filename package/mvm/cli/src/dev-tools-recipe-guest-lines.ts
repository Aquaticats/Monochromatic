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
  devToolsPackagesForNeedsOf,
  type DevToolsRecipeNeed,
  type DevToolsSystem,
} from './dev-tools-recipe-systems.ts';
import {
  pacmanKeyringRemovalLinesOf,
  type PacmanKeyringMaker,
} from './pacman-keyring.ts';
import { quotedWord, } from './dev-tools-recipe-tool-lines.ts';
import { SHELL_HISTORY_LOCATIONS, } from './shell-history-locations.ts';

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
 Lines that write the manifest naming the digest and every release held, after
 every install step succeeded.

 @param pins - recipe pins

 @param needs - large tools the recipe was asked to install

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
  needs = [],
  pins,
  system = 'ubuntu',
}: {
  readonly componentValues?: Readonly<Record<string, string>>;
  readonly needs?: readonly DevToolsRecipeNeed[];
  readonly pins: DevToolsRecipePins;
  readonly system?: DevToolsSystem;
},): readonly string[] {
  /**
   Release of each component, or the package list, by manifest key, in the
   order the manifest names them.
   */
  const releases: Readonly<Record<string, string>> = {
    'node': pins.node
      .release,
    'pnpm': pins.pnpm
      .release,
    'pants': pins.pants
      .release,
    'monochromatic-lint': pins.linter
      .release,
    'git-policy-cli': pins.gitPolicyCli
      .release,
    'cargo-nextest': pins.nextest
      .release,
    'cargo-shadow': pins.cargoShadow
      .release,
    'rust': pins.rust
      .release,
    'rustup-init': pins.rustupInit
      .release,
    'podman': pins.podman
      .release,
    'git': pins.git
      .release,
    'git-lfs': pins.gitLfs
      .release,
    'openssh': pins.openssh
      .release,
    'pwsh': pins.pwsh
      .release,
    'age': pins.age
      .release,
    'file-enforcer': pins.fileEnforcer
      .release,
    'slint-viewer': pins.slintViewer
      .release,
    'dylint-link': pins.dylintLink
      .release,
    'sops': pins.sops
      .release,
    'ripgrep': pins.ripgrep
      .release,
    'packages': devToolsPackagesForNeedsOf({
      needs,
      system,
    },)
      .join(' ',),
  };
  return [
    '{',
    String.raw`  printf '%s\n' 'digest=${DEV_TOOLS_DIGEST_PLACEHOLDER}'`,
    ...Object.entries(releases,)
      .map(function manifestLineOf([key, release,]: readonly [
        string,
        string
      ],) {
        // The value the recipe recorded names the release and a digest of the install lines. Without one the release
        // alone stands here, as in an older image, and the next preparation installs that component once more.
        return String.raw`  printf '%s\n' ${quotedWord(`${key}=${componentValues[key] ?? release}`,)}`;
      },),
    `} > ${DEV_TOOLS_MANIFEST_PATH}`,
    `chmod 0644 ${DEV_TOOLS_MANIFEST_PATH}`,
  ];
}

//endregion Helpers
