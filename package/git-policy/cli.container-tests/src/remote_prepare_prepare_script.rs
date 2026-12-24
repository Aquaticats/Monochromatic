//! What:
//!  The one everyday preparation script a rented machine runs before compiling this crate.
//! Why:
//!  A stock Ubuntu image holds none of the packages,
//!  releases,
//!  Git,
//!  btrfs root,
//!  shells or user-namespace switch the controls ask for,
//!  and each piece installs only where missing.
//!  Captured from `package/git-policy/cli/bin/native-rented-machine-prepare.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prepareScriptOf({ pins })
//! ```

/// What:
/// imports RENTED_ACCOUNT_HOME,
/// RENTED_GIT_TARBALL_SHA256,
/// RENTED_GIT_TARBALL_URL,
/// RENTED_M.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_downloaded_release_constants::{
    RENTED_ACCOUNT_HOME,
    RENTED_GIT_TARBALL_SHA256,
    RENTED_GIT_RELEASE,
    RENTED_GIT_TARBALL_URL,
    RENTED_MACHINE_ACCOUNT,
    RENTED_MACHINE_ROOT,
};
/// What:
/// imports git_lfs_lines_of,
/// git_manual_pages_lines_of,
/// launcher_lines_of,
/// openssh_lines_of.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_downloaded_release_lines::{
    git_lfs_lines_of,
    git_manual_pages_lines_of,
    launcher_lines_of,
    openssh_lines_of,
    pants_lines_of,
    pnpm_lines_of,
};
/// What:
/// imports default_running_release_kernel_source_options,
/// running_release_kernel_source_lin.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_kernel_source_lines::{
    default_running_release_kernel_source_options,
    running_release_kernel_source_lines,
};
/// What:
/// imports NEXTEST_DOWNLOAD_URL,
/// RENTED_BTRFS_IMAGE,
/// RENTED_BTRFS_IMAGE_SIZE,
/// RENTED_BTRFS_.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_machine_constants::{
    NEXTEST_DOWNLOAD_URL,
    RENTED_BTRFS_IMAGE,
    RENTED_BTRFS_IMAGE_SIZE,
    RENTED_BTRFS_MODULES_ROOT,
    RENTED_BTRFS_ROOT,
    RENTED_GIT_PREFIX,
    RENTED_MACHINE_PACKAGES,
    RUSTUP_INIT_RELEASE,
    RUSTUP_INIT_SHA256,
    RUSTUP_INIT_URL,
    RENTED_REPOSITORY_DIR,
};
/// What:
/// imports crate::remote_prepare_release_types::RentedMachinePins.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_release_types::RentedMachinePins;
/// Import the step functions of a rented machine's script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stepFunctionLinesOf, stepHereLinesOf, stepBesideLinesOf, stepWaitLineOf } from './remote_prepare_steps_beside_each_other';
/// ```
use crate::remote_prepare_steps_beside_each_other::{
    step_beside_lines_of, step_function_lines_of, step_here_lines_of, step_wait_line_of,
};
/// Import the gate's own pieces,
/// which a gate call installs beside the rest of the preparation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GATE_PIECE_NAMES, gatePiecesOf } from './remote_prepare_gate_prepare_script';
/// ```
use crate::remote_prepare_gate_prepare_script::{GATE_PIECE_NAMES, gate_pieces_of};
/// Import the builder of the lines that check out a commit,
/// and its options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commitCheckoutLinesOf, type CommitCheckoutOptions } from './rented_commit_checkout';
/// ```
use crate::rented_commit_checkout::{CommitCheckoutOptions, commit_checkout_lines_of};
/// Import the commit a call fetches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RentedFetchedCommit } from './rented_commit_source';
/// ```
use crate::rented_commit_source::RentedFetchedCommit;
/// Import the bound of one Git command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GIT_DEADLINE_MILLISECONDS } from './rented_commit_git_query';
/// ```
use crate::rented_commit_git_query::GIT_DEADLINE_MILLISECONDS;
/// Import the words that run a command as the machine's account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ACCOUNT_WORDS, RENTED_GATE_TIMELINE } from './remote_prepare_gate_script_words';
/// ```
use crate::remote_prepare_gate_script_words::{ACCOUNT_WORDS, RENTED_GATE_TIMELINE};
/// What:
/// imports DEV_TOOLS_GIT_PREFIX,
/// DEV_TOOLS_NEXTEST_BINARY,
/// DEV_TOOLS_RUSTUP_HOME.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_dev_tools::{
    DEV_TOOLS_GIT_PREFIX,
    DEV_TOOLS_NEXTEST_BINARY,
    DEV_TOOLS_RUSTUP_HOME,
    DEV_TOOLS_RUSTUP_BINARY,
    TOOLCHAIN_TOOLS,
    dev_tools_link_toolchain_lines_of,
    dev_tools_log_line_of,
    dev_tools_marker_lines_of,
};

