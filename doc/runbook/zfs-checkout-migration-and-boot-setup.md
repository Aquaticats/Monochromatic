# Move the checkout onto its own dataset and install the boot route

Status:
written by plan step 19's build-ahead round on 2026-11-25,
run in a throwaway guest on 2026-11-27 by that step's own round
(`package/git-policy/cli/e2e/zfs-step-19-guest.ts`,
`migration`),
corrected where that run showed a step that could not work as written,
not approved,
not final.
The five corrections are marked **Corrected 2026-11-27** beside the step they change,
and each names what the guest did rather than what the page assumed.
Nothing in this page has been applied to this machine.
Every act here is the agent's to run,
on the owner's answers of two records:
`doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md`,
section "Who runs the checkout migration",
where the owner's words are "You run it whenever you feel convenient.",
and `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
sections "The host setup" and "Two answers of 2026-12-07".
The acts:
the migration,
each property change on an existing dataset,
the immutable flag,
and the units.
The owner chooses the moment,
and the reboot stays the owner's own to choose.

The boot sources now live under `package/git-policy/cli/src/`
in `the_programs_a_machine_start_runs_and_the_dataset_it_reads/`.
The wrapper's `zfs-root record-checkout` mode records the checkout.

- At 2026-12-10T01:55:37-05:00 the unit and drop-in texts moved from `native/checkout_boot_units/`
  to `the_boot_units_that_reconcile_zfs_clones/`.
- The verdict for the immutable entry left `native/checkout_underlay_entry/` at 2026-12-07T21:16:06-05:00.
  It reached `the_dataset_the_checkout_sits_on/underlay_entry_verdict.rs` at 2026-12-10T01:58:15-05:00.

The design this page follows is `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
"One-time move and checkout boot protection" and "Boot and shutdown unit",
with the owner's answers in `doc/decision/cli-git-zfs-step-19-boot-mount-provider-and-ordering-choices.md`
and `doc/decision/cli-git-zfs-checkout-propagation-repair.md`.

## What this page changes

- Two sibling datasets under the home dataset:
  `monochromatic-git-checkout`,
  mounted at the checkout path,
  and the unmounted container `monochromatic-git-worktree-clone-datasets`.
- The empty startup source `zpcachyos/nosnap/git-worktree-probe@ready`.
- The immutable flag on the checkout path's covered entry in the home underlay.
- `snapdir=disabled` on both datasets,
  so `.zfs/snapshot` refuses every name.
- The root-owned configuration and the checkout record the route's gate reads.
- The boot and shutdown units,
  their drop-ins,
  and the propagation pair.
- The ZED hook's root-owned file and its link,
  where ZED will run it.

What it does not do:
enable ZED,
write `sanoid.conf`,
set `zfs allow`,
change any other dataset,
or reboot.
Writing `sanoid.conf`,
setting `zfs allow`,
and changing a property on any other dataset are host-setup commands the agent runs,
by the owner's answer "You apply,
logged (Recommended)",
with the command's output and its undo in that step's record,
in `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
section "The host setup".
Enabling ZED is a command that record does not name,
so who runs it is still the owner's to say.
A reboot is the owner's,
who chooses the moment before one,
by the same record's section "The moments everything stops".

## Workstation check at 2026-12-13T16:26:22+00:00

Codex checked the live layout without moving the checkout.
These readings are unapproved.
Repeat them during the maintenance window.

- `zpool status -x` reported healthy pools.
  The checkout and all 28 linked worktrees were on the home dataset.
  The encryption key was available.
  The [module version check][versions] returned userspace `2.4.4-1` and running module `2.4.5-1`.
- The installed `0.6.1-alpha.97` doctor exited zero but said
  `zfs route: no check could be answered`.
  The checkout dataset,
  clone container,
  configuration,
  root handler and slot identity store were absent.
  The manager reported `not-found` for the propagation and reconciliation services.
  The enabled `zfs-mount.service` had succeeded and `zfs-zed.service` was disabled.
- A real add ran Git's checkout and copied 300,450 ignored entries.
  The source held 700,256,927 tracked bytes.
  This measures the fallback used for that checkout,
  without a clone.
- The live tree occupied 241,788,958,208 allocated bytes in one pass.
  A separate pass measured 312,865,433,346 apparent bytes.
  Both finished without reporting unreadable entries.
  The home dataset had 2,776,905,277,440 bytes available at the second read.
  The checkout was active during both reads.
- The home snapshot at `2026-12-13T16:00:03+00:00` held commit `352d63efbe`.
  Reading its saved Git tree and reading that commit in the live repository gave identical listings
  for all 38,898 entries.
  Codex compared the saved copies of `AGENTS.md` and `package/git-policy/cli/Cargo.toml` too.
  This checks a local snapshot and a sample of the working files.
  It leaves the [full restoration and backup limits](zfs-sanoid-coverage-and-the-space-guard.md) unchanged.
- Processes including Codex and editor tools had working directories inside the checkout.
  This was a sample from `/proc`.
  Check all open files after sessions close.

[versions]: ../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md

## Before anything

Check for a [changed ZFS device number][changed-device] before scheduling the move.
In a disposable guest,
the same checkout dataset kept its GUID and inode but received a different device number after an import.
With version 2 records the service refused the parent identity and left the clone unmounted.
On 2026-12-12T12:46:36+00:00 Codex tested the published `0.6.1-alpha.74` executable with version 3 records.
The service attached the intended clone after the checkout device changed from 42 to 55.
Keep any unproven older record in place.
A matching name and inode alone cannot establish which dataset holds the folder.
Check [snapshot coverage](zfs-sanoid-coverage-and-the-space-guard.md) before and after the move.
The workstation's current home snapshots cannot cover a new child dataset without the configuration change.
The [recovery checks](zfs-sanoid-coverage-and-the-space-guard.md) restored the saved tracked files.
The [configured Kopia job][checkout-exclusion] intentionally excludes this checkout.
Its older off-machine copy cannot recover later edits.
Keep that exclusion and verify the pre-migration snapshot separately.
The guest restore kept the same checkout dataset and its trusted worktree directories.
It does not verify a replacement dataset or establish a current off-machine copy.

[checkout-exclusion]: ../troubleshooting/kopia-skips-the-checkout-and-an-explicit-snapshot-restores-no-files.md
Verify that the probe passes,
the gate reports a successful sweep and the expected clones are actually mounted.

[changed-device]: ../troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md

Save the configuration and checkout record before replacing them.
Inventory every path in **Write the units** and record which files are absent.
Include the mount drop-in and the enabled units.
Record the loaded service dependencies.
Keep these copies outside the trees being switched for use during rollback.

Run every step below as root,
in one session,
with no other session working in the checkout.
Every Claude Code and Pi session works inside the checkout this page moves,
and for that reason the owner closes each session,
the agent confirms that no process holds the checkout,
and runs it then;
the host-setup commands run as `sudo --non-interactive`,
each logged with its output and its undo,
in the record's section "Two answers of 2026-12-07".

1.  Confirm no process holds the checkout:

    ```bash
    sudo lsof +D /home/user/Monochromatic > /dev/null && echo 'a process holds the checkout'
    ```

    Expect no output.
    A holder is a session to end first,
    not a file to force.

2.  Record what is there,
    before anything moves:

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    set -o pipefail
    git -C /home/user/Monochromatic worktree list --porcelain
    findmnt --list --json --output TARGET,SOURCE,FSTYPE |
      jq --arg root /home/user/Monochromatic \
        '[.filesystems[] | select(.target == $root or (.target | startswith($root + "/")))]'
    zfs list -H -o name,mountpoint,used,avail -r zpcachyos/ROOT/cos/home
    ```

    Stop on a failed command.
    The array includes the checkout mount itself when present and any mount below it,
    including a dataset from outside the home subtree.
    Inspect every match.
    A nested mount must be detached before switching and restored at the same path after either switch.
    Keep its contents out of the copy and never write through its mount point.
    Stop for a same-filesystem bind mount.
    A filesystem boundary check alone cannot exclude one.

    On this workstation at 2026-12-13T16:24:45+00:00,
    `findmnt --submounts /home/user` exited 1 without printing a row.
    The account's home directory is part of the mount at `/home`.
    Filtering the full table by path found the four mounts for npm,
    the Cargo registry,
    the user cache and Cargo builds.
    Only the filtered read established that no mount was under the checkout.

