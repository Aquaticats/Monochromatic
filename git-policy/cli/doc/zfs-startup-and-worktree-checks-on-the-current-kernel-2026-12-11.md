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
The probe needed an empty `nosnap/git-worktree-probe@ready` under an encrypted parent.
With that snapshot all nine cases passed.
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
With the key unloaded the unconfigured run stopped at layout discovery.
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

## Live checks recorded at 2026-12-11T17:39:40-05:00

Codex used a new file-backed pool for each fixture.
The archive at `a0a6e7ba99` covered the sweep,
the holder scan,
unmount,
add and forced removal.
The other runs used the rebuilt test programs named here.
A test which prints `UNRUN` is not a measurement.

### The sweep, readers and unmount

- Both sweep cases passed.
  With the encryption key unloaded the sweep reported `step=checkout-propagation`.
  It stopped at 4097 children against the bound of 4096.
  Replacement and swap of a stale slot were refused.
- The holder scan passed with 15 `SCAN` lines.
  An unreadable link left `clear=false`.
  All 20 scans during process churn retained the holder.
  A pinned detached mount disappeared from the listing while the destroy request still failed.
- All four unmount cases passed.
  The busy mount was reattached and then unmounted.
  The test reopened a handle and finished after interruption at staging,
  between unmounts and after a bind over the slot.

### Adds and grants

