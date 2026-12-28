//! What:
//!  The shell words that read the mvm dev-tools image marker and the paths of the tools that image already holds.
//! Why:
//!  Every rented machine script looks in the same image folder before it installs a tool,
//!  so each tool's release check and its log summary live in one place.

/// What:
///  `DEV_TOOLS_ROOT` is the folder the mvm dev-tools image keeps its tools in.
/// Why:
///  Every tool path and the marker path derive from this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_ROOT = '/opt/mvm-dev-tools';
/// ```
pub const DEV_TOOLS_ROOT: &str = "/opt/mvm-dev-tools";

/// What:
///  `DEV_TOOLS_MANIFEST_PATH` is the image's marker naming its digest and each release.
/// Why:
///  A job reads this one file to learn whether the image carries the release it wants.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_MANIFEST_PATH = `${DEV_TOOLS_ROOT}/manifest`;
/// ```
pub const DEV_TOOLS_MANIFEST_PATH: &str = "/opt/mvm-dev-tools/manifest";

/// What:
///  `DEV_TOOLS_NODE_DIR` is the image's Node folder.
/// Why:
///  The rented gate links its Node prefix here when the marker names its release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_NODE_DIR = `${DEV_TOOLS_ROOT}/node`;
/// ```
pub const DEV_TOOLS_NODE_DIR: &str = "/opt/mvm-dev-tools/node";

/// What:
///  `DEV_TOOLS_PNPM_DIR` is the image's pnpm folder.
/// Why:
///  Rented scripts link their pnpm prefix here when the marker matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_PNPM_DIR = `${DEV_TOOLS_ROOT}/pnpm`;
/// ```
pub const DEV_TOOLS_PNPM_DIR: &str = "/opt/mvm-dev-tools/pnpm";

/// What:
///  `DEV_TOOLS_PANTS_DIR` is the image's Pants folder.
/// Why:
///  Rented scripts link their Pants prefix here when the marker matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_PANTS_DIR = `${DEV_TOOLS_ROOT}/pants`;
/// ```
pub const DEV_TOOLS_PANTS_DIR: &str = "/opt/mvm-dev-tools/pants";

/// What:
///  `DEV_TOOLS_PWSH_DIR` is the image's PowerShell 7 folder.
/// Why:
///  Rented scripts link their pwsh prefix here when the marker matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_PWSH_DIR = `${DEV_TOOLS_ROOT}/pwsh`;
/// ```
pub const DEV_TOOLS_PWSH_DIR: &str = "/opt/mvm-dev-tools/pwsh";

/// What:
///  `DEV_TOOLS_LINTER_DIR` is the image's repository linter folder.
/// Why:
///  The rented gate links its linter prefix here when the marker matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_LINTER_DIR = `${DEV_TOOLS_ROOT}/linter`;
/// ```
pub const DEV_TOOLS_LINTER_DIR: &str = "/opt/mvm-dev-tools/linter";

/// What:
///  `DEV_TOOLS_PODMAN_DIR` is the image's static podman archive folder.
/// Why:
///  The gate reads podman and its container configuration from the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_PODMAN_DIR = `${DEV_TOOLS_ROOT}/podman`;
/// ```
pub const DEV_TOOLS_PODMAN_DIR: &str = "/opt/mvm-dev-tools/podman";

/// What:
///  `DEV_TOOLS_PODMAN_ARCHIVE` is the unpacked podman archive inside the image.
/// Why:
///  The image's podman binaries and configuration files stand below this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_PODMAN_ARCHIVE = `${DEV_TOOLS_ROOT}/podman/podman-linux-amd64`;
/// ```
pub const DEV_TOOLS_PODMAN_ARCHIVE: &str = "/opt/mvm-dev-tools/podman/podman-linux-amd64";

/// What:
///  `DEV_TOOLS_GIT_PREFIX` is the image's Git installation prefix.
/// Why:
///  The rented prepare script links its own `/opt/git` prefix here when the marker matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_GIT_PREFIX = `${DEV_TOOLS_ROOT}/git`;
/// ```
pub const DEV_TOOLS_GIT_PREFIX: &str = "/opt/mvm-dev-tools/git";

/// What:
///  `DEV_TOOLS_GIT_LFS_PREFIX` is the image's git-lfs prefix.
/// Why:
///  The rented prepare script links its own `/opt/git-lfs` prefix here when the marker matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_GIT_LFS_PREFIX = `${DEV_TOOLS_ROOT}/git-lfs`;
/// ```
pub const DEV_TOOLS_GIT_LFS_PREFIX: &str = "/opt/mvm-dev-tools/git-lfs";

