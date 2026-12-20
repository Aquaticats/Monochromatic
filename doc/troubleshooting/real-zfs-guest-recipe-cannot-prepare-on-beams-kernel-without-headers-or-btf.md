# The real-ZFS guest recipe cannot prepare on Beam's kernel 6.18.64, which has no headers package or BTF

Status:
unapproved and non-final.
An agent wrote this page on 2026-12-18 and added the recipe section on 2026-12-19.
Done:
the recipe's `prepare` failure on Beam's current Ubuntu 24.04.5 image,
the measurements of the image and kernel,
a verified manual workaround on one disposable Beam spot machine,
and the recipe's own preparation on one Beam spot machine on 2026-12-19.
Checked:
the recipe's own `prepare` step,
the guest's `/proc/config.gz`,
its BTF directory and package archive,
a kernel.org source build,
an OpenZFS 2.4.4 build,
the crate's layout check against generated BTF files,
and the recipe's root and delegated suites on that machine.
Open:
issue 7038 stays open until the branch lands and the recipe's preparation is shown on another Beam run.

## Symptom

On Beam's stock Ubuntu 24.04.5 image,
the real-ZFS guest recipe
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`) fails before it builds OpenZFS.
A run of the recipe's `prepare` step printed:

```text
# doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md
# command: mise run //package/zfs/request-to-openzfs-kernel-device:e2e -- prepare --backend beam --name <guest>
the guest '<guest>' boots kernel 6.18.64, which this run prepares against
Error: mvm exec exited 100; see guest-prepare.log
```

The recipe's `guest-prepare.log` held no text because its install script
redirects `apt-get` to `/root/zfs-prepare.log`.
Reading that file in the guest gave:

```text
# doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md
# /root/zfs-prepare.log in the disposable guest, tail
E: Unable to locate package linux-headers-6.18.64
E: Couldn't find any package by glob 'linux-headers-6.18.64'
E: Couldn't find any package by regex 'linux-headers-6.18.64'
```

The same guest has no `/sys/kernel/btf` directory,
so the recipe's later copy of `/sys/kernel/btf/vmlinux`
and its check for `/sys/kernel/btf/zfs` cannot pass either.
The separate defect that Beam's kernel lacks btrfs support and module files is recorded in
[Beam's kernel without btrfs modules](beam-kernel-without-btrfs-modules.md);
this page does not repeat it.

## Root cause

The recipe accepts the kernel release the cloud guest answers with,
not a release pinned by an Ubuntu package.
`kernelReleaseOf` reads `uname --kernel-release` from a cloud guest
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:517-532`),
and `prepare` sends an image-less run to `prepareUbuntu`
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:541-549`):

```ts
function kernelReleaseOf(options: Options): string {
  if (options.kernelRelease !== undefined)
    return options.kernelRelease;
  if (options.backend.imageIsBaked)
    return EXPECTED_KERNEL_RELEASE;
  const answered = guestCapture({
    options,
    script: 'uname --kernel-release',
    log: 'guest-kernel-release.log',
    timeout: RECORD_TIMEOUT_MS,
  }).trim();
  if (answered.length === 0)
    throw new Error(`guest '${options.name}' answered no kernel release`);
  console.log(`the guest '${options.name}' boots kernel ${answered}, which this run prepares against`);
  return answered;
}
```

`prepareUbuntu` asks `apt-get` for Ubuntu's headers package for that release
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:575`):

```ts
`apt-get --option Acquire::Retries=2 --yes install ${PACKAGES} "linux-headers-$(uname --kernel-release)" >> /root/zfs-prepare.log 2>&1`,
```

Beam's image boots kernel `6.18.64`,
which is not an Ubuntu package kernel.
After `apt-get update` in the guest,
`apt-cache search "linux-headers-6.18"` printed nothing,
while `apt-cache search "^linux-headers-6\."` listed Ubuntu packages for `6.8.0`,
`6.11.0`,
`6.14.0` and `6.17.0` releases.
`apt-get install linux-headers-6.18.64` therefore exits 100
before any other package in the recipe's list is installed.

