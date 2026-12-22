//! What:
//!  The build and arm shell scripts the removal-force guest arms run,
//!  their shared constants and their pool list.
//! Why:
//!  The Rust driver writes these scripts into the guest shared folder and the
//!  captured fixture pins them byte for byte against
//!  `removal-force-guest-arm-scripts.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { ARM_LOG, CRATE_DIR, SKIP_WORD, THE_POOLS, armScript, buildScript } from './removal-force-guest-arm-scripts.ts';
//! ```

/// Import the shared swap size word.
/// What:
///     `SWAP_GIBIBYTES` is the fixed `6G` swap file size the shared bounds
///     module declares (siblings are timeout bounds and file modes).
/// Why:
///     The build script creates the guest's swap file from that one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SWAP_GIBIBYTES } from '../bin/mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;

/// Import the shared single-word shell quoting helper.
/// What:
///     `shell_quote` wraps text in single quotes and escapes each inner quote
///     (sibling helpers build host paths,
/// not shell words).
/// Why:
///     The arm script quotes the nextest filterset and every marker line for
///     the guest shell exactly as the TypeScript helper does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shellQuote } from '../bin/mvm-guest-command-line.ts';
/// ```
use git_policy_cli_container_tests::guest_script_script_text::shell_quote;

/// What:
///  Where the wrapper's tree is unpacked and built inside the guest,
///  which every account may traverse.
///  `&'static str` is baked into the binary (sibling `String` would allocate
///  for one constant).
/// Why:
///  Both scripts change into this fixed guest folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const CRATE_DIR = '/opt/removal-force-guest';
/// ```
pub const CRATE_DIR: &str = "/opt/removal-force-guest";

/// What:
///  The log the arms' own nextest output is kept in inside the guest's shared
///  folder,
///  beside the host's pull logs.
///  `&'static str` names the one constant without allocation.
/// Why:
///  The arm script writes this log and the driver pulls the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ARM_LOG = 'removal-force-arm.log';
/// ```
pub const ARM_LOG: &str = "removal-force-arm.log";

/// What:
///  The word a test binary prints at the start of a line when its arm
///  returned without running.
///  `&'static str` is the one fixed refusal word.
/// Why:
///  The arm script greps for this prefix and the driver rejects a read line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SKIP_WORD = 'SKIPPED';
/// ```
pub const SKIP_WORD: &str = "SKIPPED";

/// What:
///  The OpenZFS 2.4.4 prefix the guest recipe installs.
///  A private `&'static str` because only this module builds the two scripts
///  (sibling `String` would allocate for one constant).
/// Why:
///  Both the guest PATH and the sweep binary folder derive from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENZFS_PREFIX = '/opt/openzfs-2.4.4';
/// ```
const OPENZFS_PREFIX: &str = "/opt/openzfs-2.4.4";

/// What:
///  The `PATH` the guest's OpenZFS userspace needs.
///  `&'static str` is assembled at compile time from the fixed prefix and
///  system folders (siblings `String` would allocate at run time).
/// Why:
///  The arm script exports this search path beside the Rust toolchain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPENZFS_PATH = `${OPENZFS_PREFIX}/sbin:${OPENZFS_PREFIX}/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`;
/// ```
const OPENZFS_PATH: &str = "/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin";

/// What:
///  One arm's pool name and the folder under the account's home whose file is
///  its only vdev.
///  Both fields borrow static text because the catalog is fixed
///  (sibling `String` would allocate for each entry).
/// Why:
///  Each arm makes its own pool from its own file so a dead run leaves the
///  next arm a machine it cannot see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ArmPool = { readonly pool: string; readonly root: string };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArmPool {
    /// What:
    ///  The pool's name,
    ///  which the arm that makes it names and the script destroys.
    /// Why:
    ///  Every cleanup line names this pool.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly pool: string;
    /// ```
    pub pool: &'static str,
    /// What:
    ///  The folder under `/root` holding the pool's image and checkout.
    /// Why:
    ///  The script unmounts this folder and removes its image.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readonly root: string;
    /// ```
    pub root: &'static str,
}