/// What:
///  `git_make_words` joins the Git make arguments shared by build and install.
/// Why:
///  Git 2.56 would otherwise try to build a Rust core with cargo before cargo is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gitMakeWords = ['make', '--jobs="$(nproc)"', `prefix=${RENTED_GIT_PREFIX}`, 'NO_TCLTK=1', 'NO_GETTEXT=1', 'NO_PERL=1', 'NO_PYTHON=1', 'NO_RUST=1'].join(' ');
/// ```
fn git_make_words() -> String {
    return format!(
        "make --jobs=\"$(nproc)\" prefix={RENTED_GIT_PREFIX} NO_TCLTK=1 NO_GETTEXT=1 NO_PERL=1 NO_PYTHON=1 NO_RUST=1"
    );
}

/// What:
///  `head_lines_of` returns the first lines of the preparation:
///  the shell's strictness and the helpers that read the image's marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function headLinesOf(): string[]
/// ```
fn head_lines_of() -> Vec<String> {
    let mut lines: Vec<String> = vec![
        String::from("set -eu"),
        String::from("export DEBIAN_FRONTEND=noninteractive"),
    ];
    lines.extend(dev_tools_marker_lines_of());
    return lines;
}

/// How many lines at the start of `package_lines_of` are the exports of the homes.
const PACKAGE_EXPORT_LINES: usize = 3;

/// What:
///  `package_lines_of` returns the lines that set the account's homes
///  and install the Debian packages that are missing.
/// Why:
///  Every other step needs these packages,
///  so nothing runs beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function packageLinesOf(): string[]
/// ```
fn package_lines_of() -> Vec<String> {
    // One space-separated word list for the shell's `for`.
    let package_words: String = RENTED_MACHINE_PACKAGES.join(" ");
    return vec![
        format!("export HOME={RENTED_ACCOUNT_HOME}"),
        format!("export CARGO_HOME={RENTED_ACCOUNT_HOME}/.cargo"),
        format!("export PATH={RENTED_ACCOUNT_HOME}/.cargo/bin:$PATH"),
        String::from("missing_packages=''"),
        format!("for package in {package_words}; do"),
        String::from(
            "  if ! dpkg-query --list \"$package\" 2>/dev/null | grep --quiet '^ii'; then",
        ),
        String::from("    missing_packages=\"$missing_packages $package\""),
        String::from("  fi"),
        String::from("done"),
        String::from("if test \"$missing_packages\" != ''; then"),
        String::from("  echo \"RENTED-MACHINE: installing:$missing_packages\""),
        String::from("  dev_tools_record_installed \"packages=$missing_packages\""),
        String::from(
            "  systemctl mask --now unattended-upgrades.service apt-daily.service apt-daily-upgrade.service apt-daily.timer apt-daily-upgrade.timer > /dev/null 2>&1 || true",
        ),
        String::from(
            "  timeout 600 sh -c 'while fuser /var/lib/dpkg/lock-frontend > /dev/null 2>&1; do sleep 2; done'",
        ),
        String::from("  apt-get --option Acquire::Retries=2 update"),
        String::from("  apt-get --option Acquire::Retries=2 --yes install $missing_packages"),
        String::from("else"),
        String::from("  echo \"RENTED-MACHINE: the packages this crate needs are installed\""),
        String::from("  dev_tools_record_used packages"),
        String::from("fi"),
    ];
}

/// What:
///  `machine_root_lines_of` returns the lines that make the folder the call writes into
///  and hand it to the account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function machineRootLinesOf(): string[]
/// ```
fn machine_root_lines_of() -> Vec<String> {
    return vec![
        format!("mkdir --parents {RENTED_MACHINE_ROOT}"),
        format!("chown {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {RENTED_MACHINE_ROOT}"),
    ];
}

