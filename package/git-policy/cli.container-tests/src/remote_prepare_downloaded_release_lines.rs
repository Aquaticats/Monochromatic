//! What:
//!  Install lines for the releases a rented machine downloads outside apt:
//!  manual pages,
//!  git-lfs,
//!  pnpm,
//!  Pants and OpenSSH.
//! Why:
//!  Every block checks whether its program is present,
//!  verifies its archive against a digest and links it where the action scripts find it.
//!  Captured from `package/git-policy/cli/bin/native-rented-machine-preparation-downloaded-releases.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // gitManualPagesLinesOf(), gitLfsLinesOf(), pnpmLinesOf(release), pantsLinesOf(release), opensshLinesOf()
//! ```

/// What:
/// imports the device tools folders and the paths and releases the downloaded releases use.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_dev_tools::{
    DEV_TOOLS_GIT_LFS_PREFIX,
    DEV_TOOLS_OPENSSH_PREFIX,
    DEV_TOOLS_PANTS_DIR,
    DEV_TOOLS_PNPM_DIR,
    DEV_TOOLS_PWSH_DIR,
};
/// What:
/// imports the Git,
/// git-lfs,
/// manual pages,
/// OpenSSH,
/// Pants and pnpm paths,
/// releases,
/// addresses and digests this module writes into shell lines.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_downloaded_release_constants::{
    RENTED_GIT_LFS_PREFIX,
    RENTED_GIT_LFS_RELEASE,
    RENTED_GIT_LFS_TARBALL_SHA256,
    RENTED_GIT_LFS_TARBALL_URL,
    RENTED_GIT_MANPAGES_DIRECTORY,
    RENTED_GIT_MANPAGES_TARBALL_SHA256,
    RENTED_GIT_MANPAGES_TARBALL_URL,
    RENTED_GIT_RELEASE,
    RENTED_OPENSSH_PREFIX,
    RENTED_OPENSSH_PRIVSEP_PATH,
    RENTED_OPENSSH_RELEASE,
    RENTED_OPENSSH_TARBALL_SHA256,
    RENTED_OPENSSH_TARBALL_URL,
    RENTED_PANTS_PREFIX,
    RENTED_PNPM_PREFIX,
    RENTED_PWSH_PREFIX,
};
/// What:
/// imports RENTED_GIT_PREFIX.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_machine_constants::RENTED_GIT_PREFIX;
/// What:
/// imports crate::remote_prepare_release_types::DownloadedRelease.
/// Why:
/// the module keeps each helper it reads named at its boundary.
use crate::remote_prepare_release_types::DownloadedRelease;

/// What:
///  `git_manual_pages_lines_of` restores man-db's diverted program and installs the built Git's manual pages.
/// Why:
///  Both `man --where githooks` and `git merge --help` read the built release's pages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitManualPagesLinesOf(): string[]
/// ```
pub fn git_manual_pages_lines_of() -> Vec<String> {
    return vec![
        String::from("if test -f /usr/bin/man.REAL; then"),
        String::from(
            "  dpkg-divert --quiet --remove --rename /usr/bin/man || mv --force /usr/bin/man.REAL /usr/bin/man",
        ),
        String::from("fi"),
        String::from("dev_tools_git_pages_from_image=no"),
        format!("if dev_tools_has git {RENTED_GIT_RELEASE}; then"),
        String::from("  dev_tools_git_pages_from_image=yes"),
        String::from("fi"),
        format!(
            "if test \"$dev_tools_git_pages_from_image\" != yes && test ! -f {RENTED_GIT_MANPAGES_DIRECTORY}/man1/git-merge.1; then"
        ),
        format!("  echo \"RENTED-MACHINE: installing Git {RENTED_GIT_RELEASE} manual pages\""),
        format!("  mkdir --parents {RENTED_GIT_MANPAGES_DIRECTORY}"),
        format!(
            "  curl --fail --location --retry 2 --max-time 300 --output /root/git-manpages.tar.xz {RENTED_GIT_MANPAGES_TARBALL_URL}"
        ),
        format!(
            "  printf '%s  %s\\n' {RENTED_GIT_MANPAGES_TARBALL_SHA256} /root/git-manpages.tar.xz | sha256sum --check --strict -"
        ),
        format!(
            "  tar --extract --xz --file /root/git-manpages.tar.xz --directory {RENTED_GIT_MANPAGES_DIRECTORY}"
        ),
        String::from("  rm --force /root/git-manpages.tar.xz"),
        String::from("fi"),
        String::from("mandb --quiet"),
    ];
}

