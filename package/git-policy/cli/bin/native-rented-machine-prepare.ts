/**
 The one preparation a rented machine gets before it compiles this crate, and the reasons each piece is in it.

 A machine this package rents carries a stock Ubuntu 24.04 image, so it holds no Rust toolchain, no `cargo-nextest` and
 none of the programs this crate's tests start. That preparation is this module's script, and it is written to be run
 again on every call: each piece asks whether it is already there and installs only what is missing, so the first call
 installs and every later call costs a few answers.

 What is **not** here is the ZFS guest recipe's preparation
 (`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`, `prepare`), and the reason is that this crate's own
 four actions never open `/dev/zfs`: they type-check, lint and run the two test targets' controls, and every control
 that needs a pool acknowledges its absence or fails where the pool is. So the OpenZFS userspace and module build,
 `pahole` and the kernel headers it needs, and the autotools, `libaio`, `libattr`, `libblkid`, `libelf`, `libssl`,
 `libtirpc`, `libudev`, `libzstd`, `uuid` and `zlib` development packages that build OpenZFS are all left out. So are
 the fixture root and the kernel-release assert the recipe makes, because no arm of this crate reads either.

The packages that are here are the ones the crate's build and its controls use: `base-devel`'s equivalent for the C
 code `aws-lc-sys` compiles and for the linker, Git and its manual page that the hook-event guard reads
 (`/usr/share/man/man5/githooks.5.gz`, which Ubuntu ships in `git-man` rather than in `git`), Git LFS so the upload
 controls run instead of reporting a build without it, `strace` for the controls that trace a command, `lsof` for the
 control that lists the holders of a file, `man-db` for the `man --where` the same guard runs and for `man` itself, the
 four shells and `dash` the quoting control pastes a printed word into, and the SSH programs, because four controls ask
 a real SSH question of a throwaway `sshd`. The development packages beside them build the Git and OpenSSH releases
 below.
 `bc`, `bison`, `flex`, `kmod`, `libelf-dev` and `python3` are there for the kernel build below when a machine's kernel
 has no btrfs support: the preparation builds btrfs and the modules it selects from kernel.org's source of the running
 release with that release's own configuration, checks the tarball against kernel.org's `sha256sums.asc`, keeps the
 modules under `/opt/btrfs-modules/<release>`, and loads them with `insmod`.

 A **shell** is installed for the control that asks every kind of printed word of a real shell
 (`src/worktree/shell_quote_tests.rs`, `every_shell_reads_every_kind_of_word_to_the_same_bytes`): `bash`,
 `zsh`, `ksh` and `fish` are the shells the wrapper's printed commands are for, and `dash` is measured beside them and
 required by nothing, because whether printed commands are also for it is the owner's to decide
 (`doc/handover/questions-for-the-owner.md`, "Veto open: a printed command is read the same by bash, zsh, ksh and
 fish").
 The image's own `ksh` is `ksh93` and its own `fish` is 3.7, which reads the `$(...)` form this control's words use:
 the substitution has been in fish since 3.4.0 (`fish-shell/CHANGELOG.rst`, `fish 3.4.0`). A machine whose `apt` has
 none of them still runs the control, which names each shell it skipped.

 The programs and releases below do not come from the image's packages, because its own are older than what the
 controls compare against or are absent: a **current Git**, a **current git-lfs**, a **pnpm** the repair control
 starts, a **mise** the merge's built-file task starts, and an **OpenSSH** whose `sshd` reads the keyword the terminal
 controls write. Each is checked against a digest before it is used, and each is installed only when the machine does
 not already have it.

 A **current Git** is built from its own release tarball, installed under `/opt/git`, and given to `/usr/bin/git` as
 one file, because Ubuntu 24.04 ships Git 2.43 and this crate's fixtures ask for what came later: `git init
 --ref-format=reftable` arrived in 2.45, and `git add` with `:(attr:...)` pathspec magic later again. The crate's
 fixtures start that absolute path (`src/the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs`, `REAL_GIT`), so a search path is not enough;
 the container gate runs the tests against pacman's current Git for the same reason, and a machine that kept the
 distribution's Git would fail controls that have nothing to do with the work a round brought. The release tarball
 carries no manual pages of its own, so the release's own `git-manpages-<release>.tar.xz` from the same kernel.org
 directory, checked against the digest `www.kernel.org` publishes in its signed `sha256sums.asc`, is unpacked into
 `/usr/local/share/man`, which man-db searches before `/usr/share/man`. Ubuntu's minimised image diverts `/usr/bin/man`
 to a script that prints a notice instead of a page; the preparation removes that local diversion so man-db's own `man`
 shows the pages, which both `man --where githooks` and `git merge --help` read.

 A **mise** is installed from the Linux release archive `chromapm.lock.json` names, into the machine's own prefix and
 linked where the action's search path (`/usr/local/bin`) and a fixture's PATH (`/usr/bin`) find it, because a merge
 that rebuilds conflicted built files starts `mise run <task>` and a package task without a `task.ts` is handed to it.

 Node is still left out: pnpm's own release tarball carries the runtime it needs, and no other control of either target
 starts Node or the package manager's own runner.

 An **OpenSSH** is built into a prefix of its own, `/opt/openssh`, and installed with the release's own `install-nokeys`,
 because Ubuntu 24.04's own `sshd` is 9.6p1 and refuses the `PerSourcePenalties` keyword four terminal controls write.
 The action names that prefix in `CLI_GIT_OPENSSH_DIRECTORY`, so those controls start the built `sshd`. Nothing here
 writes `/usr/sbin/sshd`, `/etc/ssh`, a host key or a unit, because the machine's own `sshd` re-executes that path for
 every connection it serves, so a release linked over it is what each connection starts: on 2026-11-30 a preparation
 that linked its build over it left two machines answering no SSH
 (`doc/troubleshooting/a-rented-machine-answers-no-ssh-after-an-openssh-build-in-its-preparation.md`).

 Unapproved and non-final: the owner declares completion.
 */
import type { RentedMachinePins, } from './native-rented-machine-pins.ts';

/**
 The folder a rented machine keeps this crate's build in, its build folder and its memory samples beside the tree.

 The whole path is written here once, so the action's script names it literally where the rule for a deletion
 (`AGENTS.md` rule `RLW`) asks for a literal path rather than a shell variable.
 */
export const RENTED_MACHINE_ROOT = '/home/ubuntu/git-policy-cli-rented';