/// What:
///  `btrfs_lines_of` returns the lines that give the machine a btrfs folder,
///  building the kernel's modules where it ships none,
///  and set `/bin/sh` and the user-namespace switch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function btrfsLinesOf(): string[]
/// ```
fn btrfs_lines_of() -> Vec<String> {
    let btrfs_edits: [String; 2] = [
        String::from("scripts/config --module BTRFS_FS"),
        String::from("scripts/config --enable BTRFS_FS_POSIX_ACL"),
    ];
    let mut kernel_options = default_running_release_kernel_source_options(
        "RENTED-MACHINE",
        "$BTRFS_TESTS_HINT",
        "/root/linux-btrfs-tree",
        "/root/linux-btrfs.tar.xz",
        "/root/kernel-sha256sums.asc",
        &btrfs_edits,
        "btrfs modules",
    );
    kernel_options.define_release = false;
    let kernel_lines: Vec<String> = running_release_kernel_source_lines(&kernel_options);
    let mut lines: Vec<String> = vec![
        format!(
            "if ! grep --quiet --word-regexp btrfs /proc/filesystems && test -d /lib/modules/$(uname -r)/kernel/fs/btrfs; then"
        ),
        String::from(
            "  modprobe btrfs || echo \"RENTED-MACHINE: this kernel ships btrfs as a module, and modprobe could not load it\" >&2",
        ),
        String::from("fi"),
        String::from("if ! grep --quiet --word-regexp btrfs /proc/filesystems; then"),
        String::from(
            "  BTRFS_TESTS_HINT=\"the btrfs tests did not run; run them on a machine whose kernel has btrfs with CLI_GIT_TEST_ROOT=<folder on btrfs> pants --no-pantsd run //package/git-policy/cli:native.test.host.btrfs\"",
        ),
        String::from("  KERNEL_RELEASE=$(uname -r)"),
        format!("  BTRFS_MODULE_DIR={RENTED_BTRFS_MODULES_ROOT}/$KERNEL_RELEASE"),
        String::from("  if test ! -f $BTRFS_MODULE_DIR/btrfs.ko; then"),
        String::from(
            "    echo \"RENTED-MACHINE: building btrfs modules for kernel $KERNEL_RELEASE\"",
        ),
    ];
    for line in &kernel_lines {
        lines.push(line.clone());
    }
    lines.extend(vec![
        String::from("    make --jobs=\"$(nproc)\" KBUILD_MODPOST_WARN=1 M=fs/btrfs modules"),
        String::from("    make --jobs=\"$(nproc)\" KBUILD_MODPOST_WARN=1 M=crypto modules"),
        String::from("    make --jobs=\"$(nproc)\" KBUILD_MODPOST_WARN=1 M=lib/raid6 modules"),
        String::from("    make --jobs=\"$(nproc)\" KBUILD_MODPOST_WARN=1 M=lib/zstd modules"),
        String::from("    if ! grep --quiet '^CONFIG_BLK_CGROUP_PUNT_BIO=y' /root/linux-btrfs-tree/.config.running; then"),
        String::from("      mkdir --parents /root/btrfs-punt-shim"),
        String::from(
            "      printf '%s\\n' '#include <linux/module.h>' '#include <linux/bio.h>' 'void blkcg_punt_bio_submit(struct bio *bio)' '{' '  submit_bio(bio);' '}' 'EXPORT_SYMBOL_GPL(blkcg_punt_bio_submit);' 'MODULE_LICENSE(\"GPL\");' 'MODULE_DESCRIPTION(\"blkcg_punt_bio_submit fallback for a kernel built without CONFIG_BLK_CGROUP_PUNT_BIO\");' > /root/btrfs-punt-shim/blkcg_punt_shim.c",
        ),
        String::from(
            "      printf '%s\\n' 'obj-m += blkcg_punt_shim.o' > /root/btrfs-punt-shim/Makefile",
        ),
        String::from(
            "      make --jobs=\"$(nproc)\" M=/root/btrfs-punt-shim KBUILD_MODPOST_WARN=1 modules",
        ),
        String::from("    fi"),
        String::from("    install --directory --mode=0755 $BTRFS_MODULE_DIR"),
        String::from("    install --mode=0644 fs/btrfs/btrfs.ko $BTRFS_MODULE_DIR/btrfs.ko"),
        String::from("    install --mode=0644 crypto/xor.ko $BTRFS_MODULE_DIR/xor.ko"),
        String::from("    install --mode=0644 lib/raid6/raid6_pq.ko $BTRFS_MODULE_DIR/raid6_pq.ko"),
        String::from("    install --mode=0644 lib/zstd/zstd_compress.ko $BTRFS_MODULE_DIR/zstd_compress.ko"),
        String::from("    install --mode=0644 crypto/blake2b_generic.ko $BTRFS_MODULE_DIR/blake2b_generic.ko"),
        String::from("    install --mode=0644 crypto/xxhash_generic.ko $BTRFS_MODULE_DIR/xxhash_generic.ko"),
        String::from("    if test -f /root/btrfs-punt-shim/blkcg_punt_shim.ko; then"),
        String::from("      install --mode=0644 /root/btrfs-punt-shim/blkcg_punt_shim.ko $BTRFS_MODULE_DIR/blkcg_punt_shim.ko"),
        String::from("    fi"),
        String::from("    cd /"),
        String::from("    rm --recursive --force /root/linux-btrfs-tree"),
        String::from("    rm --force /root/linux-btrfs.tar.xz /root/kernel-sha256sums.asc"),
        String::from("    if test -d /root/btrfs-punt-shim; then"),
        String::from("      rm --recursive --force /root/btrfs-punt-shim"),
        String::from("    fi"),
        String::from("  fi"),
        String::from("  if ! grep --quiet '^xor ' /proc/modules; then insmod $BTRFS_MODULE_DIR/xor.ko; fi"),
        String::from("  if ! grep --quiet '^raid6_pq ' /proc/modules; then insmod $BTRFS_MODULE_DIR/raid6_pq.ko; fi"),
        String::from("  if ! grep --quiet '^zstd_compress ' /proc/modules; then insmod $BTRFS_MODULE_DIR/zstd_compress.ko; fi"),
        String::from("  if ! grep --quiet '^blake2b_generic ' /proc/modules; then insmod $BTRFS_MODULE_DIR/blake2b_generic.ko; fi"),
        String::from("  if ! grep --quiet '^xxhash_generic ' /proc/modules; then insmod $BTRFS_MODULE_DIR/xxhash_generic.ko; fi"),
        String::from("  if test -f $BTRFS_MODULE_DIR/blkcg_punt_shim.ko && ! grep --quiet '^blkcg_punt_shim ' /proc/modules; then insmod $BTRFS_MODULE_DIR/blkcg_punt_shim.ko; fi"),
        String::from("  if ! grep --quiet '^btrfs ' /proc/modules; then insmod $BTRFS_MODULE_DIR/btrfs.ko; fi"),
        String::from("  if ! grep --quiet --word-regexp btrfs /proc/filesystems; then"),
        String::from(
            "    echo \"RENTED-MACHINE: kernel $KERNEL_RELEASE still answers no btrfs after loading the modules in $BTRFS_MODULE_DIR, so the btrfs fixture root cannot be made. $BTRFS_TESTS_HINT\" >&2",
        ),
        String::from("    exit 1"),
        String::from("  fi"),
        String::from("fi"),
        format!("if ! mountpoint --quiet {RENTED_BTRFS_ROOT}; then"),
        format!("  mkdir --parents {RENTED_BTRFS_ROOT}"),
        format!("  if test ! -f {RENTED_BTRFS_IMAGE}; then"),
        format!("    truncate --size={RENTED_BTRFS_IMAGE_SIZE} {RENTED_BTRFS_IMAGE}"),
        format!("    mkfs.btrfs --quiet {RENTED_BTRFS_IMAGE}"),
        String::from("  fi"),
        format!("  mount --options=loop,user_subvol_rm_allowed {RENTED_BTRFS_IMAGE} {RENTED_BTRFS_ROOT}"),
        String::from("fi"),
        format!("chown {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {RENTED_BTRFS_ROOT}"),
        String::from("if test \"$(readlink --canonicalize /bin/sh)\" != /bin/bash; then"),
        String::from("  ln --force --symbolic /bin/bash /bin/sh"),
        String::from("fi"),
        String::from("if test -e /proc/sys/kernel/apparmor_restrict_unprivileged_userns; then"),
        String::from("  sysctl --quiet --write kernel.apparmor_restrict_unprivileged_userns=0"),
        String::from("fi"),
    ]);
    return lines;
}

