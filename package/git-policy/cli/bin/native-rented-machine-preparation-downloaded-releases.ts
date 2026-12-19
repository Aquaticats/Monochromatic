/**
 The lines of a rented machine's preparation that install the releases downloaded outside the machine's packages: the
 built Git release's manual pages, Git LFS, pnpm, the locked Pants release and the environment launcher, and the
 OpenSSH release built for the terminal controls.

 `bin/native-rented-machine-prepare.ts` keeps the pinned releases, the packages and the rest of the script; these groups
 of lines and the constants they name sit in a sibling file so that script's function stays under the file's line limit.
 Each installs only when what it brings is missing, checks each downloaded tarball against a digest, and leaves a path
 it can be found at by the action's search path and by a fixture's.

 Unapproved and non-final: the owner declares completion.

 @module
 */

/**
 The account an OVHcloud Ubuntu image logs in as, which owns the tree, the build folder and the toolchain a machine keeps.
 */
export const RENTED_MACHINE_ACCOUNT = 'ubuntu';

/**
 That account's home directory, read from the account name the image gives.
 */
export const RENTED_ACCOUNT_HOME: string = `/home/${RENTED_MACHINE_ACCOUNT}`;

/**
 The folder a rented machine keeps this crate's build in, its build folder and its memory samples beside the tree.

 The whole path is written here once, so the action's script names it literally where the rule for a deletion
 (`AGENTS.md` rule `RLW`) asks for a literal path rather than a shell variable.
 */
export const RENTED_MACHINE_ROOT: string = `${RENTED_ACCOUNT_HOME}/git-policy-cli-rented`;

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
 Where the locked Pants release a rented machine installs is unpacked, which `/usr/local/bin/pants` and `/usr/bin/pants`
 link.

 Pants owns the tasks since the end of Mise, so a rented machine carries the release `pants.toml` names rather than a
 second task runner. The release, its Linux executable and its digest are read from `chromapm.lock.json`.
 */
export const RENTED_PANTS_PREFIX: string = `${RENTED_MACHINE_ROOT}/pants`;

/**
 Where the rented machine installs the environment launcher command.

 The launcher is a workspace package built from the tree the machine already carries; this command delegates to that
 built entry point, and the tree's own `.cache` declarations supply the environment. No version is typed here because
 the tree that is unpacked owns the package.
 */
export const RENTED_LAUNCHER_PATH: string = '/usr/local/bin/launcher';

/**
 The environment launcher's built entry point inside the unpacked tree on a rented machine.
 */
export const RENTED_ENVIRONMENT_LAUNCHER_ENTRY: string =
  `${RENTED_MACHINE_ROOT}/repository/package/environment/launcher/dist/final/node/bin.mjs`;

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
 The lines that restore man-db's program where a minimised image diverted it, unpack the built Git release's own manual
 pages into the machine's local manual tree, and rebuild man-db's index.

 @returns the lines, one step each

 @example
 ```ts
 gitManualPagesLinesOf();
 ```
 */
export function gitManualPagesLinesOf(): readonly string[] {
  return [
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
  ];
}

/**
 The lines that install the `git-lfs` release from its tarball, check it against its digest, and link it where the
 machine's Git finds it by name.

 @returns the lines, one step each

 @example
 ```ts
 gitLfsLinesOf();
 ```
 */
export function gitLfsLinesOf(): readonly string[] {
  return [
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
  ];
}

/**
 The `pnpm` release a rented machine installs, as the lock names its release, Linux tarball and digest.
 */
export type PnpmRelease = {
  readonly release: string;
  readonly tarballUrl: string;
  readonly tarballSha256: string;
};

/**
 The lines that install the `pnpm` release from its tarball, check it against its digest, and link it where a repair
 control's search finds it by name.

 @param release - the release, tarball and digest the lock names

 @returns the lines, one step each

 @example
 ```ts
 pnpmLinesOf({ release: '12.29.0', tarballUrl: 'https://example.invalid/pnpm.tar.gz', tarballSha256: '00' });
 ```
 */
