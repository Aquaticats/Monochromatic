/**
 Rust installation for the suites that compile their tests in the guest.
 A guest that receives a checked executable needs only OpenZFS.
 */

//region Installer versions recorded with the guest build

/**
 The rustup release the installer comes from.
 The pin ensures {@link RUSTUP_INIT_SHA256} is that release's `rustup-init` digest,
 so an unpinned download would
 need a new digest with every rustup release.
 */
const RUSTUP_VERSION = '1.29.3';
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
const RUST_TOOLCHAIN = '1.100.0';
/**
 The `cargo-nextest` release the guest installs.
 The pin matches the same guest's `versions.log`.
 */
const NEXTEST_VERSION = '0.9.152';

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
}: {
  readonly retries: number;
  readonly downloadTimeoutSeconds: number;
},): string {
  return [
    'set -eu',
    'if test ! -x /root/.cargo/bin/cargo; then',
    `  curl --fail --location --retry ${String(retries,)} --max-time ${String(downloadTimeoutSeconds,)} --output /root/rustup-init ${RUSTUP_INIT_URL}`,
    `  printf '%s  %s\\n' ${RUSTUP_INIT_SHA256} /root/rustup-init | sha256sum --check --strict -`,
    '  chmod +x /root/rustup-init',
    `  /root/rustup-init --yes --profile minimal --default-toolchain ${RUST_TOOLCHAIN} > /root/zfs-toolchain.log 2>&1`,
    'fi',
    'if test ! -x /root/.cargo/bin/cargo-nextest; then',
    `  /root/.cargo/bin/cargo install cargo-nextest --locked --version ${NEXTEST_VERSION} >> /root/zfs-toolchain.log 2>&1`,
    'fi',
    '/root/.cargo/bin/cargo --version',
    '/root/.cargo/bin/cargo nextest --version',
  ].join('\n',);
}

//endregion Guest commands for building Rust tests