/// What:
///  `git_lines_of` returns the lines that give the machine the pinned Git.
///  `&str` borrows the one line a caller has run before the system's Git is replaced;
///  empty for none.
/// Why:
///  A fetch that runs with the system's Git has to end before that Git is replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitLinesOf(collectBeforeTheRelink: string): string[]
/// ```
fn git_lines_of(collect_before_the_relink: &str) -> Vec<String> {
    let make_words: String = git_make_words();
    return vec![
        format!("if dev_tools_has git {}; then", crate::remote_prepare_downloaded_release_constants::RENTED_GIT_RELEASE),
        String::from("  dev_tools_record_used git"),
        format!("  rm --recursive --force {RENTED_GIT_PREFIX}"),
        format!("  ln --force --symbolic {DEV_TOOLS_GIT_PREFIX} {RENTED_GIT_PREFIX}"),
        format!("elif test ! -x {RENTED_GIT_PREFIX}/bin/git; then"),
        format!("  echo \"RENTED-MACHINE: building Git {}\"", crate::remote_prepare_downloaded_release_constants::RENTED_GIT_RELEASE),
        format!("  curl --fail --location --retry 2 --max-time 300 --output /root/git.tar.xz {RENTED_GIT_TARBALL_URL}"),
        format!("  printf '%s  %s\\n' {RENTED_GIT_TARBALL_SHA256} /root/git.tar.xz | sha256sum --check --strict -"),
        String::from("  tar --extract --xz --file /root/git.tar.xz --directory /root"),
        format!("  cd /root/git-{}", crate::remote_prepare_downloaded_release_constants::RENTED_GIT_RELEASE),
        format!("  {make_words} all"),
        format!("  {make_words} install"),
        String::from("  cd /"),
        String::from("  rm --force /root/git.tar.xz"),
        format!("  rm --recursive --force /root/git-{}", crate::remote_prepare_downloaded_release_constants::RENTED_GIT_RELEASE),
        String::from("  dev_tools_record_installed git"),
        String::from("fi"),
        format!("if test -L /usr/bin/git || ! test /usr/bin/git -ef {RENTED_GIT_PREFIX}/bin/git; then"),
        format!("{collect_before_the_relink}  ln --force {RENTED_GIT_PREFIX}/bin/git /usr/bin/git"),
        String::from("fi"),
        format!("export PATH={RENTED_GIT_PREFIX}/bin:$PATH"),
        String::from("git --version"),
        String::from("/usr/bin/git --version"),
    ];
}

