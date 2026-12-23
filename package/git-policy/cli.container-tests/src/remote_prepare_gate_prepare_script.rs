//! What:
//!  The extra preparation a rented machine needs for a whole gate beyond the everyday actions.
//! Why:
//!  A gate installs the static podman release,
//!  the locked Node,
//!  pnpm,
//!  Pants,
//!  the environment launcher and the repository linter,
//!  each only where missing.
//!  Captured from `package/git-policy/cli/bin/native-rented-gate-prepare.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gatePreparationScriptOf({ pins })
//! ```

/// What:
/// imports launcher_lines_of,
/// pants_lines_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_downloaded_release_lines::{
    launcher_lines_of,
    pants_lines_of,
};
/// What:
/// imports RENTED_MACHINE_ROOT,
/// RENTED_PNPM_PREFIX.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_downloaded_release_constants::{
    RENTED_MACHINE_ROOT,
    RENTED_PNPM_PREFIX,
};
/// What:
/// imports RENTED_LINTER_PREFIX,
/// RENTED_NODE_PREFIX,
/// RENTED_PODMAN_RELEASE,
/// RENTED_PODMAN_T.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_machine_constants::{
    RENTED_LINTER_PREFIX,
    RENTED_NODE_PREFIX,
    RENTED_PODMAN_RELEASE,
    RENTED_PODMAN_TARBALL_SHA256,
    RENTED_PODMAN_TARBALL_URL,
};
/// What:
/// imports DownloadedRelease,
/// RentedMachinePins.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_release_types::{
    DownloadedRelease,
    RentedMachinePins,
};
/// What:
/// imports DEV_TOOLS_LINTER_DIR,
/// DEV_TOOLS_NODE_DIR,
/// DEV_TOOLS_PNPM_DIR.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_dev_tools::{
    DEV_TOOLS_LINTER_DIR,
    DEV_TOOLS_NODE_DIR,
    DEV_TOOLS_PNPM_DIR,
    dev_tools_log_line_of,
    dev_tools_marker_lines_of,
};

/// What:
///  `GATE_PREPARATION_ALREADY_LINE` is the line a caller greps for to confirm the gate preparation ran.
/// Why:
///  Both a door and the report read this literal sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATE_PREPARATION_ALREADY_LINE = "RENTED-MACHINE: the gate's own pieces are installed";
/// ```
pub const GATE_PREPARATION_ALREADY_LINE: &str =
    "RENTED-MACHINE: the gate's own pieces are installed";

/// What:
///  `PODMAN_ARCHIVE_ROOT` is where the static podman archive's `usr` tree is unpacked before copying.
/// Why:
///  Keeping the archive's README and completion files off the machine root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POPMAN_ARCHIVE_ROOT = '/opt/podman-static';
/// ```
const PODMAN_ARCHIVE_ROOT: &str = "/opt/podman-static";

/// What:
///  `SECCOMP_PROFILE` is the profile path the gate containers copy theirs from.
/// Why:
///  The archive's etc tree carries the file copied to this path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECCOMP_PROFILE = '/usr/share/containers/seccomp.json';
/// ```
const SECCOMP_PROFILE: &str = "/usr/share/containers/seccomp.json";

/// What:
///  `download_lines_of` downloads one release and checks its digest.
/// Why:
///  Every downloaded file is verified before being unpacked or installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function downloadLinesOf({ release }) { return [`curl --fail --location --retry 2 --max-time 600 --output ${release.path} ${release.url}`, `printf '%s  %s\\n' ${release.sha256} ${release.path} | sha256sum --check --strict -`]; }
/// ```
fn download_lines_of(
    url: &str,
    sha256: &str,
    path: &str,
) -> Vec<String> {
    return vec![
        format!(
            "curl --fail --location --retry 2 --max-time 600 --output {path} {url}"
        ),
        format!(
            "printf '%s  %s\\n' {sha256} {path} | sha256sum --check --strict -"
        ),
    ];
}

/// What:
///  `indented_download_lines_of` returns download lines indented inside an if block.
/// Why:
///  The gate preparation wraps each block in a presence test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function indentedDownloadLinesOf({ release }) { return downloadLinesOf({ release }).map((line) => `  ${line}`); }
/// ```
fn indented_download_lines_of(
    url: &str,
    sha256: &str,
    path: &str,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in download_lines_of(url, sha256, path) {
        lines.push(format!("  {line}"));
    }
    return lines;
}