/// What:
///  `git_lfs_lines_of` installs the git-lfs release from its archive and links it where Git finds it.
/// Why:
///  The hook bytes and upload refusals match this release rather than the distribution's older package,
///  and the filters are written into the system configuration file of the Git the machine runs afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gitLfsLinesOf(): string[]
/// ```
pub fn git_lfs_lines_of() -> Vec<String> {
    return vec![
        format!("if dev_tools_has git-lfs {RENTED_GIT_LFS_RELEASE}; then"),
        String::from("  dev_tools_record_used git-lfs"),
        format!("  rm --recursive --force {RENTED_GIT_LFS_PREFIX}"),
        format!("  ln --force --symbolic {DEV_TOOLS_GIT_LFS_PREFIX} {RENTED_GIT_LFS_PREFIX}"),
        String::from("else"),
        format!("if test ! -x {RENTED_GIT_LFS_PREFIX}/git-lfs; then"),
        format!("  echo \"RENTED-MACHINE: installing git-lfs {RENTED_GIT_LFS_RELEASE}\""),
        format!("  mkdir --parents {RENTED_GIT_LFS_PREFIX}"),
        format!(
            "  curl --fail --location --retry 2 --max-time 300 --output /root/git-lfs.tar.gz {RENTED_GIT_LFS_TARBALL_URL}"
        ),
        format!(
            "  printf '%s  %s\\n' {RENTED_GIT_LFS_TARBALL_SHA256} /root/git-lfs.tar.gz | sha256sum --check --strict -"
        ),
        String::from("  tar --extract --gzip --file /root/git-lfs.tar.gz --directory /root"),
        format!(
            "  install --mode=0755 /root/git-lfs-{RENTED_GIT_LFS_RELEASE}/git-lfs {RENTED_GIT_LFS_PREFIX}/git-lfs"
        ),
        String::from("  rm --force /root/git-lfs.tar.gz"),
        format!("  rm --recursive --force /root/git-lfs-{RENTED_GIT_LFS_RELEASE}"),
        String::from("  dev_tools_record_installed git-lfs"),
        String::from("fi"),
        String::from("fi"),
        format!("if ! test /usr/bin/git-lfs -ef {RENTED_GIT_LFS_PREFIX}/git-lfs; then"),
        format!("  ln --force --symbolic {RENTED_GIT_LFS_PREFIX}/git-lfs /usr/bin/git-lfs"),
        String::from("fi"),
        format!("mkdir --parents {RENTED_GIT_PREFIX}/etc"),
        String::from("git lfs install --skip-repo --system"),
        String::from("git-lfs --version"),
    ];
}

/// What:
///  `pnpm_lines_of` installs one locked pnpm release from its archive and links it by name.
/// Why:
///  A repair control starts a real pnpm and the archive carries the runtime it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pnpmLinesOf(release: PnpmRelease): string[]
/// ```
pub fn pnpm_lines_of(release: &DownloadedRelease) -> Vec<String> {
    return vec![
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
        format!(
            "  curl --fail --location --retry 2 --max-time 600 --output /root/pnpm.tar.gz {}",
            release.tarball_url
        ),
        format!(
            "  printf '%s  %s\\n' {} /root/pnpm.tar.gz | sha256sum --check --strict -",
            release.tarball_sha256
        ),
        format!("  tar --extract --gzip --file /root/pnpm.tar.gz --directory {RENTED_PNPM_PREFIX}"),
        String::from("  rm --force /root/pnpm.tar.gz"),
        String::from("  dev_tools_record_installed pnpm"),
        String::from("fi"),
        format!("chmod 0755 {RENTED_PNPM_PREFIX}/pnpm"),
        String::from("fi"),
        format!("ln --force --symbolic {RENTED_PNPM_PREFIX}/pnpm /usr/local/bin/pnpm"),
        String::from("pnpm --version"),
    ];
}

/// What:
///  `pants_lines_of` installs the locked Pants executable and links it on both search paths.
/// Why:
///  Tasks and fixture runs find pants in /usr/local/bin and /usr/bin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pantsLinesOf(release: PantsRelease): string[]
/// ```
pub fn pants_lines_of(release: &DownloadedRelease) -> Vec<String> {
    return vec![
        format!("if dev_tools_has pants {}; then", release.release),
        String::from("  dev_tools_record_used pants"),
        format!("  rm --recursive --force {RENTED_PANTS_PREFIX}"),
        format!("  ln --force --symbolic {DEV_TOOLS_PANTS_DIR} {RENTED_PANTS_PREFIX}"),
        String::from("else"),
        format!("if test ! -x {RENTED_PANTS_PREFIX}/pants; then"),
        format!(
            "  echo \"RENTED-MACHINE: installing pants {}\"",
            release.release
        ),
        format!("  mkdir --parents {RENTED_PANTS_PREFIX}"),
        format!(
            "  curl --fail --location --retry 2 --max-time 600 --output /root/pants {}",
            release.tarball_url
        ),
        format!(
            "  printf '%s  %s\\n' {} /root/pants | sha256sum --check --strict -",
            release.tarball_sha256
        ),
        format!("  install --mode=0755 /root/pants {RENTED_PANTS_PREFIX}/pants"),
        String::from("  rm --force /root/pants"),
        String::from("  dev_tools_record_installed pants"),
        String::from("fi"),
        String::from("fi"),
        format!("ln --force --symbolic {RENTED_PANTS_PREFIX}/pants /usr/local/bin/pants"),
        format!("ln --force --symbolic {RENTED_PANTS_PREFIX}/pants /usr/bin/pants"),
        String::from("mkdir --parents /root/pants-version-check"),
        String::from(": > /root/pants-version-check/pants.toml"),
        String::from("cd /root/pants-version-check"),
        String::from("pants --version"),
        String::from("cd /"),
        String::from("rm --recursive --force /root/pants-version-check"),
    ];
}

