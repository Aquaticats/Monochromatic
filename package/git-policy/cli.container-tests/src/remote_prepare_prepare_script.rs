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
};
/// What:
/// imports crate::remote_prepare_release_types::RentedMachinePins.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_release_types::RentedMachinePins;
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
///  `prepare_script_of` returns the full preparation shell script for the pinned releases.
/// Why:
///  A rented machine runs this one script to become ready for a round's actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareScriptOf({ pins }): string
/// ```
pub fn prepare_script_of(pins: &RentedMachinePins) -> String {
    let package_words: String = RENTED_MACHINE_PACKAGES.join(" ");
    let make_words: String = git_make_words();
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
        String::from("set -eu"),
        String::from("export DEBIAN_FRONTEND=noninteractive"),
    ];
    lines.extend(dev_tools_marker_lines_of());
    lines.extend(vec![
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
        format!("mkdir --parents {RENTED_MACHINE_ROOT}"),
        format!("chown {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {RENTED_MACHINE_ROOT}"),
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
    ]);
    for line in &kernel_lines {
        lines.push(line.clone());
    }
    let btrfs_tail: Vec<String> = vec![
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
        format!("  ln --force {RENTED_GIT_PREFIX}/bin/git /usr/bin/git"),
        String::from("fi"),
        format!("export PATH={RENTED_GIT_PREFIX}/bin:$PATH"),
        String::from("git --version"),
        String::from("/usr/bin/git --version"),
    ];
    lines.extend(btrfs_tail);
    lines.extend(git_manual_pages_lines_of());
    lines.extend(git_lfs_lines_of());
    lines.extend(pnpm_lines_of(&pins.pnpm));
    lines.extend(pants_lines_of(&pins.pants));
    lines.extend(launcher_lines_of());
    lines.extend(openssh_lines_of());
    lines.extend(vec![
        format!("if dev_tools_has rust {}; then", pins.rust),
        format!("  export RUSTUP_HOME={DEV_TOOLS_RUSTUP_HOME}"),
        String::from("  dev_tools_record_used rust"),
    ]);
    lines.extend(dev_tools_link_toolchain_lines_of(
        RENTED_ACCOUNT_HOME,
        pins.rust.as_str(),
    ));
    lines.extend(vec![
        String::from("else"),
        format!("  export RUSTUP_HOME={RENTED_ACCOUNT_HOME}/.rustup"),
        format!("  if test ! -x {RENTED_ACCOUNT_HOME}/.cargo/bin/rustup; then"),
        format!("    echo \"RENTED-MACHINE: installing the rustup install program {RUSTUP_INIT_RELEASE}\""),
        format!("    curl --fail --location --retry 2 --max-time 300 --output /root/rustup-init {RUSTUP_INIT_URL}"),
        format!("    printf '%s  %s\\n' {RUSTUP_INIT_SHA256} /root/rustup-init | sha256sum --check --strict -"),
        String::from("    chmod 0755 /root/rustup-init"),
        format!("    /root/rustup-init --yes --profile minimal --default-toolchain {}", pins.rust),
        String::from("    rm --force /root/rustup-init"),
        String::from("  fi"),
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
        format!("chown --recursive {RENTED_MACHINE_ACCOUNT}:{RENTED_MACHINE_ACCOUNT} {RENTED_ACCOUNT_HOME}"),
        String::from("cargo --version"),
        String::from("cargo nextest --version"),
        dev_tools_log_line_of("RENTED-MACHINE"),
        String::from("echo \"RENTED-MACHINE: prepared\""),
        String::new(),
    ]);
    return lines.join("\n");
}