/// What:
///  `rustup_lines_of` returns the lines that give the account a rustup where it has none:
///  the image's own,
///  when `image_rustup` asks for it and the image holds the pinned release,
///  else the downloaded installer.
///  `&str` borrows the toolchain's name and `bool` is true or false.
/// Why:
///  An image a day behind the locked toolchain still holds rustup,
///  so nothing but the toolchain is downloaded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustupLinesOf(toolchain: string, imageRustup: boolean): string[]
/// ```
fn rustup_lines_of(toolchain: &str, image_rustup: bool) -> Vec<String> {
    // The installer's download, checksum and first run.
    let download: Vec<String> = vec![
        format!("    echo \"RENTED-MACHINE: installing the rustup install program {RUSTUP_INIT_RELEASE}\""),
        format!("    curl --fail --location --retry 2 --max-time 300 --output /root/rustup-init {RUSTUP_INIT_URL}"),
        format!("    printf '%s  %s\\n' {RUSTUP_INIT_SHA256} /root/rustup-init | sha256sum --check --strict -"),
        String::from("    chmod 0755 /root/rustup-init"),
        format!("    /root/rustup-init --yes --profile minimal --default-toolchain {toolchain}"),
        String::from("    rm --force /root/rustup-init"),
    ];
    let mut lines: Vec<String> = vec![format!(
        "  if test ! -x {RENTED_ACCOUNT_HOME}/.cargo/bin/rustup; then"
    )];
    // What:     `if image_rustup { .. } else { .. }` runs one of the two blocks.
    // Why:      A round's own action keeps the script it always had.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (imageRustup) { ... } else { lines.push(...download); }
    // ```
    if image_rustup {
        // What:     the shell's `for` links each toolchain program's name to the copied rustup.
        // Why:      rustup runs as whichever program its name says, and the installer would have made these names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const tool of TOOLCHAIN_TOOLS) linkSync(rustup, join(cargoBin, tool));
        // ```
        lines.extend(vec![
            format!("    if dev_tools_has rustup-init {RUSTUP_INIT_RELEASE} && test -x {DEV_TOOLS_RUSTUP_BINARY}; then"),
            String::from("      dev_tools_record_used rustup-init"),
            format!("      mkdir --parents {RENTED_ACCOUNT_HOME}/.cargo/bin"),
            format!("      install --mode=0755 {DEV_TOOLS_RUSTUP_BINARY} {RENTED_ACCOUNT_HOME}/.cargo/bin/rustup"),
            format!(
                "      for tool in {}; do ln --force {RENTED_ACCOUNT_HOME}/.cargo/bin/rustup {RENTED_ACCOUNT_HOME}/.cargo/bin/$tool; done",
                TOOLCHAIN_TOOLS.join(" ")
            ),
            String::from("    else"),
        ]);
        lines.extend(download);
        lines.push(String::from("    fi"));
    } else {
        lines.extend(download);
    }
    lines.push(String::from("  fi"));
    return lines;
}

