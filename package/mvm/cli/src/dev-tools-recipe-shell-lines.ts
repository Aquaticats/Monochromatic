/**
 The POSIX shell lines that prepare a plain Ubuntu 24.04 as root for the
 repository's dev tools: Ubuntu packages, the binaries the lock file pins, Git
 and OpenSSH built from source, links in `/usr/local/bin`, and the marker file
 that names the digest and every release.

 The digest is left as a placeholder so the caller can hash the script before
 writing the digest into the marker.

 @module
 */

import {
  DEV_TOOLS_MANIFEST_PATH,
  DEV_TOOLS_PACKAGES,
  DEV_TOOLS_ROOT,
  type DevToolsRecipePins,
} from './dev-tools-recipe-pins.ts';

//region Constants

/**
 Placeholder the caller replaces with the recipe digest.
 */
export const DEV_TOOLS_DIGEST_PLACEHOLDER = '__MVM_DEV_TOOLS_DIGEST__';

/**
 Folder holding the Node release.
 */
export const DEV_TOOLS_NODE_DIR: string = `${DEV_TOOLS_ROOT}/node`;

/**
 Folder holding the pnpm binary.
 */
export const DEV_TOOLS_PNPM_DIR: string = `${DEV_TOOLS_ROOT}/pnpm`;

/**
 Folder holding the Pants binary.
 */
export const DEV_TOOLS_PANTS_DIR: string = `${DEV_TOOLS_ROOT}/pants`;

/**
 Folder holding the repository linter.
 */
export const DEV_TOOLS_LINTER_DIR: string = `${DEV_TOOLS_ROOT}/linter`;

/**
 Folder holding the static podman archive contents.
 */
export const DEV_TOOLS_PODMAN_DIR: string = `${DEV_TOOLS_ROOT}/podman`;

/**
 Folder inside the podman archive.
 */
export const DEV_TOOLS_PODMAN_ARCHIVE: string = `${DEV_TOOLS_PODMAN_DIR}/podman-linux-amd64`;

/**
 Prefix Git is built and installed into.
 */
export const DEV_TOOLS_GIT_PREFIX: string = `${DEV_TOOLS_ROOT}/git`;

/**
 Prefix git-lfs is installed into.
 */
export const DEV_TOOLS_GIT_LFS_PREFIX: string = `${DEV_TOOLS_ROOT}/git-lfs`;

/**
 Prefix OpenSSH is built and installed into.
 */
export const DEV_TOOLS_OPENSSH_PREFIX: string = `${DEV_TOOLS_ROOT}/openssh`;

/**
 Shared rustup home holding the Rust toolchain.
 */
export const DEV_TOOLS_RUSTUP_HOME: string = `${DEV_TOOLS_ROOT}/rustup`;

/**
 Folder holding rustup's own shims, not any account's Cargo folder.
 */
export const DEV_TOOLS_RUSTUP_CARGO_HOME: string = `${DEV_TOOLS_ROOT}/rustup-cargo`;

/**
 Folder holding the `cargo-nextest` binary.
 */
export const DEV_TOOLS_NEXTEST_DIR: string = `${DEV_TOOLS_ROOT}/cargo-nextest`;

/**
 Folder holding the recipe's own wrapper scripts.
 */
export const DEV_TOOLS_BIN_DIR: string = `${DEV_TOOLS_ROOT}/bin`;

/**
 Temporary archive path the recipe downloads into and removes after each step.
 */
export const DEV_TOOLS_DOWNLOAD_PATH = '/root/mvm-dev-tools-download';

//endregion Constants

//region Helpers

/**
 One shell word quoted so the shell reads it back as itself alone.

 @param word - shell word

 @returns shell word in single quotes

 @example
 ```ts
 quotedWord(`it's`); // `'it'\\''s'`
 ```
 */
function quotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 The folder a release unpacks into, named by release so a rebuild replaces it.

 @param base - folder the release belongs in

 @param release - release word

 @returns absolute folder path

 @example
 ```ts
 releaseFolderOf('/opt/mvm-dev-tools/git', '2.56.1');
 ```
 */
