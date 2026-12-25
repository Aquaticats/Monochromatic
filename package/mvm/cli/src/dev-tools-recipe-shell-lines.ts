/**
 The POSIX shell lines that prepare a plain Ubuntu 24.04 or plain CachyOS as
 root for the repository's dev tools: the system's packages, the archives the
 lock file pins, and the script assembled from those steps and the tool
 builders.

 The digest is left as a placeholder so the caller can hash the script before
 writing the digest into the marker.

 @module
 */

import { createHash, } from 'node:crypto';

import {
  DEV_TOOLS_BIN_DIR,
  DEV_TOOLS_DIGEST_PLACEHOLDER,
  DEV_TOOLS_DOWNLOAD_PATH,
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
  DEV_TOOLS_ROOT,
  DEV_TOOLS_RUSTUP_CARGO_HOME,
  DEV_TOOLS_RUSTUP_HOME,
  DEV_TOOLS_RUSTUP_INIT_PATH,
} from './dev-tools-recipe-paths.ts';
import type { CompiledProgramRecipeEntries, } from './dev-tools-compiled-programs.ts';
import { cargoShadowInstallLinesOf, } from './dev-tools-recipe-cargo-shadow.ts';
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

//region Helpers

/**
 Lines that install one archive under a destination folder after checking its
 recorded sha256.

 @param archivePath - temporary archive path

 @param compressFlag - tar compression flag, `--gzip` or `--xz`

 @param destination - folder to unpack into

 @param release - release name, address and sha256

 @param stripComponents - leading archive folders to strip

 @returns shell lines

 @example
 ```ts
 archiveInstallLinesOf({ archivePath: '/root/mvm-dev-tools-download', compressFlag: '--gzip', destination: '/opt/mvm-dev-tools/node', release: pins.node, stripComponents: 1 });
 ```
 */
function archiveInstallLinesOf({
  archivePath,
  compressFlag,
  destination,
  release,
  stripComponents,
}: {
  readonly archivePath: string;
  readonly compressFlag: string;
  readonly destination: string;
  readonly release: {
    readonly release: string;
    readonly sha256: string;
    readonly url: string;
  };
  readonly stripComponents: number;
},): readonly string[] {
  return [
    `  echo ${quotedWord(`mvm dev tools: installing ${release.release}`,)}`,
    `  mkdir --parents ${destination}`,
    `  curl --fail --location --retry 2 --max-time 600 --output ${archivePath} ${release.url}`,
    String.raw`  printf '%s  %s\n' ${release.sha256} ${archivePath} | sha256sum --check --strict -`,
    `  tar --extract ${compressFlag} --file ${archivePath} --directory ${destination} --strip-components=${String(stripComponents,)}`,
    `  rm --force ${archivePath}`,
  ];
}

/**
 Lines that install one single binary release after checking its recorded
 sha256.

 @param archivePath - temporary download path

 @param destination - final binary path

 @param release - release name, address and sha256

 @returns shell lines

 @example
 ```ts
 binaryInstallLinesOf({ archivePath: '/root/mvm-dev-tools-download', destination: '/opt/mvm-dev-tools/pants/pants', release: pins.pants });
 ```
 */
function binaryInstallLinesOf({
  archivePath,
  destination,
  release,
}: {
  readonly archivePath: string;
  readonly destination: string;
  readonly release: {
    readonly release: string;
    readonly sha256: string;
    readonly url: string;
  };
},): readonly string[] {
  return [
    `  echo ${quotedWord(`mvm dev tools: installing ${release.release}`,)}`,
    `  mkdir --parents ${destination.slice(
      0,
      destination.lastIndexOf('/',),
    )}`,
    `  curl --fail --location --retry 2 --max-time 600 --output ${archivePath} ${release.url}`,
    String.raw`  printf '%s  %s\n' ${release.sha256} ${archivePath} | sha256sum --check --strict -`,
    `  install --mode=0755 ${archivePath} ${destination}`,
    `  rm --force ${archivePath}`,
  ];
}