The dirty checkout was restored to the requested commit.
The ordinary add verified the clone and refused the second add.
The full-pool case and the cases interrupted at each phase passed.
So did the tests withholding individual permissions.
The add runs across the two selections reported ten passes,
including three cases which printed `UNRUN`.
The account arm ran separately and passed.
This selection omitted both halves of the restart tests.
[The separate run](#restart-and-abrupt-reset-on-2026-12-11t190252-0500) covers the guest reboot and reset.
The binding's `e2e/guest-backend.ts` excludes these steps from its OVHcloud driver.

The first account run expected the same failure on every kernel when the caller asked to deny group changes.
On Ubuntu `unshare` reported `cannot open /proc/self/setgroups: Permission denied`.
In the CachyOS kernel guest the read returned `deny`.
The control at `874576161c` measures that operation independently of the wrapper,
then requires the add to match the measured outcome.
The account run passed on both.
The green result still requires a real clone and a read of the inherited mountpoint.

### Removal, retry and cancellation

The four forced-removal cases passed.
They included the clone with a second dependent on its origin and a staged unmount finished by the handler.
The last receipt read `done` and the staging mount was gone.
The guest cases for destruction,
completion,
finishing a pending plan and cancellation passed.
Cancelling twice reported the previous cancellation without issuing another request.

The two bookmark cases reached the refusal for a forced invocation without a caller.
At `7860a4e2e0` the tests provide the caller through the same interface as a real forced removal.
Its test implementation ends no process.
Both cases passed on rerun.
A resume with zero or one force kept the plan and sent no request.
With two forces it rewrote the plan,
reported the lost bookmark and sent one request.

The [snapshot investigation](../../../../doc/troubleshooting/openzfs-2-4-5-destroys-a-prefix-of-a-refused-snapshot-batch.md)
records the observed deletion of a prefix on this kernel.
The same 28 tests passed on this module and Ubuntu's test module `2.4.4-1`.
Each saw the refusal on the held snapshot.
The wrapper recorded `unknown` for the unreported names and checked the saved state after reopening it.
The split test sent six names in three requests.

### Doctor's reach and cleanup

The original guest cleanup destroyed a second disposable pool during this run.
The old checks also looked under the crate's own target folder,
read a hostname program missing from the guest and ran without a process root for the namespace scan.
The new fixtures use Cargo's built program,
the kernel's hostname and the scan root that the installed command uses.
Cleanup checks the guest,
pool name and complete file device listing before unmounting anything.
It refused the wrong guest and the wrong backing file.

A rerun still met a stale staging bind,
then a slot record in a shared store despite a fresh home.
The driver at `f87cf1a276` supplies a private mount namespace,
a fresh home and a separate store.
Codex ran the driver's setup again with a second pool mounted.
The three binary tests and both library tests passed.
All 25 required messages in `e2e/doctor-zfs-route-guest.ts` appeared.
The other pool's identifier,
dataset identifier,
mounted path and file digest matched the values recorded before the run.
The store outside the namespace kept its earlier entry.

### Binding versions and cleanup

The old pinned check failed 20 cases on the newer kernel module.
The binding now checks the selected module and its matching source before touching a pool.
On this guest the explicit release was `2.4.5-1` and the source was `/root/zfs-2.4.5`.
Both negative controls failed as required,
one with the wrong source and one with the implicit `2.4.4-1` module expectation.

With matching inputs the root run passed 253 tests and the account run passed the other nine.
The selections included 23 live root cases and nine live account cases.
They emitted 17 and four measurements respectively.
The standard Ubuntu run with kernel `6.8.0-136-generic` and module `2.4.4-1` gave the same counts.
Neither run admitted a live check which returned early.

Codex verified both remaining pool file names before destroying either.
The second pool still passed the identity and mount checks after the doctor pool was destroyed.
The nested guest reported zero pools and zero datasets at 2026-12-11T22:36:20+00:00.
Both transient services stopped.
The outer machine was deleted and a fresh provider listing for its prefix was empty.
This evidence covers disposable fixtures.
The workstation's checkout,
keys and boot configuration stayed in place.

## Rechecking the guest driver on 2026-12-11T18:04:36-05:00

Codex ran the [prepared guest commands](../../../zfs/request-to-openzfs-kernel-device/e2e/README.md)
on Ubuntu with kernel `6.8.0-136-generic` and OpenZFS `2.4.4-1`.
The checkout and snapshot drivers now use the wrapper's manifest-based build in the guest.
The release build and the run both used `test-only-switches`.

- The checkout run printed ten pass rows and three `UNRUN` lines.
  Seven exercised the device.
  The account command ran the delegated case on its own and passed.
  The reboot and power-cut cases remain untested in this run.
- The standard `zfs-batch-arm` run started at `e5d36e1735`.
  All three selected tests passed.
  Six names went through three requests.
  The hold on `s2` left `s1` through `s4` present on this kernel.
  The report said `unreported=unknown`.
  The driver accepted the real output and refused a copy without the held-snapshot measurement.
  Removing that check in the test let the incomplete copy pass.
  The checkout and account logs passed the same controls with a required pass row removed.

The batch build had already started when the guest cleanup changed.
Codex checked the merged setup and teardown separately at `4379086317`.
They created and removed the expected snapshot fixture and kept the account pool.
After checking the account pool's sole image and the absence of both wrapper fixtures,
Codex removed that pool.
The guest reported zero pools and zero datasets at 2026-12-11T23:03:36+00:00.
A fresh provider listing for this guest's prefix was empty after deletion.

## Restart and abrupt reset on 2026-12-11T19:02:52-05:00

Codex exercised the split add tests at `d8bfe67e3b` in an isolated QEMU guest on a rented machine.
The test guest had its own kernel,
no network,
a disposable `virtiofs` root and one encrypted file-backed pool.
The outer machine's boot identifier stayed the same.
No workstation or cloud instance power action was involved.
The [backend restriction](../../../zfs/request-to-openzfs-kernel-device/e2e/guest-backend.ts) still applies.

### Selecting the module

The unmodified boot test ignored `MONOCHROMATIC_ZFS_FIXTURE_MODULE_RELEASE=2.4.5-1`.
It tried the Ubuntu driver's `extra/spl.ko`.
On `7.3.8-1-cachyos` the module was already loaded from `extramodules/zfs.ko.zst`.
`insmod` reported `No such file or directory` and nextest reported one failure.

The [boot and reset tests](../src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs)
now verify the selected module and its kernel type information before importing the pool.
With no explicit release the Ubuntu loader still owns that step.
For the preloaded guest,
`modinfo --field=version zfs` and `/sys/module/zfs/version` both answered `2.4.5-1`.
The user tools answered `2.4.4-1`.

- A different release,
  an empty value and a non-text value each failed before Git initialized the checkout.
- Hiding `/sys/kernel/btf/zfs` in a private mount namespace made the read-back test refuse.
- Rebuilding a disposable copy without the explicit checks let the wrong release,
  the empty value and the hidden type information pass the same read.
  With the committed test restored,
  each failed and the unmodified guest passed.
  The wrapper executable's SHA-256 was identical in all the builds.

### What survived

Codex selected each test by name in a release nextest archive with `test-only-switches`.
The phase variable was `CLI_GIT_ZFS_ADD_PHASE`,
first `before` and then `after` in a new boot.
The new kernel reported no imported pools before each second half.
Each positive read required the named test to pass and a measurement with `bytes-match=yes`.

- `the_boot_arm_reads_a_record_written_before_the_guest_rebooted` saved a 1454-byte binding.
  After `systemctl reboot` the bytes matched,
  and they matched again after an explicit pool export and import.
  The guest console also logged `Unable to finalize remaining file systems, ignoring.` during shutdown.
  The test establishes recovery across an orderly reboot request.
  It does not prove that shutdown exported every filesystem cleanly.
- For `CLI_GIT_ZFS_ADD_PLANT=1`,
  moving the unmounted `boot-plant` folder aside and making an empty replacement
  changed its inode from 388 to 10 and its birth time.
  The test failed with `slotIdentity= no longer names the slot folder`.
- `a_flushed_write_is_read_back_after_the_guest_loses_power` began without a saved record or boot identifier.
  The before half with `CLI_GIT_ZFS_ADD_CUT_POWER=1` recorded `phase=Filled` and 1466 bytes.
  The guest console reported `sysrq: Resetting`.
  The boot identifier changed again.
  The after half without the cut variable read identical bytes.
  This loses the guest kernel's cache.
  The host storage and its cache stayed powered,
  so physical media power loss remains untested.

All three saved records matched the live checkout,
clone and origin snapshot identifiers.
`zpool status -x` reported `all pools are healthy`.
A separate comparison of the records' `poolGuid` with the storage pool's own GUID failed.
The field contained the root dataset's GUID.
The restart checks only established that the bytes and the identities they checked survived.

## Pool identity and real removal on 2026-12-11T19:35:13-05:00

Codex repeated the restart checks on a fresh encrypted pool with the wrapper at `90cd4eb6c4`.
The [pool identity report](zfs-pool-and-root-dataset-identities.md) records the original mismatch,
the kernel read,
the independent OpenZFS check and the refusals on both mounted and unmounted clones.
No record or pool on the workstation was changed.

### Repeat recovery with the corrected ID

- The add and duplicate-add test passed.
  `doctor` and the saved bindings agreed with `zpool get guid`.
- The guest boot identifier changed after `systemctl reboot`.
  The new kernel had no imported pool.
  The boot case recovered the 1456-byte binding.
  It recovered the same bytes after an explicit export and import.
  The console again printed `systemd-shutdown[1]: Unable to finalize remaining file systems, ignoring.`
  This is evidence of recovery across that request with the warning.
- An empty replacement for the unmounted `boot-plant` directory at the same name changed inode 168 to 5.
  The negative control failed on the slot identity as intended.
- The isolated guest console reported `sysrq: Resetting`.
  The boot identifier changed again.
  The power case recovered its 1466-byte binding and the saved GUIDs matched the live objects.
  The underlying storage stayed powered.

### Real commands and teardown

The wrapper's live guest tests produced 21 distinct passes across the lock,
slot and removal cases.
They covered an unmounted clone and removal through a shell alias.
They also checked single force,
changed lineage,
a stale bookmark,
a held snapshot and protections for a caller and a bystander.
The handler completed the ordinary removal and the wrapper retired its records.
One of the force cases failed a startup assumption.
The [holder report](when-the-guest-reports-a-holder-before-it-enters-the-clone.md)
records the failure on `90cd4eb6c4` and the successful targeted rerun at `5a1e117b36`.

Both exported pool images kept their recorded SHA-256 across the separate slot and removal fixtures.
The inner machine reported zero imported pools,
datasets,
ZFS mounts and active test processes.
Both the virtual machine and its file server reported `ActiveState=inactive` and `MainPID=0`.
The outer boot identifier stayed unchanged.
The provider listed no machine with this run's prefix after deletion.
These are verification results for owner review.
They do not qualify physical power failure or authorize a checkout move.

## Checkout migration and rollback on 2026-12-11T20:23:48-05:00

Codex ran this rehearsal on a separate disposable Ubuntu `24.04.4` guest with Linux `6.8.0-136-generic`
and OpenZFS `2.4.4-1`.
The boot fixture had an encrypted checkout.
The migration fixture had its own pool,
a Git checkout with a linked worktree and a nested dataset.
This used the release profile of the wrapper with the [ZED link correction][link-check].
The installed program matched the build byte for byte.

### Setup on an occupied guest

The control at `0104ac626f` failed for both creation paths.
They could remove a previous test pool and its data.
At `5ea080a621` setup checks the pool inventory and reserves unused paths.
The focused unit selection passed both cases.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:test:unit -- e2e/the-guest-setup-keeps-an-existing-boot-or-migration-pool.unit.test.ts
```

Codex exercised eight isolated shell cases including a failed inventory,
a dangling link and punctuation in a filename.
On the running guest,
both `layout` and `migration` rejected a second creation and named the existing pool.
The inventory of pool and snapshot IDs,
Git files and worktrees,
configuration and key checksum matched byte for byte.
After both pools were exported,
the commands still refused the retained fixture directory and migration image.
The original images and key kept their SHA-256 digests through the fresh run.

### What the new checkout reported

The [runbook][rehearsal] produced a migrated checkout.
The new mounted report printed 32 distinct ZFS checks.
Of these,
25 passed.
The pool ID matched `zpool get -H -o value guid zfsstep19mig`.
The root dataset and the checkout dataset had different IDs.
The checkout record named the checkout's own dataset and its GUID.
The installed handler and the loaded service plan passed.

- The fixture lacked a `.parent` record,
  nine required grants and the directory `/run/git-worktree-clone-mount-results`.
  ZED was installed without an enablement link.
  These accounted for four findings.
- With the checkout mounted,
  the immutable flag on the covered directory was hidden.
  The fifth finding became a pass in the unmounted reading.
  That reading had 23 passes,
  five findings and four unknowns across the same 32 distinct checks.
  The checkout was mounted again before rollback.
- The mounted report returned `unknown` for backup coverage and Sanoid.
  Neither backup policy nor event delivery follows from a successful copy or a valid ZED link.

### What rollback proved

The [first rollback][stale-plan] restored Git but left the migration checkout in systemd's loaded plan.
At `c5934be6cf` the new check failed on that dependency.
The corrected driver saved the boot configuration,
checkout record and both shared service files before switching.
It verified the original checkout,
the temporary checkout and the return to the original checkout.

After the switch back,
the linked worktree listing and status including ignored files matched the source.
`git fsck --connectivity-only --no-progress` passed.
The home snapshot was still present and `zpool status -x` reported both pools healthy.
The saved digests matched after a further `systemctl daemon-reload`.
The boot service required its own checkout,
the propagation service bound to that checkout's mount and the migration drop-in was absent.

Codex destroyed the guest.
At 2026-12-11T20:24:50-05:00,
`mvm --backend ovh list` returned `no VMs found`.
This remains an unapproved guest check.
The workstation was neither migrated nor rebooted.

[link-check]: doctor-and-the-installed-zed-event-link.md
[rehearsal]: ../../../../doc/runbook/zfs-checkout-migration-and-boot-setup.md
[stale-plan]: when-systemd-keeps-the-migration-path-after-rollback.md

## Real kernel checks on 2026-12-12T03:36:04+00:00

Codex used a disposable Ubuntu 24.04 guest running OpenZFS `2.4.4-1`.
The [integration record](wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md)
covers the released report and the flags selected by the test builds.
This record is unapproved.

- The step 21 guest arm emitted all 20 required markers.
  Both checkouts had the expected dependency inside the project.
- The doctor arm emitted all 32 required markers.
  The release and the test fixture now read the pool GUID from the pool.
  The fixture installs the ZED event link to the executable.
  An older guest can have a regular file there.
  Inspect that path before reusing such a guest.
  The fixture refuses an occupied path instead of overwriting it.
- The Sanoid arm emitted all 13 required markers with the installed control and the measured version.
  The arm leaves the file-backed pool in its disposable guest.
  Destroying that guest removed the fixture.
- The release archive `0.6.1-alpha.69` showed the changes for a wrong property and a wrong configuration value.
  The [reproduction](../../../../doc/troubleshooting/git-doctor-omitted-the-sanoid-correction.md)
  includes the unknown case and the checks that the report made no repair.

The guest driver finished its destroy step.
The provider listing returned no guest with the run's name or the rented gate prefix.
The workstation checkout has not been migrated.

## Repair a registry package in an encrypted clone at 2026-12-12T13:40:43+00:00

Codex ran this additional guest check for [issue 6681][registry-issue].
The result is unapproved.
The existing Rust control in `binary_zfs_step_21_dependency_fixtures.rs` installs `is-odd` from the registry.
Commit `74329a786d` checks resolution via the project's own link.
The extra arm uses a separate home dataset,
the published tools,
the repository's age and trust settings and no network in the guest.

### Prepare a disposable home and checkout

- Codex selected `ms@2.1.3` from the repository lock and checked its public tarball and integrity.
  An isolated project referenced it through the catalog.
  pnpm generated the lock.
  The fixture used the repository's `storeDir`,
  `virtualStoreType`,
  `packageImportMethod`,
  `lockfileIncludeTarballUrl`,
  `minimumReleaseAge`,
  `minimumReleaseAgeStrict`,
  `minimumReleaseAgeIgnoreMissingTime`,
  `strictPeerDependencies` and `trustPolicy`.
- Seed the store files and index and the package's abbreviated and full registry mirrors in the disposable home.
  Leave out the virtual store's `links`,
  `node_modules` and the successful verification record.
  The [cache controls][mirror] distinguish missing bytes from missing metadata.
- The guest had only loopback.
  The independent home dataset,
  the encrypted checkout and its clones reported different filesystem device numbers.
  Git `0.6.1-alpha.76` ran with pnpm-shadow `0.1.3-alpha.9`,
  pnpm `12.29.0` and Node `26.15.0`.
  The root helper matched Git.
  The service was reachable.
  Running `pnpm install --offline --frozen-lockfile` in the checkout passed the supply-chain check.
  `pnpm store path` named `${HOME}/.local/share/pnpm/store/v11`.

### Check the link while the work runs and after it ends

In the checkout Codex ran `git worktree add --detach` with a new path under `.claude/worktrees` and `HEAD`.
The wrapper returned zero while its named `relink` record was in `claimed`.
The link in the new clone still had the checkout's text.
After the record reached `done`,
`readlink node_modules/ms` agreed with the path relative to the clone's own `node_modules`.
It climbed five parent directories in the clone and two in the checkout.
Both `index.js` paths had device and inode `66:390`.
The lock and package digests matched the source and Git reported a clean tree.
No private store appeared under the project.

In a fresh clone Codex withheld the full registry mirror and the verification record.
The abbreviated mirror and package bytes remained in place.
The add again returned zero.
The worker logged `ERR_PNPM_NO_OFFLINE_META` under `ERR_PNPM_META_FETCH_FAIL`.
The same offline command in the clone exited 1.
There was no `node_modules/ms` link there.
A plain package import still produced the expected answer through the parent checkout.
This command identified the wrong source by retaining the local path.

```bash
# In each project root of the disposable guest
node --preserve-symlinks --print 'require.resolve("ms")'
```

The third failure reached `failed`.
The next `git status --short` in the clone reported the reason and remedy.
The following status printed no second notice.
The add had claimed packages worked,
the journal had promised another retry and the final message had asserted that links survived.
Each contradicted this observation.

### Recover and check what survived

Codex put back only the full registry mirror.
The command from the notice,
`pnpm --dir <clone> install --offline --frozen-lockfile`,
passed the supply-chain check with no prior verification record.
Node resolved each root's own link,
each payload still had the same device and inode,
and `require("ms")("2h")` returned `7200000`.
The tracked files and lock matched in both clones and the checkout.

Ordinary `git worktree remove` removed each test clone and its own origin snapshot.
The original boot slot remained attached with its original dataset and snapshot identifiers.
The trusted records,
pointer and tracked and ignored files still matched their checksums.
The new runs checked this public package only.
They do not measure the entire migrated project or establish the cause of a failure on pnpm `12.23.0`.

[mirror]: ../../../../doc/troubleshooting/pnpm-offline-verifier-metadata-mirrors.md
[registry-issue]: https://github.com/Aquaticats/Monochromatic/issues/6681

## Restore a checkout while a clone pins its origin at 2026-12-13T08:00:55+00:00

Codex tested Git wrapper `0.6.1-alpha.90` and Kopia `0.23.1` in an isolated guest without networking.
This record is unapproved.
It covers a missing checkout tree and configuration on the original dataset.
It leaves recovery on a replacement dataset and loss of the pool open.

### Establish a live registration

The installed and guest executables had matching SHA-256 digests.
The guest ran Git `2.56.1`,
kernel `7.3.5-1-cachyos` and OpenZFS `2.4.4-1`.
Codex created a file-backed pool and a disposable encrypted checkout,
recorded its identity and started the published probe,
boot reconciliation and ZED.
As the checkout account,
Codex ran `git worktree add --quiet --detach .claude/worktrees/attached-for-recovery`.
The clone mounted at the requested path.
Git reported the registration locked.

The checkout GUID was `2306018049373780320`.
The clone GUID was `6368050681624432241` and its origin snapshot GUID was `2728762305730298667`.
The snapshot's `clones` property named the mounted dataset and `userrefs` was zero.
The clone itself kept the snapshot in use.

### Check what the job saved

The guest used a private local repository for the account and a second repository accessible only to root.
No workstation key or backup repository was mounted.
The account exercised the service's mount check and `kopia snapshot create --all` with a second source as a control.

- With the [workstation exclusions][backup-check] reproduced,
  the control acquired a new snapshot and restored its changed contents.
  The checkout kept its previous snapshot ID.
  An explicit snapshot restored zero entries.
- With the fixture explicitly included and traversal enabled,
  48 files and two symlinks restored,
  including the clone's own edit.
- With that source included and `--one-file-system=true`,
  44 files and one symlink restored.
  The copy held the shared Git administration and excluded the mounted clone.
  This was the input to the restore test.

Root saved the clone mount configuration and trusted records separately.
Codex checked the staged copies against the originals before replacing anything.
All 81 checkout descendants outside the mount,
the configuration file and four entries under the root store matched.
Checks covered names,
types,
ownership,
modes,
file digests and link targets.

### Recover the checkout and check the mount again

Codex edited a tracked file and created another file solely inside the clone after the snapshot.
The guest kept the mounted dataset,
`.claude/worktrees`,
the root identity records and the encryption key in place.
Codex moved the Git administration,
working files and mount configuration into a private recovery folder.
`git rev-parse --verify HEAD` then failed with `fatal: not a git repository`.
The checkout dataset still named the same clone in its origin snapshot's `clones` property.

Root restored the configuration from its own copy.
The unprivileged account restored the checkout in place using the snapshot that stopped at the mount.
The entire comparison passed again.
Both Git commands resolved `b414858c7a907c10008216fa893c5fb83759b2d5`.
The Git worktree listing matched byte for byte.
The clone kept its private edits and registration pointer.

The published `zfs-root shutdown-unmount` withdrew readiness and detached the clone.
A first test mistakenly expected a completely empty mountpoint.
The only entry was the saved `.git` file naming the registered worktree,
as required by [the slot protocol](../SPEC.md).
The clone-only file was hidden and ZFS reported the clone unmounted.
Codex checked the pointer,
reran the probe and invoked `zfs-root boot-reconcile`.
It attached the clone and reported zero refusals or failures.

The initial comparison included the kernel device number and caught a change from 56 to 55 on the mounted clone.
The dataset and origin GUIDs,
folder inodes,
owners,
groups and modes matched.
So did the original root file digests,
the Git registration and the output of `git status --porcelain=v1 --untracked-files=all` in the clone.
`git fsck --strict --full --no-progress` passed.
The shutdown and start were in the same boot.
This rehearsal did not restore the root identity records over the live store,
replace any trusted folder or authorize a workstation migration.

## Reading the saved backup job at 2026-12-13T08:53:58+00:00

Codex checked [Git 0.6.1-alpha.91][doctor-91].
This record is unapproved.
The [backup exclusion][backup-check] remains in place on the workstation.

The test build of `doctor` reported an absent service before the guest had one.
With an account's saved `kopia-snapshot-all.service` and `60-keep-trying.conf`,
both the test build and the downloaded executable reported a mount at `/mnt/pcloud`.
The real service precondition returned zero as that account.
In a private mount namespace with a traversable parent and a mount only at `/mnt/pcloud/rclone`,
the child check passed and the service's parent check returned 32.
Both builds identified the missing parent mount.
A rehearsal with an inaccessible parent first failed the child check with `Permission denied`.
That rehearsal did not test the mount distinction.

The report kept coverage unknown in both cases.
It named the commands for the effective service,
the timer,
the policy and the snapshots.
It did not start a backup.
The saved unit and drop-in,
both lockfiles and two private clone files kept their SHA-256 values.
The origin still named the live clone.
This release still had no per-clone facts in the live report.

The [release workflow][bump-91] signed `4821400953`.
The [binary workflow][publish-91] smoke-tested both Linux architectures.
The alpha skipped crates.io.
Both downloaded archives passed the checksum list and `gh attestation verify`.
Their attestation subjects,
source commit and workflow matched.
The installed x86-64 executable matched the extracted one.
The global frozen install changed one tool and retained 59.
The local frozen install reused all 69.
The committed lock at `3ea712a1d6` matched a clean resolution and retained the separate working `rumdl` edit locally.

The OVH run passed 869 selected library tests and six binary tests,
plus Clippy with test switches.
Formatting passed.
The changed lines drew no lint errors,
but the [Dylint failure][dylint-91] left the closure check incomplete.

[doctor-91]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.91
[bump-91]: https://github.com/Aquaticats/Monochromatic/actions/runs/49088447124
[publish-91]: https://github.com/Aquaticats/Monochromatic/actions/runs/49088583217
[dylint-91]: ../../../../doc/troubleshooting/dylint-linting-call-to-declare-lint-misses-the-trailing-comma.md

## Reading a live managed slot beside ordinary worktrees at 2026-12-13T09:37:09+00:00

Codex checked [Git 0.6.1-alpha.92][doctor-92].
This evidence is unapproved.
The workstation still has no new checkout dataset or backup policy from this work.

The pod ran the changed code against a registration relative to its worktree
and against a checkout whose mount it could not prove.
Both tests failed on `f2b6a13627`.
On `2920f65703` the selected 993 library tests and six binary tests passed.
That left 11,410 and 1,592 tests outside the two selections.

In the encrypted guest with OpenZFS 2.4.4,
native Git 2.56.1 added ordinary worktrees with absolute and relative links beside the managed clone.
The first build left the relative registration unresolved.
The new build resolved the relative `gitdir` from the directory that contains it.
The published binary found two ordinary registrations,
one managed clone and no unresolved registration.
It read the live binding at `phase=filled`,
including claim generation 1 and the clone GUID.
It also reported the same clone from the linked worktree.

Nine per-clone checks passed.
The holder check reported the guest's own mount namespace.
This is evidence for a mounted dataset,
not proof of another user of it or of the absence of other holders.
The mount covered the entry whose immutable flag the boot check needed to read.
The guest lacked the reconciliation unit and Sanoid configuration.
Kopia coverage remained unknown.
The checksums of the protected files,
the registration and binding records and the Git configuration still matched.

A disposable unreadable binding next to the intact one exposed a further defect.
From each of the checkout,
the managed clone and the relative worktree,
`doctor` still found the good binding and both ordinary worktrees.
It said it could not read the broken record but passed its registration and origin,
assigned a lock finding and passed both plan checks without the GUID needed to look up the plan.
Codex removed the test record and checked the protected files again.
The dependent checks in `.92` remained wrong until [the next release][doctor-93].

The [first signed push][changed-92] stopped when a Cargo test comment reached the branch.
The [next run][bump-92] signed `cd0406bb68`.
The [binary workflow][publish-92] built and ran the smoke checks for Linux x86-64 and ARM64.
Both archives matched their published digests and their attestations named the release commit and workflow.
The installed x86-64 program matched the guest copy.
The global install changed one tool and kept 59.
The local install reused all 69.
The committed lock in `145cf83785` matched the clean worktree resolution
and preserved the separate working `rumdl` change outside that commit.

[doctor-92]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.92
[changed-92]: https://github.com/Aquaticats/Monochromatic/actions/runs/49092326033
[bump-92]: https://github.com/Aquaticats/Monochromatic/actions/runs/49092505006
[publish-92]: https://github.com/Aquaticats/Monochromatic/actions/runs/49092644398

## A damaged binding beside the live clone at 2026-12-13T10:06:53+00:00

Codex checked [Git 0.6.1-alpha.93][doctor-93].
This evidence is unapproved.

An unreadable binding lost its read error on the way to the registration,
origin and removal checks.
With no clone identifier those checks took the path for a binding written before the clone exists.
That is a valid stage of an add only when the record itself can be read.
The new test `the_live_report_identifies_a_damaged_binding_by_its_slot` failed at `e7e0c82ebc`
when registration passed instead of naming the unreadable file.
The fix in `38568b57fc` keeps the read error through every check that depends on the binding.
The test `a_record_with_no_clone_guid_files_no_plan` still accepts the early add.
The pod passed 993 library tests,
six binary tests and Clippy.

Codex put a malformed `a-broken-restore.binding` beside the intact record in the OpenZFS 2.4.4 guest.
The checkout,
the clone and an ordinary worktree with relative links each ran `doctor`.
For both the pod build and the published x86-64 binary,
each invocation returned zero,
named the damaged record on all ten `unknown` lines for that slot,
recognized the intact binding and listed both ordinary worktrees.
The other ordinary registration used absolute paths.
The protected file digests matched before and after the fixture.
This checks how the report treats an unreadable record.
It does not prove that an absent record can always be discovered,
repair a record or change the workstation's storage or backups.

The [signed update][bump-93] produced `1784a7d614`.
The [binary workflow][publish-93] built and smoke tested Linux x86-64 and ARM64.
Both archives matched their digests and their attestations named this release and its workflow.
The installed Git program and the executable serving commits matched the x86-64 binary checked in the guest.
The separate checkout used for `df69b0563a` kept the unrelated working change to `rumdl` out of the lock update.
The global install changed one tool and kept 59.
The frozen repository install reused all 69.

## Check the published lock and staging reports at 2026-12-13T10:57:12+00:00

Codex ran [Git 0.6.1-alpha.94][doctor-94] on the guest.
These results await owner review.

The checkout,
the managed clone and a worktree using relative links each retained the damaged record's unknown verdicts.
The healthy record and the ordinary worktree remained distinct.
The [saved file check][saved-files] covers the separate lock scan on the path into Git.

### Vary the registration while the clone is mounted

A private mount namespace exposed copies of the registrations and an empty cache to the account.
The real clone remained mounted.
The unchanged registration and its lock passed.
Its covered slot identity was unknown.

- Removing the copied lock produced a missing lock finding.
  Leaving a prefix short of the complete add nonce produced the same refusal as an operator's words.
  Dropping only the final newline identified a cut-short managed lock at 168 of 169 bytes.
- Pointing `gitdir` at another path and taking away the registration each produced findings for both checks.
  A missing registration cannot be recreated by `git worktree repair`.
- Each invocation returned zero with the diagnostic on standard error.
  No invocation repaired anything.
  The registration file names,
  inodes,
  modes,
  owners and bytes matched their inputs.

### Move the clone inside the private namespace

The private bind initially showed the empty `0700` folder.
The clone on top exposed a `0755` root.
The clone state reported staging,
the uncovered slot identity passed and the managed lock and registration still passed.
The [staging diagnosis][masked-stage] records the incorrect permissions finding,
the private bind count and the separate test with another directory of the same name.

Moving the clone back restored the initial answers.
The original namespace kept its mount ID and source.
The checksums for the worktree registrations,
clone records,
Git configuration and the clone's `.git` file matched.
These are diagnostic checks.
They did not request a removal or a change to the workstation filesystem.

## Check the released diagnosis and a dirty clone at boot at 2026-12-13T11:27:16+00:00

Codex tested the [published wrapper][doctor-95] and the root handler from the same archive.
These results await owner review.
Only the disposable guest restarted.
The guest's pool used a file on the system disk and a guest key file.
This does not exercise key delivery on the workstation.

### Verify the published files

- The release rehearsal passed.
  The first push refused the concurrent account-test change in `93a8e5d012`.
  The [new release run][bump-95] used that commit and produced signed commit `94556a7fd3`.
- Both Linux jobs of the [publication run][publish-95] passed their smoke tests.
  Codex checked the signed commit,
  release metadata,
  archive checksums and build attestations for x86-64 and ARM64.
  The x86-64 executable ran on the host and in the guest.
- `20c59ee444` pins that Git release.
  The global install replaced Git and kept 59 tools.
  The repository install reused 69 tools.
  A normal commit updated the running service.
  Its executable matched the release and it answered a status request.
  The working copy kept its separate `rumdl` edit.

### Distinguish a hidden staging directory from a visible problem

A private mount namespace reproduced the [staging diagnosis][masked-stage] on the released binary.
A bind from a different directory of the same name and a clone stacked on the expected directory
each yielded `unknown`.
A private bind of the directory on itself passed.
A shared mount and a neighbouring invalid name each produced a finding.
Moving the clone back restored the passing checks and preserved the mount ID outside the namespace.

The damaged registration fixtures reported ten unknown bindings beside one intact managed clone
and two ordinary worktrees from the checkout,
the mounted clone and the worktree with relative links.
Removing the fixtures left the protected files unchanged.

### Compare the encrypted checkout before running Git

The disposable guest initially had a running ZED without an enablement link and no boot gate.
The verified handler wrote its files with `zfs-root write-boot-units`.
Codex enabled the guest's import fixture,
ZFS services,
ZED and the gate.
The service and ZED checks changed from findings to passes.

The guest agent disconnected and reconnected and the boot ID changed.
The current boot's probe passed and the gate logged one attachment.
All nine dataset name,
GUID and mount rows agreed with the saved set.
The origin and requested state agreed too.
The checkout's device changed from 58 to 49,
the clone's from 55 to 54 and the root record store's from 59 to 48.
The checkout,
worktree parent,
slot and tracked file retained their inodes,
owners and modes.
The success receipt matched the live mount ID,
device,
inode,
source,
path,
dataset ID,
operation and nonce.

The six existing checksums and ten supplementary checksums all passed before Git ran.
They covered the edited tracked file,
both untracked files,
the root identity records,
Git links and configuration.
All four worktree registrations then matched.
The clone still reported the same edit and the two untracked paths.

A separate read exposed a limit of this run.
In a private mount namespace,
a nonrecursive read-only bind of the parent exposed the empty directory on ext4.
The directory and its parent belonged to root.
The directory lacked the immutable flag even though the mounted checkout and clone passed.
The account could not write the parent.
This run alone cannot establish the protection required for an account-owned home.

### Check the visible entry as its account at 2026-12-13T11:31:30+00:00

Codex stopped the guest's ZED and gate.
The gate withdrew readiness and unmounted its one clone.
Unmounting the checkout revealed the same empty ext4 directory observed through the parent bind.
The guest account took ownership of the directory and its parent.
The ancestors remained root-owned and writable only by root.
The account renamed the directory and put it back with the same inode.

The empty directory was no longer a Git repository.
The released `doctor` stopped at `git rev-parse` there,
and from a repository on ext4 it printed no ZFS route section.
Codex used another repository on a disposable ZFS dataset.
These were separate checks of the configured checkout path from that repository.

- With the flag clear,
  `boot-protection` reported `finding: immutable`.
- With `chattr +i` on a root-owned directory in the account's home,
  it reported `finding: owner` and named both user IDs.
- With the account as owner and the flag set,
  it passed.
  The account could still write the parent.
  Its `mv --no-target-directory` and `rmdir` each exited 1 with `Operation not permitted`.
  The directory remained empty with its original inode.

### Confirm protection after unattended import at 2026-12-13T11:32:41+00:00

The second test repository was the only content of its disposable dataset.
Codex removed that dataset,
mounted the checkout with `zfs mount -a` and started the same ZED and gate again.
Each worktree and file check passed before the next reboot.

The agent reconnected after the boot ID changed.
The current boot's probe and readiness records passed.
The guest attached the clone before the first Git command.
The dataset device numbers stayed at 49 for the checkout,
54 for the clone and 48 for the record store on this boot.
The checksums,
inodes,
owners,
modes,
registered worktrees,
working files and success receipt all passed the same checks again.

A nonrecursive bind of the parent in a private mount namespace was remounted read-only.
The account-owned parent and empty entry had their saved inodes and the entry still had the immutable flag.
The visible checkout was a separate mount and its root had no such flag.
The original namespace kept its checkout and clone mount IDs,
sources and propagation.
The mounted report still gave `finding: mount`.
That result and a successful attach were the same with and without protection.
See [the misleading advice in the published build][mounted-advice].

This guest used ext4 for the parent,
so these runs do not test a ZFS rollback of the parent or substitute for the workstation's migration checks.

## Verify the published boot diagnosis at 2026-12-13T12:35:40+00:00

Codex checked [Git 0.6.1-alpha.96][doctor-96] in the disposable guest with OpenZFS `2.4.4-1`.
This is an unapproved record of a repair and remount.
The import and service configuration used for the boot check still pointed to `0.6.1-alpha.95`.
Codex invoked the newer binary explicitly.
This run does not establish a boot with the newer handler installed.

The old mounted verdict promised a check at boot that a mounted checkout cannot perform.
The repair it suggested for the wrong owner also failed with GNU `chown`.
Four controls reproduced the failures at `323154c05c`.
The 35 selected tests on OVH and the 11 host checks passed after the fixes.
See [the original advice][mounted-advice].

The [version update][bump-96] and [release][publish-96] produced the signed source revision `be4d73d3d2`
and GNU Linux archives for x86-64 and ARM64.
Codex checked the release digests and attestations and pinned both archives at `90bfd9aa9e`.
The executable from the x86-64 archive matched the one answering for the checkout's commit service
and the one exercised in the guest.

- While mounted,
  the report said why the hidden directory could not be checked.
- With the gate and event handler stopped and the checkout unmounted,
  the report from another ZFS repository passed for the empty protected entry.
  Clearing the flag gave `finding: immutable`.
  Changing only the owner to root and restoring the flag gave `finding: owner`.
- The command printed by the new build set the owner back to user 1000 with `chown --no-dereference`.
  The account's group stayed the same and the ext4 directory kept inode 262157.
  The protected result passed again.
- After remounting,
  the managed clone attached.
  The saved file checksums,
  worktree registrations and dirty clone status matched their controls.
  The report returned to `finding: mount`,
  which is the expected limit of the observation.

[doctor-96]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.96
[bump-96]: https://github.com/Aquaticats/Monochromatic/actions/runs/49107730962
[publish-96]: https://github.com/Aquaticats/Monochromatic/actions/runs/49107863173

[mounted-advice]: ../../../../doc/troubleshooting/git-doctor-mistakes-a-mounted-checkout-for-proof-of-boot-protection.md

[doctor-95]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.95
[bump-95]: https://github.com/Aquaticats/Monochromatic/actions/runs/49102467344
[publish-95]: https://github.com/Aquaticats/Monochromatic/actions/runs/49102584074

[masked-stage]: ../../../../doc/troubleshooting/git-doctor-reads-a-mounted-clone-instead-of-its-staging-folder.md
[saved-files]: ../../../../doc/troubleshooting/git-status-removes-saved-files-named-like-locks.md

## Restore or retain staging evidence at 2026-12-13T19:53:38+00:00

Codex tested the regular-user CLI and the root handler in the same disposable guest.
The code was built on the workstation and copied after checking SHA-256.
The guest booted CachyOS `7.3.5-1` with OpenZFS `2.4.4-1`,
the checkout and cache on separate encrypted datasets and AppArmor enforcing.
The [profile record][event-scope] lists exactly which scripts and rules the test exercised.
The workstation remained on its shared home dataset.
This is an unapproved verification record.

### Stop an unmount before its answer

Codex stopped event delivery inside the guest,
started an ordinary `git worktree remove` and waited for the same nonce in the repository claim and
the dataset's `unmount` intent.
Codex ended that test process and restarted delivery.
The handler produced `operation unmount` and `outcome done`.
The directory was empty.
The matching root record and the dead command's claim remained.
`git monochromatic-git-policy-cli doctor` described them without changing their checksums.
For the temporary-name control,
Codex placed a root-owned `0644` copy at the handler's temporary name beside the published record.
The interruption itself did not create that copy.

### Compare the same and changed devices

The first claim recorded device 52,
inode 258 and birth time `1797188007.797000000`.
After reboot only the device changed to 51.
The pin still named the correct source and root inode 34.
Another removal created and cleared a new staging folder successfully.
The first claim,
folder and records stayed in place.
That is the [changed-device case][stage-decision] for staging.
The separate decision about verified slot reattachment does not authorize deletion of this directory.

After a second interruption the cache kept device 51 through the next boot.
The same sweep retained the changed-device case and removed the matching folder,
record and claim.
The build at `3953dc68ac` left the temporary name behind and reported a pass for the changed device.
Both regression controls failed at `0251c9f7eb`.
At `8b6267ea2b` the doctor printed both devices and the matching inode,
owner,
mode and birth time.
All three file digests still matched.
After another real guest reboot,
a new removal cleared all four matching names including the duplicate temporary file.
The changed-device evidence still matched its original checksums.
A different or unreadable temporary file retains the claim for inspection.

### Cancel with a live holder

An open file forced the handler to report `bind-gone=true`.
The original file was still open in the restored clone.
No staging folder,
record or claim remained.
The command refused with exit 1.
A new removal after closing the file returned zero and cleared the clone,
origin snapshot,
slot,
Git registration and staging evidence.
A different-account private namespace kept the original snapshot and mount through a later parent event.
The deliberate retry succeeded once that process exited.

### Read a blocked probe

Two mounted checkouts produced `verdict blocked`,
`verdict-step none` and a first skipped step of `checkout-root` with reason `several-mounted-checkouts`.
The sweep had named the step `none` even with this evidence.
Pi on DeepSeek implemented the reason lookup.
With the reorganized client and handler at `a648c8b075`,
the probe itself exited zero and the boot reconciliation returned 2.
Its report identified the step and the reason.
Unmounting only the unused fixture restored a passing probe and readiness.
The original slot remained mounted.
The doctor,
busy-file refusal and retry also passed on this build.
The selected suite passed all 1,017 checks.
The separate Dylint registration failure leaves the closure check open.

## Recover an interrupted removal using the printed command at 2026-12-13T20:49:28+00:00

Codex checked the released `0.6.1-alpha.98` hook and client in the encrypted guest.
Owner review and the workstation switch remain open.

- The release retained the private mount held by a different account.
  The root scan identified the process and mount and reported eight incomplete namespace reads.
  Its snapshot and original mount survived a later parent event.
  Closing that mount allowed a deliberate removal without force.
- Two old requests had no staging folder left.
  One still had a matching temporary file left by the older test build.
  The released cancellation command restored the clones.
  The ordinary removals cleared the clones,
  registrations,
  origins and staging names.
  The changed-device control separately preserved its folder and all three recorded files.
- With delivery stopped in the guest,
  Codex interrupted only the fixture client after matching the published unmount request to its staging claim.
  Restarting the daemon let the unmount finish.
  There was no destruction plan.
  A new unforced removal refused with exit 1.
  The published doctor described deletion in this state and omitted the recovery command.
- Keeping the released handler,
  Codex tried the client built from `73208a8432` against the same clone.
  Both messages named the guarded command before the destructive option.
  The command `git monochromatic-git-policy-cli cancel-worktree-removal -- inspect-after-removal-was-interrupted`
  restored mount 305.
  The clone GUID and tracked file matched and Git reported a clean worktree.
  The ordinary removal then cleared the clone,
  origin,
  registration and staging names.
  The changed-device control returned 1 with its mount in place,
  both device numbers in the message and all three checksums unchanged.
- A second mounted checkout blocked the startup gate at `checkout-root`.
  Removing just the unused fixture mount restored readiness.
  The handler attached both remaining children with zero refusals,
  failures or held requests.
  Codex destroyed the disposable guest and verified an empty guest list.

The Rust tests for `blocked_removal_checks` and `clone_facts_live_reads` also distinguish the compiled waits from a build with no forced removal.
The live report previously used a fixed answer from before the waits had values.
Two force flags can stop holders in the caller's session.
The revision changes the report and preserves the removal decisions.

[event-scope]: ../../../../doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md
[stage-decision]: ../../../../doc/decision/cli-git-zfs-staging-under-cache.md
[doctor-94]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.94
[doctor-93]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.93
[bump-93]: https://github.com/Aquaticats/Monochromatic/actions/runs/49095004634
[publish-93]: https://github.com/Aquaticats/Monochromatic/actions/runs/49095117769

[backup-check]: ../../../../doc/troubleshooting/kopia-skips-the-checkout-and-an-explicit-snapshot-restores-no-files.md