function releaseFolderOf({
  base,
  release,
}: {
  readonly base: string;
  readonly release: string;
},): string {
  return `${base}/${release}`;
}

/**
 Lines that install one archive under a destination folder after checking its
 recorded sha256.

 @param release - release name, address and sha256

 @param destination - folder to unpack into

 @param archivePath - temporary archive path

 @param stripComponents - leading archive folders to strip

 @param compressFlag - tar compression flag, `--gzip` or `--xz`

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
    `  printf '%s  %s\\n' ${release.sha256} ${archivePath} | sha256sum --check --strict -`,
    `  tar --extract ${compressFlag} --file ${archivePath} --directory ${destination} --strip-components=${String(stripComponents,)}`,
    `  rm --force ${archivePath}`,
  ];
}

/**
 Lines that install one single binary release after checking its recorded
 sha256.

 @param release - release name, address and sha256

 @param destination - final binary path

 @param archivePath - temporary download path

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
    `  printf '%s  %s\\n' ${release.sha256} ${archivePath} | sha256sum --check --strict -`,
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

/**
 Lines that build and install Git from the pinned source release and its manual
 pages.

 @param pins - recipe pins

 @returns shell lines

 @example
 ```ts
 gitBuildLinesOf(pins);
 ```
 */
function gitBuildLinesOf(pins: DevToolsRecipePins,): readonly string[] {
  /**
   Folder the source unpacks into.
   */
  const sourceFolder = releaseFolderOf({
    base: '/root/git',
    release: pins.git.release,
  },);
  /**
   Make arguments shared by build and install.
   */
  const makeWords = `make --jobs="$(nproc)" prefix=${DEV_TOOLS_GIT_PREFIX} NO_TCLTK=1 NO_GETTEXT=1 NO_PERL=1 NO_PYTHON=1 NO_RUST=1`;
  return [
    `echo ${quotedWord(`mvm dev tools: building git ${pins.git.release}`,)}`,
    `rm --recursive --force ${sourceFolder}`,
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.git.url}`,
    `printf '%s  %s\\n' ${pins.git.sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
    `tar --extract --xz --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory /root`,
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
    `( cd ${sourceFolder} && ${makeWords} all && ${makeWords} install )`,
    `rm --recursive --force ${sourceFolder}`,
    `mkdir --parents /usr/local/share/man`,
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.gitManpages.url}`,
    `printf '%s  %s\\n' ${pins.gitManpages.sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
    `tar --extract --xz --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory /usr/local/share/man`,
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
  ];
}

/**
 Lines that install git-lfs from its pinned release archive.

 @param pins - recipe pins

 @returns shell lines

 @example
 ```ts
 gitLfsLinesOf(pins);
 ```
 */
function gitLfsLinesOf(pins: DevToolsRecipePins,): readonly string[] {
  /**
   Folder the archive unpacks into.
   */
  const sourceFolder = releaseFolderOf({
    base: '/root/git-lfs',
    release: pins.gitLfs.release,
  },);
  return [
    `echo ${quotedWord(`mvm dev tools: installing git-lfs ${pins.gitLfs.release}`,)}`,
    `rm --recursive --force ${sourceFolder}`,
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.gitLfs.url}`,
    `printf '%s  %s\\n' ${pins.gitLfs.sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
    `tar --extract --gzip --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory /root`,
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
    `mkdir --parents ${DEV_TOOLS_GIT_LFS_PREFIX}`,
    `install --mode=0755 ${sourceFolder}/git-lfs ${DEV_TOOLS_GIT_LFS_PREFIX}/git-lfs`,
    `rm --recursive --force ${sourceFolder}`,
  ];
}

/**
 Lines that build and install OpenSSH from its pinned source release.

 @param pins - recipe pins

 @returns shell lines

 @example
 ```ts
 opensshBuildLinesOf(pins);
 ```
 */