/// What:
///  `DEV_TOOLS_OPENSSH_PREFIX` is the image's OpenSSH prefix.
/// Why:
///  The rented prepare script links its own `/opt/openssh` prefix here when the marker matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_OPENSSH_PREFIX = `${DEV_TOOLS_ROOT}/openssh`;
/// ```
pub const DEV_TOOLS_OPENSSH_PREFIX: &str = "/opt/mvm-dev-tools/openssh";

/// What:
///  `DEV_TOOLS_RUSTUP_HOME` is the image's shared Rust toolchain folder.
/// Why:
///  Both the root and account jobs build with this one toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_RUSTUP_HOME = `${DEV_TOOLS_ROOT}/rustup`;
/// ```
pub const DEV_TOOLS_RUSTUP_HOME: &str = "/opt/mvm-dev-tools/rustup";

/// What:
///  `DEV_TOOLS_RUSTUP_CARGO_HOME` is the folder holding rustup's own binary in the image.
/// Why:
///  A job links the actual rustup program from here without forcing the image's home on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_RUSTUP_CARGO_HOME = `${DEV_TOOLS_ROOT}/rustup-cargo`;
/// ```
pub const DEV_TOOLS_RUSTUP_CARGO_HOME: &str = "/opt/mvm-dev-tools/rustup-cargo";

/// What:
///  `DEV_TOOLS_RUSTUP_BINARY` is the image's actual rustup binary.
/// Why:
///  A job can run it with its own Rust home when it needs another toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_RUSTUP_BINARY = `${DEV_TOOLS_RUSTUP_CARGO_HOME}/bin/rustup`;
/// ```
pub const DEV_TOOLS_RUSTUP_BINARY: &str = "/opt/mvm-dev-tools/rustup-cargo/bin/rustup";

/// What:
///  `DEV_TOOLS_NEXTEST_BINARY` is the image's cargo-nextest executable.
/// Why:
///  Rented jobs link their cargo-nextest path to this file when the marker matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEV_TOOLS_NEXTEST_BINARY = `${DEV_TOOLS_ROOT}/cargo-nextest/cargo-nextest`;
/// ```
pub const DEV_TOOLS_NEXTEST_BINARY: &str = "/opt/mvm-dev-tools/cargo-nextest/cargo-nextest";

/// What:
///  `TOOLCHAIN_TOOLS` are the Rust programs a job links from the shared toolchain.
/// Why:
///  Cargo,
///  rustc and the Clippy and rustfmt helpers then resolve their own files from the image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOLCHAIN_TOOLS = ['cargo', 'rustc', 'rustdoc', 'rustfmt', 'cargo-clippy', 'cargo-fmt', 'clippy-driver'];
/// ```
pub const TOOLCHAIN_TOOLS: [&str; 7] = [
    "cargo",
    "rustc",
    "rustdoc",
    "rustfmt",
    "cargo-clippy",
    "cargo-fmt",
    "clippy-driver",
];

/// What:
///  `dev_tools_marker_lines_of` returns the shell functions and starting values
///  every rented script uses to read the image marker.
/// Why:
///  A job must trust only an intact marker and must still record what it found,
///  used and installed in one log line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = devToolsMarkerLinesOf();
/// ```
pub fn dev_tools_marker_lines_of() -> Vec<String> {
    return vec![
        String::from("dev_tools_found='none'"),
        String::from("dev_tools_used='none'"),
        String::from("dev_tools_installed='none'"),
        String::from("dev_tools_marker_valid() {"),
        format!("  dev_tools_marker_path={DEV_TOOLS_MANIFEST_PATH}"),
        String::from(
            "  if test ! -f \"$dev_tools_marker_path\" || test ! -r \"$dev_tools_marker_path\"; then",
        ),
        String::from("    return 1"),
        String::from("  fi"),
        String::from("  if ! awk '"),
        String::from(
            "    NR == 1 { if ($0 !~ /^digest=[0-9a-f]+$/ || length($0) != 39) exit 1; next }",
        ),
        String::from("    {"),
        String::from("      if ($0 !~ /^[a-z][a-z0-9-]*=.+$/) exit 1"),
        String::from("      split($0, parts, \"=\")"),
        String::from("      if (parts[1] in seen) exit 1"),
        String::from("      seen[parts[1]] = 1"),
        String::from("    }"),
        String::from("    END { if (NR < 2) exit 1 }"),
        String::from("  ' \"$dev_tools_marker_path\"; then"),
        String::from("    return 1"),
        String::from("  fi"),
        String::from("  return 0"),
        String::from("}"),
        String::from("dev_tools_has() {"),
        String::from("  dev_tools_wanted_tool=\"$1\""),
        String::from("  dev_tools_wanted_release=\"$2\""),
        String::from("  if ! dev_tools_marker_valid; then"),
        String::from("    return 1"),
        String::from("  fi"),
        String::from(
            "  if grep --fixed-strings --line-regexp --quiet -- \"$dev_tools_wanted_tool=$dev_tools_wanted_release\" \"$dev_tools_marker_path\"; then",
        ),
        String::from("    return 0"),
        String::from("  fi"),
        String::from("  return 1"),
        String::from("}"),
        String::from("dev_tools_record_used() {"),
        String::from(
            "  if test \"$dev_tools_used\" = none; then dev_tools_used=\"$1\"; else dev_tools_used=\"$dev_tools_used $1\"; fi",
        ),
        String::from("}"),
        String::from("dev_tools_record_installed() {"),
        String::from(
            "  if test \"$dev_tools_installed\" = none; then dev_tools_installed=\"$1\"; else dev_tools_installed=\"$dev_tools_installed $1\"; fi",
        ),
        String::from("}"),
        format!("if dev_tools_marker_valid; then"),
        String::from(
            "  dev_tools_found=\"$(awk -F= 'NR > 1 && $1 != \"packages\" { value = $0; sub(/^[^=]*=/, \"\", value); printf \"%s%s=%s\", separator, $1, value; separator = \" \" }' \"$dev_tools_marker_path\")\"",
        ),
        String::from("  if test -z \"$dev_tools_found\"; then dev_tools_found=none; fi"),
        String::from("fi"),
    ];
}