The build step assumes Ubuntu's headers exist and that the running kernel exposes its own base BTF file.
Its own comment states the assumption
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:589-596`):

```ts
    // Ubuntu's headers ship no `vmlinux`, and 6.8's scripts/Makefile.modfinal
    // runs `pahole -J --btf_base vmlinux $@` for an out-of-tree module whenever
    // CONFIG_DEBUG_INFO_BTF_MODULES is set (Ubuntu's is): the only missing piece
    // is that file, so the kernel's own BTF is copied into the build directory
    // and the module is built with `.BTF`, which the kernel then exposes at
    // /sys/kernel/btf/zfs for the layout test.
    `mkdir --parents /lib/modules/$(uname --kernel-release)/build`,
    `if test ! -f /lib/modules/$(uname --kernel-release)/build/vmlinux; then cp ${KERNEL_BTF} /lib/modules/$(uname --kernel-release)/build/vmlinux; fi`,
```

Beam's running config in `/proc/config.gz` has no `CONFIG_DEBUG_INFO_BTF`
and in fact sets `CONFIG_DEBUG_INFO_NONE=y`:

```text
# doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md
# zcat /proc/config.gz | grep -E 'BTF|DEBUG_INFO' in the disposable guest
CONFIG_DEBUG_INFO_NONE=y
# CONFIG_DEBUG_INFO_DWARF_TOOLCHAIN_DEFAULT is not set
# CONFIG_DEBUG_INFO_DWARF4 is not set
# CONFIG_DEBUG_INFO_DWARF5 is not set
```

The kernel therefore creates no `/sys/kernel/btf` directory and no `/sys/kernel/btf/vmlinux`.
Loading an OpenZFS module built without BTF exposes no `/sys/kernel/btf/zfs` either.
The recipe's build step checks for that file after loading the module
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:603`):

```ts
    `test -f ${MODULE_BTF}`,
```

The wrapper's start-time compatibility gate reads both files,
`base_btf` at `/sys/kernel/btf/vmlinux` and `module_btf` at `/sys/kernel/btf/zfs`,
from `GatePaths::live()` in
`package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_paths_and_module_identity_a_compatibility_check_reads/gate_paths.rs`
(lines 31 to 35 and 57 to 68):

```rust
/// The kernel's own type information,
/// which a module's file extends.
pub const BASE_BTF_PATH: &str = "/sys/kernel/btf/vmlinux";
/// The loaded module's type information.
pub const MODULE_BTF_PATH: &str = "/sys/kernel/btf/zfs";
```

The binding's README says a missing or unreadable file disables every raw request,
reads included,
with no force flag or environment override
(`package/zfs/request-to-openzfs-kernel-device/README.md:181-204`).
So even a module loaded by hand cannot serve the live suites on this kernel
until both BTF paths exist and parse.

The image also mounts the module directory read-only.
`/lib/modules/6.18.64` is `/usr/lib/modules/6.18.64` on Ubuntu,
and `/proc/self/mountinfo` showed:

```text
# doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md
# /proc/self/mountinfo in the disposable guest, one line
59 29 0:38 / /usr/lib/modules/6.18.64 ro,nosuid,nodev,relatime shared:29 - tmpfs tmpfs ro,mode=755
```