3.  Estimate how much data the copy needs to read.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    du --one-file-system --summarize --apparent-size --block-size=1 /home/user/Monochromatic
    ```

    Check for errors and compare the result with the destination's available space and quotas.
    The apparent size counts hard-linked files once.
    Allocation on the destination also depends on compression,
    sparse files and metadata.
    At 2026-12-13T16:24:25+00:00 a sparse file of 1,048,576 bytes gave 512 with `--block-size=1` alone.
    Adding `--apparent-size` gave 1,048,576.

4.  Take a recoverable backup and prove it:

    ```bash
    sudo zfs snapshot "zpcachyos/ROOT/cos/home@before-checkout-migration-$(date --iso-8601=date)"
    sudo zfs list -H -o name,used,refer -t snapshot -r zpcachyos/ROOT/cos/home
    ```

    **Corrected 2026-11-27:**
    the name carried the day the page was written,
    so a second run on another day failed on an existing snapshot or named one a reader could not tell from the first.
    The name is the day the operator runs the step,
    and the second command lists the snapshots the parent holds.

    Keep the snapshot until the checkout,
    every linked worktree and every nested mount pass the checks below.
    A rollback to a snapshot taken before the immutable flag also removes the flag,
    which is why the protection is verified after a rollback and not only at installation.

5.  Confirm the copies' free space covers the measured bytes plus a margin:

    ```bash
    zfs list -H -o name,avail zpcachyos/ROOT/cos/home
    ```

## Create the two datasets

The checkout dataset mounts at the checkout path itself.
The container is unmounted,
`mountpoint=legacy`,
`canmount=off`,
`setuid=off` and `devices=off`,
and every clone inherits `mountpoint=legacy` from it.

```bash
sudo zfs create -o mountpoint=/mnt/checkout-migration \
  -o snapdir=disabled zpcachyos/ROOT/cos/home/monochromatic-git-checkout
sudo zfs create -o mountpoint=legacy -o canmount=off \
  -o setuid=off -o devices=off \
  -o snapdir=disabled zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets
```

**Corrected 2026-11-27:**
the checkout dataset was made with `-o mountpoint=<the checkout path>`,
which mounts it over the very tree the next section has to read,
and "Copy the checkout" then created the same dataset a second time at a temporary mount point,
which answers `cannot create ...: dataset already exists` and stops the page.
The dataset is made once,
at the staging mount point the copy and verify steps use,
and the mountpoint moves in "Switch the mounts at the same path".
A person whose `/mnt/checkout-migration` is already a mount picks another
temporary folder there and uses that name throughout.

`snapdir=disabled` is the project's answer of 2026-11-23
(`doc/decision/cli-git-zfs-step-8-sweep-choices.md`,
"What hiding comes to,
answered 2026-11-23").
It exists from OpenZFS 2.3.0 on,
and where the loaded module refuses the value the two commands fail with the module's own error.
Read that as the answer it is:
this module cannot hide the snapshot directories,
the mount table's bound is all that stands in their place,
and the next mount is when a value takes effect.
Report the refusal with `zfs version` and stop rather than reporting a set that was not made.

A value set on a live mount is only partly in force,
and a clone inherits the container's value,
so both datasets carry it before the account's next mount of either.

## Copy the checkout

The source is the home dataset's folder at the checkout path while the checkout dataset is unmounted,
so the copy is one dataset's tree into another.
It preserves ownership,
permissions,
times,
hard links,
ACLs and extended attributes:

The destination cannot be mounted at the checkout path yet:
the copy still reads that path,
so the dataset is made once at a temporary mount point,
filled there,
verified there,
and switched to the checkout path only after the checks pass.
The temporary mount point is the operator's choice and the only value this page leaves to them:

```bash
sudo rsync --archive --hard-links --acls --xattrs --numeric-ids --one-file-system --sparse \
  /home/user/Monochromatic/ /mnt/checkout-migration/