/**
 The btrfs filesystem the crate's controls write their fixtures on, which a stock image's root is not.

 The controls under `src/subvolume/`, `src/process/process_use*` and the worktree snapshot arms make real
 subvolumes and snapshots, so they ask for a fixture root on btrfs and refuse to run on anything else. The container
 gate's image has one; a stock Ubuntu 24.04 image keeps its root on ext4, so a rented machine makes its own: a sparse
 file, formatted once, mounted here.

 Measured on 2026-11-30 on a `c3-16-flex`: with this mounted and `CLI_GIT_TEST_ROOT` naming it, the subvolume controls
 that had refused the image's own root passed, unchanged.
 */
export const RENTED_BTRFS_ROOT: string = `${RENTED_MACHINE_ROOT}/btrfs-fixture`;

/**
 The sparse file `RENTED_BTRFS_ROOT` is mounted from, which costs only what its fixtures write.

 Sized at 16 GiB because a whole-library run's snapshots of this crate's fixtures fit in a few hundred MiB and a sparse
 file costs nothing until written.
 */
export const RENTED_BTRFS_IMAGE: string = `${RENTED_BTRFS_ROOT}.image`;

/**
 The btrfs image's size, as `truncate` takes it.
 */
export const RENTED_BTRFS_IMAGE_SIZE = '16G';

/**
 Where the btrfs modules built for one kernel release are kept on a rented machine, one folder per release.

 A machine kernel can have no btrfs support while still allowing modules to be loaded: a Beam kernel measured on
 2026-12-16 had CONFIG_BTRFS_FS unset, CONFIG_MODULES set and no module files. The preparation builds btrfs and the
 modules it selects for the running release from kernel.org's own source, checks the source against the release's
 digest in kernel.org's `sha256sums.asc`, and keeps the result here under the release `uname -r` answers. A later
 call on the same kernel, including one after the machine restarts with the modules unloaded, loads this folder with
 `insmod`. When Beam changes its kernel a new release folder is built on the next preparation; a release whose source
 or digest kernel.org does not publish leaves the preparation failing nonzero with a message naming the release and
 the source address, so the run never reads as a pass without its btrfs controls.
 */
export const RENTED_BTRFS_MODULES_ROOT = '/opt/btrfs-modules';

/**
 The site kernel.org publishes Linux release tarballs and each series' `sha256sums.asc` under.

 The series is read from the running kernel's release, so no kernel version is written here as a fixed number.
 */
export const RENTED_KERNEL_SOURCE_SITE = 'https://cdn.kernel.org/pub/linux/kernel';

/**
 The account an OVHcloud Ubuntu image logs in as, which owns the tree, the build folder and the toolchain a machine keeps.

 The crate's controls are written for an account that is not root, as the container gate is: a control that proves a
 folder cannot be written, or that a process of the account's own cannot be inspected, reads a different world when it
 runs as root, and measured on 2026-11-30 a whole-library run as root failed tens of controls for that reason alone.
 */
export const RENTED_MACHINE_ACCOUNT = 'ubuntu';

/**
 That account's home directory, which holds the toolchain, the tree and the build folder.
 */
export const RENTED_ACCOUNT_HOME: string = `/home/${RENTED_MACHINE_ACCOUNT}`;

/**
 Where the Git this preparation builds is installed, which the action's script puts first on its search path.
 */
export const RENTED_GIT_PREFIX = '/opt/git';

/**
 The Git release a rented machine builds, which is the release the container gate's own image carries.

 Pinned: the tarball's digest is checked against {@link RENTED_GIT_TARBALL_SHA256} before anything is built, so the
 bytes a machine compiles are the bytes `www.kernel.org` published.
 */
export const RENTED_GIT_RELEASE = '2.56.1';

/**
 The address the release tarball is downloaded from.
 */
export const RENTED_GIT_TARBALL_URL: string =
  `https://www.kernel.org/pub/software/scm/git/git-${RENTED_GIT_RELEASE}.tar.xz`;

/**
 sha256 of that tarball, as `www.kernel.org` publishes it in its signed `sha256sums.asc`.

 Measured here on 2026-11-30: the file that address answered hashed to this digest
 (`curl --fail --location --output git.tar.xz <url>` then `sha256sum git.tar.xz`), and the digest is the line
 `sha256sums.asc` holds for it.
 */
export const RENTED_GIT_TARBALL_SHA256 = 'f0b0bf89264b9bd2e1c640363e7529643989da76281600473c50745cd34a607f';

/**
 The address the manual pages of that release are downloaded from.

 `www.kernel.org` publishes them beside the release tarball, in the same signed `sha256sums.asc`.
 */
export const RENTED_GIT_MANPAGES_TARBALL_URL: string =
  `https://www.kernel.org/pub/software/scm/git/git-manpages-${RENTED_GIT_RELEASE}.tar.xz`;

/**
 sha256 of that manual-pages tarball, as `www.kernel.org` publishes it in its signed `sha256sums.asc`.

 Measured on 2026-12-17: the file that address answered hashed to this digest, and the digest is the line
 `sha256sums.asc` holds for `git-manpages-2.56.1.tar.xz`.
 */
export const RENTED_GIT_MANPAGES_TARBALL_SHA256 = '6ea093f15745a9ac85fe1b1d4fe488413d54e68d0fcb10bab62f047f362cf6de';

/**
 Where those manual pages are unpacked, which man-db searches before `/usr/share/man`.

 The directory is the machine's own local manual tree, so every later `man` finds the built release's pages without
 any `MANPATH` being passed to the process.
 */
export const RENTED_GIT_MANPAGES_DIRECTORY = '/usr/local/share/man';

/**
 The release of the rustup install program the guest recipe downloads and checks, and where it comes from.

 The guest pins live in
 `package/zfs/request-to-openzfs-kernel-device/e2e/fixture.rust-tools-for-guest-builds.ts`.
 `native-rented-machine.unit.test.ts` checks the release, URL and digest against that file.
 */
export const RUSTUP_INIT_RELEASE = '1.29.3';

/**
 The installer's own archive path for that release, which is the address the recipe downloads.
 */
export const RUSTUP_INIT_URL: string =
  `https://static.rust-lang.org/rustup/archive/${RUSTUP_INIT_RELEASE}/x86_64-unknown-linux-gnu/rustup-init`;

/**
 sha256 of that installer, copied from the recipe's `RUSTUP_INIT_SHA256` and checked against it.

 Measured here on 2026-11-30: the file that address answered hashed to this digest
 (`curl --fail --location --output rustup-init <url>` then `sha256sum rustup-init`).
 */
export const RUSTUP_INIT_SHA256 = 'b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55';