function opensshBuildLinesOf(pins: DevToolsRecipePins,): readonly string[] {
  /**
   Folder the source unpacks into.
   */
  const sourceFolder = releaseFolderOf({
    base: '/root/openssh',
    release: pins.openssh.release,
  },);
  /**
   Privilege separation directory inside the prefix.
   */
  const privsep = `${DEV_TOOLS_OPENSSH_PREFIX}/var/empty`;
  return [
    `echo ${quotedWord(`mvm dev tools: building OpenSSH ${pins.openssh.release}`,)}`,
    `rm --recursive --force ${sourceFolder}`,
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.openssh.url}`,
    `printf '%s  %s\\n' ${pins.openssh.sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
    `tar --extract --gzip --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory /root`,
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
    `( cd ${sourceFolder} && ./configure --prefix=${DEV_TOOLS_OPENSSH_PREFIX} --with-privsep-path=${privsep} --with-ssl-dir=/usr --with-zlib=/usr --without-pam --without-xauth && make --jobs="$(nproc)" && make install-nokeys )`,
    `rm --recursive --force ${sourceFolder}`,
    `install --directory --mode=0755 ${privsep}`,
  ];
}

/**
 Lines that install rustup, the shared toolchain and its locked components.

 @param pins - recipe pins

 @returns shell lines

 @example
 ```ts
 rustLinesOf(pins);
 ```
 */
function rustLinesOf(pins: DevToolsRecipePins,): readonly string[] {
  /**
   Toolchain components as repeated `--component` flags.
   */
  const componentFlags = pins.rust.components
    .map(function componentFlag(component: string,): string {
      return ` --component ${quotedWord(component,)}`;
    },)
    .join('',);
  return [
    `echo ${quotedWord(`mvm dev tools: installing rustup ${pins.rustupInit.release}`,)}`,
    `curl --fail --location --retry 2 --max-time 600 --output /root/mvm-dev-tools-rustup-init ${pins.rustupInit.url}`,
    String.raw`printf '%s  %s\n' ${pins.rustupInit.sha256} /root/mvm-dev-tools-rustup-init | sha256sum --check --strict -`,
    'chmod 0755 /root/mvm-dev-tools-rustup-init',
    `RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME} CARGO_HOME=${DEV_TOOLS_RUSTUP_CARGO_HOME} /root/mvm-dev-tools-rustup-init --yes --profile minimal --default-toolchain ${quotedWord(pins.rust.release,)} --no-modify-path`,
    'rm --force /root/mvm-dev-tools-rustup-init',
    `echo ${quotedWord(`mvm dev tools: installing Rust ${pins.rust.release}`,)}`,
    `RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME} CARGO_HOME=${DEV_TOOLS_RUSTUP_CARGO_HOME} ${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/rustup toolchain install ${quotedWord(pins.rust.release,)} --profile minimal${componentFlags} --no-self-update`,
    `RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME} CARGO_HOME=${DEV_TOOLS_RUSTUP_CARGO_HOME} ${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/rustup default ${quotedWord(pins.rust.release,)} >/dev/null`,
  ];
}

/**
 Lines that link every installed tool into the system's search path and copy
 podman's configuration onto the machine's root filesystem.

 @param pins - recipe pins

 @returns shell lines

 @example
 ```ts
 linksLinesOf(pins);
 ```
 */