```

**Corrected 2026-11-27:**
the `zfs create` at the head of this block made the dataset a second time,
and the previous section now makes it once.

`--one-file-system` keeps the nested dataset's contents out of the copy,
which is what the design asks.
A copy that crossed into it would either duplicate the dataset's bytes or write into its mount.

## Verify before the switch

Every check reads the destination and changes nothing.
A check that fails stops the migration here,
with the source still in place.

```bash
sudo git -C /mnt/checkout-migration fsck --no-progress --connectivity-only
sudo git -C /mnt/checkout-migration status --porcelain=v1 --untracked-files=all --ignored=matching
sudo git -C /mnt/checkout-migration worktree list --porcelain
```

Compare the `status` output with the same command run in the source before the copy,
and every linked worktree's pointer and back-link with the `worktree list` recorded above.
The design's sentence is that the Git object database,
tracked,
untracked and eligible ignored state,
and each linked pointer and back-link are verified;
these three commands are the reading of it,
and their output is the evidence a person keeps.

## Switch the mounts at the same path

Nothing but the two mounts changes,
because the path stays the same:
no consumer rewrite and no Git repair is needed solely for the move.

```bash
sudo zfs set mountpoint=/home/user/Monochromatic zpcachyos/ROOT/cos/home/monochromatic-git-checkout
sudo zfs mount zpcachyos/ROOT/cos/home/monochromatic-git-checkout
sudo mount --make-rprivate /home/user/Monochromatic
```

**Corrected 2026-11-27:**
the `sudo umount /home/user/Monochromatic` this block began with answers `not mounted` and stops a run under `set -e`:
the tree being replaced is a folder of the home dataset,
and only the dataset the two `zfs` lines mount is a mount of its own.
Its folders stay where they are and the new dataset hides them,
which is what the covered entry below is set on.
The `mount --make-rprivate` line is here because a mount made by hand comes up shared:
until the boot units exist nothing else makes the checkout private.

The checkout's own mount is `shared` on this host's home dataset until the boot unit makes it private,
and a mount made by hand comes up shared again.
That is what the propagation unit and the boot unit's first act exist for;
they are installed below,
and until then a clone attached under a shared checkout is copied into every other mount namespace.

Reopen the watches and the sessions the move stopped only after the checks pass.

## Roll back, if a check fails

Keep sessions closed and preserve the copy if anything wrote to it.
The home snapshot covers the original tree.
It cannot recover changes written to a separate dataset after the switch.

If the switch changed root-owned files or units,
restore their recorded state before detaching the checkout.
Undo only changes verified against this run's log.
Account for the propagation service and its mount drop-in as well as the boot service.
Reload the manager and compare both dependencies with the saved answers.

```sh
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
sudo systemctl daemon-reload
systemctl show --property=RequiresMountsFor reconcile-git-worktree-clone-mounts.service
systemctl show --property=BindsTo checkout-propagation.service
```

If a unit was absent before the switch,
verify that the switch has left no dependency on the new mount.
Stop if the old state is uncertain.
A clean Git status cannot rule out [a stale boot service][stale-boot].

[stale-boot]: ../../package/git-policy/cli/doc/when-systemd-keeps-the-migration-path-after-rollback.md

Only discard a verified disposable copy.
The guest rehearsal did so while the original checkout and its backup were still present.

```bash
sudo zfs unmount /home/user/Monochromatic
sudo zfs set mountpoint=/mnt/checkout-migration zpcachyos/ROOT/cos/home/monochromatic-git-checkout
sudo zfs destroy zpcachyos/ROOT/cos/home/monochromatic-git-checkout
sudo chattr -i /home/user/Monochromatic
```

**Corrected 2026-11-27:**
three things in this block could not do what they say.
The `umount` named a path that is not a mount,
the `zfs mount` of the home dataset answers `filesystem already mounted`
because that dataset was never unmounted,
and the covered entry keeps the immutable flag the section below sets,
so a person who rolled back found the folder they had to fill again was unchanged only because it was still flagged.
The guest unmounted the dataset by its checkout path.
The `chattr -i` is the flag's own removal,
which a person runs before the path may be used as a folder again.

A rollback of the home dataset itself to the pre-migration snapshot is the last resort.
It removes the immutable flag the next section sets,
so the protection is verified again after it.

## Protect the covered entry

The account can replace an unmounted checkout path on its own dataset,
so the project decided an ordinary checkout mountpoint plus an immutable covered entry
(VM item 8 measured that the flag refused the account's rename and removal while unmounted,
still allowed ordinary mounting,
and survived a reboot with a manual import and key load).

Use the installation's maintenance window.
Stop processes using the checkout and arrange for nested mounts to be down first.
Work outside the tree as the account that owns the checkout.
The commands assume that account's checkout is at `$HOME/Monochromatic`.

1.  Unmount the checkout during setup.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    cd -- "$HOME"
    checkout="$HOME/Monochromatic"
    sudo umount "$checkout"
    ```

    Stop on any error.
    The empty directory on the home dataset should now be visible.