/// What:
///  `pwsh_lines_of` unpacks the locked PowerShell 7 archive and links it by name.
/// Why:
///  The shell control asks pwsh for every word it claims the printed command is for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pwshLinesOf(release: PwshRelease): string[]
/// ```
pub fn pwsh_lines_of(release: &DownloadedRelease) -> Vec<String> {
    return vec![
        format!("if dev_tools_has pwsh {}; then", release.release),
        String::from("  dev_tools_record_used pwsh"),
        format!("  rm --recursive --force {RENTED_PWSH_PREFIX}"),
        format!("  ln --force --symbolic {DEV_TOOLS_PWSH_DIR} {RENTED_PWSH_PREFIX}"),
        String::from("else"),
        format!("if test ! -x {RENTED_PWSH_PREFIX}/pwsh; then"),
        format!(
            "  echo \"RENTED-MACHINE: installing pwsh {}\"",
            release.release
        ),
        format!("  mkdir --parents {RENTED_PWSH_PREFIX}"),
        format!(
            "  curl --fail --location --retry 2 --max-time 600 --output /root/pwsh.tar.gz {}",
            release.tarball_url
        ),
        format!(
            "  printf '%s  %s\\n' {} /root/pwsh.tar.gz | sha256sum --check --strict -",
            release.tarball_sha256
        ),
        format!(
            "  tar --extract --gzip --file /root/pwsh.tar.gz --directory {RENTED_PWSH_PREFIX}"
        ),
        String::from("  rm --force /root/pwsh.tar.gz"),
        format!("  chmod 0755 {RENTED_PWSH_PREFIX}/pwsh"),
        String::from("  dev_tools_record_installed pwsh"),
        String::from("fi"),
        String::from("fi"),
        format!("ln --force --symbolic {RENTED_PWSH_PREFIX}/pwsh /usr/local/bin/pwsh"),
        String::from("pwsh --version"),
    ];
}

/// What:
///  `openssh_lines_of` builds the OpenSSH release into its own prefix and prints both versions.
/// Why:
///  Four terminal controls need an sshd that accepts PerSourcePenalties,
///  and the machine's own sshd must stay untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function opensshLinesOf(): string[]
/// ```
pub fn openssh_lines_of() -> Vec<String> {
    return vec![
        format!("if dev_tools_has openssh {RENTED_OPENSSH_RELEASE}; then"),
        String::from("  dev_tools_record_used openssh"),
        format!("  rm --recursive --force {RENTED_OPENSSH_PREFIX}"),
        format!("  ln --force --symbolic {DEV_TOOLS_OPENSSH_PREFIX} {RENTED_OPENSSH_PREFIX}"),
        String::from("else"),
        format!("if test ! -x {RENTED_OPENSSH_PREFIX}/sbin/sshd; then"),
        format!(
            "  echo \"RENTED-MACHINE: building OpenSSH {RENTED_OPENSSH_RELEASE} into {RENTED_OPENSSH_PREFIX}\""
        ),
        format!(
            "  curl --fail --location --retry 2 --max-time 300 --output /root/openssh.tar.gz {RENTED_OPENSSH_TARBALL_URL}"
        ),
        format!(
            "  printf '%s  %s\\n' {RENTED_OPENSSH_TARBALL_SHA256} /root/openssh.tar.gz | sha256sum --check --strict -"
        ),
        String::from("  tar --extract --gzip --file /root/openssh.tar.gz --directory /root"),
        format!("  cd /root/openssh-{RENTED_OPENSSH_RELEASE}"),
        format!(
            "  ./configure --prefix={RENTED_OPENSSH_PREFIX} --with-privsep-path={RENTED_OPENSSH_PRIVSEP_PATH} --with-ssl-dir=/usr --with-zlib=/usr --without-pam --without-xauth"
        ),
        String::from("  make --jobs=\"$(nproc)\""),
        String::from("  make install-nokeys"),
        String::from("  cd /"),
        String::from("  rm --force /root/openssh.tar.gz"),
        format!("  rm --recursive --force /root/openssh-{RENTED_OPENSSH_RELEASE}"),
        String::from("  dev_tools_record_installed openssh"),
        String::from("fi"),
        String::from("fi"),
        format!("{RENTED_OPENSSH_PREFIX}/sbin/sshd -V"),
        String::from("/usr/sbin/sshd -V"),
    ];
}