/**
 The address `cargo-nextest` publishes a prebuilt Linux binary at, per release.

 `get.nexte.st/<release>/linux` answers one tarball holding one file named `cargo-nextest`; measured here on
 2026-11-30 by downloading release `0.9.152`, listing the tarball (`tar --list --gzip`) and running the binary's own
 `nextest --version`, which answered `cargo-nextest 0.9.152 (26ebeda79 2026-11-13)`. The prebuilt release is installed in
 place of the recipe's `cargo install cargo-nextest`, which compiles the runner and takes minutes per machine.
 */
export const NEXTEST_DOWNLOAD_URL: string = 'https://get.nexte.st';

/**
 The `git-lfs` release a rented machine installs, which is the one a control's expected hook bytes come from.

 Ubuntu 24.04 ships 3.4.1, whose `git lfs install` writes the older `echo` hook, and the crate's `lfs_shim_text` holds
 the text 3.8.0 writes (`lfs/hook.go`, `hookBaseContent`, which `printf`s the same sentence). Three controls compare the
 real program's bytes or its own refusal text with that, so the machine installs the release they were written against.
 */
export const RENTED_GIT_LFS_RELEASE = '3.8.1';

/**
 Where the `git-lfs` release a rented machine installs is kept, whose path `/usr/bin/git-lfs` answers with.
 */
export const RENTED_GIT_LFS_PREFIX = '/opt/git-lfs';

/**
 The address that release's Linux tarball is downloaded from.
 */
export const RENTED_GIT_LFS_TARBALL_URL: string =
  `https://github.com/git-lfs/git-lfs/releases/download/v${RENTED_GIT_LFS_RELEASE}/git-lfs-linux-amd64-v${RENTED_GIT_LFS_RELEASE}.tar.gz`;

/**
 sha256 of that tarball, as the release's own `hashes.asc` publishes it.

 Measured here on 2026-11-30: the file that address answered hashed to this digest, and `hashes.asc` is the line the
 release publishes for it (`SHA256 (git-lfs-linux-amd64-v3.8.1.tar.gz) = ...`).
 */
export const RENTED_GIT_LFS_TARBALL_SHA256 = 'e72cf723a4a660438862282e8aecf3885fc8123e88bfcad534cf6b941a354b75';

/**
 Where the `pnpm` release this repository pins is installed, which `/usr/local/bin` links.

 The repair controls search this process's own `PATH` for a real `pnpm` and reject a shadow, so the machine carries the
 release `chromapm.lock.json` names rather than one a distribution ships.
 */
export const RENTED_PNPM_PREFIX: string = `${RENTED_MACHINE_ROOT}/pnpm`;

/**
 Where the Node release this repository pins is unpacked, which `/usr/local/bin/node` links.

 A gate runs the package's own programs and the workspace's tasks under this Node: the TypeScript checks beside the gate
 are the workspace's, and Node is what they run in.
 */
export const RENTED_NODE_PREFIX: string = `${RENTED_MACHINE_ROOT}/node`;

/**
 Where the `mise` release a rented machine installs is unpacked, which `/usr/local/bin/mise` and `/usr/bin/mise` link.

 The checks are three tasks of the workspace (`native:ts-checks` runs `mise run` for each), and a merge's built-file
 task and a package task without a `task.ts` are started by `mise run` too, so the machine carries the task runner
 rather than a copy of what each task's line says. The release is the one `chromapm.lock.json` names and is checked
 against the digest of its own tarball.
 */
export const RENTED_MISE_PREFIX: string = `${RENTED_MACHINE_ROOT}/mise`;
/**
 Where the repository linter a gate's checks start by name is unpacked, which `/usr/local/bin/monochromatic-lint` links.

 `bin/the-crate-split-rounds-left-linter-reading.ts` starts the linter by the name `monochromatic-lint`, which this
 workstation resolves through the gitignored `.cache/toolchain-bin` its mise environment puts first on the search path.
 A rented machine carries neither that folder nor a distribution package of the program, so the gate's own preparation
 installs the release this repository publishes there, and both of the gate's scripts hand the checks a search path that
 holds `/usr/local/bin`.
 */
export const RENTED_LINTER_PREFIX: string = `${RENTED_MACHINE_ROOT}/monochromatic-lint`;

/**
 Where the container engine a gate's own image builds and runs are started by is unpacked, which `/usr/local/bin` links.

 A gate builds two images and runs two containers, so its machine needs an engine of its own. Ubuntu 24.04 ships podman
 4.9.3, and the gate's first step is `podman pull --policy=newer`, which that release has no word for; the release this
 machine installs is the one this workstation runs (both answered `podman version 6.2.1` on 2026-12-01), as a static
 build that carries the engine and every program it starts: `crun`, `conmon`, `netavark`, `passt` and `fuse-overlayfs`.
 Its own configuration lands under `/usr/local`, which leaves the seccomp profile the gate reads at
 `/usr/share/containers/seccomp.json` to be copied from the archive's own `etc/containers/seccomp.json`.
 */
export const RENTED_PODMAN_RELEASE = '6.2.1';

/**
 The address the static podman release is downloaded from.
 */
export const RENTED_PODMAN_TARBALL_URL: string =
  `https://github.com/mgoltzsche/podman-static/releases/download/v${RENTED_PODMAN_RELEASE}/podman-linux-amd64.tar.gz`;

/**
 sha256 of that tarball, as the release's own asset listing publishes it.

 Read on 2026-12-01 with `gh api /repos/mgoltzsche/podman-static/releases/tags/v6.2.1 --jq '.assets[] | "\(.name) \(.digest)"'`,
 whose row for this file held this digest, and the archive's own `podman --version` answered `podman version 6.2.1`.
 */
export const RENTED_PODMAN_TARBALL_SHA256 = 'e95435d3ad37be41ec00a6b10ea5063563c9f8b485da47fbb1cbc21eb102464f';

/**
 Where the OpenSSH release a rented machine builds for the terminal controls is installed, which is a prefix of its own.

 The four terminal controls of the executable's target write `PerSourcePenalties` into a throwaway `sshd`'s
 configuration, and Ubuntu 24.04's own 9.6p1 refuses it as a bad option, so that server never listened on a machine. The
 release is built and installed here, and the action names this folder in `CLI_GIT_OPENSSH_DIRECTORY`, so those controls
 start this `sshd` and never the machine's own.

 It stands in a prefix of its own for a measured reason: the withdrawn preparation linked its build over
 `/usr/sbin/sshd`, and every connection the machine's own `ssh.socket` handed to that path then failed, because the
 socket reads that path for every connection rather than keeping a listener of its own
 (`doc/troubleshooting/a-rented-machine-answers-no-ssh-after-an-openssh-build-in-its-preparation.md`).
 */