2.  Inspect the directory before changing any attribute.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    stat --format='%F %d %i %u %a %n' "$HOME" "$checkout"
    sudo ls --almost-all "$checkout"
    sudo lsattr -d "$checkout"
    ```

    Both paths must be directories on the home device and belong to the checkout account.
    Compare the inodes and permissions with the saved setup record.
    The listing of the checkout path must be empty.
    A different device,
    a symbolic link,
    unexpected contents or an unproved identity means stop and check the migration records.
    A device match alone cannot rule out another bind of the same filesystem.

3.  If the entry is correct and the flag is absent,
    set it and check it again.

    ```bash
    # doc/runbook/zfs-checkout-migration-and-boot-setup.md
    sudo chattr +i "$checkout"
    sudo lsattr -d "$checkout"
    ```

    Expect `i` among the attribute letters.
    The other letters depend on the filesystem.
    If the operation fails or the flag is absent,
    keep the checkout unmounted and resolve the failure before enabling automatic mounting.

4.  If another Git repository on ZFS is available,
    run `git monochromatic-git-policy-cli doctor` from that repository while the checkout is still unmounted.
    Check the installed configuration names this checkout.
    Expect `zfs: boot-protection: pass` and a separate `checkout-mount` finding.
    The checkout path is empty at this point.
    Running Git inside it fails to find a repository.
    A repository on ext4 did not print the ZFS section in the [guest check][covered-entry].

Check again before mounting after a reimport,
restore or rollback.
A rollback to a snapshot taken before the flag was set can remove it.
Once mounted,
the checkout hides the entry.
A `boot-protection: finding: mount` then describes the limit of that read.
A successful boot or clone attachment cannot prove the hidden flag.
Use the migration rollback procedure if setup must be undone.
Never clear the flag on a mounted checkout.

Codex verified the unmounted owner repair and remount with Git `0.6.1-alpha.96`
in the [disposable guest][covered-entry] at 2026-12-13T12:35:40+00:00.
That check used an ext4 parent.
Repeat the check on the intended parent before mounting the workstation checkout.

[covered-entry]: ../troubleshooting/git-doctor-mistakes-a-mounted-checkout-for-proof-of-boot-protection.md

## The key provider the boot needs

**Added 2026-11-27:**
the checkout dataset is encrypted,
and `zfs mount -a` does not load a key from a file `keylocation`.
Measured in the guest of 2026-11-27:
with the key unloaded,
`zfs mount -a` exits zero and mounts nothing,
and the checkout's `keystatus` stays `unavailable`,
so a boot with no key provider comes up with no checkout,
and the gate then refuses for the checkout's own state rather than for its ordering.

Check which service,
if any,
loads the key before the boot gate starts.

```bash
# Read the system manager's unit files and loaded units.
systemctl list-unit-files 'zfs-load-key*'
systemctl list-units --all 'zfs-load-key*' 'zfs-load-key@*'
```

An installed template and the state of a running instance answer different questions.
On the disposable encrypted guest,
the global service was masked.
The test template appeared as `static` in the first listing even with no loaded instance in the second.
The checkout record does not select a key service.
`write-boot-units` leaves the key service out of the gate's `Requires=` and `After=` lines.
Running it again leaves that ordering unchanged.

For an encrypted checkout,
`doctor` asks the system manager about the service for the dataset that owns the key.
An available service can still be inactive.
Check the key and mount separately before starting the gate.
If boot does not load the key first,
load it through the machine's normal key provider before bringing the checkout up.
If the mount is unavailable,
use [the key recovery checks](#diagnose-an-unavailable-key-without-changing-the-checkout).

## Write the route's root-owned files

Use the release archive the repository lock selects.
Run the installation from the trusted checkout as the usual account.
It verifies the archive and can reuse a matching installation.
Use the actual program under `current`.
The `git` launcher on `PATH` can be the tool manager's dispatcher.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
mise run toolchain:install -- --frozen-lockfile
data="${XDG_DATA_HOME:-$HOME/.local/share}"
tool="$data/monochromatic-dev/toolchain/cargo-monochromatic-git-policy-cli"
bin="$tool/current/monochromatic-git-policy-cli"
"$bin" monochromatic-git-policy-cli zfs-root --version
```

Check the version against `cargo:monochromatic-git-policy-cli` in `toolchain.lock.json`.
Stop on a failed install,
missing file or version difference.
Keep the source and destination in the same shell.
Install the root program and the event link during setup,
while the route is inactive.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
handler=/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets
sudo install -D --mode=0755 --owner=root --group=root "$bin" "$handler" &&
  cmp "$bin" "$handler" &&
  sudo ln --symbolic --force "$handler" /etc/zfs/zed.d/history_event-mount_git_worktree_clone_datasets
```

The wrapper itself runs the root modes.
Check for `zfs: handler-installation: pass` in the route report.
The root program must be executable by its owner and deny group and other writes.
Keep the ZED name as a link to the program.
[The link diagnostic][event-link] explains how to verify older builds that flag this layout.

[event-link]: ../../package/git-policy/cli/doc/doctor-and-the-installed-zed-event-link.md

See [the single program decision](../decision/cli-git-zfs-one-program-only-the-root-modes-join-the-wrapper.md).
Check the installed bytes with the words that carry no mode:

```bash
/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets \
  monochromatic-git-policy-cli zfs-root --version