/// What:
///  `container_engine_lines` installs the static podman release and its container configuration.
/// Why:
///  The gate pulls and builds images with podman and reads the seccomp and policy files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function containerEngineLines(): string[]
/// ```
fn container_engine_lines() -> Vec<String> {
    let mut lines: Vec<String> = vec![
        format!("if dev_tools_has podman {RENTED_PODMAN_RELEASE}; then"),
        String::from("  dev_tools_record_used podman"),
        String::from("else"),
        String::from("if test ! -x /usr/local/bin/podman; then"),
        format!(
            "  echo \"RENTED-MACHINE: installing the static podman {RENTED_PODMAN_RELEASE}\""
        ),
        format!("  mkdir --parents {PODMAN_ARCHIVE_ROOT}"),
    ];
    lines.extend(indented_download_lines_of(
        RENTED_PODMAN_TARBALL_URL,
        RENTED_PODMAN_TARBALL_SHA256,
        "/root/podman-static.tar.gz",
    ));
    lines.extend(vec![
        format!(
            "  tar --extract --gzip --file /root/podman-static.tar.gz --directory {PODMAN_ARCHIVE_ROOT}"
        ),
        format!(
            "  cp --recursive --force {PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/usr/. /usr/"
        ),
        String::from("  rm --force /root/podman-static.tar.gz"),
        String::from("  dev_tools_record_installed podman"),
        String::from("fi"),
        format!("if test ! -f {SECCOMP_PROFILE}; then"),
        String::from("  mkdir --parents /usr/share/containers"),
        format!(
            "  cp --force {PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/etc/containers/seccomp.json {SECCOMP_PROFILE}"
        ),
        String::from("fi"),
        String::from("if test ! -f /etc/containers/policy.json; then"),
        String::from("  mkdir --parents /etc/containers"),
        format!(
            "  cp --force {PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/etc/containers/policy.json /etc/containers/policy.json"
        ),
        String::from("fi"),
        String::from("if test ! -f /etc/containers/registries.conf; then"),
        String::from("  mkdir --parents /etc/containers"),
        format!(
            "  cp --force {PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/etc/containers/registries.conf /etc/containers/registries.conf"
        ),
        String::from("fi"),
        String::from("if test ! -f /etc/containers/storage.conf; then"),
        String::from("  mkdir --parents /etc/containers"),
        format!(
            "  cp --force {PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/etc/containers/storage.conf /etc/containers/storage.conf"
        ),
        String::from("fi"),
        String::from("if test ! -f /etc/containers/containers.conf; then"),
        String::from("  mkdir --parents /etc/containers"),
        format!(
            "  cp --force {PODMAN_ARCHIVE_ROOT}/podman-linux-amd64/etc/containers/containers.conf /etc/containers/containers.conf"
        ),
        String::from("fi"),
        String::from("fi"),
        String::from(
            "podman info --format \"{{.Host.Security.Rootless}}\" > /dev/null",
        ),
        String::from("podman --version"),
        String::from("crun --version"),
    ]);
    return lines;
}

/// What:
///  `node_lines` installs the locked Node release and links node,
///  npm and npx.
/// Why:
///  The gate's checks are Node programs written against this release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeLinesOf({ pins }): string[]
/// ```
fn node_lines(
    release: &DownloadedRelease,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![
        format!("if dev_tools_has node {}; then", release.release),
        String::from("  dev_tools_record_used node"),
        format!("  rm --recursive --force {RENTED_NODE_PREFIX}"),
        format!("  ln --force --symbolic {DEV_TOOLS_NODE_DIR} {RENTED_NODE_PREFIX}"),
        format!("elif test ! -x {RENTED_NODE_PREFIX}/bin/node; then"),
        format!("  echo \"RENTED-MACHINE: installing Node {}\"", release.release),
        format!("  mkdir --parents {RENTED_NODE_PREFIX}"),
    ];
    lines.extend(indented_download_lines_of(
        release.tarball_url.as_str(),
        release.tarball_sha256.as_str(),
        "/root/node.tar.gz",
    ));
    lines.extend(vec![
        format!(
            "  tar --extract --gzip --file /root/node.tar.gz --directory {RENTED_NODE_PREFIX} --strip-components=1"
        ),
        String::from("  rm --force /root/node.tar.gz"),
        String::from("  dev_tools_record_installed node"),
        String::from("fi"),
        format!(
            "ln --force --symbolic {RENTED_NODE_PREFIX}/bin/node /usr/local/bin/node"
        ),
        format!("ln --force --symbolic {RENTED_NODE_PREFIX}/bin/npm /usr/local/bin/npm"),
        format!("ln --force --symbolic {RENTED_NODE_PREFIX}/bin/npx /usr/local/bin/npx"),
        String::from("node --version"),
    ]);
    return lines;
}

