/**
 The POSIX shell lines that prepare a plain Ubuntu 26.04 or plain CachyOS as
 root for the repository's dev tools: the system's packages, the archives the
 lock file pins, and the script assembled from those steps and the tool
 builders. Every component's install is guarded by its manifest entry, so a
 machine from a stored image installs only the components whose release or
 install lines differ.

 The digest is left as a placeholder so the caller can hash the script before
 writing the digest into the marker.

 @module
 */

import { shellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  DEV_TOOLS_BIN_DIR,
  DEV_TOOLS_DIGEST_PLACEHOLDER,
  DEV_TOOLS_DOWNLOAD_PATH,
  DEV_TOOLS_GIT_LFS_PREFIX,
  DEV_TOOLS_GIT_PREFIX,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_PODMAN_DIR,
  DEV_TOOLS_PWSH_DIR,
  DEV_TOOLS_ROOT,
  DEV_TOOLS_RUSTUP_CARGO_HOME,
  DEV_TOOLS_RUSTUP_HOME,
  DEV_TOOLS_RUSTUP_INIT_PATH,
} from './dev-tools-recipe-paths.ts';

import type { CompiledProgramRecipeEntries, } from './compiled-program-recipe.ts';
import {
  cargoShadowBuildFromMainLinesOf,
  cargoShadowInstallLinesOf,
  cargoShadowUseMainLinesOf,
} from './dev-tools-recipe-cargo-shadow.ts';
import {
  archiveInstallLinesOf,
  componentLinesOf,
} from './dev-tools-recipe-component-lines.ts';
import { lockComponentLinesOf, } from './dev-tools-recipe-lock-component-lines.ts';
import {
  pinnedToolsLinesOf,
  type PinnedToolsBinSourcedTool,
} from './dev-tools-recipe-pinned-tools-lines.ts';
import { orcaInstallLinesOf, } from './dev-tools-recipe-orca-lines.ts';
import { ORCA_RELEASE, } from './orca-release.ts';
import type { DevToolsRecipePins, } from './dev-tools-recipe-pins.ts';
import { devToolsAndroidLinesOf, } from './dev-tools-recipe-android.ts';
import {
  devToolsPackageCleanLinesOf,
  devToolsPackageInstallLinesOf,
  devToolsPackagesForNeedsOf,
  type DevToolsRecipeNeed,
  type DevToolsSystem,
} from './dev-tools-recipe-systems.ts';
import {
  gitBuildLinesOf,
  gitLfsLinesOf,
  linksLinesOf,
  rustLinesOf,
  systemGitCleanupLinesOf,
  systemGitPathLinesOf,
} from './dev-tools-recipe-tool-lines.ts';
import {
  guestAccountLinesOf,
  manifestLinesOf,
} from './dev-tools-recipe-guest-lines.ts';

//region Script

/**
 Builds the recipe's shell script with the digest still a placeholder.

 @param pins - releases, packages and components the script installs

 @param system - system whose package names, install command and cleaning differ

 @param compiledPrograms - finished archives to install instead of compiling, absent to compile

 @param needs - large tools the recipe was asked to install

 @param pinnedToolsBinSourced - bin-sourced lock rows the recipe installs from their own archives

 @returns one POSIX shell script ending nonzero when a step fails

 @example
 ```ts
 const template = devToolsRecipeTemplateOf({ pins, system: 'ubuntu' });
 ```
 */