function linksLinesOf(pins: DevToolsRecipePins,): readonly string[] {
  /**
   Toolchain's own executable folder.
   */
  const toolchainBin = `${DEV_TOOLS_RUSTUP_HOME}/toolchains/${pins.rust.release}-x86_64-unknown-linux-gnu/bin`;
  return [
    'mkdir --parents /usr/local/bin /usr/local/sbin /usr/local/lib/podman',
    'link_tool() {',
    '  target="$1"',
    '  link="$2"',
    '  if test -L "$link" && test "$(readlink "$link")" = "$target"; then',
    '    return 0',
    '  fi',
    '  mkdir --parents "$(dirname "$link")"',
    '  ln --force --symbolic "$target" "$link"',
    '}',
    `link_tool ${DEV_TOOLS_NODE_DIR}/bin/node /usr/local/bin/node`,
    `link_tool ${DEV_TOOLS_NODE_DIR}/bin/npm /usr/local/bin/npm`,
    `link_tool ${DEV_TOOLS_NODE_DIR}/bin/npx /usr/local/bin/npx`,
    `link_tool ${DEV_TOOLS_PNPM_DIR}/pnpm /usr/local/bin/pnpm`,
    `link_tool ${DEV_TOOLS_PANTS_DIR}/pants /usr/local/bin/pants`,
    `link_tool ${DEV_TOOLS_LINTER_DIR}/monochromatic-lint /usr/local/bin/monochromatic-lint`,
    `link_tool ${DEV_TOOLS_NEXTEST_DIR}/cargo-nextest /usr/local/bin/cargo-nextest`,
    `link_tool ${DEV_TOOLS_GIT_PREFIX}/bin/git /usr/local/bin/git`,
    `link_tool ${DEV_TOOLS_GIT_LFS_PREFIX}/git-lfs /usr/local/bin/git-lfs`,
    'link_tool /opt/mvm-dev-tools/bin/rustup /usr/local/bin/rustup',
    `for tool in ${toolchainBin}/cargo ${toolchainBin}/rustc ${toolchainBin}/rustdoc ${toolchainBin}/rustfmt ${toolchainBin}/cargo-clippy ${toolchainBin}/cargo-fmt ${toolchainBin}/clippy-driver ${toolchainBin}/rust-gdb ${toolchainBin}/rust-gdbgui ${toolchainBin}/rust-lldb; do`,
    '  if test -x "$tool"; then',
    '    link_tool "$tool" "/usr/local/bin/$(basename "$tool")"',
    '  fi',
    'done',
    `for binary in ${DEV_TOOLS_PODMAN_ARCHIVE}/usr/local/bin/*; do`,
    '  if test -x "$binary"; then',
    '    link_tool "$binary" "/usr/local/bin/$(basename "$binary")"',
    '  fi',
    'done',
    `for helper in ${DEV_TOOLS_PODMAN_ARCHIVE}/usr/local/lib/podman/*; do`,
    '  if test -f "$helper"; then',
    '    link_tool "$helper" "/usr/local/lib/podman/$(basename "$helper")"',
    '  fi',
    'done',
    `for tool in ${DEV_TOOLS_OPENSSH_PREFIX}/bin/*; do`,
    '  if test -x "$tool"; then',
    '    link_tool "$tool" "/usr/local/bin/$(basename "$tool")"',
    '  fi',
    'done',
    `for tool in ${DEV_TOOLS_OPENSSH_PREFIX}/sbin/*; do`,
    '  if test -x "$tool"; then',
    '    link_tool "$tool" "/usr/local/sbin/$(basename "$tool")"',
    '  fi',
    'done',
    'mkdir --parents /usr/share/containers /etc/containers',
    `if test ! -f /usr/share/containers/seccomp.json; then cp --force ${DEV_TOOLS_PODMAN_ARCHIVE}/etc/containers/seccomp.json /usr/share/containers/seccomp.json; fi`,
    `if test ! -f /etc/containers/policy.json; then cp --force ${DEV_TOOLS_PODMAN_ARCHIVE}/etc/containers/policy.json /etc/containers/policy.json; fi`,
    `if test ! -f /etc/containers/registries.conf; then cp --force ${DEV_TOOLS_PODMAN_ARCHIVE}/etc/containers/registries.conf /etc/containers/registries.conf; fi`,
    `if test ! -f /etc/containers/storage.conf; then cp --force ${DEV_TOOLS_PODMAN_ARCHIVE}/etc/containers/storage.conf /etc/containers/storage.conf; fi`,
    `if test ! -f /etc/containers/containers.conf; then cp --force ${DEV_TOOLS_PODMAN_ARCHIVE}/etc/containers/containers.conf /etc/containers/containers.conf; fi`,
  ];
}