export const RENTED_OPENSSH_PREFIX = '/opt/openssh';

/**
 The privilege separation directory of that build, kept inside its own prefix.

 OpenSSH's `make install` makes the privilege separation directory its configure compiled in, which is `/var/empty`
 unless configure is told otherwise, so naming one inside the prefix keeps the whole install there and the machine's own
 folders untouched. The controls start their server as an account that is not root, which separates no privilege.
 */
export const RENTED_OPENSSH_PRIVSEP_PATH: string = `${RENTED_OPENSSH_PREFIX}/var/empty`;

/**
 The OpenSSH release a rented machine builds, whose `sshd` reads the configuration a terminal control writes.

 Ubuntu 24.04 ships 9.6p1, whose `sshd` refuses a configuration holding `PerSourcePenalties`, a keyword that arrived in
 9.8; the four terminal controls write it, so their throwaway server never listened on this image.
 */
export const RENTED_OPENSSH_RELEASE = '10.6p2';

/**
 The address that release's portable tarball is downloaded from.
 */
export const RENTED_OPENSSH_TARBALL_URL: string =
  `https://cdn.openbsd.org/pub/OpenBSD/OpenSSH/portable/openssh-${RENTED_OPENSSH_RELEASE}.tar.gz`;

/**
 sha256 of that tarball, as the release publishes it and as a rented machine's own `sha256sum` answered it.

 Measured on 2026-11-30 by the round that first built this release there: the preparation's digest check printed
 `/root/openssh.tar.gz: OK`, and the release signs the file with `openssh-10.6p2.tar.gz.asc`.
 */
export const RENTED_OPENSSH_TARBALL_SHA256 = '9ae44872090cf2f06b3cf9ff147e7f16f309671340763ed2f99248398ae29d5b';
/**
 The Debian packages this crate's build, its library controls and the Git build below need, in one list.

 Each is named in this module's top doc beside what uses it, and `native-rented-machine.unit.test.ts` holds the list a
 slice rather than a count of words.
 */
export const RENTED_MACHINE_PACKAGES: readonly string[] = [
  'bash',
  'bc',
  'bison',
  'btrfs-progs',
  'build-essential',
  'dash',
  'fish',
  'flex',
  'git',
  'git-lfs',
  'git-man',
  'kmod',
  'ksh',
  'libcurl4-openssl-dev',
  'libelf-dev',
  'libexpat1-dev',
  'libssl-dev',
  'lsof',
  'man-db',
  'openssh-client',
  'openssh-server',
  'python3',
  'strace',
  'xz-utils',
  'zlib1g-dev',
  'zsh',
];

/**
 The status `dpkg-query --list` prints for an installed package, which is the first field of its line.
 */
const INSTALLED_PACKAGE_LINE = '^ii';

/**
 The preparation script a rented machine runs, as the shell text one `mvm exec` hands its shell.

 The text names every path literally and quotes every word it holds, because it is read back by the machine's own shell
 after `mvm` joins the words of one command line with spaces.

 @param pins - the Rust toolchain and `cargo-nextest` releases this repository pins

 @returns the script, one line per step

 @example
 ```ts
 const script = prepareScriptOf({ pins: { rust: 'nightly-2026-11-30', nextest: '0.9.152' } });
 ```
 */
