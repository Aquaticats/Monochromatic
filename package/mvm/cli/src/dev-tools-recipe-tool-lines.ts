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
  DEV_TOOLS_AGE_DIR,
  DEV_TOOLS_BIN_DIR,
  DEV_TOOLS_DOWNLOAD_PATH,
  DEV_TOOLS_DYLINT_LINK_DIR,
  DEV_TOOLS_FILE_ENFORCER_DIR,
  DEV_TOOLS_GIT_LFS_PREFIX,
  DEV_TOOLS_GIT_POLICY_CLI_BIN_DIR,
  DEV_TOOLS_GIT_POLICY_CLI_DIR,
  DEV_TOOLS_GIT_PREFIX,
  DEV_TOOLS_LINTER_DIR,
  DEV_TOOLS_NEXTEST_DIR,
  DEV_TOOLS_NODE_DIR,
  DEV_TOOLS_OPENSSH_PREFIX,
  DEV_TOOLS_PANTS_DIR,
  DEV_TOOLS_PNPM_DIR,
  DEV_TOOLS_PWSH_DIR,
  DEV_TOOLS_RIPGREP_DIR,
  DEV_TOOLS_ROOT,
  DEV_TOOLS_RUSTUP_CARGO_HOME,
  DEV_TOOLS_RUSTUP_HOME,
  DEV_TOOLS_RUSTUP_INIT_PATH,
  DEV_TOOLS_SLINT_VIEWER_DIR,
  DEV_TOOLS_SOPS_DIR,
  devToolsPodmanArchiveOf,
} from './dev-tools-recipe-paths.ts';
import type { DevToolsRecipePins, } from './dev-tools-recipe-pins.ts';
import type { DevToolsSystem, } from './dev-tools-recipe-systems.ts';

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
    return gitCompiledLinesOf({
      pins,
      sha256: compiledSha256,
    },);
  /**
   Folder the source unpacks into.
   */
  const sourceFolder = releaseFolderOf({
    base: '/root/git',
    release: pins.git
      .release,
  },);
  /**
   Make arguments shared by build and install. Without `sysconfdir`, Git reads its system settings below its own
   prefix, in a folder nobody makes: `/etc/gitconfig` is not read, and `git config --system`, which Ubuntu's
   `git-lfs` package runs when it is installed, fails.
   */
  const makeWords = `make --jobs="$(nproc)" prefix=${DEV_TOOLS_GIT_PREFIX} sysconfdir=/etc NO_TCLTK=1 NO_GETTEXT=1 NO_PERL=1 NO_PYTHON=1 NO_RUST=1`;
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
    return opensshCompiledLinesOf({
      pins,
      sha256: compiledSha256,
    },);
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
 File telling apt to keep a settings file that already stands.
 */
