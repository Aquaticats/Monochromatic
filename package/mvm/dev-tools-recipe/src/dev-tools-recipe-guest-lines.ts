/**
 The recipe's guest account and manifest shell lines.

 @module
 */

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  DEV_TOOLS_DIGEST_PLACEHOLDER,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_ROOT,
} from './dev-tools-recipe-paths.ts';
import { ORCA_RELEASE, } from './orca-release.ts';
import type { DevToolsRecipePins, } from './dev-tools-recipe-pins.ts';
import {
  devToolsPackagesForNeedsOf,
  type DevToolsRecipeNeed,
  type DevToolsSystem,
} from './dev-tools-recipe-systems.ts';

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
    ...((needs.includes('java',)
      || needs.includes('android',)
      || needs.includes('android-ndk',))
      ? {
        java: pins.java
          .release,
      }
      : {}),
    ...((needs.includes('android',)
      || needs.includes('android-ndk',))
      ? {
        'android-sdk': pins.androidSdk
          .release,
      }
      : {}),
    ...(needs.includes('android-ndk',)
      ? {
        'android-ndk': 'highest-on-github',
        'cargo-ndk': pins.cargoNdk
          .release,
      }
      : {}),
    'podman': pins.podman
      .release,
    'git': pins.git
      .release,
    'git-lfs': pins.gitLfs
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
    ...(needs.includes('desktop',) ? { orca: ORCA_RELEASE, } : {}),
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
        return String.raw`  printf '%s\n' ${shellQuote(`${key}=${componentValues[key] ?? release}`,)}`;
      },),
    `} > ${DEV_TOOLS_MANIFEST_PATH}`,
    `chmod 0644 ${DEV_TOOLS_MANIFEST_PATH}`,
  ];
}

//endregion Helpers