/**
 Lines that let the image's login account run rootless Podman and remove any
 machine identity or host key a bake's first boot created.

 @returns shell lines

 @example
 ```ts
 guestAccountAndCleanupLinesOf();
 ```
 */
function guestAccountAndCleanupLinesOf(): readonly string[] {
  return [
    'if id ubuntu >/dev/null 2>&1; then',
    '  for subid_file in /etc/subuid /etc/subgid; do',
    '    if ! grep --quiet \'^ubuntu:\' "$subid_file" 2>/dev/null; then',
    '      printf \'%s\\n\' \'ubuntu:100000:65536\' >> "$subid_file"',
    '    fi',
    '  done',
    'fi',
    "printf '%s\\n' 'kernel.apparmor_restrict_unprivileged_userns=0' > /etc/sysctl.d/99-mvm-dev-tools.conf",
    'sysctl --quiet --write kernel.apparmor_restrict_unprivileged_userns=0 >/dev/null 2>&1 || true',
    'truncate --size=0 /etc/machine-id 2>/dev/null || true',
    'rm --force /var/lib/dbus/machine-id',
    'rm --force /var/lib/systemd/credential.secret /var/lib/systemd/random-seed',
    'rm --force /etc/ssh/ssh_host_rsa_key /etc/ssh/ssh_host_rsa_key.pub /etc/ssh/ssh_host_ecdsa_key /etc/ssh/ssh_host_ecdsa_key.pub /etc/ssh/ssh_host_ed25519_key /etc/ssh/ssh_host_ed25519_key.pub',
    'rm --force /etc/ssl/private/ssl-cert-snakeoil.key /etc/ssl/certs/ssl-cert-snakeoil.pem',
    'rm --force /home/ubuntu/.bash_history /root/.bash_history',
    'chmod --recursive a+rX /opt/mvm-dev-tools',
  ];
}

/**
 Lines that write the manifest naming the digest and every release held, after
 every install step succeeded.

 @param pins - recipe pins

 @returns shell lines

 @example
 ```ts
 manifestLinesOf(pins);
 ```
 */
function manifestLinesOf(pins: DevToolsRecipePins,): readonly string[] {
  return [
    '{',
    `  printf '%s\\n' 'digest=${DEV_TOOLS_DIGEST_PLACEHOLDER}'`,
    `  printf '%s\\n' ${quotedWord(`node=${pins.node.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`pnpm=${pins.pnpm.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`pants=${pins.pants.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`monochromatic-lint=${pins.linter.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`cargo-nextest=${pins.nextest.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`rust=${pins.rust.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`rustup-init=${pins.rustupInit.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`podman=${pins.podman.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`git=${pins.git.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`git-lfs=${pins.gitLfs.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`openssh=${pins.openssh.release}`,)}`,
    `  printf '%s\\n' ${quotedWord(`packages=${DEV_TOOLS_PACKAGES.join(' ',)}`,)}`,
    `} > ${DEV_TOOLS_MANIFEST_PATH}`,
    `chmod 0644 ${DEV_TOOLS_MANIFEST_PATH}`,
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
  const toolchainBin = `${DEV_TOOLS_RUSTUP_HOME}/toolchains/${pins.rust.release}-x86_64-unknown-linux-gnu/bin`;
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
    `echo ${quotedWord(`mvm dev tools: installing node ${pins.node.release}`,)}`,
    `mkdir --parents ${DEV_TOOLS_NODE_DIR}`,
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.node.url}`,
    `printf '%s  %s\\n' ${pins.node.sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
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
    ...guestAccountAndCleanupLinesOf(),
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH} /root/mvm-dev-tools-rustup-init`,
    'apt-get --option Acquire::Retries=2 clean',
    'rm --recursive --force /var/lib/apt/lists/*',
    ...manifestLinesOf(pins,),
    `echo ${quotedWord(`mvm dev tools: prepared ${toolchainBin}`,)}`,
    '',
  ];
  return lines.join('\n',);
}

//endregion Script