/// What:
///  Every pool the arms make,
///  each from its own file and folder.
///  A static slice is the ordered catalog (siblings `Vec` would allocate).
/// Why:
///  The arm script unmounts,
///  destroys and removes every pool before and after the nextest run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const THE_POOLS: readonly ArmPool[] = [ ... ];
/// ```
pub const THE_POOLS: &[ArmPool] = &[
    ArmPool {
        pool: "removalforce1",
        root: "removal-force-arm-1",
    },
    ArmPool {
        pool: "removalforce2",
        root: "removal-force-arm-2",
    },
    ArmPool {
        pool: "removalforce3",
        root: "removal-force-arm-3",
    },
    ArmPool {
        pool: "removalforce4",
        root: "removal-force-arm-4",
    },
    ArmPool {
        pool: "removalforce5",
        root: "removal-force-arm-5",
    },
    ArmPool {
        pool: "removalforce6",
        root: "removal-force-arm-6",
    },
    ArmPool {
        pool: "removalforce7",
        root: "removal-force-arm-7",
    },
    ArmPool {
        pool: "removalforce8",
        root: "removal-force-arm-8",
    },
    ArmPool {
        pool: "removalforce9",
        root: "removal-force-arm-9",
    },
    ArmPool {
        pool: "removalforce10",
        root: "removal-force-arm-10",
    },
    ArmPool {
        pool: "removalforce11",
        root: "removal-force-arm-11",
    },
    ArmPool {
        pool: "removalforce12",
        root: "removal-force-arm-12",
    },
    ArmPool {
        pool: "removalforce13",
        root: "removal-force-arm-13",
    },
    ArmPool {
        pool: "removalforce14",
        root: "removal-force-arm-14",
    },
    ArmPool {
        pool: "removalforce15",
        root: "removal-force-arm-15",
    },
    ArmPool {
        pool: "removalforce16",
        root: "removal-force-arm-16",
    },
    ArmPool {
        pool: "removalforce17",
        root: "removal-force-arm-17",
    },
    ArmPool {
        pool: "removalforce18",
        root: "removal-force-arm-18",
    },
];

/// What:
///  The script the guest runs to unpack the wrapper and build the library and
///  its test binary.
///  The returned `String` owns the newline-joined lines (sibling `&str` would
///  borrow a temporary list).
/// Why:
///  The build step pushes this exact script and requires zero status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function buildScript({ fresh }): string {
///   return [ ...(fresh ? [...] : [...]), ... ].join('\n');
/// }
/// ```
pub fn build_script(fresh: bool) -> String {
    // What: Collect the script lines in run order.
    // Why: The guest shell executes them top to bottom under `set -eu`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("set -eu"));
    lines.push(String::from("test -f /mnt/shared/subject.tar.gz"));
    lines.push(String::from(
        "cp /mnt/shared/subject.tar.gz /root/subject.tar.gz",
    ));
    if fresh {
        // What: Remove the old guest tree before creating it again.
        // Why: `--fresh` plants a clean unpack while keeping no stale files.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`rm --recursive --force ${CRATE_DIR}`);
        // ```
        lines.push(format!("rm --recursive --force {CRATE_DIR}"));
    }
    lines.push(format!("mkdir --parents {CRATE_DIR}"));
    lines.push(format!(
        "tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIR}"
    ));
    lines.push(format!("cd {CRATE_DIR}/package/git-policy/cli"));
    lines.push(String::from("export PATH=/root/.cargo/bin:$PATH"));
    lines.push(String::from("df --human-readable / /mnt/shared"));
    lines.push(String::from("free"));
    lines.push(format!(
        "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
    ));
    lines.push(String::from("free"));
    lines.push(String::from(
        "cargo build --release --locked --features test-only-switches --jobs 1 --test native_binary",
    ));
    // What: Join the lines with newlines and no trailing newline.
    // Why: The captured script text ends at the last character of the last line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.join('\n');
    // ```
    return lines.join("\n");
}