/// What:
///  `rust_toolchain_lines_of` returns the lines that install or link the locked Rust toolchain
///  and then cargo-nextest,
///  which goes into the same folder and so comes after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rustToolchainLinesOf(pins: RentedMachinePins): string[]
/// ```
fn rust_toolchain_lines_of(pins: &RentedMachinePins, image_rustup: bool) -> Vec<String> {
    let mut lines: Vec<String> = vec![
        format!("if dev_tools_has rust {}; then", pins.rust),
        format!("  export RUSTUP_HOME={DEV_TOOLS_RUSTUP_HOME}"),
        String::from("  dev_tools_record_used rust"),
    ];
    lines.extend(dev_tools_link_toolchain_lines_of(
        RENTED_ACCOUNT_HOME,
        pins.rust.as_str(),
    ));
    lines.extend(vec![
        String::from("else"),
        format!("  export RUSTUP_HOME={RENTED_ACCOUNT_HOME}/.rustup"),
    ]);
    lines.extend(rustup_lines_of(pins.rust.as_str(), image_rustup));
    lines.extend(vec![
        format!("  rustup toolchain install {} --profile minimal --component clippy --component rustfmt --no-self-update", pins.rust),
        format!("  rustup default {}", pins.rust),
        String::from("  dev_tools_record_installed rust"),
        String::from("fi"),
        format!("if dev_tools_has cargo-nextest {}; then", pins.nextest),
        String::from("  dev_tools_record_used cargo-nextest"),
        format!("  mkdir --parents {RENTED_ACCOUNT_HOME}/.cargo/bin"),
        format!("  ln --force --symbolic {DEV_TOOLS_NEXTEST_BINARY} {RENTED_ACCOUNT_HOME}/.cargo/bin/cargo-nextest"),
        format!("elif test ! -x {RENTED_ACCOUNT_HOME}/.cargo/bin/cargo-nextest; then"),
        format!("  echo \"RENTED-MACHINE: installing cargo-nextest {}\"", pins.nextest),
        format!("  curl --fail --location --retry 2 --max-time 300 --output /root/cargo-nextest.tar.gz {NEXTEST_DOWNLOAD_URL}/{}/linux", pins.nextest),
        format!("  tar --extract --gzip --file /root/cargo-nextest.tar.gz --directory {RENTED_ACCOUNT_HOME}/.cargo/bin"),
        String::from("  rm --force /root/cargo-nextest.tar.gz"),
        String::from("  dev_tools_record_installed cargo-nextest"),
        String::from("fi"),
    ]);
    return lines;
}

/// What:
///  `end_lines_of` returns the lines that hand the account its files and say what was prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endLinesOf(): string[]
/// ```
fn end_lines_of() -> Vec<String> {
    return vec![
        format!("chown --recursive {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {RENTED_ACCOUNT_HOME}"),
        String::from("cargo --version"),
        String::from("cargo nextest --version"),
        dev_tools_log_line_of("RENTED-MACHINE"),
        String::from("echo \"RENTED-MACHINE: prepared\""),
        String::new(),
    ];
}

/// What:
///  `prepare_script_of` returns the full preparation shell script for the pinned releases,
///  one step after another.
/// Why:
///  A rented machine runs this one script to become ready for a round's actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareScriptOf({ pins }): string
/// ```
pub fn prepare_script_of(pins: &RentedMachinePins) -> String {
    let mut lines: Vec<String> = head_lines_of();
    lines.extend(package_lines_of());
    lines.extend(machine_root_lines_of());
    lines.extend(btrfs_lines_of());
    // `""`: no fetch runs beside a round's own action, so nothing is collected before the relink.
    lines.extend(git_lines_of(""));
    lines.extend(git_manual_pages_lines_of());
    lines.extend(git_lfs_lines_of());
    lines.extend(pnpm_lines_of(&pins.pnpm));
    lines.extend(pants_lines_of(&pins.pants));
    lines.extend(launcher_lines_of());
    lines.extend(openssh_lines_of());
    lines.extend(rust_toolchain_lines_of(pins, false));
    lines.extend(end_lines_of());
    return lines.join("\n");
}