/// What:
///  `workspace_pnpm_lines` installs or links the locked pnpm release a gate's workspace install needs.
/// Why:
///  The gate runs pnpm install --frozen-lockfile before its checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workspacePnpmLinesOf({ pins }): string[]
/// ```
fn workspace_pnpm_lines(
    release: &DownloadedRelease,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![
        format!("if dev_tools_has pnpm {}; then", release.release),
        String::from("  dev_tools_record_used pnpm"),
        format!("  rm --recursive --force {RENTED_PNPM_PREFIX}"),
        format!("  ln --force --symbolic {DEV_TOOLS_PNPM_DIR} {RENTED_PNPM_PREFIX}"),
        String::from("else"),
        format!("if test ! -x {RENTED_PNPM_PREFIX}/pnpm; then"),
        format!(
            "  echo \"RENTED-MACHINE: installing pnpm {}\"",
            release.release
        ),
        format!("  mkdir --parents {RENTED_PNPM_PREFIX}"),
    ];
    lines.extend(indented_download_lines_of(
        release.tarball_url.as_str(),
        release.tarball_sha256.as_str(),
        "/root/pnpm.tar.gz",
    ));
    lines.extend(vec![
        format!(
            "  tar --extract --gzip --file /root/pnpm.tar.gz --directory {RENTED_PNPM_PREFIX}"
        ),
        String::from("  rm --force /root/pnpm.tar.gz"),
        String::from("  dev_tools_record_installed pnpm"),
        String::from("fi"),
        format!("chmod 0755 {RENTED_PNPM_PREFIX}/pnpm"),
        String::from("fi"),
        format!("ln --force --symbolic {RENTED_PNPM_PREFIX}/pnpm /usr/local/bin/pnpm"),
        String::from("pnpm --version --silent"),
        format!(
            "echo \"RENTED-MACHINE: the gate's pnpm is {}\"",
            release.release
        ),
    ]);
    return lines;
}

/// What:
///  `linter_lines` installs the locked repository linter and links it by name.
/// Why:
///  Three package test files start monochromatic-lint from the checkout search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linterLinesOf({ pins }): string[]
/// ```
fn linter_lines(
    release: &DownloadedRelease,
) -> Vec<String> {
    let mut lines: Vec<String> = vec![
        format!("if dev_tools_has monochromatic-lint {}; then", release.release),
        String::from("  dev_tools_record_used monochromatic-lint"),
        format!("  rm --recursive --force {RENTED_LINTER_PREFIX}"),
        format!("  ln --force --symbolic {DEV_TOOLS_LINTER_DIR} {RENTED_LINTER_PREFIX}"),
        String::from("else"),
        format!("if test ! -x {RENTED_LINTER_PREFIX}/monochromatic-lint; then"),
        format!(
            "  echo \"RENTED-MACHINE: installing the repository linter {}\"",
            release.release
        ),
        format!("  mkdir --parents {RENTED_LINTER_PREFIX}"),
    ];
    lines.extend(indented_download_lines_of(
        release.tarball_url.as_str(),
        release.tarball_sha256.as_str(),
        "/root/monochromatic-lint.tar.gz",
    ));
    lines.extend(vec![
        format!(
            "  tar --extract --gzip --file /root/monochromatic-lint.tar.gz --directory {RENTED_LINTER_PREFIX} --strip-components=1"
        ),
        String::from("  rm --force /root/monochromatic-lint.tar.gz"),
        String::from("  dev_tools_record_installed monochromatic-lint"),
        String::from("fi"),
        format!("chmod 0755 {RENTED_LINTER_PREFIX}/monochromatic-lint"),
        String::from("fi"),
        format!(
            "ln --force --symbolic {RENTED_LINTER_PREFIX}/monochromatic-lint /usr/local/bin/monochromatic-lint"
        ),
        String::from("monochromatic-lint --version"),
    ]);
    return lines;
}

/// What:
///  `gate_preparation_script_of` returns the complete rented gate preparation script.
/// Why:
///  A rented gate machine runs this once before its first gate action.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gatePreparationScriptOf({ pins }): string
/// ```
pub fn gate_preparation_script_of(pins: &RentedMachinePins) -> String {
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from("export DEBIAN_FRONTEND=noninteractive"),
    ];
    lines.extend(dev_tools_marker_lines_of());
    lines.push(format!("mkdir --parents {RENTED_MACHINE_ROOT}"));
    lines.extend(container_engine_lines());
    lines.extend(node_lines(&pins.node));
    lines.extend(workspace_pnpm_lines(&pins.pnpm));
    lines.extend(pants_lines_of(&pins.pants));
    lines.extend(launcher_lines_of());
    lines.extend(linter_lines(&pins.lint));
    lines.push(dev_tools_log_line_of("RENTED-MACHINE"));
    lines.push(format!(
        "echo {}",
        serde_json::to_string(GATE_PREPARATION_ALREADY_LINE)
            .expect("a string literal always serializes as JSON")
    ));
    lines.push(String::new());
    return lines.join("\n");
}