const APT_KEEPS_STANDING_SETTINGS_PATH = '/etc/apt/apt.conf.d/90-mvm-keeps-settings-that-already-stand';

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
   Folder the static podman archive unpacks into on this architecture.
   */
  const podmanArchive = devToolsPodmanArchiveOf(pins.architecture,);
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
    `link_tool ${DEV_TOOLS_AGE_DIR}/age /usr/local/bin/age`,
    `link_tool ${DEV_TOOLS_AGE_DIR}/age-keygen /usr/local/bin/age-keygen`,
    `link_tool ${DEV_TOOLS_FILE_ENFORCER_DIR}/file-enforcer /usr/local/bin/file-enforcer`,
    `link_tool ${DEV_TOOLS_SLINT_VIEWER_DIR}/bin/slint-viewer /usr/local/bin/slint-viewer`,
    `link_tool ${DEV_TOOLS_DYLINT_LINK_DIR}/bin/dylint-link /usr/local/bin/dylint-link`,
    `link_tool ${DEV_TOOLS_SOPS_DIR}/sops /usr/local/bin/sops`,
    `link_tool ${DEV_TOOLS_RIPGREP_DIR}/rg /usr/local/bin/rg`,
    `link_tool ${DEV_TOOLS_NEXTEST_DIR}/cargo-nextest /usr/local/bin/cargo-nextest`,
    `link_tool ${DEV_TOOLS_GIT_PREFIX}/bin/git /usr/local/bin/git`,
    `link_tool ${DEV_TOOLS_GIT_POLICY_CLI_DIR}/monochromatic-git-policy-cli ${DEV_TOOLS_GIT_POLICY_CLI_BIN_DIR}/git`,
    `link_tool ${DEV_TOOLS_GIT_LFS_PREFIX}/git-lfs /usr/local/bin/git-lfs`,
    `link_tool ${DEV_TOOLS_PWSH_DIR}/pwsh /usr/local/bin/pwsh`,
    `link_tool ${DEV_TOOLS_BIN_DIR}/rustup /usr/local/bin/rustup`,
    `for tool in ${toolchainBin}/cargo ${toolchainBin}/rustc ${toolchainBin}/rustdoc ${toolchainBin}/rustfmt ${toolchainBin}/cargo-clippy ${toolchainBin}/cargo-fmt ${toolchainBin}/clippy-driver ${toolchainBin}/rust-gdb ${toolchainBin}/rust-gdbgui ${toolchainBin}/rust-lldb; do`,
    '  if test -x "$tool"; then',
    '    link_tool "$tool" "/usr/local/bin/$(basename "$tool")"',
    '  fi',
    'done',
    `for binary in ${podmanArchive}/usr/local/bin/*; do`,
    '  if test -x "$binary"; then',
    '    link_tool "$binary" "/usr/local/bin/$(basename "$binary")"',
    '  fi',
    'done',
    `for helper in ${podmanArchive}/usr/local/lib/podman/*; do`,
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
    `if test ! -f /usr/share/containers/seccomp.json; then cp --force ${podmanArchive}/etc/containers/seccomp.json /usr/share/containers/seccomp.json; fi`,
    `if test ! -f /etc/containers/policy.json; then cp --force ${podmanArchive}/etc/containers/policy.json /etc/containers/policy.json; fi`,
    `if test ! -f /etc/containers/registries.conf; then cp --force ${podmanArchive}/etc/containers/registries.conf /etc/containers/registries.conf; fi`,
    `if test ! -f /etc/containers/storage.conf; then cp --force ${podmanArchive}/etc/containers/storage.conf /etc/containers/storage.conf; fi`,
    `if test ! -f /etc/containers/containers.conf; then cp --force ${podmanArchive}/etc/containers/containers.conf /etc/containers/containers.conf; fi`,
    // A later `apt-get install podman` meets the settings placed here: without an answer given in advance dpkg asks
    // whether to keep them, and a command nobody watches ends there with every package unconfigured.
    `if test -d /etc/apt/apt.conf.d; then printf '%s\\n' 'Dpkg::Options { "--force-confdef"; "--force-confold"; };' > ${APT_KEEPS_STANDING_SETTINGS_PATH}; fi`,
  ];
}

/**
 Lines that make `/usr/bin/git` the Git the recipe installed.

 Ubuntu's own `git` package owns `/usr/bin/git`. A local diversion moves that
 file aside so `dpkg` installs its copies at the diverted name and the recipe's
 Git stands at `/usr/bin/git`. CachyOS's pacman `git` package is as new as the
 recipe's pinned release, so `/usr/bin/git` already is that Git and the recipe
 leaves it alone.

 @param system - system whose `/usr/bin/git` is set

 @returns shell lines

 @example
 ```ts
 systemGitPathLinesOf('ubuntu');
 ```
 */
export function systemGitPathLinesOf(system: DevToolsSystem,): readonly string[] {
  if (system === 'cachyos')
    return [];
  return [
    'if test "$(dpkg-divert --local --listpackage /usr/bin/git)" != LOCAL; then',
    '  dpkg-divert --local --rename --add /usr/bin/git',
    'fi',
    `link_tool ${DEV_TOOLS_GIT_PREFIX}/bin/git /usr/bin/git`,
  ];
}

/**
 Lines that take the recipe's `/usr/bin/git` link and local diversion back
 before the recipe replaces its tools, restoring Ubuntu's own Git.

 Ubuntu's own file is no link, so while the diversion stands any link at that
 name is one that was put there in its place, whatever it points at. It goes
 first: `dpkg-divert` refuses to put the diverted file back over another one.

 @param system - system whose `/usr/bin/git` is restored

 @returns shell lines

 @example
 ```ts
 systemGitCleanupLinesOf('ubuntu');
 ```
 */
export function systemGitCleanupLinesOf(system: DevToolsSystem,): readonly string[] {
  if (system === 'cachyos')
    return [];
  return [
    'if test "$(dpkg-divert --local --listpackage /usr/bin/git)" = LOCAL; then',
    '  if test -L /usr/bin/git; then rm --force /usr/bin/git; fi',
    '  dpkg-divert --local --rename --remove /usr/bin/git',
    'fi',
  ];
}

//endregion Helpers