export function pnpmLinesOf(release: PnpmRelease,): readonly string[] {
  return [
    // One repair control starts a real `pnpm` and needs the release this repository pins, and pnpm's own tarball carries
    // the runtime it needs, so no Node is installed for it. Measured on 2026-11-30: without it, that control failed
    // naming `CLI_GIT_REAL_TOOLS_ABSENT_ACKNOWLEDGED`.
    `if test ! -x ${RENTED_PNPM_PREFIX}/pnpm; then`,
    `  echo "RENTED-MACHINE: installing pnpm ${release.release}"`,
    `  mkdir --parents ${RENTED_PNPM_PREFIX}`,
    `  curl --fail --location --retry 2 --max-time 600 --output /root/pnpm.tar.gz ${release.tarballUrl}`,
    `  printf '%s  %s\\n' ${release.tarballSha256} /root/pnpm.tar.gz | sha256sum --check --strict -`,
    `  tar --extract --gzip --file /root/pnpm.tar.gz --directory ${RENTED_PNPM_PREFIX}`,
    '  rm --force /root/pnpm.tar.gz',
    'fi',
    `chmod 0755 ${RENTED_PNPM_PREFIX}/pnpm`,
    `ln --force --symbolic ${RENTED_PNPM_PREFIX}/pnpm /usr/local/bin/pnpm`,
    'pnpm --version',
  ];
}

/**
 The locked Pants release a rented machine installs, as the lock names its release, Linux executable and digest.
 */
export type PantsRelease = {
  readonly release: string;
  readonly tarballUrl: string;
  readonly tarballSha256: string;
};

/**
 The lines that install the locked Pants release from its executable, check it against its digest, and link it where the
 action's search path and a fixture's search path find it.

 @param release - the release, address and digest the lock names

 @returns the lines, one step each

 @example
 ```ts
 pantsLinesOf({ release: '2.33.2', tarballUrl: 'https://example.invalid/pants', tarballSha256: '00' });
 ```
 */
export function pantsLinesOf(release: PantsRelease,): readonly string[] {
  return [
    `if test ! -x ${RENTED_PANTS_PREFIX}/pants; then`,
    `  echo "RENTED-MACHINE: installing pants ${release.release}"`,
    `  mkdir --parents ${RENTED_PANTS_PREFIX}`,
    `  curl --fail --location --retry 2 --max-time 600 --output /root/pants ${release.tarballUrl}`,
    `  printf '%s  %s\\n' ${release.tarballSha256} /root/pants | sha256sum --check --strict -`,
    `  install --mode=0755 /root/pants ${RENTED_PANTS_PREFIX}/pants`,
    '  rm --force /root/pants',
    'fi',
    `ln --force --symbolic ${RENTED_PANTS_PREFIX}/pants /usr/local/bin/pants`,
    `ln --force --symbolic ${RENTED_PANTS_PREFIX}/pants /usr/bin/pants`,
    // Pants refuses to start outside a build root, so its version check needs a directory holding a pants.toml.
    'mkdir --parents /root/pants-version-check',
    ': > /root/pants-version-check/pants.toml',
    'cd /root/pants-version-check',
    'pants --version',
    'cd /',
    'rm --recursive --force /root/pants-version-check',
  ];
}

/**
 The lines that install the environment launcher command pointing at the workspace package built inside the unpacked
 tree. A tree unpacked from the fallback archive carries no `.git` marker, so the command keeps the package bin folders
 on the search path there instead of asking the launcher to find a repository root it cannot see.

 @returns the lines, one step each

 @example
 ```ts
 launcherLinesOf();
 ```
 */
export function launcherLinesOf(): readonly string[] {
  return [
    `if test ! -x ${RENTED_LAUNCHER_PATH}; then`,
    '  echo "RENTED-MACHINE: installing the environment launcher"',
    `  printf '%s\\n' '#!/bin/sh' 'repository=${RENTED_MACHINE_ROOT}/repository' 'if test -e "$repository/.git"; then' '  exec node ${RENTED_ENVIRONMENT_LAUNCHER_ENTRY} "$@"' 'fi' 'PATH="$repository/node_modules/.bin:$PATH" exec "$@"' > ${RENTED_LAUNCHER_PATH}`,
    `  chmod 0755 ${RENTED_LAUNCHER_PATH}`,
    'fi',
  ];
}

/**
 The lines that build the OpenSSH release into a prefix of its own and print the release the machine's own connection is
 served by.

 @returns the lines, one step each

 @example
 ```ts
 opensshLinesOf();
 ```
 */
export function opensshLinesOf(): readonly string[] {
  return [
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
  ];
}