export function devToolsRecipeTemplateOf({
  compiledPrograms,
  needs = [],
  pinnedToolsBinSourced = [],
  pins,
  system = 'ubuntu',
}: {
  readonly compiledPrograms?: CompiledProgramRecipeEntries;
  readonly needs?: readonly DevToolsRecipeNeed[];
  readonly pinnedToolsBinSourced?: readonly PinnedToolsBinSourcedTool[];
  readonly pins: DevToolsRecipePins;
  readonly system?: DevToolsSystem;
},): string {
  /**
   Rust release the toolchain folder names.
   */
  const { rust, } = pins;
  /**
   Rust release the toolchain folder names.
   */
  const { release: rustRelease, } = rust;
  /**
   Rust target triple the toolchain folder names.
   */
  const { target: rustTarget, } = rust;
  /**
   Toolchain's own executable folder.
   */
  const toolchainBin = `${DEV_TOOLS_RUSTUP_HOME}/toolchains/${rustRelease}-${rustTarget}/bin`;
  /**
   Destination fields of the compiled Git archive, when given.
   */
  const gitCompiled = compiledPrograms?.git;
  /**
   Destination fields of the compiled Git archive, when given.
   */
  const compiledGit = (gitCompiled === undefined) ? {} : { compiledSha256: gitCompiled.sha256, };
  /**
   Manifest value of each component: its release or package list and a digest
   of the lines that install it, so a changed way of installing the same
   release installs that component again.
   */
  const componentValues: Record<string, string> = {};
  /**
   cargo-shadow pin read without a member chain on one line.
   */
  const { cargoShadow, } = pins;
  /**
   System packages the recipe installs, including the asked-for large tools.
   */
  const packages = devToolsPackagesForNeedsOf({
    needs,
    system,
  },);
  /**
   Every line of the script, in order.
   */
  const lines: string[] = [
    '#!/bin/sh',
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    'export LC_ALL=C',
    'export HOME=/root',
    `dev_tools_digest='${DEV_TOOLS_DIGEST_PLACEHOLDER}'`,
    `if test -f ${DEV_TOOLS_MANIFEST_PATH} && test "$(head --lines=1 ${DEV_TOOLS_MANIFEST_PATH} 2>/dev/null || true)" = "digest=$dev_tools_digest"; then`,
    '  exit 0',
    'fi',
    'dev_tools_has() {',
    `  test -f ${DEV_TOOLS_MANIFEST_PATH} || return 1`,
    `  grep --fixed-strings --quiet --line-regexp -- "$1=$2" ${DEV_TOOLS_MANIFEST_PATH}`,
    '}',
    'link_tool() {',
    '  target="$1"',
    '  link="$2"',
    '  if test -L "$link" && test "$(readlink "$link")" = "$target"; then',
    '    return 0',
    '  fi',
    '  mkdir --parents "$(dirname "$link")"',
    '  ln --force --symbolic "$target" "$link"',
    '}',
    `mkdir --parents ${DEV_TOOLS_ROOT}`,
    ...componentLinesOf({
      body: devToolsPackageInstallLinesOf({
        packages,
        system,
      },),
      entries: { packages: packages.join(' ',), },
      remove: [],
      values: componentValues,
    },),
    ...(needs.includes('desktop',)
      ? componentLinesOf({
        body: orcaInstallLinesOf(),
        entries: { orca: ORCA_RELEASE, },
        remove: [],
        values: componentValues,
      },)
      : []),
    ...lockComponentLinesOf({
      componentValues,
      needs,
      pins,
    },),
    ...componentLinesOf({
      body: archiveInstallLinesOf({
        archivePath: DEV_TOOLS_DOWNLOAD_PATH,
        compressFlag: '--gzip',
        destination: DEV_TOOLS_PODMAN_DIR,
        release: pins.podman,
        stripComponents: 0,
      },),
      entries: { podman: pins.podman
        .release, },
      remove: [DEV_TOOLS_PODMAN_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...systemGitCleanupLinesOf(system,),
        ...gitBuildLinesOf({
          ...compiledGit,
          pins,
        },),
        ...systemGitPathLinesOf(system,),
      ],
      entries: { git: pins.git
        .release, },
      remove: [DEV_TOOLS_GIT_PREFIX,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: gitLfsLinesOf(pins,),
      entries: { 'git-lfs': pins.gitLfs
        .release, },
      remove: [DEV_TOOLS_GIT_LFS_PREFIX,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_PWSH_DIR,
          release: pins.pwsh,
          stripComponents: 0,
        },),
        `chmod 0755 ${DEV_TOOLS_PWSH_DIR}/pwsh`,
      ],
      entries: { pwsh: pins.pwsh
        .release, },
      remove: [DEV_TOOLS_PWSH_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: rustLinesOf(pins,),
      entries: {
        'rust': pins.rust
          .release,
        'rustup-init': pins.rustupInit
          .release,
      },
      remove: [
        DEV_TOOLS_RUSTUP_HOME,
        DEV_TOOLS_RUSTUP_CARGO_HOME,
      ],
      values: componentValues,
    },),
    ...(needs.includes('windows-target',)
      ? componentLinesOf({
        body: [
          `RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME} CARGO_HOME=${DEV_TOOLS_RUSTUP_CARGO_HOME} ${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/rustup target add x86_64-pc-windows-gnu`,
        ],
        entries: { 'windows-target': 'x86_64-pc-windows-gnu', },
        remove: [],
        values: componentValues,
      },)
      : []),
    ...devToolsAndroidLinesOf({
      needs,
      pins,
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...cargoShadowInstallLinesOf({ release: pins.cargoShadow, }),
        ...cargoShadowBuildFromMainLinesOf({
          release: pins.cargoShadow,
          rustRelease: rust.release,
          rustTarget: rust.target,
        },),
        ...cargoShadowUseMainLinesOf(),
      ],
      entries: { 'cargo-shadow': cargoShadow.release, },
      remove: [
        '/opt/mvm-dev-tools/cargo-shadow',
        '/opt/mvm-dev-tools/cargo-shadow-bin',
        '/opt/mvm-dev-tools/cargo-shadow-main',
        '/usr/local/sbin/cargo',
        '/usr/local/bin/cargo-shadow',
        '/etc/profile.d/mvm-dev-tools-cargo-shadow.sh',
      ],
      values: componentValues,
    },),
    `mkdir --parents ${DEV_TOOLS_BIN_DIR}`,
    `printf '%s\\n' '#!/bin/sh' 'export RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME}' 'program=${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/\${0##*/}' 'if test ! -x "$program"; then program=${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/rustup; fi' 'exec "$program" "$@"' > ${DEV_TOOLS_BIN_DIR}/rustup`,
    `chmod 0755 ${DEV_TOOLS_BIN_DIR}/rustup`,
    ...linksLinesOf(pins,),
    ...guestAccountLinesOf(),
    ...(needs.includes('pinned-tools',) ? pinnedToolsLinesOf(pinnedToolsBinSourced,) : []),
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH} ${DEV_TOOLS_RUSTUP_INIT_PATH}`,
    ...devToolsPackageCleanLinesOf(system,),
    ...manifestLinesOf({
      componentValues,
      needs,
      pins,
      system,
    },),
    `echo ${shellQuote(`mvm dev tools: prepared ${toolchainBin}`,)}`,
    '',
  ];
  return lines.join('\n',);
}

//endregion Script
