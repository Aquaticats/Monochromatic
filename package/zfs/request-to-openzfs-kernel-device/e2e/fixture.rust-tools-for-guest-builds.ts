/**
 Rust installation for the suites that compile their tests in the guest.
 A guest that receives a checked executable needs only OpenZFS.
 */

// This module's name matches the test-import rule's fixture glob, and its source module is the guest recipe itself,
// not a package artifact a test should reach: this crate ships only Rust, and has no JavaScript build to import.
// The rule's documented out-of-scope form is the dynamic import (doc/planning/oxlint-test-import-eventual-artifact.md).
/**
 The marker and toolchain shell lines the guest recipe installs with.
 */
const {
  DEV_TOOLS_ROOT,
  devToolsLinkToolchainLines,
  devToolsLogLine,
  devToolsMarkerLines,
} = await import('./dev-tools-marker-for-the-guest.ts');

//region Installer versions recorded with the guest build

/**
 The rustup release the installer comes from.
 The pin ensures {@link RUSTUP_INIT_SHA256} is that release's `rustup-init` digest,
 so an unpinned download would
 need a new digest with every rustup release.
 */
export const RUSTUP_VERSION = '1.29.3';
/**
 The pinned installer's own archive path.
 */
const RUSTUP_INIT_URL = `https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init`;
/**
 sha256 of that installer (`rustup-init.sha256` beside it in the same release).
 */
const RUSTUP_INIT_SHA256 = 'b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55';
/**
 The stable Rust release the guest installs.
 The pinned version matches `versions.log` from the 2026-11-19 guest verification.
 */
export const RUST_TOOLCHAIN = '1.100.0';
/**
 The `cargo-nextest` release the guest installs.
 The pin matches the same guest's `versions.log`.
 */
export const NEXTEST_VERSION = '0.9.152';
/**
 The published GNU/Linux executable runs on the same x86-64 Ubuntu guest as the Rust installer.
 */
const NEXTEST_RELEASE = `cargo-nextest-${NEXTEST_VERSION}`;
/**
 The guest retains this asset so a missing executable can be restored without downloading it again.
 */
const NEXTEST_ARCHIVE = `${NEXTEST_RELEASE}-x86_64-unknown-linux-gnu.tar.gz`;
/**
 Only the named upstream release supplies the archive.
 */
const NEXTEST_URL = `https://github.com/nextest-rs/nextest/releases/download/${NEXTEST_RELEASE}/${NEXTEST_ARCHIVE}`;
/**
 The release asset's SHA-256 matches the publisher's adjacent checksum.
 Update both version and digest together.
 */
const NEXTEST_SHA256 = 'd039b43c3e0958441b6ad0a39c8884d018b3d2e8fb9928f209074b1100b5e17a';

//endregion Installer versions recorded with the guest build

//region Guest commands for building Rust tests

/**
 Template checks made only when the caller will build inside the guest.
 */
export const templateRustChecks = [
  'test -x /root/.cargo/bin/cargo',
  'test -x /root/.cargo/bin/cargo-nextest',
] as const;

/**
 Build the guest commands that install missing tools and record the versions present.

 @param retries - retry count shared with the kernel module download

 @param downloadTimeoutSeconds - bound for an installer download

 @returns installation and version checks for the guest shell

 @example
 ```ts
 const commands = guestRustInstallScript({ retries, downloadTimeoutSeconds });
 ```
 */