```

Two files carry the route's names for a person and for root:

- `/etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc`,
  naming `cloneMounts.checkout`,
  `cloneMounts.checkoutDataset` and `cloneMounts.parent`.
  Step 8's handler answers a file that names neither dataset through its own names,
  so naming them here is the preferred reading and never the condition of the route.
- The checkout record,
  written by the wrapper's own mode rather than by hand:

    ```bash
    sudo /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets \
      monochromatic-git-policy-cli zfs-root record-checkout --checkout /home/user/Monochromatic
    ```

  The mode proves the checkout's path,
  dataset,
  GUID,
  container and pool against the kernel,
  refuses rather than writing a name the pool does not answer for,
  and prints the GUID a later `--replace` takes when a legitimate restore moves it.
  It writes `/var/lib/monochromatic-git-policy-cli/git-worktree-clone-checkout.json`.
  It refuses before the path's dataset exists,
  so it runs after the switch at the checkout path.

### Prepare the worktrees folder before the gate runs

Let the checkout account create its worktrees folder on the mounted dataset.
Keep any existing records under `/var/lib`.
The boot gate creates the missing store itself,
after checking the folder that holds it.
It refuses unsafe ownership,
links and permissions that allow another account to write.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
mkdir --parents .claude/worktrees
stat --format='%F %u:%g %a %n' .claude/worktrees
```

The checkout account owns `.claude/worktrees`.
The gate checks the mounted checkout before it records that folder as `.parent`,
even when there are no clones.
It accepts the same identity on the next run.
If the identity changed,
preserve the records and investigate before any adoption.
`adopt-worktree-parent` only replaces a verified existing record.
It cannot create the first one.
Check `zfs: parent-identity: pass` with `git monochromatic-git-policy-cli doctor` as the checkout account.
Keep the configuration and checkout record owned by root and readable by that account.

### Record the checkout account's cache dataset before the first removal

This is a one-time root operation on the mounted checkout.
The wrapper needs this record before it can prepare the temporary directory for an unmount.
The installed unit writer and `record-checkout` do not write the cache record.
The [cache decision](../decision/cli-git-zfs-staging-under-cache.md) requires both the dataset source
and the inode of its mounted root.
The device number describes the mount in this boot and may change.
Keep the JSON quotes around the inode and device number in the `printf` command.
The reader requires decimal strings for both fields and refuses bare numbers.

In a trusted root Bash shell,
start in the mounted checkout owned by the account that will remove the worktrees.
Use the account database for its home directory.
On this machine the expected dataset is `zpcachyos/nosnap/user-cache`.
Confirm the approved dataset for the machine before running the block.
Do not substitute a value copied from an unverified mount.
Keep the mount and account unchanged during setup.

If a record already exists,
keep it.
Compare the recorded source and root inode with the intended dataset at the account's `.cache`.
Stop on disagreement and inspect the mounts before considering a change.
A different device number alone does not require a new pin.
For a first installation the check requires the root-owned state directory at mode `0755`.
A second attempt stops before writing a temporary file.
An interrupted installation can leave an unpublished `.cache-pin.` file.
The final move refuses to replace a record that appeared during installation.

```bash
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
(
  set -euo pipefail
  expected=zpcachyos/nosnap/user-cache
  owner=$(stat --format=%u .)
  test "$owner" != 0
  home=$(getent passwd "$owner" | cut --delimiter=: --fields=6)
  test -n "$home"
  cache="$home/.cache"
  test "$(realpath --canonicalize-existing "$cache")" = "$cache"
  test "$(stat --format=%u "$cache")" = "$owner"
  test "$(findmnt --mountpoint "$cache" --noheadings --output=FSTYPE)" = zfs
  test "$(findmnt --mountpoint "$cache" --noheadings --output=FSROOT)" = /
  test "$(findmnt --mountpoint "$cache" --noheadings --output=SOURCE)" = "$expected"
  test "$(zfs get -H -o value mountpoint "$expected")" = "$cache"
  identity=$(stat --format='%i %d' "$cache")
  state=/var/lib/monochromatic-git-policy-cli
  test "$(realpath --canonicalize-existing "$state")" = "$state"
  test "$(stat --format=%u:%g:%a "$state")" = 0:0:755
  pin="$state/user-cache-pin"
  test ! -e "$pin"
  test ! -L "$pin"
  pending=$(mktemp --tmpdir="$state" .cache-pin.XXXXXXXXXX)
  printf '{"version":"v1","kind":"user-cache-pin","source":"%s","root-inode":"%s","device":"%s"}\n' \
    "$expected" "${identity% *}" "${identity#* }" > "$pending"
  chmod 0644 "$pending"
  sync "$pending"
  test "$(findmnt --mountpoint "$cache" --noheadings --output=SOURCE)" = "$expected"
  test "$(stat --format='%i %d' "$cache")" = "$identity"
  mv --update=none-fail --no-target-directory "$pending" "$pin"
  sync "$state"
  stat --format='%u:%g %a %n' "$pin"
  cat "$pin"
)
```

The named file must belong to root with mode `0644`.
Return to the checkout account before running Git.
On 2026-12-12T08:12:47+00:00 Codex ran this procedure with the guest dataset `zfsrelease/user-cache`.
The result matched the record used by a successful removal byte for byte.
Running the same commands with the file present stopped at the existence check.
The host measurement verified the expected source,
a ZFS mount root and the checkout user's process identity.
No record was installed on the workstation.

### Diagnose an unavailable key without changing the checkout

On 2026-12-11T15:56:55-05:00 Codex checked the mount-first decision in a disposable guest.
An unmounted checkout hid its Git repository.
A diagnostic repository on another filesystem skipped ZFS checks.
A repository on a mounted ZFS dataset in the same pool reached them,
but without configured names the missing mount also hid the layout.