`touch /lib/modules/6.18.64/zy-write-test` answered `Read-only file system`.
A header tree built on the host or under `/usr/src` therefore cannot be put under `/lib/modules/6.18.64/build`
until a writable mount covers that directory.
The recipe's package list
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts:205-231`) also has neither `bc`,
needed by the kernel's header preparation,
nor `kmod`,
which supplies `depmod`,
`insmod`,
`modinfo` and `modprobe`.
On the fresh image `make modules_prepare` stopped at `/bin/sh: 1: bc: not found`,
and `depmod`,
`insmod` and `modprobe` were not found until `kmod` was installed.

Even with headers built,
OpenZFS 2.4.4's configure script expects a `Module.symvers` in the kernel tree
and searches a fixed source path for the symbol `lookup_bdev`.
Kernel 6.18.64 defines it in [`block/bdev.c:1191`](https://github.com/gregkh/linux/blob/v6.18.64/block/bdev.c#L1191)
and exports it at [`block/bdev.c:1230`](https://github.com/gregkh/linux/blob/v6.18.64/block/bdev.c#L1230):

```c
int lookup_bdev(const char *pathname, dev_t *dev)
```

OpenZFS 2.4.4's configure asks for the export from `fs/block_dev.c`
([`config/kernel-blkdev.m4:422-437`](https://github.com/openzfs/zfs/blob/zfs-2.4.4/config/kernel-blkdev.m4#L422-L437)):

```m4
	ZFS_LINUX_TEST_RESULT_SYMBOL([lookup_bdev_devt],
	    [lookup_bdev], [fs/block_dev.c], [
```

and its export check greps the source file under `$LINUX/$file`
([`config/kernel.m4:1087-1110`](https://github.com/openzfs/zfs/blob/zfs-2.4.4/config/kernel.m4#L1087-L1110)):

```m4
			grep -q -E "EXPORT_SYMBOL.*($1)" \
				"$LINUX/$file" 2>/dev/null
```

With no `Module.symvers`,
configure stopped with
`configure: error: Please make sure the kernel devel package for your distribution is installed`.
With an empty `Module.symvers`,
configure stopped with `None of the expected "lookup_bdev()" interfaces were detected`.
The verified workaround in Verified workarounds adds an empty `Module.symvers`
and a symlink from `fs/block_dev.c` to `../block/bdev.c`.

## Verification

Measured on 2026-12-18 on one disposable Beam spot machine of 4 vCPUs and 8 GiB,
created with the round's `zy` prefix and destroyed through `mvm` before this page was written;
the listing after the destroy answered `no VM begins this round's prefix`.
The guest reported Ubuntu 24.04.5 LTS and kernel `6.18.64` from `uname -r`.
Its `pahole` was v1.25 after the recipe's packages were installed.
The kernel.org source was `linux-6.18.64.tar.xz`,
whose line in `sha256sums.asc` is `020d45510c539972e6f14c5c71566878d3b7ef56fb082b3e09134f2ebaade562`;
`sha256sum --check --strict` printed `linux-6.18.64.tar.xz: OK`.
The OpenZFS source was `zfs-2.4.4.tar.gz`,
checked against the recipe's pinned `2a3c70d55a37cc71618a95a60e81ad66530201eb118d37741dc92efcf848c8b1`
and printed `OK`.

The runnable harness for the failure is the recipe's own step,
followed by reading files inside the same guest:

```sh
mise run //package/zfs/request-to-openzfs-kernel-device:e2e -- \
  prepare --backend beam --name <guest> --log-dir <dir>
mvm --backend beam exec <guest> -- 'tail --lines=30 /root/zfs-prepare.log'
```

### Failing patterns

- The recipe's `prepare` step exits with `Error: mvm exec exited 100; see guest-prepare.log`,
  and `/root/zfs-prepare.log` carries the three `Unable to locate package linux-headers-6.18.64` lines.
- `apt-cache policy linux-headers-6.18.64` printed nothing,
  and `apt-cache search "linux-headers-6.18"` printed nothing,
  after `apt-get update` succeeded.
- `test -f /sys/kernel/btf/vmlinux` and `ls /sys/kernel/btf` both fail;
  `/sys/kernel/btf` does not exist.
- `touch /lib/modules/6.18.64/zy-write-test` answers `cannot touch ...: Read-only file system`.
- `make --jobs=4 modules_prepare` in the extracted kernel tree stops at `include/generated/timeconst.h` with
  `/bin/sh: 1: bc: not found`.
- `depmod`,
  `insmod` and `modprobe` are absent after installing the recipe's `PACKAGES` list;
  `dpkg -l kmod` showed `un`.
- OpenZFS configure without `Module.symvers` stops with
  `Please make sure the kernel devel package for your distribution is installed`.
- OpenZFS configure with an empty `Module.symvers` and no `fs/block_dev.c`
  stops with `None of the expected "lookup_bdev()" interfaces were detected`.
- `pahole -J --btf_base <base> zfs.ko` failed to add a `.BTF` section with `llvm-objcopy: not found` and
  `btf_encoder__write_elf: failed to add .BTF section to 'zfs.ko'`.
- The recipe's own `guest-prepare.log` is empty on this failure because
  the install script redirects `apt-get` output to `/root/zfs-prepare.log`.

### Working patterns

- Copying `/proc/config.gz` to `/usr/src/linux-6.18.64/.config`,
  running `make olddefconfig`,
  installing `bc`,
  and running `make --jobs=4 modules_prepare` succeeds.
  `include/generated/autoconf.h` and `include/config/auto.conf` exist;
  `Module.symvers` does not.
- Backing up `/usr/lib/modules/6.18.64`,
  mounting `tmpfs` over it,
  copying the metadata back,
  and linking `build` to `/usr/src/linux-6.18.64` makes `/lib/modules/6.18.64` writable.
- Creating an empty `Module.symvers` and a symlink `/usr/src/linux-6.18.64/fs/block_dev.c -> ../block/bdev.c`
  lets OpenZFS configure complete:
  `configure-status:0`.
- `KBUILD_MODPOST_WARN=1 make --jobs=4` builds OpenZFS 2.4.4 userspace and both modules on the 4-vCPU guest.
  Module paths are `module/spl.ko` and `module/zfs.ko`.
  modpost prints unresolved-symbol warnings and suppresses the remainder;
  the build exits 0.
  `make --jobs=4 install`,
  installing `kmod`,
  `depmod --all`,
  `insmod module/spl.ko` and `insmod module/zfs.ko` leave `/sys/module/zfs/version` reporting `2.4.4-1`.
- Reconfiguring the kernel source with `CONFIG_DEBUG_INFO=y` and
  `CONFIG_DEBUG_INFO_DWARF4=y` (leaving `CONFIG_DEBUG_INFO_BTF` unset),
  rebuilding `zfs.ko` (107 MiB with DWARF),
  and encoding a detached BTF file with `pahole --btf_base empty.btf --btf_encode_detached=zfs.btf zfs.ko`
  produces a module BTF file of 805,473 bytes with a 24-byte header.
  The empty base is 33 bytes:
  the 32-byte header,
  an empty type section,
  and one NUL string.
  Mounting `tmpfs` over `/sys/kernel`,
  creating `/sys/kernel/btf`,
  and copying those two files there as `vmlinux` and `zfs` leaves `/sys/module/zfs/version`,
  `srcversion` and its build ID note readable.
- The crate's own `check_module_layout` on those two files answers:

  ```text
  # doc/troubleshooting/real-zfs-guest-recipe-cannot-prepare-on-beams-kernel-without-headers-or-btf.md
  # host probe linking package/zfs/request-to-openzfs-kernel-device
  compatible base_bytes=33 module_bytes=805473 base_header_bytes=32 module_header_bytes=24
  ```

## Verified workarounds

A person can prepare one guest by hand with these steps,
run as root in the disposable guest.
They are not in the recipe today.

1. Install the recipe's packages plus `bc` and `kmod`,
   download `https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-6.18.64.tar.xz`
   and its `sha256sums.asc`,
   check the tarball against the matching digest line,
   and extract it to `/usr/src/linux-6.18.64`.
   Copy `/proc/config.gz` to `.config`,
   run `make olddefconfig`,
   then `make --jobs=4 modules_prepare`.
   Tradeoff:
   needs the kernel.org tarball and digest line for the running release,
   network access,
   about 1.7 GiB of disk after extraction,
   and several minutes of build on the guest;
   a distribution-patched local suffix would not exist on kernel.org.
2. Back up `/usr/lib/modules/6.18.64`,
   mount a writable `tmpfs` over it,
   copy the metadata back,
   and link `build` to `/usr/src/linux-6.18.64`.
   Create an empty `Module.symvers` there,
   link `fs/block_dev.c` to `../block/bdev.c`,
   then run OpenZFS configure with `--with-linux` naming that `build` link,
   build with `KBUILD_MODPOST_WARN=1`,
   install,
   run `depmod --all`,
   and insert `spl.ko` then `zfs.ko` with `insmod`.
   Tradeoff:
   `KBUILD_MODPOST_WARN=1` suppresses modpost's unresolved-symbol errors
   because the kernel symbol table was not built;
   the kernel resolves exported symbols at `insmod`;
   the `fs/block_dev.c` link stands for OpenZFS's configure check and
   another moved source path would need the same shim.
3. For the start-time compatibility gate,
   rebuild the kernel tree and `zfs.ko` with DWARF debug info,
   encode `zfs.btf` with `pahole --btf_base <empty.btf> --btf_encode_detached`,
   mount `tmpfs` over `/sys/kernel`,
   and put the empty 33-byte base BTF and `zfs.btf` at `/sys/kernel/btf/vmlinux` and `/sys/kernel/btf/zfs`.
   Tradeoff:
   the base file is a synthetic empty BTF rather than the running kernel's own vmlinux BTF,
   so the gate compares the module's declaration against the crate's expectation through the module's BTF,
   not against the kernel's complete type set;
   mounting `tmpfs` over `/sys/kernel` hides other `/sys/kernel` entries
   for as long as it is mounted,
   while `/sys/module` and the module identity files remain readable.

## What does not work

- Asking Ubuntu for `linux-headers-6.18.64` or searching for a `6.18` headers package:
  the archive for this image has no such package.
- Letting the recipe continue to its build step on this image:
  it copies `/sys/kernel/btf/vmlinux`,
  which is absent because `/sys/kernel/btf` does not exist,
  and then checks `/sys/kernel/btf/zfs`,
  which a kernel without BTF support does not create.
- Writing into `/lib/modules/6.18.64` before covering it with a writable mount:
  the existing `tmpfs` mount is read-only.
- Building the kernel headers without `bc`,
  or loading the module without `kmod`:
  the first stops in `make modules_prepare`,
  and the second lacks `depmod` and `insmod`.
- Configuring OpenZFS with no `Module.symvers`:
  configure refuses before it reaches the compiler.
- Configuring OpenZFS with an empty `Module.symvers` but without the `fs/block_dev.c` source path:
  configure finds no `lookup_bdev()` interface.
- `pahole -J` adding `.BTF` directly into `zfs.ko` on this image:
  pahole invokes `llvm-objcopy`,
  which is not installed;
  the detached-file option avoids that dependency.

## Upstream filing decision

Nothing to file.
The failing code is this repository's recipe,
and the missing Ubuntu package and missing BTF belong to the provider's custom kernel image.
`.out-of-scope/` was checked and holds no entry for Beam,
Linux kernel headers or OpenZFS.
No new-issue draft or comment draft is kept.

The six constraints:

1. Is it really upstream's fault?
   No.
   The recipe asks Ubuntu's archive for headers of a kernel Beam built,
   and assumes a BTF file that the running kernel's config does not build.
   The kernel,
   apt and OpenZFS behave as their inputs say.
2. Can upstream fix it?
   No upstream project was asked to supply a headers package for this image's kernel;
   the recipe has to prepare the guest from kernel.org source or use an image that carries headers and BTF.
3. Are they supporting this use case?
   Not applicable.
   No upstream issue or feature request would naturally own the provider's image choice.
4. Would the repo welcome our contribution?
   No target repository was chosen,
   so no contribution policy applies.
   `.out-of-scope/` holds files for unrelated tools only.
5. Will they likely fix it?
   Not applicable while nothing is filed.
6. Have we prototyped a minimal fix compatible with their architecture?
   No upstream fix is proposed.
   The manual workaround in Verified workarounds was verified on one disposable guest.

## The recipe's preparation and its run of 2026-12-19

Status:
unapproved and non-final;
the round that wrote it declares no owner acceptance.
What is done:
the recipe's `prepare` now follows the verified workaround in
`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`,
through `prepare-the-ubuntu-guest-install.ts`,
`prepare-the-ubuntu-guest-build.ts` and
`expose-the-zfs-device-to-the-delegated-account.ts`,
and shares the kernel.org download and preparation lines with the btrfs rented-machine preparation
(`package/git-policy/cli/bin/linux-kernel-source-modules-for-a-running-release.ts`).
The preparation installs `bc`, `kmod` and `xz-utils`,
installs Ubuntu's headers package only where the guest's archive carries it,
builds the running release's source from kernel.org when it carries none or the kernel exposes no BTF,
checks the tarball against the release's digest line,
makes a read-only module directory writable with a tmpfs,
creates the empty `Module.symvers` and the `fs/block_dev.c` link,
builds with `KBUILD_MODPOST_WARN=1`,
loads the modules,
sets `/dev/zfs` to mode `0666`,
and writes the empty 33-byte base and detached module BTF files under `/sys/kernel/btf`.
What is checked:
on one Beam spot machine of the round's `zq-` prefix,
destroyed through `mvm` before this section was written and with none of the prefix in the listing afterwards,
the guest answered kernel `6.18.64` and Ubuntu `24.04.5`.
The recipe's `prepare` ended 0,
its `versions.log` recorded `2.4.4-1`,
`/sys/module/zfs/version` read `2.4.4-1`,
and its `guest-build.log` showed the kernel.org source path and the synthetic BTF files.
The recipe's `run` ended 0:
the root suite ran 255 tests with 255 passed and 9 skipped,
and the account suite ran 9 tests with 9 passed and 255 skipped.
The root suite's log carried
`MEASUREMENT gate expected=compatible release=2.4.4-1 module_btf=805473 verdict=compatible base=33 module=805473`,
`MEASUREMENT gate-header declared=24 reported=24 oldest=24 layout=32`,
`layout zfs_cmd bytes=13744 ... source=/sys/kernel/btf/zfs`
and `MEASUREMENT guest kernel=6.18.64 module=2.4.4-1`.
The first run on that machine showed the delegated suite failing with
`Permission denied` on `/dev/zfs`,
because Beam's image runs no udev daemon while the module loads and the device kept mode `0600`;
the recipe now sets the mode `0666` the OpenZFS udev rule sets.
The guest was destroyed through the recipe's `destroy` step,
and `mvm --backend beam list` named no machine of the round's prefix.
What is open:
no other Beam image was measured,
a guest arm that needs a reboot still needs a backend that power-cycles its guest,
and issue 7038 stays open until this branch lands.

Readiness check for a filing,
none of whose items leads to a draft:

1. Reproduce on the latest release and maintained lines:
   the current Beam image was measured on 2026-12-18;
   no other Beam image line was tested.
2. Prior art in the code the bug touches:
   not searched,
   because no upstream target was chosen.
3. Fit the target's intake:
   not checked,
   because no upstream target was chosen.
4. What automation does to a new filing:
   not run,
   because nothing is filed.
5. Re-run duplicate and work-in-progress searches on the day:
   not run,
   because nothing is filed.
6. Run the draft's reproduction exactly as written:
   the recipe's own `prepare` command was run and failed as quoted in Symptom and Verification.
7. Make the reproduction runnable by others:
   not made public;
   no filing is recommended,
   and the run's logs are kept with its scratch record.
8. Verdict:
   nothing to file upstream,
   because the defect is in this repository's recipe and in the provider image's kernel,
   both recorded here.
