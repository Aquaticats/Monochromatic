/**
 The POSIX shell lines that install the tools built from source or linked into
 the system path: Git, git-lfs, OpenSSH and their manual pages, rustup and the
 Rust toolchain, the links in `/usr/local/bin`, the guest account setup, the
 machine-traces removal script run at the end of a bake, and the marker file.

 @module
 */

import {
  gitCompiledLinesOf,
  opensshCompiledLinesOf,
} from './dev-tools-recipe-compiled-lines.ts';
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
  DEV_TOOLS_PODMAN_ARCHIVE,
  DEV_TOOLS_ROOT,
  DEV_TOOLS_RUSTUP_CARGO_HOME,
  DEV_TOOLS_RUSTUP_HOME,
  DEV_TOOLS_RUSTUP_INIT_PATH,
} from './dev-tools-recipe-paths.ts';
import type { DevToolsRecipePins, } from './dev-tools-recipe-pins.ts';
import {
  devToolsPackageInstallLinesOf,
  devToolsPackagesOf,
  type DevToolsSystem,
} from './dev-tools-recipe-systems.ts';
import { PACMAN_HOOKS_IN_A_CONTAINER_COMMAND, } from './pacman-hooks-in-a-container.ts';
import {
  pacmanKeyringRemovalLinesOf,
  type PacmanKeyringMaker,
} from './pacman-keyring.ts';

//region Build steps

/**
 Shell lines that install the system's own recipe packages and build one
 compiled program inside a container whose base is the target image's base.

The recipe's own package list and Git or OpenSSH build lines are the only
 source of these steps; the compiled archive is added by the caller.

 @param pins - recipe pins

 @param program - program to build

 @param system - system whose package manager installs the packages

 @returns shell lines, ending with the program installed under `/opt/mvm-dev-tools`

 @example
 ```ts
 compiledProgramBuildLinesOf({ pins, program: 'git', system: 'ubuntu' });
 ```
 */
export function compiledProgramBuildLinesOf({
  pins,
  program,
  system,
}: {
  readonly pins: DevToolsRecipePins;
  readonly program: 'git' | 'openssh';
  readonly system: DevToolsSystem;
},): readonly string[] {
  return [
    ...((system === 'cachyos') ? [PACMAN_HOOKS_IN_A_CONTAINER_COMMAND,] : []),
    ...devToolsPackageInstallLinesOf(system,),
    ...((program === 'git')
      ? gitBuildLinesOf({ pins, },)
      : opensshBuildLinesOf({ pins, },)),
    ...((program === 'git')
      ? [
        `export PATH=${DEV_TOOLS_GIT_PREFIX}/bin:$PATH`,
        `${DEV_TOOLS_GIT_PREFIX}/bin/git --version | grep --fixed-strings --quiet ${quotedWord(`git version ${pins.git.release}`,)}`,
        `test -x ${DEV_TOOLS_GIT_PREFIX}/libexec/git-core/git-remote-https`,
        ...libraryChecksLinesOf([
          `${DEV_TOOLS_GIT_PREFIX}/bin/git`,
          `${DEV_TOOLS_GIT_PREFIX}/libexec/git-core/git-remote-https`,
        ],),
      ]
      : [
        `openssh_ssh_version=$(${DEV_TOOLS_OPENSSH_PREFIX}/bin/ssh -V 2>&1 || true)`,
        `printf '%s\\n' "$openssh_ssh_version" | grep --fixed-strings --quiet ${quotedWord(`OpenSSH_${pins.openssh.release}`,)}`,
        `openssh_sshd_version=$(${DEV_TOOLS_OPENSSH_PREFIX}/sbin/sshd -V 2>&1 || true)`,
        `printf '%s\\n' "$openssh_sshd_version" | grep --fixed-strings --quiet ${quotedWord(`OpenSSH_${pins.openssh.release}`,)}`,
        ...libraryChecksLinesOf([
          `${DEV_TOOLS_OPENSSH_PREFIX}/bin/ssh`,
          `${DEV_TOOLS_OPENSSH_PREFIX}/sbin/sshd`,
        ],),
      ]),
  ];
}

/**
 Shell lines that fail the build when `ldd` cannot read one installed binary or
 names any library as `not found`.

 @param binaries - absolute paths of the installed binaries to check

 @returns shell lines ending the build with a sentence when a check fails

 @example
 ```ts
 libraryChecksLinesOf(['/opt/mvm-dev-tools/git/bin/git']);
 ```
 */