Keep the root-owned configuration in the setup record.
These are the names for this runbook's layout.
Preserve other entries and verify each name against the migration inventory.

```jsonc
// /etc/monochromatic-git-policy-cli/git-worktree-clone-mounts.jsonc
{
  "cloneMounts": {
    "checkout": "/home/user/Monochromatic",
    "checkoutDataset": "zpcachyos/ROOT/cos/home/monochromatic-git-checkout",
    "parent": "zpcachyos/ROOT/cos/home/monochromatic-git-worktree-clone-datasets"
  }
}
```

If the gate cannot prove the checkout mount,
check the key and the mount directly.
Run the diagnostic command from an accessible Git repository on ZFS with this configuration in place.
The property read works independently of that repository.

```bash
# Check the registered checkout dataset without mounting it or loading a key.
sudo zfs get -H -o property,value encryptionroot,keystatus,mounted zpcachyos/ROOT/cos/home/monochromatic-git-checkout
git monochromatic-git-policy-cli doctor
```

The guest reported `keystatus` as `unavailable` and `mounted` as `no`.
With the layout configured,
`zfs: key: finding` named the encryption root
and `zfs: checkout-mount: finding` named the missing mount.
After the key provider loaded the key,
the checkout was mounted and the gate ran again,
both checks and `zfs: readiness` passed.
Do not initialize a repository in the exposed directory or write there while the checkout is absent.

### Compare the pool with the installed wrapper's report

Codex verified this distinction in a disposable pool at 2026-12-11T19:28:52-05:00.
For this machine's planned layout run the following from the mounted checkout.
The account needs permission to read the pool and root dataset.

```sh
# doc/runbook/zfs-checkout-migration-and-boot-setup.md
git monochromatic-git-policy-cli doctor
zpool get -H -o value guid zpcachyos
zfs get -H -p -o value guid zpcachyos
```

The GUID in `zfs: pool: pass` must match the `zpool` answer.
The `zfs` answer belongs to the root dataset.
The worktree binding's `poolGuid` must match the pool.
The checkout record instead stores the checkout dataset's `guid` and the pool name in `pool`.
An older wrapper can report a pass while printing that dataset's GUID instead.
If the pool value is missing or differs,
stop before using the route and check the installed build and pool.
Preserve existing worktrees and their records.
[The pool identity report](../../package/git-policy/cli/doc/zfs-pool-and-root-dataset-identities.md)
shows how to check them without forcing removal.

The source of the machine readings moved out of `package/git-policy/cli/src/native/machine_route_facts/`
at 2026-12-10T02:04:26-05:00.
See `the_facts_of_this_machine_the_zfs_route_report_reads/`
under `package/git-policy/cli/src/the_doctor_report_of_your_setup/`.

## Give the startup probe its empty snapshot

Codex checked this sequence in a disposable encrypted pool on 2026-12-11T15:50:38-05:00.
The setup has to supply a private source for a real attach and detach,
as [the probe decision](../decision/cli-git-zfs-start-probe.md) requires.
Neither `record-checkout` nor `write-boot-units` creates it.
In the guest both commands succeeded without it and `start-probe` still recorded
`step attach-exclusive-create not-exercised errno ENOENT reason missing-source`.
The mounted checkout and working key alone did not enable managed attaches.

### Check the parent and any previous setup

Use the checkout's own pool.
These commands use this machine's existing `zpcachyos/nosnap` parent and the default source.
If the root configuration names a different `startProbe.dataset`,
use that dataset with its `@ready` snapshot.
The parent must exist and any encryption key it passes to the source must be available when the probe runs.

```bash
# Check the existing parent and look for the dedicated child and its snapshots.
sudo zfs list -H -o name,canmount,mountpoint,keystatus zpcachyos/nosnap
sudo zfs list -H -r -t filesystem,snapshot -o name,mounted zpcachyos/nosnap
```

Leave the parent and its other children alone.
If the dedicated child exists,
check the setup record for its origin and use the verification commands.
Stop on a missing parent,
missing key,
unknown contents or a conflicting source.
Never snapshot an existing tree to fill a missing `@ready` or replace an existing snapshot by name.

### Create a fresh source only when the child is absent

Keep it empty and unmounted.
Run the snapshot only if creation succeeded.
Also give the probe its own Sanoid section to exclude it from automatic snapshots.

```bash
# The child inherits encryption from the parent. Neither command mounts it.
sudo zfs create -o mountpoint=legacy -o canmount=off -o com.sun:auto-snapshot=false \
  zpcachyos/nosnap/git-worktree-probe &&
  sudo zfs snapshot zpcachyos/nosnap/git-worktree-probe@ready
```

Both commands should exit successfully without output.
If snapshot creation fails,
leave the new dataset unmounted and record the failure.
Resume only after verifying that this setup made the child and it has stayed empty.
Keep the source during rollback until its origin and every boot consumer have been checked.

### Check the source before loading the units

```bash
# Read the properties, the exact snapshot and the result of exercising it.
sudo zfs get -H -o property,value mountpoint,canmount,com.sun:auto-snapshot,keystatus,mounted \
  zpcachyos/nosnap/git-worktree-probe
sudo zfs list -H -t snapshot -o name zpcachyos/nosnap/git-worktree-probe@ready
sudo /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets \
  monochromatic-git-policy-cli zfs-root start-probe
sudo cat /run/git-worktree-clone-mount-probe/result
```

Expect `legacy`,
`off`,
`false`,
`available` for encrypted storage and `no`,
then the exact snapshot name.
Read the result even when the command exits successfully.
Require `verdict passed` and a pass for every arm before counting the route as usable.
With the empty snapshot the guest passed every arm and the live gate published checkout and pool readiness.
This did not move a live checkout or test the workstation's boot.

## Write the units

