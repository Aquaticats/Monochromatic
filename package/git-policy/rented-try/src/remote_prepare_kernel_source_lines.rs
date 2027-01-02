//! What:
//!  Shell lines that download,
//!  verify,
//!  unpack and prepare one running kernel's source tree from kernel.org.
//! Why:
//!  The btrfs module build in the preparation needs the running kernel's source and configuration,
//!  checked against kernel.org's signed digest list,
//!  and refuses configurations that cannot load an unsigned module.
//!  Captured from `package/git-policy/cli/bin/linux-kernel-source-modules-for-a-running-release.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runningReleaseKernelSourceLines({ label, hintReference, sourceDirectory, tarballPath, sumsPath, configEdits, subject, site, defineRelease })
//! ```

/// What:
///  `RunningReleaseKernelSourceOptions` holds the paths,
///  label,
///  hint and configuration edits one caller supplies.
/// Why:
///  Defaults cover site,
///  proc and boot directories,
///  timeouts and retries so the caller names only what differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunningReleaseKernelSourceOptions = { label: string; hintReference: string; sourceDirectory: string; tarballPath: string; sumsPath: string; configEdits: readonly string[]; subject: string; site?: string; defineRelease?: boolean; procDirectory?: string; bootDirectory?: string; downloadTimeoutSeconds?: number; sumsTimeoutSeconds?: number; downloadRetries?: number };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct RunningReleaseKernelSourceOptions<'a> {
    /// Prefix printed before every message.
    pub label: &'a str,
    /// Shell expression naming the caller's hint variable.
    pub hint_reference: &'a str,
    /// Directory the extracted source tree stands in.
    pub source_directory: &'a str,
    /// File the release archive is downloaded to.
    pub tarball_path: &'a str,
    /// File the digest list is downloaded to.
    pub sums_path: &'a str,
    /// Configuration edits run before olddefconfig.
    pub config_edits: &'a [String],
    /// Subject named in refusal sentences.
    pub subject: &'a str,
    /// kernel.org base address.
    pub site: &'a str,
    /// Whether to emit `KERNEL_RELEASE=$(uname -r)` first.
    pub define_release: bool,
    /// Directory holding `config.gz`,
    /// or `/proc` by default.
    pub proc_directory: &'a str,
    /// Directory holding `config-<release>`,
    /// or `/boot` by default.
    pub boot_directory: &'a str,
    /// Seconds one archive download may take.
    pub download_timeout_seconds: u32,
    /// Seconds the digest-list download may take.
    pub sums_timeout_seconds: u32,
    /// How often curl retries a mid-transfer failure.
    pub download_retries: u32,
}

