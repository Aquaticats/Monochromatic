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

import {
  DEV_TOOLS_AGE_DIR,
  DEV_TOOLS_BIN_DIR,
  DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR,
  DEV_TOOLS_DIGEST_PLACEHOLDER,
  DEV_TOOLS_DOWNLOAD_PATH,
  DEV_TOOLS_FILE_ENFORCER_DIR,
  DEV_TOOLS_GIT_LFS_PREFIX,
  DEV_TOOLS_GIT_PREFIX,
  DEV_TOOLS_LINTER_DIR,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_NEXTEST_DIR,
  DEV_TOOLS_NODE_DIR,
  DEV_TOOLS_OPENSSH_PREFIX,
  DEV_TOOLS_PANTS_DIR,
  DEV_TOOLS_PNPM_DIR,
  DEV_TOOLS_PODMAN_DIR,
  DEV_TOOLS_PWSH_DIR,
  DEV_TOOLS_RIPGREP_DIR,
  DEV_TOOLS_ROOT,
  DEV_TOOLS_RUSTUP_CARGO_HOME,
  DEV_TOOLS_RUSTUP_HOME,
  DEV_TOOLS_RUSTUP_INIT_PATH,
  DEV_TOOLS_SLINT_VIEWER_DIR,
  DEV_TOOLS_SOPS_DIR,
} from './dev-tools-recipe-paths.ts';
import type { CompiledProgramRecipeEntries, } from './dev-tools-compiled-programs.ts';
import { cargoShadowInstallLinesOf, } from './dev-tools-recipe-cargo-shadow.ts';
import {
  archiveInstallLinesOf,
  binaryInstallLinesOf,
  componentLinesOf,
} from './dev-tools-recipe-component-lines.ts';
import type { DevToolsRecipePins, } from './dev-tools-recipe-pins.ts';
import {
  devToolsPackageCleanLinesOf,
  devToolsPackageInstallLinesOf,
  devToolsPackagesOf,
  type DevToolsSystem,
} from './dev-tools-recipe-systems.ts';
import {
  gitBuildLinesOf,
  gitLfsLinesOf,
  linksLinesOf,
  opensshBuildLinesOf,
  quotedWord,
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

 @returns one POSIX shell script ending nonzero when a step fails

 @example
 ```ts
 const template = devToolsRecipeTemplateOf({ pins, system: 'ubuntu' });
 ```
 */
export function devToolsRecipeTemplateOf({
  compiledPrograms,
  pins,
  system = 'ubuntu',
}: {
  readonly compiledPrograms?: CompiledProgramRecipeEntries;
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
   Destination fields of the compiled OpenSSH archive, when given.
   */
  const opensshCompiled = compiledPrograms?.openssh;
  /**
   Destination fields of the compiled OpenSSH archive, when given.
   */
  const compiledOpenssh = (opensshCompiled === undefined) ? {} : { compiledSha256: opensshCompiled.sha256, };
  /**
   Manifest value of each component: its release or package list and a digest
   of the lines that install it, so a changed way of installing the same
   release installs that component again.
   */
  const componentValues: Record<string, string> = {};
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
      body: devToolsPackageInstallLinesOf(system,),
      entries: { packages: devToolsPackagesOf(system,)
        .join(' ',), },
      remove: [],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        `echo ${quotedWord(`mvm dev tools: installing node ${pins.node
          .release}`,)}`,
        `mkdir --parents ${DEV_TOOLS_NODE_DIR}`,
        `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.node
          .url}`,
        String.raw`printf '%s  %s\n' ${pins.node
          .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
        `tar --extract --gzip --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory ${DEV_TOOLS_NODE_DIR} --strip-components=1`,
        `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
      ],
      entries: { node: pins.node
        .release, },
      remove: [DEV_TOOLS_NODE_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_PNPM_DIR,
          release: pins.pnpm,
          stripComponents: 0,
        },),
        `chmod 0755 ${DEV_TOOLS_PNPM_DIR}/pnpm`,
      ],
      entries: { pnpm: pins.pnpm
        .release, },
      remove: [DEV_TOOLS_PNPM_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: binaryInstallLinesOf({
        archivePath: DEV_TOOLS_DOWNLOAD_PATH,
        destination: `${DEV_TOOLS_PANTS_DIR}/pants`,
        release: pins.pants,
      },),
      entries: { pants: pins.pants
        .release, },
      remove: [DEV_TOOLS_PANTS_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_LINTER_DIR,
          release: pins.linter,
          stripComponents: 1,
        },),
        `chmod 0755 ${DEV_TOOLS_LINTER_DIR}/monochromatic-lint`,
      ],
      entries: { 'monochromatic-lint': pins.linter
        .release, },
      remove: [DEV_TOOLS_LINTER_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_AGE_DIR,
          release: pins.age,
          stripComponents: 1,
        },),
        `chmod 0755 ${DEV_TOOLS_AGE_DIR}/age ${DEV_TOOLS_AGE_DIR}/age-keygen`,
        `${DEV_TOOLS_AGE_DIR}/age --version >/dev/null`,
        `${DEV_TOOLS_AGE_DIR}/age-keygen --version >/dev/null`,
      ],
      entries: { 'age': pins.age
        .release, },
      remove: [DEV_TOOLS_AGE_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_FILE_ENFORCER_DIR,
          release: pins.fileEnforcer,
          stripComponents: 1,
        },),
        `chmod 0755 ${DEV_TOOLS_FILE_ENFORCER_DIR}/file-enforcer`,
        `${DEV_TOOLS_FILE_ENFORCER_DIR}/file-enforcer --version >/dev/null`,
      ],
      entries: { 'file-enforcer': pins.fileEnforcer
        .release, },
      remove: [DEV_TOOLS_FILE_ENFORCER_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        `echo ${quotedWord(`mvm dev tools: installing slint-viewer ${pins.slintViewer
          .release}`,)}`,
        `mkdir --parents ${DEV_TOOLS_SLINT_VIEWER_DIR} ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}`,
        `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.cargoBinstall
          .url}`,
        String.raw`printf '%s  %s\n' ${pins.cargoBinstall
          .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
        `tar --extract --gzip --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR} --strip-components=0`,
        `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
        `chmod 0755 ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cargo-binstall`,
        `CARGO_HOME=${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cargo-home XDG_CACHE_HOME=${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cache ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}/cargo-binstall --no-confirm --disable-strategies compile,quick-install --version ${quotedWord(pins.slintViewer
          .release,)} --root ${DEV_TOOLS_SLINT_VIEWER_DIR} slint-viewer`,
        `rm --recursive --force ${DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR}`,
        `chmod 0755 ${DEV_TOOLS_SLINT_VIEWER_DIR}/bin/slint-viewer`,
        `${DEV_TOOLS_SLINT_VIEWER_DIR}/bin/slint-viewer --version >/dev/null`,
      ],
      entries: { 'slint-viewer': pins.slintViewer
        .release, },
      remove: [DEV_TOOLS_SLINT_VIEWER_DIR, DEV_TOOLS_CARGO_BINSTALL_TEMP_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...binaryInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          destination: `${DEV_TOOLS_SOPS_DIR}/sops`,
          release: pins.sops,
        },),
        `${DEV_TOOLS_SOPS_DIR}/sops --version >/dev/null`,
      ],
      entries: { 'sops': pins.sops
        .release, },
      remove: [DEV_TOOLS_SOPS_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_RIPGREP_DIR,
          release: pins.ripgrep,
          stripComponents: 1,
        },),
        `chmod 0755 ${DEV_TOOLS_RIPGREP_DIR}/rg`,
        `${DEV_TOOLS_RIPGREP_DIR}/rg --version >/dev/null`,
      ],
      entries: { 'ripgrep': pins.ripgrep
        .release, },
      remove: [DEV_TOOLS_RIPGREP_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: [
        ...archiveInstallLinesOf({
          archivePath: DEV_TOOLS_DOWNLOAD_PATH,
          compressFlag: '--gzip',
          destination: DEV_TOOLS_NEXTEST_DIR,
          release: pins.nextest,
          stripComponents: 0,
        },),
        `chmod 0755 ${DEV_TOOLS_NEXTEST_DIR}/cargo-nextest`,
      ],
      entries: { 'cargo-nextest': pins.nextest
        .release, },
      remove: [DEV_TOOLS_NEXTEST_DIR,],
      values: componentValues,
    },),
    ...componentLinesOf({
      body: cargoShadowInstallLinesOf({ release: pins.cargoShadow, }),
      entries: { 'cargo-shadow': pins.cargoShadow
        .release, },
      remove: [
        '/opt/mvm-dev-tools/cargo-shadow',
        '/opt/mvm-dev-tools/cargo-shadow-bin',
        '/usr/local/sbin/cargo',
        '/usr/local/bin/cargo-shadow',
        '/etc/profile.d/mvm-dev-tools-cargo-shadow.sh',
      ],
      values: componentValues,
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
      body: opensshBuildLinesOf({
        ...compiledOpenssh,
        pins,
      },),
      entries: { openssh: pins.openssh
        .release, },
      remove: [DEV_TOOLS_OPENSSH_PREFIX,],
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
    `mkdir --parents ${DEV_TOOLS_BIN_DIR}`,
    `printf '%s\\n' '#!/bin/sh' 'export RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME}' 'exec ${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/rustup "$@"' > ${DEV_TOOLS_BIN_DIR}/rustup`,
    `chmod 0755 ${DEV_TOOLS_BIN_DIR}/rustup`,
    ...linksLinesOf(pins,),
    ...guestAccountLinesOf(),
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH} ${DEV_TOOLS_RUSTUP_INIT_PATH}`,
    ...devToolsPackageCleanLinesOf(system,),
    ...manifestLinesOf({
      componentValues,
      pins,
      system,
    },),
    `echo ${quotedWord(`mvm dev tools: prepared ${toolchainBin}`,)}`,
    '',
  ];
  return lines.join('\n',);
}

//endregion Script
