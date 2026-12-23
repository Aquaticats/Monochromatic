/**
 The POSIX shell lines that prepare a plain Ubuntu 24.04 as root for the
 repository's dev tools: Ubuntu packages, the archives the lock file pins, and
 the script assembled from those steps and the tool builders.

 The digest is left as a placeholder so the caller can hash the script before
 writing the digest into the marker.

 @module
 */

import {
  DEV_TOOLS_BIN_DIR,
  DEV_TOOLS_DIGEST_PLACEHOLDER,
  DEV_TOOLS_DOWNLOAD_PATH,
  DEV_TOOLS_LINTER_DIR,
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_NEXTEST_DIR,
  DEV_TOOLS_NODE_DIR,
  DEV_TOOLS_PANTS_DIR,
  DEV_TOOLS_PNPM_DIR,
  DEV_TOOLS_PODMAN_DIR,
  DEV_TOOLS_ROOT,
  DEV_TOOLS_RUSTUP_CARGO_HOME,
  DEV_TOOLS_RUSTUP_HOME,
  DEV_TOOLS_RUSTUP_INIT_PATH,
} from './dev-tools-recipe-paths.ts';
import {
  DEV_TOOLS_PACKAGES,
  type DevToolsRecipePins,
} from './dev-tools-recipe-pins.ts';
import {
  gitBuildLinesOf,
  gitLfsLinesOf,
  guestAccountLinesOf,
  linksLinesOf,
  manifestLinesOf,
  opensshBuildLinesOf,
  quotedWord,
  rustLinesOf,
} from './dev-tools-recipe-tool-lines.ts';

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

/**
 Lines that check which Ubuntu packages are missing and install only those.

 @param packages - package names

 @returns shell lines

 @example
 ```ts
 packagesLinesOf(DEV_TOOLS_PACKAGES);
 ```
 */
function packagesLinesOf(packages: readonly string[],): readonly string[] {
  return [
    "missing_packages=''",
    `for package in ${packages.join(' ',)}; do`,
    "  if ! dpkg-query --list \"$package\" 2>/dev/null | grep --quiet '^ii'; then",
    '    missing_packages="$missing_packages $package"',
    '  fi',
    'done',
    "if test \"$missing_packages\" != ''; then",
    '  echo "mvm dev tools: installing Ubuntu packages$missing_packages"',
    '  if command -v systemctl >/dev/null 2>&1; then',
    '    systemctl mask --now unattended-upgrades.service apt-daily.service apt-daily-upgrade.service apt-daily.timer apt-daily-upgrade.timer >/dev/null 2>&1 || true',
    '  fi',
    '  if command -v fuser >/dev/null 2>&1; then',
    "    timeout 300 sh -c 'while fuser /var/lib/dpkg/lock-frontend >/dev/null 2>&1; do sleep 2; done' || true",
    '  fi',
    '  apt-get --option Acquire::Retries=2 update',
    '  apt-get --option Acquire::Retries=2 --yes --no-install-recommends install $missing_packages',
    'fi',
  ];
}

//endregion Helpers

//region Script

/**
 Builds the recipe's shell script with the digest still a placeholder.

 @param pins - releases, packages and components the script installs

 @returns one POSIX shell script ending nonzero when a step fails

 @example
 ```ts
 const template = devToolsRecipeTemplateOf(pins);
 ```
 */
export function devToolsRecipeTemplateOf(pins: DevToolsRecipePins,): string {
  /**
   Toolchain's own executable folder.
   */
  const toolchainBin = `${DEV_TOOLS_RUSTUP_HOME}/toolchains/${pins.rust
    .release}-x86_64-unknown-linux-gnu/bin`;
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
    `mkdir --parents ${DEV_TOOLS_ROOT}`,
    'rm --recursive --force /opt/mvm-dev-tools/node /opt/mvm-dev-tools/pnpm /opt/mvm-dev-tools/pants /opt/mvm-dev-tools/linter /opt/mvm-dev-tools/podman /opt/mvm-dev-tools/git /opt/mvm-dev-tools/git-lfs /opt/mvm-dev-tools/openssh /opt/mvm-dev-tools/rustup /opt/mvm-dev-tools/rustup-cargo /opt/mvm-dev-tools/cargo-nextest /opt/mvm-dev-tools/bin',
    'rm --force /opt/mvm-dev-tools/manifest',
    ...packagesLinesOf(DEV_TOOLS_PACKAGES,),
    `echo ${quotedWord(`mvm dev tools: installing node ${pins.node
      .release}`,)}`,
    `mkdir --parents ${DEV_TOOLS_NODE_DIR}`,
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.node
      .url}`,
    String.raw`printf '%s  %s\n' ${pins.node
      .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
    `tar --extract --gzip --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory ${DEV_TOOLS_NODE_DIR} --strip-components=1`,
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
    ...archiveInstallLinesOf({
      archivePath: DEV_TOOLS_DOWNLOAD_PATH,
      compressFlag: '--gzip',
      destination: DEV_TOOLS_PNPM_DIR,
      release: pins.pnpm,
      stripComponents: 0,
    },),
    `chmod 0755 ${DEV_TOOLS_PNPM_DIR}/pnpm`,
    ...binaryInstallLinesOf({
      archivePath: DEV_TOOLS_DOWNLOAD_PATH,
      destination: `${DEV_TOOLS_PANTS_DIR}/pants`,
      release: pins.pants,
    },),
    ...archiveInstallLinesOf({
      archivePath: DEV_TOOLS_DOWNLOAD_PATH,
      compressFlag: '--gzip',
      destination: DEV_TOOLS_LINTER_DIR,
      release: pins.linter,
      stripComponents: 1,
    },),
    `chmod 0755 ${DEV_TOOLS_LINTER_DIR}/monochromatic-lint`,
    ...archiveInstallLinesOf({
      archivePath: DEV_TOOLS_DOWNLOAD_PATH,
      compressFlag: '--gzip',
      destination: DEV_TOOLS_NEXTEST_DIR,
      release: pins.nextest,
      stripComponents: 0,
    },),
    `chmod 0755 ${DEV_TOOLS_NEXTEST_DIR}/cargo-nextest`,
    ...archiveInstallLinesOf({
      archivePath: DEV_TOOLS_DOWNLOAD_PATH,
      compressFlag: '--gzip',
      destination: DEV_TOOLS_PODMAN_DIR,
      release: pins.podman,
      stripComponents: 0,
    },),
    ...gitBuildLinesOf(pins,),
    ...gitLfsLinesOf(pins,),
    ...opensshBuildLinesOf(pins,),
    ...rustLinesOf(pins,),
    `mkdir --parents ${DEV_TOOLS_BIN_DIR}`,
    `printf '%s\\n' '#!/bin/sh' 'export RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME}' 'exec ${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/rustup "$@"' > ${DEV_TOOLS_BIN_DIR}/rustup`,
    `chmod 0755 ${DEV_TOOLS_BIN_DIR}/rustup`,
    ...linksLinesOf(pins,),
    ...guestAccountLinesOf(),
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH} ${DEV_TOOLS_RUSTUP_INIT_PATH}`,
    'apt-get --option Acquire::Retries=2 clean',
    'rm --recursive --force /var/lib/apt/lists/*',
    ...manifestLinesOf(pins,),
    `echo ${quotedWord(`mvm dev tools: prepared ${toolchainBin}`,)}`,
    '',
  ];
  return lines.join('\n',);
}

//endregion Script
