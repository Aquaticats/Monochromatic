/**
 The shell lines the ZFS guest recipe uses to read the mvm dev-tools image
 marker and to link the image's shared Rust toolchain into an account's Cargo
 folder.

 @module
 */

//region Paths

/**
 Folder the mvm dev-tools image keeps its tools in.
 */
export const DEV_TOOLS_ROOT = '/opt/mvm-dev-tools';

/**
 Marker file naming the image's digest and every release it holds.
 */
export const DEV_TOOLS_MANIFEST_PATH: string = `${DEV_TOOLS_ROOT}/manifest`;

/**
 Shared Rust toolchain folder inside the image.
 */
export const DEV_TOOLS_RUSTUP_HOME: string = `${DEV_TOOLS_ROOT}/rustup`;

/**
 The image's cargo-nextest executable.
 */
export const DEV_TOOLS_NEXTEST_BINARY: string = `${DEV_TOOLS_ROOT}/cargo-nextest/cargo-nextest`;

/**
 One account's Cargo folder.
 */
export const DEV_TOOLS_ROOT_CARGO_HOME = '/root/.cargo';

/**
 The account home the delegated suites run as.
 */
export const DEV_TOOLS_ACCOUNT_HOME = '/home/ubuntu';

//endregion Paths

//region Shell lines

/**
 Shell functions and starting values that read the image marker and record
 what a guest step found, used and installed.
 
 @returns POSIX shell lines

 @example
 ```ts
 const lines = devToolsMarkerLines({ root: '/opt/mvm-dev-tools' });
 ```
 */
export function devToolsMarkerLines({
  root = DEV_TOOLS_ROOT,
}: {
  readonly root?: string;
} = {},): readonly string[] {
  return [
    "dev_tools_found='none'",
    "dev_tools_used='none'",
    "dev_tools_installed='none'",
    'dev_tools_marker_valid() {',
    `  dev_tools_marker_path=${root}/manifest`,
    '  if test ! -f "$dev_tools_marker_path" || test ! -r "$dev_tools_marker_path"; then',
    '    return 1',
    '  fi',
    "  if ! awk '",
    '    NR == 1 { if ($0 !~ /^digest=[0-9a-f]+$/ || length($0) != 39) exit 1; next }',
    '    {',
    '      if ($0 !~ /^[a-z][a-z0-9-]*=.+$/) exit 1',
    '      split($0, parts, "=")',
    '      if (parts[1] in seen) exit 1',
    '      seen[parts[1]] = 1',
    '    }',
    '    END { if (NR < 2) exit 1 }',
    "  ' \"$dev_tools_marker_path\"; then",
    '    return 1',
    '  fi',
    '  return 0',
    '}',
    'dev_tools_has() {',
    '  dev_tools_wanted_tool="$1"',
    '  dev_tools_wanted_release="$2"',
    '  if ! dev_tools_marker_valid; then',
    '    return 1',
    '  fi',
    '  if grep --fixed-strings --line-regexp --quiet -- "$dev_tools_wanted_tool=$dev_tools_wanted_release" "$dev_tools_marker_path"; then',
    '    return 0',
    '  fi',
    '  return 1',
    '}',
    'dev_tools_record_used() {',
    '  if test "$dev_tools_used" = none; then dev_tools_used="$1"; else dev_tools_used="$dev_tools_used $1"; fi',
    '}',
    'dev_tools_record_installed() {',
    '  if test "$dev_tools_installed" = none; then dev_tools_installed="$1"; else dev_tools_installed="$dev_tools_installed $1"; fi',
    '}',
    'if dev_tools_marker_valid; then',
    '  dev_tools_found="$(awk -F= \'NR > 1 && $1 != "packages" { value = $0; sub(/^[^=]*=/, "", value); printf "%s%s=%s", separator, $1, value; separator = " " }\' "$dev_tools_marker_path")"',
    '  if test -z "$dev_tools_found"; then dev_tools_found=none; fi',
    'fi',
  ];
}

/**
 The one shell line that records a step's marker finding, tools used from the
 image and tools installed.
 
 @param label - prefix naming the step in the guest log

 @returns one shell line

 @example
 ```ts
 devToolsLogLine('zfs prepare');
 ```
 */
export function devToolsLogLine(label: string,): string {
  return `echo "${label}: dev tools: found \${dev_tools_found}; used from image: \${dev_tools_used}; installed: \${dev_tools_installed}"`;
}

/**
 Shell lines linking one account's Cargo bin folder to the image's shared Rust
 toolchain, without touching the image's folder.

 @param accountHome - the account's home folder holding `.cargo`

 @param toolchain - the Rust toolchain release the job wants

 @returns POSIX shell lines

 @example
 ```ts
 devToolsLinkToolchainLines('/root', '1.100.0');
 ```
 */
export function devToolsLinkToolchainLines({
  accountHome,
  toolchain,
  root = DEV_TOOLS_ROOT,
}: {
  readonly accountHome: string;
  readonly toolchain: string;
  readonly root?: string;
},): readonly string[] {
  /**
   Folder holding the image's executables for the requested toolchain.
   */
  const toolchainBin = `${root}/rustup/toolchains/${toolchain}-x86_64-unknown-linux-gnu/bin`;
  return [
    `mkdir --parents ${accountHome}/.cargo/bin`,
    'for dev_tools_tool in cargo rustc rustdoc rustfmt cargo-clippy cargo-fmt clippy-driver; do',
    `  if test -x ${toolchainBin}/$dev_tools_tool; then ln --force --symbolic ${toolchainBin}/$dev_tools_tool ${accountHome}/.cargo/bin/$dev_tools_tool; fi`,
    'done',
  ];
}

//endregion Shell lines