/// What:
///  `dev_tools_link_toolchain_lines_of` returns the shell lines that link one
///  account's Cargo bin folder to the image's shared Rust toolchain.
/// Why:
///  Both root and the account build with the shared toolchain while their Cargo
///  downloads and caches stay in their own `CARGO_HOME`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = devToolsLinkToolchainLinesOf({ accountHome: '/home/ubuntu', toolchain: 'nightly-2026-12-22' });
/// ```
pub fn dev_tools_link_toolchain_lines_of(
    account_home: &str,
    toolchain: &str,
) -> Vec<String> {
    let toolchain_bin: String =
        format!("{DEV_TOOLS_RUSTUP_HOME}/toolchains/{toolchain}-x86_64-unknown-linux-gnu/bin");
    let mut lines: Vec<String> = vec![
        format!("mkdir --parents {account_home}/.cargo/bin"),
        String::from(
            "for dev_tools_tool in cargo rustc rustdoc rustfmt cargo-clippy cargo-fmt clippy-driver; do",
        ),
    ];
    for tool in TOOLCHAIN_TOOLS {
        lines.push(format!(
            "  if test -x {toolchain_bin}/{tool}; then ln --force --symbolic {toolchain_bin}/{tool} {account_home}/.cargo/bin/{tool}; fi"
        ));
    }
    lines.push(String::from("done"));
    return lines;
}

/// What:
///  `guest_rust_toolchain_lines_of` returns the shell lines a Git-wrapper guest
///  build runs to choose the image's Rust toolchain or install the pinned one.
/// Why:
///  The wrapper builds with the repository's pinned nightly and must not write
///  into the image's shared toolchain folder when the marker already names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = guestRustToolchainLinesOf('nightly-2026-12-22');
/// ```
pub fn guest_rust_toolchain_lines_of(toolchain: &str) -> Vec<String> {
    let quoted_toolchain: String = crate::rented_commit_shell_quote::shell_quote(toolchain);
    let mut lines: Vec<String> = dev_tools_marker_lines_of();
    lines.extend(vec![
        format!("if dev_tools_has rust {toolchain}; then"),
        format!("  export RUSTUP_HOME={DEV_TOOLS_RUSTUP_HOME}"),
        String::from("  dev_tools_record_used rust"),
        String::from("else"),
        String::from("  export RUSTUP_HOME=/root/.rustup"),
        String::from("  export PATH=/root/.cargo/bin:$PATH"),
        format!("  rustup toolchain install {quoted_toolchain} --profile minimal --no-self-update --override"),
        String::from("  dev_tools_record_installed rust"),
        String::from("fi"),
        String::from("export CARGO_HOME=/root/.cargo"),
        format!("export PATH=$RUSTUP_HOME/toolchains/{toolchain}-x86_64-unknown-linux-gnu/bin:/root/.cargo/bin:$PATH"),
        dev_tools_log_line_of("guest build"),
    ]);
    return lines;
}

/// What:
///  `dev_tools_log_line_of` returns the one shell line that records a script's marker finding,
///  tools used from the image and tools installed.
/// Why:
///  A slow start is explained by one line naming what came from the image and what the job installed itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = devToolsLogLineOf('RENTED-MACHINE');
/// ```
pub fn dev_tools_log_line_of(label: &str) -> String {
    return format!(
        "echo \"{label}: dev tools: found ${{dev_tools_found}}; used from image: ${{dev_tools_used}}; installed: ${{dev_tools_installed}}\""
    );
}