//endregion Helpers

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
   Toolchain's own executable folder.
   */
  const toolchainBin = `${DEV_TOOLS_RUSTUP_HOME}/toolchains/${pins.rust
    .release}-x86_64-unknown-linux-gnu/bin`;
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
   Digest of one component's own install lines and removals.

   @param body - shell lines that install the component

   @param remove - folders or links that go before reinstalling it

   @returns short hexadecimal digest
   */
  function componentDigestOf({
    body,
    remove,
  }: {
    readonly body: readonly string[];
    readonly remove: readonly string[];
  },): string {
    return createHash('sha256',)
      .update(JSON.stringify({ body, remove, },),)
      .digest('hex',)
      .slice(0, 16,);
  }
  /**
   One component's install block, skipped only when the manifest already holds
   both its release and the digest of its install lines.

   @param marker - manifest key the component is recorded under

   @param value - release or package list this recipe installs

   @param remove - folders or links that go before reinstalling the component

   @param body - shell lines that install the component

   @returns the guarded lines
   */
  function componentLinesOf({
    body,
    marker,
    remove,
    value,
  }: {
    readonly body: readonly string[];
    readonly marker: string;
    readonly remove: readonly string[];
    readonly value: string;
  },): readonly string[] {
    /**
     Manifest value of this component, naming its release and install lines.
     */
    const counted = `${value}:${componentDigestOf({ body, remove, },)}`;
    componentValues[marker] = counted;
    return [
      `if ! dev_tools_has ${quotedWord(marker,)} ${quotedWord(counted,)}; then`,
      ...remove.map(function removeLine(path,) {
        return `  rm --recursive --force ${path}`;
      },),
      ...body,
      'fi',
    ];
  }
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
      marker: 'packages',
      remove: [],
      value: devToolsPackagesOf(system,)
        .join(' ',),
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
      marker: 'node',
      remove: [DEV_TOOLS_NODE_DIR,],
      value: pins.node
        .release,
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
      marker: 'pnpm',
      remove: [DEV_TOOLS_PNPM_DIR,],
      value: pins.pnpm
        .release,
    },),
    ...componentLinesOf({
      body: binaryInstallLinesOf({
        archivePath: DEV_TOOLS_DOWNLOAD_PATH,
        destination: `${DEV_TOOLS_PANTS_DIR}/pants`,
        release: pins.pants,
      },),
      marker: 'pants',
      remove: [DEV_TOOLS_PANTS_DIR,],
      value: pins.pants
        .release,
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
      marker: 'monochromatic-lint',
      remove: [DEV_TOOLS_LINTER_DIR,],
      value: pins.linter
        .release,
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
      marker: 'cargo-nextest',
      remove: [DEV_TOOLS_NEXTEST_DIR,],
      value: pins.nextest
        .release,
    },),
    ...componentLinesOf({
      body: cargoShadowInstallLinesOf({ release: pins.cargoShadow, }),
      marker: 'cargo-shadow',
      remove: [
        '/opt/mvm-dev-tools/cargo-shadow',
        '/opt/mvm-dev-tools/cargo-shadow-bin',
        '/usr/local/sbin/cargo',
        '/usr/local/bin/cargo-shadow',
        '/etc/profile.d/mvm-dev-tools-cargo-shadow.sh',
      ],
      value: pins.cargoShadow
        .release,
    },),
    ...componentLinesOf({
      body: archiveInstallLinesOf({
        archivePath: DEV_TOOLS_DOWNLOAD_PATH,
        compressFlag: '--gzip',
        destination: DEV_TOOLS_PODMAN_DIR,
        release: pins.podman,
        stripComponents: 0,
      },),
      marker: 'podman',
      remove: [DEV_TOOLS_PODMAN_DIR,],
      value: pins.podman
        .release,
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
      marker: 'git',
      remove: [DEV_TOOLS_GIT_PREFIX,],
      value: pins.git
        .release,
    },),
    ...componentLinesOf({
      body: gitLfsLinesOf(pins,),
      marker: 'git-lfs',
      remove: [DEV_TOOLS_GIT_LFS_PREFIX,],
      value: pins.gitLfs
        .release,
    },),
    ...componentLinesOf({
      body: opensshBuildLinesOf({
        ...compiledOpenssh,
        pins,
      },),
      marker: 'openssh',
      remove: [DEV_TOOLS_OPENSSH_PREFIX,],
      value: pins.openssh
        .release,
    },),
    ...(function rustComponentLinesOf(): readonly string[] {
      /**
       Lines that install rustup and the locked Rust toolchain.
       */
      const body = rustLinesOf(pins,);
      /**
       Folders the installer replaces.
       */
      const remove = [DEV_TOOLS_RUSTUP_HOME, DEV_TOOLS_RUSTUP_CARGO_HOME,];
      /**
       Digest of rustup and Rust together, since one list installs both.
       */
      const digest = componentDigestOf({ body, remove, },);
      /**
       Manifest values naming both releases and their install lines.
       */
      const rustValue = `${pins.rust.release}:${digest}`;
      /**
       Manifest value of rustup-init.
       */
      const rustupInitValue = `${pins.rustupInit.release}:${digest}`;
      componentValues.rust = rustValue;
      componentValues['rustup-init'] = rustupInitValue;
      return [
        `if ! { dev_tools_has ${quotedWord('rust',)} ${quotedWord(rustValue,)} && dev_tools_has ${quotedWord('rustup-init',)} ${quotedWord(rustupInitValue,)}; }; then`,
        ...remove.map(function removeLine(path,) {
          return `  rm --recursive --force ${path}`;
        },),
        ...body,
        'fi',
      ];
    })(),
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