function libraryChecksLinesOf(binaries: readonly string[],): readonly string[] {
  return [
    `for compiled_program_binary in ${binaries.join(' ',)}; do`,
    '  if ! compiled_program_ldd=$(ldd "$compiled_program_binary" 2>&1); then',
    "    printf 'mvm: ldd failed for %s: %s\\n' \"$compiled_program_binary\" \"$compiled_program_ldd\" >&2",
    '    exit 1',
    '  fi',
    "  if printf '%s\\n' \"$compiled_program_ldd\" | grep --fixed-strings 'not found' >/dev/null; then",
    "    printf 'mvm: %s names a missing library: %s\\n' \"$compiled_program_binary\" \"$compiled_program_ldd\" >&2",
    '    exit 1',
    '  fi',
    'done',
  ];
}

//endregion Build steps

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
export function quotedWord(word: string,): string {
  return `'${word.replaceAll(
    "'",
    `'\\''`,
  )}'`;
}

/**
 The folder a release archive unpacks into at `/root`, named so a rebuild
 replaces it.

 @param base - archive name prefix before the release

 @param release - release word

 @returns absolute folder path

 @example
 ```ts
 releaseFolderOf({ base: '/root/git', release: '2.56.1' }); // '/root/git-2.56.1'
 ```
 */
export function releaseFolderOf({
  base,
  release,
}: {
  readonly base: string;
  readonly release: string;
},): string {
  return `${base}-${release}`;
}

/**
 Lines that build and install Git from the pinned source release and its manual
 pages.

 @param pins - recipe pins

 @param compiledSha256 - sha256 of a finished archive to install instead of building, absent to build

 @returns shell lines

 @example
 ```ts
 gitBuildLinesOf({ pins });
 ```
 */
