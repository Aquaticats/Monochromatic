# A Beam machine's kernel has no btrfs support or module files, so the wrapper's btrfs tests fail there

## Symptom

On a machine rented at Beam,
`mise run //package/git-policy/cli:native:rented:test -- --backend beam <machine> btrfs` failed
in every control that needs a btrfs fixture root.
The preparation printed,
from `/home/ubuntu/git-policy-cli-rented/btrfs-fixture` being a plain directory:

```text
RENTED-MACHINE: this kernel has no btrfs support, so /home/ubuntu/git-policy-cli-rented/btrfs-fixture is a plain directory and the controls that need btrfs will report it
```

The controls then failed with:

```text
the control <name> needs a btrfs fixture root, but /home/ubuntu/git-policy-cli-rented/btrfs-fixture is on Ext4; set CLI_GIT_TEST_ROOT to a directory on btrfs, or set CLI_GIT_BTRFS_ABSENT_ACKNOWLEDGED=1 to state that this run has none
```

`modprobe` alone did not help:
`/proc/filesystems` held no `btrfs`,
`/lib/modules/$(uname -r)` held only metadata and no `.ko` files,
and no modules package installed one for that release (measured on 2026-12-17).

## Root cause

The machine's running kernel was built without `CONFIG_BTRFS_FS` and without btrfs as built-in filesystem.
The running configuration in `/proc/config.gz` answered,
on a machine measured on 2026-12-17:

```text
CONFIG_MODULES=y
CONFIG_MODULE_SIG is not set
CONFIG_MODVERSIONS is not set
CONFIG_BTRFS_FS is not set
CONFIG_BLK_CGROUP_PUNT_BIO is absent
```

`fs/btrfs/Kconfig` of the kernel.org source for that release (`linux-<uname -r>.tar.xz`)
selects the modules btrfs needs:

```text
config BTRFS_FS
	tristate "Btrfs filesystem support"
	select BLK_CGROUP_PUNT_BIO
	select CRC32
	select CRYPTO
	select CRYPTO_CRC32C
	select CRYPTO_XXHASH
	select CRYPTO_SHA256
	select CRYPTO_BLAKE2B
	select ZLIB_INFLATE
	select ZLIB_DEFLATE
	select LZO_COMPRESS
	select LZO_DECOMPRESS
	select ZSTD_COMPRESS
	select ZSTD_DECOMPRESS
	select FS_IOMAP
	select RAID6_PQ
	select XOR_BLOCKS
```

The same source's `block/Kconfig:45` makes `BLK_CGROUP_PUNT_BIO` a hidden boolean and
`block/blk-cgroup.c:237` exports `blkcg_punt_bio_submit` only inside `#ifdef CONFIG_BLK_CGROUP_PUNT_BIO`.
Because the running kernel had `CONFIG_BTRFS_FS` unset,
that select never ran when the kernel was built,
so its `blkcg_punt_bio_submit` symbol is absent.
A btrfs module built from that configuration after `scripts/config --module BTRFS_FS`,
`scripts/config --enable BTRFS_FS_POSIX_ACL`
and `make olddefconfig` then reports,

```text
btrfs: Unknown symbol blkcg_punt_bio_submit (err -2)
```

`fs/btrfs/bio.c:499` calls the symbol only for writes marked `REQ_BTRFS_CGROUP_PUNT`;
on the root cgroup the in-kernel function calls `submit_bio` directly
(`block/blk-cgroup.c:237` to `251`).
A small GPL module can provide the same fallback while the running kernel has no `CONFIG_BLK_CGROUP_PUNT_BIO=y`,
without patching the running kernel.

## Verification

Measured on 2026-12-17 on a Beam machine of 4 vCPUs and 8 GiB,
Ubuntu 24.04.5,
with the running release from `uname -r`:

- `/proc/config.gz` answered `CONFIG_MODULES=y`,
  `CONFIG_MODULE_SIG` and `CONFIG_MODVERSIONS` unset,
  `CONFIG_BTRFS_FS` unset and `CONFIG_KEXEC_FILE=y`.
- The kernel.org tarball for that release downloaded and checked against its digest line in `sha256sums.asc`:
  `linux-<uname -r>.tar.xz: OK`.
- `scripts/config --module BTRFS_FS` and `scripts/config --enable BTRFS_FS_POSIX_ACL`
  then `make olddefconfig` selected `BTRFS_FS=m`,
  `BTRFS_FS_POSIX_ACL=y`,
  `XOR_BLOCKS=m`,
  `CRYPTO_BLAKE2B=m`,
  `CRYPTO_XXHASH=m`,
  `RAID6_PQ=m` and `ZSTD_COMPRESS=m`,
  and added `BLK_CGROUP_PUNT_BIO=y` to the new config.