export function guestRustInstallScript({
  retries,
  downloadTimeoutSeconds,
  devToolsRoot = DEV_TOOLS_ROOT,
  rootDirectory = '/root',
}: {
  readonly retries: number;
  readonly downloadTimeoutSeconds: number;
  readonly devToolsRoot?: string;
  readonly rootDirectory?: string;
},): string {
  return [
    'set -eu',
    ...devToolsMarkerLines({ root: devToolsRoot, }),
    `if dev_tools_has rust ${RUST_TOOLCHAIN}; then`,
    '  dev_tools_record_used rust',
    ...devToolsLinkToolchainLines({
      accountHome: rootDirectory,
      root: devToolsRoot,
      toolchain: RUST_TOOLCHAIN,
    },),
    `  ln --force --symbolic ${devToolsRoot}/rustup-cargo/bin/rustup ${rootDirectory}/.cargo/bin/rustup`,
    'else',
    `  if test ! -x ${rootDirectory}/.cargo/bin/cargo; then`,
    `    curl --fail --location --retry ${String(retries,)} --max-time ${String(downloadTimeoutSeconds,)} --output ${rootDirectory}/rustup-init ${RUSTUP_INIT_URL}`,
    `    printf '%s  %s\\n' ${RUSTUP_INIT_SHA256} ${rootDirectory}/rustup-init | sha256sum --check --strict -`,
    `    chmod +x ${rootDirectory}/rustup-init`,
    `    ${rootDirectory}/rustup-init --yes --profile minimal --default-toolchain ${RUST_TOOLCHAIN} > ${rootDirectory}/zfs-toolchain.log 2>&1`,
    '  fi',
    '  dev_tools_record_installed rust',
    'fi',
    `if dev_tools_has cargo-nextest ${NEXTEST_VERSION}; then`,
    '  dev_tools_record_used cargo-nextest',
    `  mkdir --parents ${rootDirectory}/.cargo/bin`,
    `  ln --force --symbolic ${devToolsRoot}/cargo-nextest/cargo-nextest ${rootDirectory}/.cargo/bin/cargo-nextest`,
    'else',
    `  if test ! -x ${rootDirectory}/.cargo/bin/cargo-nextest; then`,
    `    archive=${rootDirectory}/${NEXTEST_ARCHIVE}`,
    `    checksum="${NEXTEST_SHA256}  $archive"`,
    String.raw`    if ! test -f "$archive" || ! printf "%s\n" "$checksum" | sha256sum --check --strict --status -; then`,
    `      curl --fail --location --retry ${String(retries,)} --max-time ${String(downloadTimeoutSeconds,)} --output "$archive" ${NEXTEST_URL}`,
    String.raw`      printf "%s\n" "$checksum" | sha256sum --check --strict -`,
    '    fi',
    // Publish only a complete executable. A failed extraction must leave the next preparation free to retry.
    `    staged=${rootDirectory}/.cargo/bin/cargo-nextest.part`,
    '    tar --extract --gzip --to-stdout --file "$archive" cargo-nextest > "$staged"',
    '    chmod +x "$staged"',
    `    mv "$staged" ${rootDirectory}/.cargo/bin/cargo-nextest`,
    '  fi',
    '  dev_tools_record_installed cargo-nextest',
    'fi',
    `${rootDirectory}/.cargo/bin/cargo --version`,
    `${rootDirectory}/.cargo/bin/cargo nextest --version`,
    devToolsLogLine('zfs prepare',),
  ].join('\n',);
}

/**
 Shell lines one guest account runs to link its Cargo bin folder to the image's
 shared Rust toolchain and cargo-nextest without writing into the image.

 @param accountHome - the account home whose Cargo bin folder links the tools

 @param devToolsRoot - folder the image keeps its shared tools in

 @returns POSIX shell lines, leaving `account_rustup_home` set

 @example
 ```ts
 const lines = guestRustAccountEnvironmentLines();
 ```
 */
export function guestRustAccountEnvironmentLines({
  accountHome = '/home/ubuntu',
  devToolsRoot = DEV_TOOLS_ROOT,
}: {
  readonly accountHome?: string;
  readonly devToolsRoot?: string;
} = {},): readonly string[] {
  return [
    ...devToolsMarkerLines({ root: devToolsRoot, }),
    `if dev_tools_has rust ${RUST_TOOLCHAIN}; then`,
    '  dev_tools_record_used rust',
    ...devToolsLinkToolchainLines({
      accountHome,
      root: devToolsRoot,
      toolchain: RUST_TOOLCHAIN,
    },),
    `  mkdir --parents ${accountHome}/.cargo/bin`,
    `  ln --force --symbolic ${devToolsRoot}/rustup-cargo/bin/rustup ${accountHome}/.cargo/bin/rustup`,
    'fi',
    `if dev_tools_has cargo-nextest ${NEXTEST_VERSION}; then`,
    '  dev_tools_record_used cargo-nextest',
    `  mkdir --parents ${accountHome}/.cargo/bin`,
    `  ln --force --symbolic ${devToolsRoot}/cargo-nextest/cargo-nextest ${accountHome}/.cargo/bin/cargo-nextest`,
    'fi',
    `account_rustup_home=${accountHome}/.rustup`,
    `if test ! -d ${accountHome}/.rustup; then account_rustup_home=${devToolsRoot}/rustup; fi`,
    devToolsLogLine('zfs prepare',),
  ];
}

//endregion Guest commands for building Rust tests
