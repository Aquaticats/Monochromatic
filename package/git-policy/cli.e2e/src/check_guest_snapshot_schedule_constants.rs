//! What:
//!  The fixed words,
//!  time bounds,
//!  marker lines and guest scripts of the Sanoid snapshot schedule guest driver.
//! Why:
//!  The TypeScript driver prints and sends these exact texts,
//!  so the Rust port keeps each one in one place instead of joining strings at every call site.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from e2e/sanoid-coverage-guest.ts
//! const CRATE_DIR = '/opt/git-policy-cli-sanoid-coverage';
//! const GREEN_MARKERS = ['SANOID-GUEST layout-built', ...];
//! ```

/// What:
///  The folder the crate is unpacked into and built inside the guest.
///  `&'static str` is part of the executable rather than an owned `String`,
///  because it never changes and no allocation is needed.
/// Why:
///  Both the build script and the arm script cd into the same guest folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_DIR = '/opt/git-policy-cli-sanoid-coverage';
/// ```
pub const CRATE_DIR: &str = "/opt/git-policy-cli-sanoid-coverage";

/// Import the export lines that set a guest build's jobs and codegen units.
/// What:
///  `guest_build_export_lines()` computes the job count and codegen units from the guest's own processors and memory;
///  its sibling fixed `CARGO_BUILD_JOBS=2` kept a large guest on two processors.
/// Why:
///  both the build script and the arm script export those values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBuildExportLines } from './guest-build-shell-words.ts';
/// ```
use crate::guest_build_shell_words::guest_build_export_lines;

/// What:
///  The guest variable the arm reads to confirm it runs in the named guest.
///  `&'static str` avoids allocating one constant.
/// Why:
///  The arm prints `SKIP` when this variable is absent or empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_VARIABLE = 'CLI_GIT_ZFS_SANOID_GUEST';
/// ```
pub const GUEST_VARIABLE: &str = "CLI_GIT_ZFS_SANOID_GUEST";

/// What:
///  The Sanoid release the arms measure.
///  `&'static str` holds the version word without allocation.
/// Why:
///  The install script checks the measured release against this word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANOID_RELEASE = '2.3.0';
/// ```
pub const SANOID_RELEASE: &str = "2.3.0";

/// What:
///  Where the measured Sanoid release is unpacked inside the guest.
///  `&'static str` is a fixed path in the guest image.
/// Why:
///  The arm runs this release and the defaults file beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANOID_SOURCE = `/opt/sanoid-${SANOID_RELEASE}`;
/// ```
pub const SANOID_SOURCE: &str = "/opt/sanoid-2.3.0";

/// What:
///  The published archive address the guest downloads for the measured release.
///  `&'static str` holds the exact URL the TypeScript sends.
/// Why:
///  The install script requests this address and checks the archive digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANOID_URL = `https://github.com/jimsalterjrs/sanoid/archive/refs/tags/v${SANOID_RELEASE}.tar.gz`;
/// ```
pub const SANOID_URL: &str =
    "https://github.com/jimsalterjrs/sanoid/archive/refs/tags/v2.3.0.tar.gz";

/// What:
///  The SHA-256 digest of that archive,
///  copied from `e2e/sanoid-coverage-guest.ts` as the measured release's data.
///  `&'static str` keeps the digest in the install script without allocation.
/// Why:
///  A regenerated GitHub archive must fail the digest check rather than measure other bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANOID_SHA256 = '1d8735a271a34ec87ea46313a66f6f20bd38b583886924574d3c1f72ea173620';
/// ```
pub const SANOID_SHA256: &str = "1d8735a271a34ec87ea46313a66f6f20bd38b583886924574d3c1f72ea173620";

/// What:
///  The release word of the Ubuntu package kept beside the measured release as a control.
///  `&'static str` avoids allocating one short word.
/// Why:
///  The install script refuses a package whose version is not this control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONTROL_RELEASE = '2.2';
/// ```
pub const CONTROL_RELEASE: &str = "2.2";

/// What:
///  Milliseconds the guest's Sanoid install may take.
///  `i64` matches the timeout fields the shared runner takes,
///  unlike `u32` which would need conversion.
/// Why:
///  The install runs apt and a download on a rented machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SANOID_INSTALL_TIMEOUT_MS = 600_000;
/// ```
pub const SANOID_INSTALL_TIMEOUT_MS: i64 = 600_000;

/// What:
///  Milliseconds the guest's crate build may take.
///  `i64` matches the shared step request's timeout field.
/// Why:
///  Building the wrapper's test binary takes minutes inside the guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CRATE_BUILD_TIMEOUT_MS = 2_400_000;
/// ```
pub const CRATE_BUILD_TIMEOUT_MS: i64 = 2_400_000;