/// What:
///  The script the guest runs to perform the selected arms,
///  require every promised line and clean up every pool.
///  The returned `String` owns the joined lines.
/// Why:
///  It carries the nextest filterset and one fixed-string grep per marker,
///  exactly as the TypeScript arm script does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armScript({ name, filterset, markers }): string {
///   return [ 'set -eu', ... ].join('\n');
/// }
/// ```
pub fn arm_script(
    name: &str,
    filterset: &str,
    markers: &[String],
) -> String {
    // What: Collect the script lines in run order.
    // Why: The guest shell runs the bounded nextest command and its checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines: string[] = [];
    // ```
    let mut lines: Vec<String> = Vec::new();
    lines.push(String::from("set -eu"));
    lines.push(format!("export PATH={OPENZFS_PATH}:/root/.cargo/bin:$PATH"));
    lines.push(format!("export CLI_GIT_ZFS_REMOVAL_FORCE_GUEST={name}"));
    lines.push(format!(
        "export CLI_GIT_ZFS_SWEEP_SBIN={OPENZFS_PREFIX}/sbin"
    ));
    lines.push(format!("cd {CRATE_DIR}/package/git-policy/cli"));
    lines.push(String::from(
        "umount --recursive --force /root/.cache 2>/dev/null || true",
    ));
    for pool in THE_POOLS {
        // What: Unmount one arm pool folder left by an earlier run.
        // Why: A reused guest must start with no mount of a gone pool.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`umount --recursive --force /root/${pool.root} 2>/dev/null || true`);
        // ```
        lines.push(format!(
            "umount --recursive --force /root/{} 2>/dev/null || true",
            pool.root
        ));
    }
    // What: Run the selected nextest arms while keeping their output and status.
    // Why: The log must reach the shared folder before any assertion fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lines.push(`if cargo nextest run ... --filterset ${shellQuote(filterset)} > /root/${ARM_LOG} 2>&1; then status=0; else status=$?; fi`);
    // ```
    lines.push(format!(
        "if cargo nextest run --release --locked --features test-only-switches --test native_binary --no-capture --no-fail-fast --status-level fail --filterset {} > /root/{ARM_LOG} 2>&1; then status=0; else status=$?; fi",
        shell_quote(filterset)
    ));
    lines.push(format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG} || true"));
    lines.push(format!("tail --lines=200 /root/{ARM_LOG}"));
    lines.push(String::from("test \"$status\" = 0"));
    lines.push(format!(
        "if grep --quiet '^{SKIP_WORD}' /root/{ARM_LOG}; then echo 'an arm returned without running'; exit 1; fi"
    ));
    for marker in markers {
        // What: Require one promised marker line as a fixed string.
        // Why: A missing marker means the arm ran without doing its scene.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`grep --quiet --fixed-strings ${shellQuote(marker)} /root/${ARM_LOG}`);
        // ```
        lines.push(format!(
            "grep --quiet --fixed-strings {} /root/{ARM_LOG}",
            shell_quote(marker)
        ));
    }
    lines.push(format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG}"));
    for pool in THE_POOLS {
        // What: Destroy one arm pool left behind by any arm.
        // Why: A reused guest is ready for another run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`zpool destroy -f ${pool.pool} 2>/dev/null || true`);
        // ```
        lines.push(format!(
            "zpool destroy -f {} 2>/dev/null || true",
            pool.pool
        ));
    }
    for pool in THE_POOLS {
        // What: Remove one pool image file left under the arm's root.
        // Why: The next run makes its own file at the same path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // lines.push(`rm --force /root/${pool.root}/pool.img 2>/dev/null || true`);
        // ```
        lines.push(format!(
            "rm --force /root/{}/pool.img 2>/dev/null || true",
            pool.root
        ));
    }
    // What: Join the script lines with newlines and no trailing newline.
    // Why: The captured script text ends at the last cleanup line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lines.join('\n');
    // ```
    return lines.join("\n");
}
