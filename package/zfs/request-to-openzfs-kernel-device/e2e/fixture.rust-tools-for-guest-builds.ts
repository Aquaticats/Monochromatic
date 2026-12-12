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
    `  archive=/root/${NEXTEST_ARCHIVE}`,
    `  checksum="${NEXTEST_SHA256}  $archive"`,
    String.raw`  if ! test -f "$archive" || ! printf "%s\n" "$checksum" | sha256sum --check --strict --status -; then`,
    `    curl --fail --location --retry ${String(retries,)} --max-time ${String(downloadTimeoutSeconds,)} --output "$archive" ${NEXTEST_URL}`,
    String.raw`    printf "%s\n" "$checksum" | sha256sum --check --strict -`,
    '  fi',
    // Publish only a complete executable. A failed extraction must leave the next preparation free to retry.
    '  staged=/root/.cargo/bin/cargo-nextest.part',
    '  tar --extract --gzip --to-stdout --file "$archive" cargo-nextest > "$staged"',
    '  chmod +x "$staged"',
    '  mv "$staged" /root/.cargo/bin/cargo-nextest',
    'fi',
    '/root/.cargo/bin/cargo --version',
    '/root/.cargo/bin/cargo nextest --version',
  ].join('\n',);
}

//endregion Guest commands for building Rust tests