The texts are built by the release code,
not retyped here.
`checkout_boot_units::install_plan` returns the whole list,
in the order a setup run writes it:

- `/etc/systemd/system/reconcile-git-worktree-clone-mounts.service`
- `/etc/systemd/system/reconcile-git-worktree-clone-mounts.service.d/zz-checkout-stop-failure-mode.conf`
- `/etc/systemd/system/zfs-mount.service.d/reconcile-git-worktree-clone-mounts-after-checkout.conf`
- `/etc/systemd/system/checkout-propagation.service`
- `/etc/systemd/system/<the checkout's mount unit>.d/10-upholds-propagation.conf`
- one `/etc/systemd/system/git-worktree-nested-<short word>-mount.service` per dataset whose mountpoint
  lies inside the checkout

The plan refuses a value a systemd line cannot carry,
and it refuses to write the propagation pair beside a gate whose text lacks `ExecReload=`:
without that line the pair's request is a restart,
which runs the gate's stop pass and unmounts every attached clone.

Each nested dataset also carries `canmount=noauto`,
which the agent sets on an existing dataset,
itself with sudo,
in the moment the owner picks for the migration:
the record's section "Who runs the checkout migration",
`doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md`,
said "at a time it chooses",
and the later record's section "The moments everything stops",
`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
gives that moment to the owner
("You pick,
I prepare"),
and what keeps `zfs mount -a` from mounting it before the gate proved the checkout.
The one this page was written for,
`zpcachyos/nosnap/vm-builder-output`,
was destroyed by the owner on 2026-11-30,
so the command is the step for a nested dataset the inventory finds,
and this host has none to run it on:

```bash
sudo zfs set canmount=noauto <the nested dataset the inventory found>
```

One command writes the plan where systemd reads it,
since the merge `1c060d6a13` (2026-12-04T14:09:16-05:00).
It is typed as the step that writes the checkout record is typed,
through the installed file and as root,
because it writes inside `/etc/systemd/system`:

```bash
sudo /usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets \
  monochromatic-git-policy-cli zfs-root write-boot-units --checkout /home/user/Monochromatic
```

Its `--print` answers the same texts and writes nothing,
and it refuses a file another writer left unless `--replace` is passed.
It loads nothing and enables nothing,
which is the README's own account of the mode,
and so the two commands below are not its acts,
and the host setup's record makes them the agent's too,
because its list names the boot and shutdown units,
in `doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
section "The host setup",
and in `package/git-policy/cli/README.md`,
"The boot and shutdown units,
and the one root mode that writes them".

Load the units and enable the gate:

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now reconcile-git-worktree-clone-mounts.service
store=/var/lib/monochromatic-git-policy-cli/git-worktree-clone-slot-identities
stat --format='%F %u:%g %a %n' "$store" "$store/.parent"
```

On a fresh store expect root ownership,
mode `755` on the directory and `644` on its parent record.
Check the version line in `$store/.parent` and each slot record.
For a fresh version 3 record,
compare its last field with the checkout dataset GUID from `zfs get -H -o value guid` on that dataset.
Use the checkout dataset for the parent and for the slot beneath a clone.
A mounted clone hides that slot.
A matching live mount and GUID can account for a change of device alone.
The inode,
owner,
mode and both access lists must still agree.
Keep the root records in place.
A version 2 record lacks that proof and still requires its original device number.
If the numbers differ,
keep the clone unmounted and [inspect the recorded and live evidence][renumbered-checkout].
Never copy the current GUID into an old file or delete a record to make the gate pass.

[renumbered-checkout]: ../troubleshooting/git-zfs-worktree-mount-refused-after-the-device-number-changes.md

An older gate can start without leaving a parent record.
If that happened,
verify the installed release and read the gate's journal before adding a worktree.

Do not start the propagation service by hand:
the mount unit's `Upholds=` starts it,
and an enabled copy would run at a boot whose checkout may not be mounted at all.
The provider drop-in asks the gate for a reload after `zfs mount -a`,
including a provider started by something other than the boot,
which is the trigger a key-load event before the checkout cannot give.

Read what the manager loaded,
rather than trusting the files:

```bash
systemctl show --property=TimeoutStartUSec,TimeoutStopUSec,DropInPaths,CanReload \
  reconcile-git-worktree-clone-mounts.service
systemd-analyze verify /etc/systemd/system/reconcile-git-worktree-clone-mounts.service
```

The verify command reports one line for the propagation pair on a machine whose mount unit systemd
learned from the mount table (`Unit <escaped checkout path>.mount not found`);
that is an artifact of verify having no live manager,
and the pair resolves once the mount unit is loaded.
Any other line is a finding.

## After the boot

A reboot is the owner's act,
never this page's,
because it ends every session and the desktop
(`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
"The moments everything stops").
After a reboot,
read the order and check the startup probe as well as readiness and propagation.

```bash
journalctl --boot --unit=reconcile-git-worktree-clone-mounts.service --unit=checkout-propagation.service
sudo cat /run/git-worktree-clone-mount-probe/result
cat /run/git-worktree-clone-mount-readiness/result
cat /run/git-worktree-clone-mount-propagation/result
```

The gate's start bound is `5min` and its stop bound `1min`,
the owner's numbers,
which plan step 22 replaces with measured ceilings.
A start that failed its stop pass leaves the stop line prefixed with `-`,
so a shutdown reports the unmount refusal and still ends.

## Check dependency repair before relying on a clone

Keep the pnpm store in the account's home and preserve the matching registry metadata cache.
See [offline verification](../troubleshooting/pnpm-offline-verifier-metadata-mirrors.md) for the missing inputs.
Wait for the worktree's named `relink` record to reach `done` and check the worktree's own package links.
A normal import can succeed using the original checkout's dependency.
The [registry check][offline-clone] shows how to distinguish them and how to recover from a missing mirror.