export function gitBuildLinesOf({
  compiledSha256,
  pins,
}: {
  readonly compiledSha256?: string;
  readonly pins: DevToolsRecipePins;
},): readonly string[] {
  if (compiledSha256 !== undefined)
    return gitCompiledLinesOf({ pins, sha256: compiledSha256, },);
  /**
   Folder the source unpacks into.
   */
  const sourceFolder = releaseFolderOf({
    base: '/root/git',
    release: pins.git
      .release,
  },);
  /**
   Make arguments shared by build and install.
   */
  const makeWords = `make --jobs="$(nproc)" prefix=${DEV_TOOLS_GIT_PREFIX} NO_TCLTK=1 NO_GETTEXT=1 NO_PERL=1 NO_PYTHON=1 NO_RUST=1`;
  return [
    `echo ${quotedWord(`mvm dev tools: building git ${pins.git
      .release}`,)}`,
    `rm --recursive --force ${sourceFolder}`,
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.git
      .url}`,
    `printf '%s  %s\\n' ${pins.git
      .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
    `tar --extract --xz --file ${DEV_TOOLS_DOWNLOAD_PATH} --directory /root`,
    `rm --force ${DEV_TOOLS_DOWNLOAD_PATH}`,
    `( cd ${sourceFolder} && ${makeWords} all && ${makeWords} install )`,
    `rm --recursive --force ${sourceFolder}`,
    'mkdir --parents /usr/local/share/man',
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.gitManpages
      .url}`,
    `printf '%s  %s\\n' ${pins.gitManpages
      .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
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
export function gitLfsLinesOf(pins: DevToolsRecipePins,): readonly string[] {
  /**
   Folder the archive unpacks into.
   */
  const sourceFolder = releaseFolderOf({
    base: '/root/git-lfs',
    release: pins.gitLfs
      .release,
  },);
  return [
    `echo ${quotedWord(`mvm dev tools: installing git-lfs ${pins.gitLfs
      .release}`,)}`,
    `rm --recursive --force ${sourceFolder}`,
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.gitLfs
      .url}`,
    `printf '%s  %s\\n' ${pins.gitLfs
      .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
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

 @param compiledSha256 - sha256 of a finished archive to install instead of building, absent to build

 @returns shell lines

 @example
 ```ts
 opensshBuildLinesOf({ pins });
 ```
 */
export function opensshBuildLinesOf({
  compiledSha256,
  pins,
}: {
  readonly compiledSha256?: string;
  readonly pins: DevToolsRecipePins;
},): readonly string[] {
  if (compiledSha256 !== undefined)
    return opensshCompiledLinesOf({ pins, sha256: compiledSha256, },);
  /**
   Folder the source unpacks into.
   */
  const sourceFolder = releaseFolderOf({
    base: '/root/openssh',
    release: pins.openssh
      .release,
  },);
  /**
   Privilege separation directory inside the prefix.
   */
  const privsep = `${DEV_TOOLS_OPENSSH_PREFIX}/var/empty`;
  return [
    `echo ${quotedWord(`mvm dev tools: building OpenSSH ${pins.openssh
      .release}`,)}`,
    `rm --recursive --force ${sourceFolder}`,
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_DOWNLOAD_PATH} ${pins.openssh
      .url}`,
    `printf '%s  %s\\n' ${pins.openssh
      .sha256} ${DEV_TOOLS_DOWNLOAD_PATH} | sha256sum --check --strict -`,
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
export function rustLinesOf(pins: DevToolsRecipePins,): readonly string[] {
  /**
   Toolchain components as repeated `--component` flags.
   */
  const componentFlags = pins.rust
    .components
    .map(function componentFlag(component: string,): string {
      return ` --component ${quotedWord(component,)}`;
    },)
    .join('',);
  return [
    `echo ${quotedWord(`mvm dev tools: installing rustup ${pins.rustupInit
      .release}`,)}`,
    `curl --fail --location --retry 2 --max-time 600 --output ${DEV_TOOLS_RUSTUP_INIT_PATH} ${pins.rustupInit
      .url}`,
    String.raw`printf '%s  %s\n' ${pins.rustupInit
      .sha256} ${DEV_TOOLS_RUSTUP_INIT_PATH} | sha256sum --check --strict -`,
    `chmod 0755 ${DEV_TOOLS_RUSTUP_INIT_PATH}`,
    `RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME} CARGO_HOME=${DEV_TOOLS_RUSTUP_CARGO_HOME} ${DEV_TOOLS_RUSTUP_INIT_PATH} --yes --profile minimal --default-toolchain ${quotedWord(pins.rust
      .release,)} --no-modify-path`,
    `rm --force ${DEV_TOOLS_RUSTUP_INIT_PATH}`,
    `echo ${quotedWord(`mvm dev tools: installing Rust ${pins.rust
      .release}`,)}`,
    `RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME} CARGO_HOME=${DEV_TOOLS_RUSTUP_CARGO_HOME} ${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/rustup toolchain install ${quotedWord(pins.rust
      .release,)} --profile minimal${componentFlags} --no-self-update`,
    `RUSTUP_HOME=${DEV_TOOLS_RUSTUP_HOME} CARGO_HOME=${DEV_TOOLS_RUSTUP_CARGO_HOME} ${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/rustup default ${quotedWord(pins.rust
      .release,)} >/dev/null`,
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
export function linksLinesOf(pins: DevToolsRecipePins,): readonly string[] {
  /**
   Toolchain's own executable folder.
   */
  const toolchainBin = `${DEV_TOOLS_RUSTUP_HOME}/toolchains/${pins.rust
    .release}-x86_64-unknown-linux-gnu/bin`;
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
    `link_tool ${DEV_TOOLS_BIN_DIR}/rustup /usr/local/bin/rustup`,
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

 @returns shell lines

 @example
 ```ts
 manifestLinesOf({ pins, system: 'ubuntu' });
 ```
 */
export function manifestLinesOf({
  pins,
  system = 'ubuntu',
}: {
  readonly pins: DevToolsRecipePins;
  readonly system?: DevToolsSystem;
},): readonly string[] {
  return [
    '{',
    String.raw`  printf '%s\n' 'digest=${DEV_TOOLS_DIGEST_PLACEHOLDER}'`,
    String.raw`  printf '%s\n' ${quotedWord(`node=${pins.node
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`pnpm=${pins.pnpm
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`pants=${pins.pants
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`monochromatic-lint=${pins.linter
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`cargo-nextest=${pins.nextest
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`cargo-shadow=${pins.cargoShadow
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`rust=${pins.rust
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`rustup-init=${pins.rustupInit
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`podman=${pins.podman
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`git=${pins.git
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`git-lfs=${pins.gitLfs
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`openssh=${pins.openssh
      .release}`,)}`,
    String.raw`  printf '%s\n' ${quotedWord(`packages=${devToolsPackagesOf(system,)
      .join(' ',)}`,)}`,
    `} > ${DEV_TOOLS_MANIFEST_PATH}`,
    `chmod 0644 ${DEV_TOOLS_MANIFEST_PATH}`,
  ];
}

//endregion Helpers
