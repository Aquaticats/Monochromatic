# ZFS startup and worktree checks on `7.3.8-1-cachyos`

Codex's unapproved record of 2026-12-11T16:10:58-05:00.
The [earlier kernel run](../../../../doc/planning/cli-git-zfs-step-23-host-kernel-qualification-run.md)
covers `7.3.5-1-cachyos`.
The [integration record](wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md)
names the source changes and the separate whole-package check.
The workstation has not been migrated.
Only the owner declares a release qualified.

## What ran on the same kernel build

Codex read the workstation's kernel release and `/sys/module/zfs/version`.
The user-space package and the running kernel module have different releases.
An unprivileged `zfs version` could not read the workstation's module through the device.
The module's own version file and `modinfo` agreed.
In the disposable guest,
before creating any pool,
the same commands as root gave these answers.

```text
# Guest log before the file-backed pool was created
pool count 0
dataset count 0
7.3.8-1-cachyos
zfs-2.4.4-1
zfs-kmod-2.4.5-1
```

The SHA-256 lists for these paths compared equal with `cmp`.
A fresh `sha256sum --check` on the workstation verified every entry again.

```text
# Host and guest Linux type information and ZFS user-space programs
a635e13ebaf3f5bcd20c5e3a84912faf6012b631ac4c2e5d375448264c62b4eb  /sys/kernel/btf/zfs
6ce8202b410b544c1477d1c354475a8810339649ffef0ec60e09e24f693b5799  /sys/kernel/btf/vmlinux
77bc199234925eea1857ff358c6db5470803107a37af2cc896afc77fb345eac9  /usr/bin/zfs
d02413969ab304b1bd138f4334ba08f7f595fcf3497c48383582ec5d99693942  /usr/bin/zpool
```

### How Codex built the guest

An OVHcloud machine provisioned through `mvm` ran QEMU with KVM and the guest's own kernel.
The guest had no network adapter and booted an Arch Linux root through virtiofs.
The workstation supplied signed distribution archives and public verification keys.
No workstation filesystem or pool was attached to the guest.
Codex verified signatures on the Arch bootstrap and the cached kernel,
headers,
ZFS module and utilities packages.
The CachyOS package versions were `7.3.8-1` for the kernel set and `2.4.4-3` for `zfs-utils`.
The outer machine provided the compiler.
The nested system used generic Arch userspace for the other tools.
The workstation's complete userspace,
hardware and pool performance were outside this test.

Preparing the Rust toolchain restarted the outer machine's QEMU service.
Codex discarded the first boot's temporary pool state,
checked the kernel and pool inventory again and created the fixtures afresh.
The loaded module reported `2.4.5-1` on that boot.
The guest's compatibility check accepted the module's request layout.

## Startup and key recovery

The startup exercise used the wrapper from the standard sweep run at `6edc4da9ce`.
In a private encrypted checkout with a sibling clone container,
Codex registered the checkout and wrote the five boot files.
A missing checkout blocked the initial probe.
With a mounted checkout and no probe snapshot the attach step recorded
`not-exercised errno ENOENT reason missing-source`.
Creating the dedicated empty `nosnap/git-worktree-probe@ready` under an encrypted parent
made all nine arms pass.
The systemd manager loaded the generated units and drop-ins.
It ran the propagation and reconciliation services successfully.
The manager saw the mount from the mount table even though offline verification of the pair
reported the missing mount unit.
The [setup runbook](../../../../doc/runbook/zfs-checkout-migration-and-boot-setup.md)
now installs the executable before registration and checks this prerequisite before enabling the route.

With the checkout unmounted and its key unloaded,
the configured gate refused the checkout mount and `doctor` could identify the missing key
from a second repository on a mounted ZFS dataset.
The [encrypted sweep record](zfs-sweep-item-5-encrypted-clone-lineage-2026-12-11.md)
states which configuration and repository the diagnostic requires.
After key load and remount the live gate published both readiness entries,
the sweep finished and the key and checkout mount checks passed.
The unconfigured case remained blocked.
The setup used an empty clone container.
No live checkout was switched or rebooted.

## The merged binary

Codex built a release-profile Nextest archive of `native_binary` with `test-only-switches`
from the integrated source at `a0a6e7ba99`.
The package snapshot was prepared by the rented runner.
The archive carried both the test program and the wrapper.
The extracted wrapper and the outer build had the same SHA-256.

```text
# Release-profile build in the rented test workspace
1af06f09c550b994c57b80c8a1a771610ef59385ff80354219ccde8af3162db2  merged-release.tar.zst
c112073209081d331845624f3acb3f3ed9470ea6b55439682262dc6c4f3f8672  target/release/monochromatic-git-policy-cli
```

The kernel checks use the real device and a file-backed pool.
The arm's hostname guard,
its output markers and its Nextest summary must all agree before a pass is counted.
This is a test build.
It was never installed on the workstation.