[offline-clone]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md

## What is still owed before this page is final

Codex repeated the migration and rollback on 2026-12-11T20:23:48-05:00.
The migrated checkout passed the pool,
checkout record,
handler installation and service unit checks.
The unmounted read passed the immutable entry check.
The [guest record][migrated-guest] lists the other findings and what the rollback restored.

[migrated-guest]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md

Run in a throwaway guest on 2026-11-27 by plan step 19's own round
(`package/git-policy/cli/e2e/zfs-step-19-guest.ts`):
the migration and its rollback on a disposable layout,
each step's command and output kept in that run's logs;
the install plan written at the paths systemd reads,
each unit file parsed by the guest's own `systemd-analyze verify`,
and every drop-in read back from the guest's manager;
the immutable entry's verdict against a real folder carrying the kernel's flag on a real dataset,
with the account's own refused rename and removal beside it;
the `snapdir=disabled` set on both datasets and the clone that inherits it;
and a reboot of the guest with the plan installed,
and three boots whose import,
key and checkout mount did not happen,
where nothing attached and no mountpoint folder appeared in the home underlay.

What the boot arms showed:

- The plan's files written where systemd reads them,
  the gate enabled and the guest rebooted,
  the manager starts the gate,
  its `ExecStartPre` runs the start probe,
  and a probe that cannot prove the route refuses the whole reconciliation:
  the gate ends `failed` with `Result=exit-code`,
  no readiness record is published for that boot,
  the nested dataset's unit stays `inactive`,
  no nested dataset is mounted,
  and no mountpoint folder appears under the checkout path in the home underlay.
  That is the plan's "fail a prerequisite,
  assert no nested dataset attaches or creates mountpoint folders in the home underlay" arm,
  run against a real manager (the step 19 guest of 2026-11-27,
  `STEP19-BOOT read expect=failed gate=failed ... nested-mounted=false underlay-folder=false`).
- The same boot also ran `ExecStopPost`'s `shutdown-unmount`,
  which refuses in words that name plan step 19,
  so the journal of one boot carries both an undone start and an undone stop.
- `zfs-root shutdown-unmount` runs its built pass in this release,
  and `worktree_clone_mount_handler/shutdown_unmount_mode.rs` calls `run_the_pass` there,
  so a real shutdown read it:
  one guest booted,
  then shut down under a live manager with two clones,
  an idle one and one a process still held,
  and the reading stands at:
  `package/git-policy/cli/doc/the-step-19-stop-line-runs-the-pass-in-a-real-shutdown.md`,
  merged `26ab6378ac` (2026-12-06T05:50:12-05:00):
  `STEP19-STOP stop-lines=3` counts the stop lines that ran,
  `STEP19-STOP idle=unmounted` and `STEP19-STOP busy=held` say what each clone did,
  and `STEP19-STOP counts=2-1-1-0` totals them.
- The arm that expects an idle clone attached again after a reboot has run.
  The guest of the Ubuntu recipe boots its own packaged ZFS module
  (2.2.2),
  because `modprobe` searches `kernel/` before the `extra/` folder
  which the recipe installs the release it built into,
  so the route's compatibility gate refuses that boot and nothing attaches.
  The module the arm waited for is the one the route's releases are built against,
  and one guest booted it:
  `package/git-policy/cli/doc/the-step-19-boot-arm-reboots-the-guest-and-boots-the-built-openzfs.md`,
  merged `13328452d3` (2026-12-05T02:29:10-05:00).
  Its line `STEP19-BOOT clone-attached=…` follows a boot that read `expect=healthy`,
  and there the gate attached the idle clone at the slot the driver named.

Still owed:

- The propagation step (`checkout_propagation`) is built,
  and it is called at the head of `boot-reconcile` and of the default sweep
  (`worktree_clone_mount_handler/propagation_step_before_a_sweep.rs`,
  `SPEC.md`,
  "The private-propagation step,
  reached by both sweeps"):
  the boot unit this page installs sets the checkout's mount private before it reconciles a clone mount,
  and a checkout replaced by hand comes back shared until a root run calls the step,
  which a reload of the gate or the default sweep's own run does.
  Its kernel half is the arm in a throwaway guest
  (`propagation_guest_arms_tests.rs`,
  driven by `package/git-policy/cli/e2e/propagation-step-guest.ts`),
  which is also the measurement the accepted design asks of the provisional systemd trigger:
  whether it sees a replacement typed by hand and whether it loops.
  That measurement's numbers are recorded,
  in `doc/planning/cli-git-zfs-private-propagation-guest-measurements.md`,
  and whether the trigger stays is still the project's to decide,
  which neither that page nor this one does.
- The [release checks][event-checks] covered ZED restart,
  an unrelated event,
  overlapping sweeps,
  stale receipts and pending removal in a disposable guest.
  A separate test of the ordering used the test binary with real ZED and a stand-in for the sweep body.
  Check the workstation's `/etc/apparmor.d/local/zed` and delivery here before relying on it.
  Use `journalctl --boot --identifier=monochromatic-git-policy-cli _UID=0` for decisions.
  Read `journalctl --boot --unit=zfs-zed.service` for ZED's starts and stops.
  A decision can lack a service field.
  Compare the dataset and time of the change to the handler's report.
- This page has not been run on this machine:
  the owner chooses the moment,
  and the migration,
  the property changes,
  the flag and the units wait on that moment,
  then the agent runs them,
  by the answers the Status section cites.

[event-checks]: ../../package/git-policy/cli/doc/wrapper-and-shadow-integration-after-the-encrypted-sweep-2026-12-11.md