- `make --jobs=4 KBUILD_MODPOST_WARN=1 M=fs/btrfs modules`,
  `M=crypto`,
  `M=lib/raid6` and `M=lib/zstd` built `fs/btrfs/btrfs.ko`,
  `crypto/xor.ko`,
  `lib/raid6/raid6_pq.ko`,
  `lib/zstd/zstd_compress.ko`,
  `crypto/blake2b_generic.ko` and `crypto/xxhash_generic.ko` in about eleven seconds on the 4-vCPU machine,
  after `modules_prepare` had created the generated headers.
  An empty `Module.symvers` plus `KBUILD_MODPOST_WARN=1` was required because
  the full `vmlinux` symbol table is not built;
  the kernel resolves exported symbols at `insmod`.
- `insmod` of the dependency modules,
  the `blkcg_punt_bio_submit` shim and `btrfs.ko` made `/proc/filesystems` list `btrfs`.
  `truncate --size=1G`,
  `mkfs.btrfs`,
  and `mount --options=loop,user_subvol_rm_allowed` then mounted a btrfs filesystem;
  `btrfs subvolume create`,
  `btrfs subvolume list` and `btrfs subvolume delete` worked on it.

The preparation (`package/git-policy/cli/bin/native-rented-machine-prepare.ts`) does this
automatically on a machine whose `/proc/filesystems` does not list `btrfs`:

- it reads the running release from `uname -r` and the series from the release's first number,
  downloads `https://cdn.kernel.org/pub/linux/kernel/v<series>.x/linux-<release>.tar.xz`
  and that series' `sha256sums.asc`,
  checks the tarball with `sha256sum --check --strict`,
  and configures from `/proc/config.gz` (or `/boot/config-<release>`);
- it builds the modules and the `blkcg_punt_bio_submit` shim when the running config lacks
  `CONFIG_BLK_CGROUP_PUNT_BIO=y`,
  installs them under `/opt/btrfs-modules/<release>`,
  and loads them with `insmod`;
- a later call,
  including one after a machine restart that loses loaded modules,
  finds that release's folder and loads it without rebuilding.

When Beam changes the machine kernel,
`uname -r` names a new release,
so the next preparation downloads and builds that release's source into a new `/opt/btrfs-modules/<release>` folder.
If kernel.org publishes no tarball or digest line for that release,
or the running config has `CONFIG_MODULES` unset,
`CONFIG_MODVERSIONS=y` or `CONFIG_MODULE_SIG_FORCE=y`,
or the kernel still lists no btrfs after loading,
the preparation exits nonzero with a sentence naming the release and the source or configuration
that stopped it.
The person then runs the btrfs controls on a machine whose kernel has btrfs built in:

```sh
CLI_GIT_TEST_ROOT=<folder on that filesystem that Git may write to> \
  mise run //package/git-policy/cli:native:test:host:btrfs -- btrfs
```

On an AppArmor-confined host such as the project's workstation,
that folder is one the Git profile names:
`grep btrfs-fixtures /etc/apparmor.d/local/git` shows it.

## Verified workarounds

- The preparation's module build above:
  keeps the kernel release dynamic,
  checks the source digest as the Git build does,
  caches per release,
  and fails loudly rather than leaving a plain directory.
  Tradeoff:
  requires kernel.org to publish that exact release and `CONFIG_MODULES=y` with no forced signature or modversions;
  a distribution kernel with a local version suffix is not on kernel.org and must use
  a host with btrfs or a distribution source with its own digest.
- For a one-off probe,
  the same commands can be run by hand as root on a machine,
  but the preparation already does them and a hand build is not kept across kernels.

## What does not work

- `modprobe btrfs`:
  no module file exists in `/lib/modules/$(uname -r)` on the stock Beam image.
- Building only `make M=fs/btrfs modules`:
  modpost reports hundreds of unresolved symbols without the dependency modules and an empty `Module.symvers`;
  the dependency modules must be built and loaded first.
- Loading `fs/btrfs/btrfs.ko` without the shim on a kernel whose running config lacks `CONFIG_BLK_CGROUP_PUNT_BIO`:
  `insmod` fails with `Unknown symbol blkcg_punt_bio_submit (err -2)`.
- `kexec` was not needed because the modules loaded.
  It was not tried,
  and `/proc/sys/kernel/kexec_load_disabled` and
  `/sys/kernel/security/lockdown` do not decide this case while modules work.
- A user-mode Linux kernel was not needed.
  It would still lack `strace`,
  namespaces and several processors for other controls.
- An emulated machine without `/dev/kvm` was not needed;
  it is slower and the module solution is built into the ordinary preparation.

## Upstream filing decision

No upstream filing.
The kernel builds the btrfs module correctly when `CONFIG_BTRFS_FS` is set in its own config;
`block/blk-cgroup.c` and `fs/btrfs/Kconfig` behave as intended.
Beam's image supplies a kernel configuration without btrfs and no module files,
which is a provider image choice,
not a defect in a third-party project this repository can report.
Nothing to add to a kernel or Beam tracker.
