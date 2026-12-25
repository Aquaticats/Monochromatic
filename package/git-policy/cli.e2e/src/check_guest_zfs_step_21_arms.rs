//! The shell scripts the step 21 guest arms hand to a guest shell.
//! Why:
//!  `guest-tools.ts`,
//!  `crate-build.ts` and `arms.ts` each build one script line by line,
//!  and the scripts must stay byte-identical to the captured TypeScript ones.
//!  Keeping the builders here lets tests compare pulled step files directly.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { installTheTools } from './step-21-arms/guest-tools.ts';
//! ```

/// Import the fixed step 21 paths and names.
/// What:
///  The constants module supplies the crate folder,
///  pool,
///  checkout and script variables (sibling local strings could drift).
/// Why:
///  The scripts and fixture constants use one source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fixture from './step-21-arms/step-21-fixture.ts';
/// ```
use crate::check_guest_zfs_step_21_constants::{
    ARM_LOG,
    CHECKOUT,
    CRATE_DIRECTORY,
    FIXTURE_ROOT,
    GUEST_VARIABLE,
    OPEN_ZFS_PATH_WITH_TOOLS,
    OPEN_ZFS_SBIN,
    POOL,
    POOL_VARIABLE,
    ROOT_VARIABLE,
    SBIN_VARIABLE,
    STAMP_NAME,
};
/// Import the shared swap-file size word.
/// What:
///  `SWAP_GIBIBYTES` is the captured `6G` shell word (sibling `String` would allocate).
/// Why:
///  The build script creates a swap file of that size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SWAP_GIBIBYTES } from './mvm-guest-bounds.ts';
/// ```
use git_policy_cli_container_tests::guest_options_bounds::SWAP_GIBIBYTES;
/// Import the shell words that set a guest build's jobs and codegen units.
/// What:
///     `guest_build_words()` computes the job count and codegen units from the guest's own processors and memory;
///     its sibling fixed `CARGO_BUILD_JOBS=1` kept a large guest on one processor.
/// Why:
///     the build script prefixes those words to its compiler command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBuildWords } from './guest-build-shell-words.ts';
/// ```
use crate::guest_build_shell_words::guest_build_words;

/// The guest tool install script.
/// What:
///  `install_the_tools_script` returns the apt,
///  npm and pnpm install lines (sibling `Vec<String>` would split the script).
/// Why:
///  `tools` starts this script detached with the guest-name check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', 'export DEBIAN_FRONTEND=noninteractive', ...].join('\n');
/// ```
pub fn install_the_tools_script() -> String {
    // Join the captured lines in order.
    // Why: The detached step file quotes this whole text as one shell word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return script;
    // ```
    return [
        String::from("set -eu"),
        String::from("export DEBIAN_FRONTEND=noninteractive"),
        String::from("timeout 600 sh -c 'while fuser /var/lib/dpkg/lock-frontend > /dev/null 2>&1; do sleep 2; done'"),
        String::from("if test ! -x /usr/bin/node; then apt-get --option Acquire::Retries=2 update > /root/step21-tools.log 2>&1; apt-get --option Acquire::Retries=2 --yes install nodejs npm >> /root/step21-tools.log 2>&1; fi"),
        String::from("if test ! -x /usr/local/bin/pnpm; then npm install --global pnpm >> /root/step21-tools.log 2>&1; fi"),
        String::from("/usr/bin/node --version"),
        String::from("/usr/local/bin/pnpm --version"),
        String::from("tail --lines=5 /root/step21-tools.log"),
    ]
    .join("\n");
}

/// The pool script `run` lays before the arms.
/// What:
///  `lay_the_pool_script` returns the file-backed pool lines (sibling `Vec<String>` would split the script).
/// Why:
///  The pool survives a second run and only the file image is made once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', `export PATH=${openZfsPathWithTools}`, ...].join('\n');
/// ```
pub fn lay_the_pool_script() -> String {
    // Join the captured pool lines in order.
    // Why: `zpool` and `truncate` run inside the guest's own bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return script;
    // ```
    return [
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH_WITH_TOOLS}"),
        format!("mkdir --parents {FIXTURE_ROOT}"),
        format!("mkdir --parents {CHECKOUT}"),
        format!("if ! zpool list -H -o name {POOL} > /dev/null 2>&1; then truncate --size 4G {FIXTURE_ROOT}/pool.img; zpool create -f -O mountpoint=none {POOL} {FIXTURE_ROOT}/pool.img; fi"),
        format!("zpool list -H -o name,size {POOL}"),
    ]
    .join("\n");
}