/// What:
///  Milliseconds the coverage arm may take.
///  `i64` matches the shared step request's timeout field.
/// Why:
///  The arm creates a file-backed pool and runs several Sanoid passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ARM_TIMEOUT_MS = 1_200_000;
/// ```
pub const ARM_TIMEOUT_MS: i64 = 1_200_000;

/// What:
///  The guest name used when the command line gives no `--name`.
///  `&'static str` is the fixed default word.
/// Why:
///  A real run names its disposable guest this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_GUEST_NAME = 'git-policy-sanoid-coverage';
/// ```
pub const DEFAULT_GUEST_NAME: &str = "git-policy-sanoid-coverage";

/// What:
///  The log folder name below the wrapper package's `target` folder when the command line gives no `--log-dir`.
///  `&'static str` names one fixed folder.
/// Why:
///  The default matches the TypeScript driver's own log location.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_LOG_DIRECTORY_NAME = 'sanoid-coverage-guest-logs';
/// ```
pub const DEFAULT_LOG_DIRECTORY_NAME: &str = "sanoid-coverage-guest-logs";

/// What:
///  The word a test binary prints at the start of a line when its arm did not run.
///  `&'static str` is the exact word the driver searches for at line starts.
/// Why:
///  A green exit status with `SKIP` is a failed run rather than a measured one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SKIP_WORD = 'SKIP';
/// ```
pub const SKIP_WORD: &str = "SKIP";

/// What:
///  The label the whole-run lifecycle uses in its keep-guest and no-destroy lines.
///  `&'static str` holds the fixed driver label.
/// Why:
///  Those lines name this driver so a person knows which guest was kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// label: 'git-policy sanoid-coverage guest'
/// ```
pub const LIFECYCLE_LABEL: &str = "git-policy sanoid-coverage guest";

/// What:
///  The log name the Sanoid install step writes inside the log directory.
///  `&'static str` names one file inside the run's log folder.
/// Why:
///  A failed `mvm exec` names this log in its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'guest-sanoid-install.log'
/// ```
pub const SANOID_INSTALL_LOG: &str = "guest-sanoid-install.log";

/// What:
///  The log name the crate build step writes inside the log directory.
///  `&'static str` names one file inside the run's log folder.
/// Why:
///  A failed `mvm exec` names this log in its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'guest-crate-build.log'
/// ```
pub const CRATE_BUILD_LOG: &str = "guest-crate-build.log";

/// What:
///  The log name the coverage arm writes inside the log directory.
///  `&'static str` names one file inside the run's log folder.
/// Why:
///  The driver reads this log back and judges its markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// log: 'guest-arm.log'
/// ```
pub const ARM_LOG: &str = "guest-arm.log";

/// What:
///  The lines a green arm must print,
///  one per claim it makes.
///  `[&str; 13]` is a fixed list borrowed from the executable;
///  the siblings `Vec<String>` and `&[String]` would allocate at compile time.
/// Why:
///  A missing line means the arm ran without performing what it claims.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GREEN_MARKERS: readonly string[] = [ ... ];
/// ```
pub const GREEN_MARKERS: [&str; 13] = [
    "SANOID-GUEST layout-built",
    "SANOID-GUEST coverage-passes",
    "SANOID-GUEST 2-3-0-covers-home-only",
    "SANOID-GUEST 2-3-0-order-captures-the-exclusion",
    "SANOID-GUEST 2-3-0-zfs-recursion-captures-the-exclusion",
    "SANOID-GUEST 2-2-0-covers-home-only",
    "SANOID-GUEST 2-2-0-order-captures-the-exclusion",
    "SANOID-GUEST prune-keeps-the-pinned-origin",
    "SANOID-GUEST marker-finding-and-correction-apply",
    "SANOID-GUEST order-finding-and-correction-apply",
    "SANOID-GUEST recursion-finding-and-correction-apply",
    "SANOID-GUEST store-finding-and-nothing-reaches-it",
    "SANOID-GUEST guard-scope-names-what-it-cannot-prune",
];