/// What:
///  `commit_fetch_beside_lines_of` returns the lines that fetch and check out the call's commit
///  as the machine's account,
///  with the Git the shell variable `rented_early_git_directory` names.
///  `&RentedFetchedCommit` borrows the commit and the address it is fetched from.
/// Why:
///  They are the lines the call's own fetch step runs later,
///  which then finds the commit already checked out and proves it the same way.
///  Each Git command is bounded,
///  so a fetch that hangs cannot hold the preparation for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commitFetchBesideLinesOf(fetched: RentedFetchedCommit): string[]
/// ```
fn commit_fetch_beside_lines_of(fetched: &RentedFetchedCommit) -> Vec<String> {
    // Whole seconds one Git command may take, from the deadline the call's own Git steps have.
    let seconds: u64 = GIT_DEADLINE_MILLISECONDS / 1_000;
    // What:     `.join(" ")` glues the account words; `format!` builds the text before each `git`.
    //           The quoted variable and the `/` make `git` the program in that folder.
    // Why:      The account owns the checkout,
    //           and the Git the preparation does not replace is the one that fetches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefix = `${ACCOUNT_WORDS.join(' ')} timeout ${seconds} "$rented_early_git_directory"/`;
    // ```
    let prefix: String = format!(
        "{} timeout {seconds} \"$rented_early_git_directory\"/",
        ACCOUNT_WORDS.join(" ")
    );
    // The new checkout folder is made by root and handed to the account.
    let before_init: Vec<String> = vec![format!(
        "chown {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {RENTED_REPOSITORY_DIR}"
    )];
    // What:     `&fetched.commit` and the other `&` values lend the texts to the line builder.
    // Why:      One builder writes the checkout for this step and for the call's own fetch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = commitCheckoutLinesOf({ repositoryDir, remoteUrl, commit, gitPrefix, beforeInitLines });
    // ```
    let mut lines: Vec<String> = commit_checkout_lines_of(&CommitCheckoutOptions {
        repository_dir: RENTED_REPOSITORY_DIR,
        remote_url: fetched.remote_url.as_str(),
        commit: fetched.commit.as_str(),
        git_prefix: prefix.as_str(),
        before_init_lines: before_init.as_slice(),
    });
    lines.push(format!(
        "echo 'RENTED-MACHINE: fetched commit {} beside the preparation'",
        fetched.commit
    ));
    return lines;
}

/// What:
///  `beside_steps_lines_of` returns the lines that start every step of the preparation which needs
///  nothing but the packages,
///  each beside the others.
///  `&RentedMachinePins` borrows the releases.
/// Why:
///  A step waits for no step it does not need.
///  The fetch of the commit starts first,
///  being the longest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function besideStepsLinesOf({ pins, fetchedCommit }): string[]
/// ```
fn beside_steps_lines_of(
    pins: &RentedMachinePins,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // What:     `if let Some(fetched)` runs the block only when there is a commit, and names it.
    // Why:      A call that pushes a snapshot has nothing to fetch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fetchedCommit) { ... }
    // ```
    if let Some(fetched) = fetched_commit {
        // The image's Git when it has the pinned release, else the system's, which the packages installed.
        lines.push(format!(
            "if dev_tools_has git {RENTED_GIT_RELEASE}; then rented_early_git_directory={DEV_TOOLS_GIT_PREFIX}/bin; else rented_early_git_directory=/usr/bin; fi"
        ));
        lines.extend(step_beside_lines_of(
            "commit-fetch",
            commit_fetch_beside_lines_of(fetched),
        ));
    }
    lines.extend(step_beside_lines_of("git-manual-pages", git_manual_pages_lines_of()));
    lines.extend(step_beside_lines_of("pants", pants_lines_of(&pins.pants)));
    lines.extend(step_beside_lines_of("openssh", openssh_lines_of()));
    // Later lines of this shell read the toolchain's folder, which a step beside cannot set for them.
    lines.push(format!(
        "if dev_tools_has rust {}; then export RUSTUP_HOME={DEV_TOOLS_RUSTUP_HOME}; else export RUSTUP_HOME={RENTED_ACCOUNT_HOME}/.rustup; fi",
        pins.rust
    ));
    lines.extend(step_beside_lines_of("rust-toolchain", rust_toolchain_lines_of(pins, true)));
    // What:     `for (name, body) in ..` unpacks each pair, as TS's `for (const [name, body] of ..)`.
    // Why:      The gate's own pieces need nothing from the steps started before them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [name, body] of gatePiecesOf(pins)) lines.push(...stepBesideLinesOf(name, body));
    // ```
    for (name, body) in gate_pieces_of(pins) {
        lines.extend(step_beside_lines_of(name, body));
    }
    return lines;
}