export function prepareScriptOf({ pins, }: { readonly pins: RentedMachinePins; },): string {
  /**
   The pinned pnpm release, which three lines of the script name by its release, its archive and that archive's digest.
   */
  const {
    pnpm,
    mise,
  } = pins;
  /**
   The packages, as one `for` list, so the same words ask the question and make the install.
   */
  const packageWords = RENTED_MACHINE_PACKAGES.join(' ',);
  /**
   The Git build's own words, which the build and its install share.
   */
  const gitMakeWords = [
    'make',
    '--jobs="$(nproc)"',
    `prefix=${RENTED_GIT_PREFIX}`,
    'NO_TCLTK=1',
    'NO_GETTEXT=1',
    'NO_PERL=1',
    'NO_PYTHON=1',
    // Git 2.56 builds a Rust core beside its C code unless this is defined, and that core needs `cargo`, which a fresh
    // machine has not installed when it builds Git (measured on 2026-11-30: a first call failed the build with
    // `cargo: command not found`). The crate's fixtures start the `git` program, so the C build is what they need.
    'NO_RUST=1',
  ].join(' ',);
  return [
    'set -eu',
    // apt reads this and skips every question, which a machine nobody watches can answer.
    'export DEBIAN_FRONTEND=noninteractive',
    // sudo does not promise HOME. Everything below belongs to the account `mvm` reaches the machine as, so the
    // toolchain is installed into that account's home and handed to it at the end.
    `export HOME=${RENTED_ACCOUNT_HOME}`,
    `export CARGO_HOME=${RENTED_ACCOUNT_HOME}/.cargo`,
    `export RUSTUP_HOME=${RENTED_ACCOUNT_HOME}/.rustup`,
    `export PATH=${RENTED_ACCOUNT_HOME}/.cargo/bin:$PATH`,
    "missing_packages=''",
    `for package in ${packageWords}; do`,
    `  if ! dpkg-query --list "$package" 2>/dev/null | grep --quiet '${INSTALLED_PACKAGE_LINE}'; then`,
    '    missing_packages="$missing_packages $package"',
    '  fi',
    'done',
    'if test "$missing_packages" != \'\'; then',
    '  echo "RENTED-MACHINE: installing:$missing_packages"',
    // A cloud image's unattended upgrade starts at its first boot and holds the dpkg lock for minutes, which is what
    // the ZFS guest recipe met and answered the same way (`run-fixture.ts`, `prepareUbuntu`).
    '  systemctl mask --now unattended-upgrades.service apt-daily.service apt-daily-upgrade.service apt-daily.timer apt-daily-upgrade.timer > /dev/null 2>&1 || true',
    '  timeout 600 sh -c \'while fuser /var/lib/dpkg/lock-frontend > /dev/null 2>&1; do sleep 2; done\'',
    '  apt-get --option Acquire::Retries=2 update',
    '  apt-get --option Acquire::Retries=2 --yes install $missing_packages',
    'else',
    '  echo "RENTED-MACHINE: the packages this crate needs are installed"',
    'fi',
    `mkdir --parents ${RENTED_MACHINE_ROOT}`,
    `chown ${RENTED_MACHINE_ACCOUNT}:${RENTED_MACHINE_ACCOUNT} ${RENTED_MACHINE_ROOT}`,
    // The crate's fixture root: a btrfs filesystem of the machine's own, because the subvolume controls make real
    // subvolumes and snapshots and refuse a root that is not btrfs. A machine kernel can come without btrfs support:
    // a Beam guest kernel measured on 2026-12-16 had CONFIG_BTRFS_FS unset and no module files, while its config
    // held CONFIG_MODULES and no signature requirement. The preparation therefore builds btrfs and the modules its
    // Kconfig selects as modules for the running release from kernel.org's source, with that release's own config,
    // checks the source against kernel.org's sha256sums.asc, keeps them under RENTED_BTRFS_MODULES_ROOT by release,
    // and loads them with insmod. A kernel that still cannot provide btrfs stops the preparation nonzero rather than
    // leaving a plain directory that would make the btrfs controls fail as a known failure.
    // A kernel that ships btrfs as a module of its own, as Ubuntu's generic kernels do, needs no build: kernel.org
    // publishes no source under such a kernel's release name. Its module is loaded, and the build below is for a
    // kernel that still answers no btrfs.
    `if ! grep --quiet --word-regexp btrfs /proc/filesystems && test -d /lib/modules/$(uname -r)/kernel/fs/btrfs; then`,
    '  modprobe btrfs || echo "RENTED-MACHINE: this kernel ships btrfs as a module, and modprobe could not load it" >&2',
    'fi',
    `if ! grep --quiet --word-regexp btrfs /proc/filesystems; then`,
    '  BTRFS_TESTS_HINT="the btrfs tests did not run; run them on a machine whose kernel has btrfs with CLI_GIT_TEST_ROOT=<folder on btrfs> mise run //package/git-policy/cli:native:test:host:btrfs -- btrfs"',
    '  KERNEL_RELEASE=$(uname -r)',
    `  BTRFS_MODULE_DIR=${RENTED_BTRFS_MODULES_ROOT}/$KERNEL_RELEASE`,
    '  if test ! -f $BTRFS_MODULE_DIR/btrfs.ko; then',
    '    echo "RENTED-MACHINE: building btrfs modules for kernel $KERNEL_RELEASE"',
    '    KERNEL_SERIES=$(uname -r | cut --delimiter=. --fields=1)',
    `    if ! curl --fail --location --retry 2 --max-time 900 --output /root/linux-btrfs.tar.xz ${RENTED_KERNEL_SOURCE_SITE}/v$KERNEL_SERIES.x/linux-$KERNEL_RELEASE.tar.xz; then`,
    '      echo "RENTED-MACHINE: kernel.org has no source tarball linux-$KERNEL_RELEASE.tar.xz for this machine kernel; the btrfs fixture root cannot be built. $BTRFS_TESTS_HINT" >&2',
    '      exit 1',
    '    fi',
    `    if ! curl --fail --location --retry 2 --max-time 120 --output /root/kernel-sha256sums.asc ${RENTED_KERNEL_SOURCE_SITE}/v$KERNEL_SERIES.x/sha256sums.asc; then`,
    '      echo "RENTED-MACHINE: kernel.org has no sha256sums.asc for source series v$KERNEL_SERIES.x, so the btrfs modules for kernel $KERNEL_RELEASE cannot be checked. $BTRFS_TESTS_HINT" >&2',
    '      exit 1',
    '    fi',
    '    KERNEL_SHA256=$(awk -v name="linux-$KERNEL_RELEASE.tar.xz" \'$2 == name {print $1}\' /root/kernel-sha256sums.asc)',
    '    if test -z "$KERNEL_SHA256"; then',
    '      echo "RENTED-MACHINE: kernel.org sha256sums.asc names no linux-$KERNEL_RELEASE.tar.xz, so the btrfs modules for kernel $KERNEL_RELEASE cannot be checked. $BTRFS_TESTS_HINT" >&2',
    '      exit 1',
    '    fi',
    `    printf '%s  %s\\n' "$KERNEL_SHA256" /root/linux-btrfs.tar.xz | sha256sum --check --strict -`,
    '    if test -d /root/linux-btrfs-tree; then',
    '      rm --recursive --force /root/linux-btrfs-tree',
    '    fi',
    '    mkdir --parents /root/linux-btrfs-tree',
    '    tar --extract --xz --file /root/linux-btrfs.tar.xz --directory /root/linux-btrfs-tree --strip-components=1',
    '    if test -r /proc/config.gz; then',
    '      zcat /proc/config.gz > /root/linux-btrfs-tree/.config',
    '    elif test -r /boot/config-$KERNEL_RELEASE; then',
    '      cp /boot/config-$KERNEL_RELEASE /root/linux-btrfs-tree/.config',
    '    else',
    '      echo "RENTED-MACHINE: kernel $KERNEL_RELEASE exposes no configuration at /proc/config.gz or /boot/config-$KERNEL_RELEASE, so its btrfs modules cannot be built from the running configuration. $BTRFS_TESTS_HINT" >&2',
    '      exit 1',
    '    fi',
    '    cp /root/linux-btrfs-tree/.config /root/linux-btrfs-tree/.config.running',
    '    if ! grep --quiet \'^CONFIG_MODULES=y\' /root/linux-btrfs-tree/.config.running; then',
    '      echo "RENTED-MACHINE: kernel $KERNEL_RELEASE was built without CONFIG_MODULES, so its btrfs module cannot be loaded. $BTRFS_TESTS_HINT" >&2',
    '      exit 1',
    '    fi',
    '    if grep --quiet \'^CONFIG_MODVERSIONS=y\' /root/linux-btrfs-tree/.config.running; then',
    '      echo "RENTED-MACHINE: kernel $KERNEL_RELEASE was built with CONFIG_MODVERSIONS=y, whose symbol versions are not in /proc/config.gz or /boot/config-$KERNEL_RELEASE, so its btrfs module cannot be built safely. $BTRFS_TESTS_HINT" >&2',
    '      exit 1',
    '    fi',
    '    if grep --quiet \'^CONFIG_MODULE_SIG_FORCE=y\' /root/linux-btrfs-tree/.config.running; then',
    '      echo "RENTED-MACHINE: kernel $KERNEL_RELEASE requires signed modules (CONFIG_MODULE_SIG_FORCE=y), so its unsigned btrfs module cannot be loaded. $BTRFS_TESTS_HINT" >&2',
    '      exit 1',
    '    fi',
    '    cd /root/linux-btrfs-tree',
    '    scripts/config --module BTRFS_FS',
    '    scripts/config --enable BTRFS_FS_POSIX_ACL',
    '    make olddefconfig',
    '    : > Module.symvers',
    '    make --jobs="$(nproc)" modules_prepare',
    '    make --jobs="$(nproc)" KBUILD_MODPOST_WARN=1 M=fs/btrfs modules',
    '    make --jobs="$(nproc)" KBUILD_MODPOST_WARN=1 M=crypto modules',
    '    make --jobs="$(nproc)" KBUILD_MODPOST_WARN=1 M=lib/raid6 modules',
    '    make --jobs="$(nproc)" KBUILD_MODPOST_WARN=1 M=lib/zstd modules',
    '    if ! grep --quiet \'^CONFIG_BLK_CGROUP_PUNT_BIO=y\' /root/linux-btrfs-tree/.config.running; then',
    '      mkdir --parents /root/btrfs-punt-shim',
    `      printf '%s\\n' '#include <linux/module.h>' '#include <linux/bio.h>' 'void blkcg_punt_bio_submit(struct bio *bio)' '{' '  submit_bio(bio);' '}' 'EXPORT_SYMBOL_GPL(blkcg_punt_bio_submit);' 'MODULE_LICENSE("GPL");' 'MODULE_DESCRIPTION("blkcg_punt_bio_submit fallback for a kernel built without CONFIG_BLK_CGROUP_PUNT_BIO");' > /root/btrfs-punt-shim/blkcg_punt_shim.c`,
    String.raw`      printf '%s\n' 'obj-m += blkcg_punt_shim.o' > /root/btrfs-punt-shim/Makefile`,
    '      make --jobs="$(nproc)" M=/root/btrfs-punt-shim KBUILD_MODPOST_WARN=1 modules',
    '    fi',
    '    install --directory --mode=0755 $BTRFS_MODULE_DIR',
    '    install --mode=0644 fs/btrfs/btrfs.ko $BTRFS_MODULE_DIR/btrfs.ko',
    '    install --mode=0644 crypto/xor.ko $BTRFS_MODULE_DIR/xor.ko',
    '    install --mode=0644 lib/raid6/raid6_pq.ko $BTRFS_MODULE_DIR/raid6_pq.ko',
    '    install --mode=0644 lib/zstd/zstd_compress.ko $BTRFS_MODULE_DIR/zstd_compress.ko',
    '    install --mode=0644 crypto/blake2b_generic.ko $BTRFS_MODULE_DIR/blake2b_generic.ko',
    '    install --mode=0644 crypto/xxhash_generic.ko $BTRFS_MODULE_DIR/xxhash_generic.ko',
    '    if test -f /root/btrfs-punt-shim/blkcg_punt_shim.ko; then',
    '      install --mode=0644 /root/btrfs-punt-shim/blkcg_punt_shim.ko $BTRFS_MODULE_DIR/blkcg_punt_shim.ko',
    '    fi',
    '    cd /',
    '    rm --recursive --force /root/linux-btrfs-tree',
    '    rm --force /root/linux-btrfs.tar.xz /root/kernel-sha256sums.asc',
    '    if test -d /root/btrfs-punt-shim; then',
    '      rm --recursive --force /root/btrfs-punt-shim',
    '    fi',
    '  fi',
    '  if ! grep --quiet \'^xor \' /proc/modules; then insmod $BTRFS_MODULE_DIR/xor.ko; fi',
    '  if ! grep --quiet \'^raid6_pq \' /proc/modules; then insmod $BTRFS_MODULE_DIR/raid6_pq.ko; fi',
    '  if ! grep --quiet \'^zstd_compress \' /proc/modules; then insmod $BTRFS_MODULE_DIR/zstd_compress.ko; fi',
    '  if ! grep --quiet \'^blake2b_generic \' /proc/modules; then insmod $BTRFS_MODULE_DIR/blake2b_generic.ko; fi',
    '  if ! grep --quiet \'^xxhash_generic \' /proc/modules; then insmod $BTRFS_MODULE_DIR/xxhash_generic.ko; fi',
    '  if test -f $BTRFS_MODULE_DIR/blkcg_punt_shim.ko && ! grep --quiet \'^blkcg_punt_shim \' /proc/modules; then insmod $BTRFS_MODULE_DIR/blkcg_punt_shim.ko; fi',
    '  if ! grep --quiet \'^btrfs \' /proc/modules; then insmod $BTRFS_MODULE_DIR/btrfs.ko; fi',
    '  if ! grep --quiet --word-regexp btrfs /proc/filesystems; then',
    '    echo "RENTED-MACHINE: kernel $KERNEL_RELEASE still answers no btrfs after loading the modules in $BTRFS_MODULE_DIR, so the btrfs fixture root cannot be made. $BTRFS_TESTS_HINT" >&2',
    '    exit 1',
    '  fi',
    'fi',
    `if ! mountpoint --quiet ${RENTED_BTRFS_ROOT}; then`,
    `  mkdir --parents ${RENTED_BTRFS_ROOT}`,
    `  if test ! -f ${RENTED_BTRFS_IMAGE}; then`,
    `    truncate --size=${RENTED_BTRFS_IMAGE_SIZE} ${RENTED_BTRFS_IMAGE}`,
    `    mkfs.btrfs --quiet ${RENTED_BTRFS_IMAGE}`,
    '  fi',
    // `user_subvol_rm_allowed` is the option the crate's own message names: without it a control's subvolume destroy
    // answers EPERM, and measured on 2026-11-30 ten controls failed on that alone.
    `  mount --options=loop,user_subvol_rm_allowed ${RENTED_BTRFS_IMAGE} ${RENTED_BTRFS_ROOT}`,
    'fi',
    `chown ${RENTED_MACHINE_ACCOUNT}:${RENTED_MACHINE_ACCOUNT} ${RENTED_BTRFS_ROOT}`,
    // `sh` is bash on the distribution the container gate runs, and four of this crate's controls start a holder
    // through `sh -c 'exec 3<>/dev/tcp/...'`, which is bash's own redirection: Ubuntu's `sh` is dash, which has no
    // such path, so the holder exits before it connects and the control never sees it. Measured on 2026-11-30.
    `if test "$(readlink --canonicalize /bin/sh)" != /bin/bash; then`,
    '  ln --force --symbolic /bin/bash /bin/sh',
    'fi',
    // A control that makes a user namespace of its own is refused by Ubuntu 24.04's AppArmor restriction until this
    // is answered, and measured on 2026-11-30 fifty-three of them refused for that reason alone.
    'if test -e /proc/sys/kernel/apparmor_restrict_unprivileged_userns; then',
    '  sysctl --quiet --write kernel.apparmor_restrict_unprivileged_userns=0',
    'fi',
    `if test ! -x ${RENTED_GIT_PREFIX}/bin/git; then`,
    `  echo "RENTED-MACHINE: building Git ${RENTED_GIT_RELEASE}"`,
    `  curl --fail --location --retry 2 --max-time 300 --output /root/git.tar.xz ${RENTED_GIT_TARBALL_URL}`,
    `  printf '%s  %s\\n' ${RENTED_GIT_TARBALL_SHA256} /root/git.tar.xz | sha256sum --check --strict -`,
    '  tar --extract --xz --file /root/git.tar.xz --directory /root',
    `  cd /root/git-${RENTED_GIT_RELEASE}`,
    `  ${gitMakeWords} all`,
    `  ${gitMakeWords} install`,
    '  cd /',
    '  rm --force /root/git.tar.xz',
    `  rm --recursive --force /root/git-${RENTED_GIT_RELEASE}`,
    'fi',
    // The crate's fixtures start `/usr/bin/git` by its absolute path (`src/the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs`,
    // `REAL_GIT`) and compare the executable a process runs with that path, read from `/proc/<pid>/exe`. A symbolic link
    // leaves that read naming the release under `/opt`, so the path holds the release as one file: a hard link, which
    // the kernel reports by the name it was started through. A link of either kind satisfies `-ef`, which follows it, so
    // a link standing at the path is replaced too. Measured on 2026-11-30: with a link, one control answered `process
    // <n> never became /usr/bin/git`.
    `if test -L /usr/bin/git || ! test /usr/bin/git -ef ${RENTED_GIT_PREFIX}/bin/git; then`,
    `  ln --force ${RENTED_GIT_PREFIX}/bin/git /usr/bin/git`,
    'fi',
    `export PATH=${RENTED_GIT_PREFIX}/bin:$PATH`,
    'git --version',
    '/usr/bin/git --version',
    // Ubuntu's minimised image diverts `/usr/bin/man` to a script that prints a notice instead of a page, and the
    // distribution's own `git-man` pages are excluded from that image too. Removing the local diversion restores
    // man-db's own program, and the built Git release's own manual pages are unpacked into a directory man-db searches
    // before `/usr/share/man`: both `man --where githooks` and `git merge --help` read them.
    'if test -f /usr/bin/man.REAL; then',
    '  dpkg-divert --quiet --remove --rename /usr/bin/man || mv --force /usr/bin/man.REAL /usr/bin/man',
    'fi',
    `if test ! -f ${RENTED_GIT_MANPAGES_DIRECTORY}/man1/git-merge.1; then`,
    `  echo "RENTED-MACHINE: installing Git ${RENTED_GIT_RELEASE} manual pages"`,
    `  mkdir --parents ${RENTED_GIT_MANPAGES_DIRECTORY}`,
    `  curl --fail --location --retry 2 --max-time 300 --output /root/git-manpages.tar.xz ${RENTED_GIT_MANPAGES_TARBALL_URL}`,
    `  printf '%s  %s\\n' ${RENTED_GIT_MANPAGES_TARBALL_SHA256} /root/git-manpages.tar.xz | sha256sum --check --strict -`,
    `  tar --extract --xz --file /root/git-manpages.tar.xz --directory ${RENTED_GIT_MANPAGES_DIRECTORY}`,
    '  rm --force /root/git-manpages.tar.xz',
    'fi',
    'mandb --quiet',
    // The crate's `lfs_shim_text` holds the hook bytes `git-lfs` 3.8 writes, and two upload controls compare a server
    // error's own words, so the machine carries that release rather than Ubuntu's 3.4.1, which writes the older
    // `echo` hook and words a 503 differently. Measured on 2026-11-30: three controls failed with the distribution's.
    `if test ! -x ${RENTED_GIT_LFS_PREFIX}/git-lfs; then`,
    `  echo "RENTED-MACHINE: installing git-lfs ${RENTED_GIT_LFS_RELEASE}"`,
    `  mkdir --parents ${RENTED_GIT_LFS_PREFIX}`,
    `  curl --fail --location --retry 2 --max-time 300 --output /root/git-lfs.tar.gz ${RENTED_GIT_LFS_TARBALL_URL}`,
    `  printf '%s  %s\\n' ${RENTED_GIT_LFS_TARBALL_SHA256} /root/git-lfs.tar.gz | sha256sum --check --strict -`,
    '  tar --extract --gzip --file /root/git-lfs.tar.gz --directory /root',
    `  install --mode=0755 /root/git-lfs-${RENTED_GIT_LFS_RELEASE}/git-lfs ${RENTED_GIT_LFS_PREFIX}/git-lfs`,
    '  rm --force /root/git-lfs.tar.gz',
    `  rm --recursive --force /root/git-lfs-${RENTED_GIT_LFS_RELEASE}`,
    'fi',
    // The program is found by name, so the path a distribution puts it at answers with the release rather than with its
    // own package's copy.
    `if ! test /usr/bin/git-lfs -ef ${RENTED_GIT_LFS_PREFIX}/git-lfs; then`,
    `  ln --force --symbolic ${RENTED_GIT_LFS_PREFIX}/git-lfs /usr/bin/git-lfs`,
    'fi',
    'git-lfs --version',
    // One repair control starts a real `pnpm` and needs the release this repository pins, and pnpm's own tarball carries
    // the runtime it needs, so no Node is installed for it. Measured on 2026-11-30: without it, that control failed
    // naming `CLI_GIT_REAL_TOOLS_ABSENT_ACKNOWLEDGED`.
    `if test ! -x ${RENTED_PNPM_PREFIX}/pnpm; then`,
    `  echo "RENTED-MACHINE: installing pnpm ${pnpm.release}"`,
    `  mkdir --parents ${RENTED_PNPM_PREFIX}`,
    `  curl --fail --location --retry 2 --max-time 600 --output /root/pnpm.tar.gz ${pnpm.tarballUrl}`,
    `  printf '%s  %s\\n' ${pnpm.tarballSha256} /root/pnpm.tar.gz | sha256sum --check --strict -`,
    `  tar --extract --gzip --file /root/pnpm.tar.gz --directory ${RENTED_PNPM_PREFIX}`,
    '  rm --force /root/pnpm.tar.gz',
    'fi',
    `chmod 0755 ${RENTED_PNPM_PREFIX}/pnpm`,
    `ln --force --symbolic ${RENTED_PNPM_PREFIX}/pnpm /usr/local/bin/pnpm`,
    'pnpm --version',
    // A merge that rebuilds conflicted built files starts `mise run <task>`, and a package task without a `task.ts`
    // is handed to `mise` too. The release is the one `chromapm.lock.json` names, checked against its digest, and
    // linked where both the action's search path (`/usr/local/bin`) and a fixture's PATH (`/usr/bin`) find it.
    `if test ! -x ${RENTED_MISE_PREFIX}/bin/mise; then`,
    `  echo "RENTED-MACHINE: installing mise ${mise.release}"`,
    `  mkdir --parents ${RENTED_MISE_PREFIX}`,
    `  curl --fail --location --retry 2 --max-time 600 --output /root/mise.tar.gz ${mise.tarballUrl}`,
    `  printf '%s  %s\\n' ${mise.tarballSha256} /root/mise.tar.gz | sha256sum --check --strict -`,
    `  tar --extract --gzip --file /root/mise.tar.gz --directory ${RENTED_MISE_PREFIX} --strip-components=1`,
    '  rm --force /root/mise.tar.gz',
    'fi',
    `ln --force --symbolic ${RENTED_MISE_PREFIX}/bin/mise /usr/local/bin/mise`,
    `ln --force --symbolic ${RENTED_MISE_PREFIX}/bin/mise /usr/bin/mise`,
    'mise --version',
    // The four terminal controls write `PerSourcePenalties` into a throwaway `sshd`'s configuration, which this image's
    // own 9.6p1 refuses as a bad option, so their server never listened here. The release is built into a prefix of its
    // own, and the action names that prefix, so those controls start this `sshd` and the machine's own is never touched.
    // Measured on 2026-12-01: the withdrawn preparation's `ln --force --symbolic` over `/usr/sbin/sshd` left a machine
    // whose `ssh.socket` started the built release for every connection, and every connection failed. Nothing of this
    // block writes `/usr/sbin/sshd`, `/etc/ssh`, a host key or a unit
    // (`doc/troubleshooting/a-rented-machine-answers-no-ssh-after-an-openssh-build-in-its-preparation.md`).
    `if test ! -x ${RENTED_OPENSSH_PREFIX}/sbin/sshd; then`,
    `  echo "RENTED-MACHINE: building OpenSSH ${RENTED_OPENSSH_RELEASE} into ${RENTED_OPENSSH_PREFIX}"`,
    `  curl --fail --location --retry 2 --max-time 300 --output /root/openssh.tar.gz ${RENTED_OPENSSH_TARBALL_URL}`,
    `  printf '%s  %s\\n' ${RENTED_OPENSSH_TARBALL_SHA256} /root/openssh.tar.gz | sha256sum --check --strict -`,
    '  tar --extract --gzip --file /root/openssh.tar.gz --directory /root',
    `  cd /root/openssh-${RENTED_OPENSSH_RELEASE}`,
    `  ./configure --prefix=${RENTED_OPENSSH_PREFIX} --with-privsep-path=${RENTED_OPENSSH_PRIVSEP_PATH} --with-ssl-dir=/usr --with-zlib=/usr --without-pam --without-xauth`,
    '  make --jobs="$(nproc)"',
    // `install-nokeys` is the release's own install target without the two steps this machine may not have: `host-key`
    // would generate host keys, and `check-config` would run an `sshd -t` against the installed configuration. The
    // controls make their own throwaway host key.
    '  make install-nokeys',
    '  cd /',
    '  rm --force /root/openssh.tar.gz',
    `  rm --recursive --force /root/openssh-${RENTED_OPENSSH_RELEASE}`,
    'fi',
    `${RENTED_OPENSSH_PREFIX}/sbin/sshd -V`,
    // Printed and never changed: this is the release the machine's own connection is served by, and the one a reader
    // compares the built release against.
    '/usr/sbin/sshd -V',
    `if test ! -x ${RENTED_ACCOUNT_HOME}/.cargo/bin/rustup; then`,
    `  echo "RENTED-MACHINE: installing the rustup install program ${RUSTUP_INIT_RELEASE}"`,
    `  curl --fail --location --retry 2 --max-time 300 --output /root/rustup-init ${RUSTUP_INIT_URL}`,
    `  printf '%s  %s\\n' ${RUSTUP_INIT_SHA256} /root/rustup-init | sha256sum --check --strict -`,
    '  chmod 0755 /root/rustup-init',
    // The installer takes no `--no-self-update`: that option belongs to `rustup toolchain install`, which this script
    // runs below. The words are the ZFS guest recipe's own (`run-fixture.ts`, `installToolchain`).
    `  /root/rustup-init --yes --profile minimal --default-toolchain ${pins.rust}`,
    '  rm --force /root/rustup-init',
    'fi',
    // A dated nightly never moves, so this asks for the release already here and adds the components this crate's
    // actions use where a machine was prepared before a component was part of the pin: `clippy` for the linting
    // action, and `rustfmt` for the source-move suites, which format the files a move wrote and refuse the move when
    // the formatter fails. Measured on `gr-check-1` on 2026-12-10: without `rustfmt`, seventy-two cases of
    // `moveSourceFolder` refused with `'rustfmt' is not installed for the toolchain`.
    `rustup toolchain install ${pins.rust} --profile minimal --component clippy --component rustfmt --no-self-update`,
    `rustup default ${pins.rust}`,
    `if test ! -x ${RENTED_ACCOUNT_HOME}/.cargo/bin/cargo-nextest; then`,
    `  echo "RENTED-MACHINE: installing cargo-nextest ${pins.nextest}"`,
    `  curl --fail --location --retry 2 --max-time 300 --output /root/cargo-nextest.tar.gz ${NEXTEST_DOWNLOAD_URL}/${pins.nextest}/linux`,
    `  tar --extract --gzip --file /root/cargo-nextest.tar.gz --directory ${RENTED_ACCOUNT_HOME}/.cargo/bin`,
    '  rm --force /root/cargo-nextest.tar.gz',
    'fi',
    // The toolchain was installed by root into the account's home, so the account is what must own it: `cargo fetch`
    // writes its registry cache there.
    `chown --recursive ${RENTED_MACHINE_ACCOUNT}:${RENTED_MACHINE_ACCOUNT} ${RENTED_ACCOUNT_HOME}/.cargo ${RENTED_ACCOUNT_HOME}/.rustup ${RENTED_MACHINE_ROOT}`,
    'cargo --version',
    'cargo nextest --version',
    'echo "RENTED-MACHINE: prepared"',
    '',
  ].join('\n',);
}
