/**
 The one preparation a rented machine gets before it compiles this crate, and the reasons each piece is in it.

 A machine this package rents carries a stock Ubuntu 24.04 image, so it holds no Rust toolchain, no `cargo-nextest` and
 none of the programs this crate's tests start. That preparation is this module's script, and it is written to be run
 again on every call: each piece asks whether it is already there and installs only what is missing, so the first call
 installs and every later call costs a few answers.

 What is **not** here is the ZFS guest recipe's preparation
 (`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`, `prepare`), and the reason is that this crate's own
 three actions never open `/dev/zfs`: they type-check, lint and run the library's tests, and every control that needs a
 pool acknowledges its absence or fails where the pool is. So the OpenZFS userspace and module build, `pahole` and the
 kernel headers it needs, and the autotools, `libaio`, `libattr`, `libblkid`, `libelf`, `libssl`, `libtirpc`, `libudev`,
 `libzstd`, `uuid` and `zlib` development packages that build OpenZFS are all left out. So are the fixture root and the
 kernel-release assert the recipe makes, because no arm of this crate reads either.

 The packages that are here are the ones the crate's build and its controls use: `base-devel`'s equivalent for the C
 code `ring` compiles and for the linker, Git and its manual page that the hook-event guard reads
 (`/usr/share/man/man5/githooks.5.gz`, which Ubuntu ships in `git-man` rather than in `git`), Git LFS so the upload
 controls run instead of reporting a build without it, `strace` for the controls that trace a command, `lsof` for the
 control that lists the holders of a file, and `man-db` for the `man --where` the same guard runs. Node and pnpm, which
 the container gate's image also carries, are left out: no library test of this crate starts either, and the gate's
 other steps are not run here.

 Unapproved and non-final: the owner declares completion.
 */
import type { RentedMachinePins, } from './native-rented-machine-pins.ts';

/**
 The folder a rented machine keeps this crate's build in, its build folder and its memory samples beside the tree.

 The whole path is written here once, so the action's script names it literally where the rule for a deletion
 (`AGENTS.md` rule `RLW`) asks for a literal path rather than a shell variable.
 */
export const RENTED_MACHINE_ROOT = '/root/git-policy-cli-rented';

/**
 The release of the rustup install program the guest recipe downloads and checks, and where it comes from.

 Copied from the recipe's own `RUSTUP_VERSION` (`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`), and
 `native-rented-machine.unit.test.ts` holds the three constants below equal to that file's text: one release is
 downloaded by both, and a move of it is one commit's work in both places.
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
 The Debian packages this crate's build and its library controls need, in one list.

 Each is named in this module's top doc beside what uses it, and `native-rented-machine.unit.test.ts` holds the list a
 slice rather than a count of words.
 */
export const RENTED_MACHINE_PACKAGES: readonly string[] = [
  'build-essential',
  'git',
  'git-lfs',
  'git-man',
  'lsof',
  'man-db',
  'strace',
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
   The packages, as one `for` list, so the same words ask the question and make the install.
   */
  const packageWords = RENTED_MACHINE_PACKAGES.join(' ',);
  return [
    'set -eu',
    // apt reads this and skips every question, which a machine nobody watches can answer.
    'export DEBIAN_FRONTEND=noninteractive',
    // sudo does not promise HOME, and the toolchain lives under root's own home on both backends.
    'export HOME=/root',
    'export CARGO_HOME=/root/.cargo',
    'export RUSTUP_HOME=/root/.rustup',
    'export PATH=/root/.cargo/bin:$PATH',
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
    'if test ! -x /root/.cargo/bin/rustup; then',
    `  echo "RENTED-MACHINE: installing the rustup install program ${RUSTUP_INIT_RELEASE}"`,
    `  curl --fail --location --retry 2 --max-time 300 --output /root/rustup-init ${RUSTUP_INIT_URL}`,
    `  printf '%s  %s\\n' ${RUSTUP_INIT_SHA256} /root/rustup-init | sha256sum --check --strict -`,
    '  chmod 0755 /root/rustup-init',
    `  /root/rustup-init --yes --no-self-update --profile minimal --default-toolchain ${pins.rust}`,
    '  rm --force /root/rustup-init',
    'fi',
    // A dated nightly never moves, so this asks for the release already here and adds the one component the linting
    // action needs where a machine was prepared before the component was part of the pin.
    `rustup toolchain install ${pins.rust} --profile minimal --component clippy --no-self-update`,
    `rustup default ${pins.rust}`,
    'if test ! -x /root/.cargo/bin/cargo-nextest; then',
    `  echo "RENTED-MACHINE: installing cargo-nextest ${pins.nextest}"`,
    `  curl --fail --location --retry 2 --max-time 300 --output /root/cargo-nextest.tar.gz ${NEXTEST_DOWNLOAD_URL}/${pins.nextest}/linux`,
    '  tar --extract --gzip --file /root/cargo-nextest.tar.gz --directory /root/.cargo/bin',
    '  rm --force /root/cargo-nextest.tar.gz',
    'fi',
    'cargo --version',
    'cargo nextest --version',
    'git --version',
    'echo "RENTED-MACHINE: prepared"',
    '',
  ].join('\n',);
}