/// What:
///  `beside_steps_wait_lines_of` returns the waits for the steps `beside_steps_lines_of` starts,
///  in the order their results are recorded.
/// Why:
///  What follows the preparation needs every one of them.
///  A failed fetch does not end the preparation:
///  the call's own fetch step asks again and answers as it always has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function besideStepsWaitLinesOf(fetchedCommit): string[]
/// ```
fn beside_steps_wait_lines_of(fetched_commit: Option<&RentedFetchedCommit>) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // `is_some` asks whether there is a commit, and so a fetch to collect.
    if fetched_commit.is_some() {
        lines.push(String::from("step_collect commit-fetch"));
    }
    for name in ["git-manual-pages", "pants", "openssh", "rust-toolchain"] {
        lines.push(step_wait_line_of(name));
    }
    for name in GATE_PIECE_NAMES {
        lines.push(step_wait_line_of(name));
    }
    return lines;
}

/// What:
///  `gate_call_prepare_script_of` returns the preparation script of a gate or checks call.
///  `Option<&RentedFetchedCommit>` is either `None` (the call pushes a snapshot) or a borrowed commit.
/// Why:
///  Such a call knows what follows the preparation,
///  so the commit's fetch and the gate's own pieces run beside it,
///  each step is timed and named,
///  and each is waited for before the first line that needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gateCallPrepareScriptOf({ pins, fetchedCommit }): string
/// ```
pub fn gate_call_prepare_script_of(
    pins: &RentedMachinePins,
    fetched_commit: Option<&RentedFetchedCommit>,
) -> String {
    let mut lines: Vec<String> = head_lines_of();
    // The timeline is this call's own, so the preparation empties it and every later script appends.
    lines.push(format!("mkdir --parents {RENTED_MACHINE_ROOT}"));
    lines.push(format!(": > {RENTED_GATE_TIMELINE}"));
    lines.extend(step_function_lines_of("the-preparation"));
    // What:     `.iter().position(..)` answers the index of the first line that passes the test.
    //           `.split_off(at)` cuts the list there and returns the second part.
    // Why:      The homes are exported at once; the packages are the first timed step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exports = all.splice(0, at);
    // ```
    let mut exports: Vec<String> = package_lines_of();
    let packages: Vec<String> = exports.split_off(PACKAGE_EXPORT_LINES);
    lines.extend(exports);
    lines.extend(step_here_lines_of("packages", packages));
    lines.extend(machine_root_lines_of());
    // The steps that need only the packages start here, beside each other and beside the lines below.
    lines.extend(beside_steps_lines_of(pins, fetched_commit));
    lines.extend(step_here_lines_of("btrfs-filesystem", btrfs_lines_of()));
    // What:     `if .. { .. } else { .. }` is an expression, like TS's `cond ? a : b`.
    // Why:      A fetch that runs with the system's Git ends before that Git is replaced.
    //           The image's Git, which the other case fetches with, is not replaced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collect = fetchedCommit ? 'if ...; then step_collect commit-fetch; fi\n' : '';
    // ```
    let collect_before_the_relink: &str = if fetched_commit.is_some() {
        "  if test \"$rented_early_git_directory\" = /usr/bin; then step_collect commit-fetch; fi\n"
    } else {
        ""
    };
    lines.extend(step_here_lines_of("git", git_lines_of(collect_before_the_relink)));
    lines.extend(step_here_lines_of("git-lfs", git_lfs_lines_of()));
    lines.extend(step_here_lines_of("pnpm", pnpm_lines_of(&pins.pnpm)));
    lines.extend(launcher_lines_of());
    // Every step started beside is waited for here, before the account's files are handed over.
    lines.extend(beside_steps_wait_lines_of(fetched_commit));
    lines.extend(end_lines_of());
    return lines.join("\n");
}