/// The build script `build` runs inside the guest.
/// What:
///  `build_guest_script` returns the archive wait,
///  digest check,
///  unpack,
///  swap and Cargo build lines (sibling `Vec<String>` would split the script).
///  `digest` is borrowed and the result owns the script.
/// Why:
///  The build must refuse a stale archive and fit its one rustc job in the guest's memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', 'test -f /mnt/shared/subject.tar.gz', ...].join('\n');
/// ```
pub fn build_guest_script(digest: &str) -> String {
    // The archive check compares the named digest in the pushed stamp.
    // Why: A guest that copied an earlier run's archive must not build the wrong tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `tries=0; until grep --quiet '${digest}' /mnt/shared/${STAMP_NAME} ...`;
    // ```
    let wait_line: String = format!(
        "tries=0; until grep --quiet '{digest}' /mnt/shared/{STAMP_NAME} 2>/dev/null; do tries=$((tries+1)); test \"$tries\" -lt 600 || {{ echo 'the pushed archive never reached the guest'; exit 3; }}; sleep 1; done"
    );
    // The digest check line spans a literal newline inside the quoted format word.
    // Why: The TypeScript template literal turned its `\n` escape into a newline before shell quoting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `printf '%s  %s\n' '${digest}' /root/subject.tar.gz | sha256sum --check --strict -`;
    // ```
    let digest_check_line: String =
        format!("printf '%s  %s\n' '{digest}' /root/subject.tar.gz | sha256sum --check --strict -");
    // The swap line creates swap only when none is active.
    // Why: One rustc job needs more than the guest's memory alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // `if ! swapon --show | grep --quiet /swapfile; then fallocate --length ${SWAP_GIBIBYTES} /swapfile; ...; fi`;
    // ```
    let swap_line: String = format!(
        "if ! swapon --show | grep --quiet /swapfile; then fallocate --length {SWAP_GIBIBYTES} /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi"
    );
    // Join the captured build lines in order.
    // Why: The detached step file quotes this whole text as one shell word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return script;
    // ```
    return [
        String::from("set -eu"),
        String::from("test -f /mnt/shared/subject.tar.gz"),
        wait_line,
        String::from("cp /mnt/shared/subject.tar.gz /root/subject.tar.gz"),
        digest_check_line,
        format!("mkdir --parents {CRATE_DIRECTORY}"),
        format!("tar --extract --gzip --file /root/subject.tar.gz --directory {CRATE_DIRECTORY}"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        String::from("export PATH=/root/.cargo/bin:$PATH"),
        String::from("df --human-readable / /mnt/shared"),
        String::from("free"),
        swap_line,
        String::from("free"),
        format!(
            "{} cargo build --release --test native_binary --locked > /root/step21-build.log 2>&1",
            guest_build_words()
        ),
        String::from("tail --lines=3 /root/step21-build.log"),
    ]
    .join("\n");
}

/// The arms script `run` hands to the built test target.
/// What:
///  `run_the_arms_script` returns the environment exports,
///  nextest command and marker log copy lines (sibling `Vec<String>` would split the script).
///  `hostname` is borrowed and the result owns the script.
/// Why:
///  One run must perform every arm and copy its log back even when the target fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const script = ['set -eu', `export PATH=${openZfsPathWithTools}`, ...].join('\n');
/// ```
pub fn run_the_arms_script(hostname: &str) -> String {
    // Join the captured arm lines in order.
    // Why: The driver waits on this script's status line and pulls its log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return script;
    // ```
    return [
        String::from("set -eu"),
        format!("export PATH={OPEN_ZFS_PATH_WITH_TOOLS}"),
        format!("export {GUEST_VARIABLE}={hostname}"),
        format!("export {POOL_VARIABLE}={POOL}"),
        format!("export {SBIN_VARIABLE}={OPEN_ZFS_SBIN}"),
        format!("export {ROOT_VARIABLE}={CHECKOUT}"),
        format!("cd {CRATE_DIRECTORY}/package/git-policy/cli"),
        String::from("if cargo nextest run --release --locked --test native_binary --no-capture --status-level all --filterset \"test(the_step_21_guest_arms)\" > /root/step-21-arms.log 2>&1; then status=0; else status=$?; fi"),
        format!("cp /root/{ARM_LOG} /mnt/shared/{ARM_LOG} || true"),
        String::from("tail --lines=200 /root/step-21-arms.log"),
        String::from("test \"$status\" = 0"),
    ]
    .join("\n");
}