/// What:
///  Build the guest script that installs the Ubuntu control package and the measured Sanoid archive.
///  `String` owns the joined script text because the runner borrows one constructed string;
///  the sibling `&'static str` would need one very long literal.
/// Why:
///  The prepare step sends this exact script through `mvm exec`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', ...].join('\n');
/// ```
pub fn prepare_script() -> String {
    // What: `lines` is the array of script lines in order.
    // Why: The TypeScript joins its line array with newlines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = ['set -eu'].join('\n');
    // ```
    let lines: [&str; 14] = [
        "set -eu",
        "export DEBIAN_FRONTEND=noninteractive",
        "apt-get --option Acquire::Retries=2 --yes install sanoid > /root/sanoid-install.log 2>&1",
        "installed=$(command -v sanoid)",
        "installed_version=$(\"$installed\" --version)",
        "echo \"installed $installed_version at $installed\" >> /root/sanoid-install.log",
        "case \"$installed_version\" in *2.2*) ;; *) echo \"the Ubuntu package is not 2.2: $installed_version\" >&2; exit 1;; esac",
        "curl --fail --location --retry 3 --max-time 600 --output /root/sanoid-2.3.0.tar.gz https://github.com/jimsalterjrs/sanoid/archive/refs/tags/v2.3.0.tar.gz >> /root/sanoid-install.log 2>&1",
        "printf '%s  %s\\n' 1d8735a271a34ec87ea46313a66f6f20bd38b583886924574d3c1f72ea173620 /root/sanoid-2.3.0.tar.gz | sha256sum --check --strict - >> /root/sanoid-install.log 2>&1",
        "tar --extract --gzip --file /root/sanoid-2.3.0.tar.gz --directory /opt",
        "measured=$(perl /opt/sanoid-2.3.0/sanoid --version)",
        "case \"$measured\" in *2.3.0*) ;; *) echo \"the archive is not 2.3.0: $measured\" >&2; exit 1;; esac",
        "echo \"measured $measured from the archive\" >> /root/sanoid-install.log",
        "tail --lines=6 /root/sanoid-install.log",
    ];
    return lines.join("\n");
}

/// What:
///  Build the guest script that unpacks and builds the wrapper's test binary.
///  `String` owns the joined text for the step runner.
/// Why:
///  The build step sends this exact script through `mvm exec`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', ...].join('\n');
/// ```
pub fn build_script() -> String {
    // What: `lines` holds the build script lines in order.
    // Why: The runner needs one string with the same line breaks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = ['set -eu'].join('\n');
    // ```
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from(
            "if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi",
        ),
        String::from("rm --recursive --force /opt/git-policy-cli-sanoid-coverage"),
        String::from("mkdir --parents /opt/git-policy-cli-sanoid-coverage"),
        String::from(
            "tar --extract --gzip --file /root/subject.tar.gz --directory /opt/git-policy-cli-sanoid-coverage",
        ),
        String::from("cd /opt/git-policy-cli-sanoid-coverage/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
    ];
    lines.extend(guest_build_export_lines());
    lines.extend([
        String::from("if cargo build --locked --test native_binary > /root/sanoid-coverage-build.log 2>&1; then status=0; else status=$?; fi"),
        String::from("grep --extended-regexp \"^(error|warning)\" --after-context=6 /root/sanoid-coverage-build.log | tail --lines=80 || true"),
        String::from("tail --lines=5 /root/sanoid-coverage-build.log"),
        String::from("exit $status"),
    ]);
    return lines.join("\n");
}

/// What:
///  Build the guest script that runs the Sanoid coverage arm.
///  `guest_hostname` is borrowed to form the exported guest variable line,
///  and `String` owns the joined script.
/// Why:
///  The arm step sends this exact script through `mvm exec`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', ..., `export ${GUEST_VARIABLE}=${backend.hostnameOf(chosen.name)}`, ...].join('\n');
/// ```
pub fn arm_script(guest_hostname: &str) -> String {
    // What: `guest_line` is the one line naming the guest the arm runs in.
    // Why: The arm reads this variable and prints SKIP when it is absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const guestLine = `export ${GUEST_VARIABLE}=${backend.hostnameOf(chosen.name)}`;
    // ```
    let guest_line: String = format!("export {GUEST_VARIABLE}={guest_hostname}");
    // What: `lines` collects the fixed lines and the formatted guest line.
    // Why: The script is one newline-joined text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = [ ...lines, guestLine, ... ].join('\n');
    // ```
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        format!("cd {CRATE_DIR}/package/git-policy/cli"),
        String::from(
            "export PATH=/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:$PATH",
        ),
        String::from("export LD_LIBRARY_PATH=/opt/openzfs-2.4.4/lib"),
    ];
    lines.extend(guest_build_export_lines());
    lines.push(guest_line);
    lines.extend([
        String::from(
            "if /root/.cargo/bin/cargo nextest run --locked --test native_binary --no-capture --status-level all --filterset \"test(zfs_sanoid_coverage_guest)\" > /root/sanoid-coverage-arm.log 2>&1; then status=0; else status=$?; fi",
        ),
        String::from("cat /root/sanoid-coverage-arm.log"),
        String::from("exit $status"),
    ]);
    return lines.join("\n");
}

/// What:
///  Copy the green markers into owned strings for the shared marker checker.
///  `Vec<String>` owns the copies because `require_markers` takes a slice of owned strings;
///  the sibling `&[&str]` would need another checker signature.
/// Why:
///  The shared arm log module compares whole marker strings in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...GREEN_MARKERS];
/// ```
pub fn green_markers_owned() -> Vec<String> {
    // What: `markers` collects one owned copy per static marker.
    // Why: The shared marker checker takes `&[String]`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markers = GREEN_MARKERS.map((line) => line);
    // ```
    let markers: Vec<String> = GREEN_MARKERS
        .iter()
        .map(|marker| return (*marker).to_owned())
        .collect();
    return markers;
}