/// What:
///  `running_release_kernel_source_lines` returns the shell lines for one running kernel source.
/// Why:
///  Both the btrfs preparation and the ZFS guest recipe call this one shared sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runningReleaseKernelSourceLines(options): string[]
/// ```
pub fn running_release_kernel_source_lines(
    options: &RunningReleaseKernelSourceOptions<'_>
) -> Vec<String> {
    let label: &str = options.label;
    let hint: &str = options.hint_reference;
    let subject: &str = options.subject;
    let source: &str = options.source_directory;
    let tarball: &str = options.tarball_path;
    let sums: &str = options.sums_path;
    let proc_dir: &str = options.proc_directory;
    let boot_dir: &str = options.boot_directory;
    let site: &str = options.site;
    let mut lines: Vec<String> = Vec::new();
    if options.define_release {
        lines.push(String::from("KERNEL_RELEASE=$(uname -r)"));
    }
    lines.push(String::from(
        "KERNEL_SERIES=$(uname -r | cut --delimiter=. --fields=1)",
    ));
    lines.push(format!(
        "if ! curl --fail --location --retry {} --max-time {} --output {tarball} {site}/v$KERNEL_SERIES.x/linux-$KERNEL_RELEASE.tar.xz; then",
        options.download_retries, options.download_timeout_seconds
    ));
    lines.push(format!(
        "  echo \"{label}: kernel.org has no source tarball linux-$KERNEL_RELEASE.tar.xz for this machine kernel; the {subject} cannot be built. {hint}\" >&2"
    ));
    lines.push(String::from("  exit 1"));
    lines.push(String::from("fi"));
    lines.push(format!(
        "if ! curl --fail --location --retry {} --max-time {} --output {sums} {site}/v$KERNEL_SERIES.x/sha256sums.asc; then",
        options.download_retries, options.sums_timeout_seconds
    ));
    lines.push(format!(
        "  echo \"{label}: kernel.org has no sha256sums.asc for source series v$KERNEL_SERIES.x, so the {subject} for kernel $KERNEL_RELEASE cannot be checked. {hint}\" >&2"
    ));
    lines.push(String::from("  exit 1"));
    lines.push(String::from("fi"));
    lines.push(format!(
        "KERNEL_SHA256=$(awk -v name=\"linux-$KERNEL_RELEASE.tar.xz\" '$2 == name {{print $1}}' {sums})"
    ));
    lines.push(String::from("if test -z \"$KERNEL_SHA256\"; then"));
    lines.push(format!(
        "  echo \"{label}: kernel.org sha256sums.asc names no linux-$KERNEL_RELEASE.tar.xz, so the {subject} for kernel $KERNEL_RELEASE cannot be checked. {hint}\" >&2"
    ));
    lines.push(String::from("  exit 1"));
    lines.push(String::from("fi"));
    lines.push(format!(
        "printf '%s  %s\\n' \"$KERNEL_SHA256\" {tarball} | sha256sum --check --strict -"
    ));
    lines.push(format!("if test -d {source}; then"));
    lines.push(format!("  rm --recursive --force {source}"));
    lines.push(String::from("fi"));
    lines.push(format!("mkdir --parents {source}"));
    lines.push(format!(
        "tar --extract --xz --file {tarball} --directory {source} --strip-components=1"
    ));
    lines.push(format!("if test -r {proc_dir}/config.gz; then"));
    lines.push(format!("  zcat {proc_dir}/config.gz > {source}/.config"));
    lines.push(format!(
        "elif test -r {boot_dir}/config-$KERNEL_RELEASE; then"
    ));
    lines.push(format!(
        "  cp {boot_dir}/config-$KERNEL_RELEASE {source}/.config"
    ));
    lines.push(String::from("else"));
    lines.push(format!(
        "  echo \"{label}: kernel $KERNEL_RELEASE exposes no configuration at {proc_dir}/config.gz or {boot_dir}/config-$KERNEL_RELEASE, so its {subject} cannot be built from the running configuration. {hint}\" >&2"
    ));
    lines.push(String::from("  exit 1"));
    lines.push(String::from("fi"));
    lines.push(format!("cp {source}/.config {source}/.config.running"));
    lines.push(format!(
        "if ! grep --quiet '^CONFIG_MODULES=y' {source}/.config.running; then"
    ));
    lines.push(format!(
        "  echo \"{label}: kernel $KERNEL_RELEASE was built without CONFIG_MODULES, so its {subject} cannot be loaded. {hint}\" >&2"
    ));
    lines.push(String::from("  exit 1"));
    lines.push(String::from("fi"));
    lines.push(format!(
        "if grep --quiet '^CONFIG_MODVERSIONS=y' {source}/.config.running; then"
    ));
    lines.push(format!(
        "  echo \"{label}: kernel $KERNEL_RELEASE was built with CONFIG_MODVERSIONS=y, whose symbol versions are not in {proc_dir}/config.gz or {boot_dir}/config-$KERNEL_RELEASE, so its {subject} cannot be built safely. {hint}\" >&2"
    ));
    lines.push(String::from("  exit 1"));
    lines.push(String::from("fi"));
    lines.push(format!(
        "if grep --quiet '^CONFIG_MODULE_SIG_FORCE=y' {source}/.config.running; then"
    ));
    lines.push(format!(
        "  echo \"{label}: kernel $KERNEL_RELEASE requires signed modules (CONFIG_MODULE_SIG_FORCE=y), so its unsigned {subject} cannot be loaded. {hint}\" >&2"
    ));
    lines.push(String::from("  exit 1"));
    lines.push(String::from("fi"));
    lines.push(format!("cd {source}"));
    for edit in options.config_edits {
        lines.push(edit.clone());
    }
    lines.push(String::from("make olddefconfig"));
    lines.push(String::from(": > Module.symvers"));
    lines.push(String::from("make --jobs=\"$(nproc)\" modules_prepare"));
    return lines;
}

/// What:
///  `default_running_release_kernel_source_options` builds the options with the TypeScript defaults.
/// Why:
///  Callers overriding only a few fields start from these shared defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { site: KERNEL_SOURCE_SITE, defineRelease: true, procDirectory: '/proc', bootDirectory: '/boot', downloadTimeoutSeconds: 900, sumsTimeoutSeconds: 120, downloadRetries: 2 }
/// ```
pub fn default_running_release_kernel_source_options<'a>(
    label: &'a str,
    hint_reference: &'a str,
    source_directory: &'a str,
    tarball_path: &'a str,
    sums_path: &'a str,
    config_edits: &'a [String],
    subject: &'a str,
) -> RunningReleaseKernelSourceOptions<'a> {
    return RunningReleaseKernelSourceOptions {
        label,
        hint_reference,
        source_directory,
        tarball_path,
        sums_path,
        config_edits,
        subject,
        site: "https://cdn.kernel.org/pub/linux/kernel",
        define_release: true,
        proc_directory: "/proc",
        boot_directory: "/boot",
        download_timeout_seconds: 900,
        sums_timeout_seconds: 120,
        download_retries: 2,
    };
}
