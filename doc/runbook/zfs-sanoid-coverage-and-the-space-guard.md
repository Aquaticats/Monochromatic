# Give home recursive snapshots, name the exclusions and read the guard's scope

## What this proves

Plan step 20 of the ZFS route
(`doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
"Step 20:
Sanoid coverage,
the exclusions and the guard's report") gives the home dataset recursive Sanoid coverage,
names each excluded dataset in the one order Sanoid reads an exclusion out of effect,
marks every exclusion for the other snapshotting tools,
and reports what the space guard can actually prune.

Codex verified the shared home dataset and a disposable restore.
The [workstation result](#workstation-coverage-on-2026-12-13) covers the two new datasets.
The procedure remains open for owner review.

This page is the agent's act on the owner's authorisation,
logged,
by the owner's answers of 2026-11-26
(`doc/decision/cli-git-zfs-host-setup-measurement-and-image-build-are-the-agents-act.md`,
merged as `0a58781554`,
2026-11-26T01:37:29-05:00):
the agent runs each command below with sudo once plan step 20 is wired and proven in a guest,
and records the command,
its output and how to undo it.
No step of the route writes `sanoid.conf`,
sets `com.sun:auto-snapshot`,
or changes a property on an existing dataset here.
`doctor` prints each of these lines and runs none of them.

## Why the order and the words matter

Sanoid reads its sections in file order and copies a recursive section's
settings onto every child dataset without checking for a child section of its own
(`/usr/bin/sanoid`,
the `Config::IniFiles` tie and the recursion pass).
So an exclusion section written before its recursive ancestor is snapshotted anyway,
and `recursive = zfs` takes one `zfs snapshot -r` that no child can be left out of.
Both were measured on Sanoid 2.3.0 and reproduced on the 2.2.0 the guest had
(`doc/planning/cli-git-zfs-clones-mounted-under-the-checkout.md`,
"Sanoid's section order,
reproduced").

A value is read as Sanoid reads it:
both ends are trimmed,
the first of a repeated key wins,
and a trailing `# comment` stays part of the value,
so `autosnap = no # keep` is a non-empty string and the dataset is snapshotted.

## The pool this page names, as the machine held it

Read on this machine at 2026-11-30T05:47:54-05:00,
with `zfs list -r -o name,mountpoint,mounted zpcachyos/nosnap`:

```console
NAME                             MOUNTPOINT                  MOUNTED
zpcachyos/nosnap                 none                        no
zpcachyos/nosnap/cargo-build     ~/.cargo/build     yes
zpcachyos/nosnap/cargo-registry  ~/.cargo/registry  yes
zpcachyos/nosnap/libvirt-images  /var/lib/libvirt/images     yes
zpcachyos/nosnap/npm             ~/.npm             yes
zpcachyos/nosnap/user-cache      ~/.cache           yes
```

Six datasets stand here:
the unmounted container and the five it holds.
The one exclusion outside this subtree is `zpcachyos/ROOT/cos/varcache`,
mounted at `/var/cache`,
which the same command names
(`zfs list -H -o name,mountpoint,mounted zpcachyos/ROOT/cos/varcache`).
The eighth exclusion is `zpcachyos/nosnap/git-worktree-probe`,
a dataset under this container that the owner has not created yet.
`zpcachyos/nosnap/libvirt-images` is kept although nothing uses it,
and the owner's answer of 2026-11-30 keeps it,
because it protects the root dataset's hourlies from a future guest image at no cost.

Until 2026-11-30 the page named a ninth dataset,
`zpcachyos/nosnap/vm-builder-output`,
mounted inside the main checkout at `package/vm-builder/cli/output`.
The owner destroyed it at 05:24:32 that day,
by then empty,
because the VM builder has written to the account's cache folder since 2026-11-29.
That answer is the decision record,
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Four answers of 2026-11-30 at about 05:22",
its subsection on that dataset.
So the pool holds no dataset mounted under the checkout any more:
`package/vm-builder/cli/output` is an ordinary Git-ignored folder of the checkout.
Neither the sections of step 1 nor the markers of step 2 name that dataset.

## Workstation check at 2026-12-12T12:48:47+00:00

Codex found 25 direct hourly snapshots of `zpcachyos/ROOT/cos/home`.
The Sanoid timer was active.
The noon UTC snapshot exposed the checkout's `.git/HEAD` and `package/git-policy/cli/Cargo.toml`.
Its `AGENTS.md` matched the working copy by SHA-256.
This checks a sample on the same pool.
This check alone did not verify a restore or an independent copy.

The home section and `template_home` in `/etc/sanoid/sanoid.conf` did not set `recursive`.
The installed defaults leave it empty.
The test in `/usr/bin/sanoid` at lines 1075 to 1076 requires a true value or ZFS recursion.
A newly mounted checkout dataset needs the recursive home policy and exclusions in this procedure.
Verify a fresh snapshot of the checkout dataset itself after setup.
The existing user service points at an executable Kopia link.
Its `kopia-snapshot-all.timer` was disabled and inactive with no last trigger in the unit status.
That observation establishes neither an independent backup nor its absence.
No policy changed in this check.

### Effective guard settings at 2026-12-12T13:07:47+00:00

Codex read the unit and the script without running either.
The loaded service named `/usr/local/sbin/zfs-space-guard` directly,
with one argument including the program name,
no drop-ins,
no environment files and no dataset override.
`systemctl show` and read-only queries for the loaded unit on the system bus agreed.
The manager reported no pending reload.
Its enabled timer last fired at 13:00:02 UTC in the 13:00:14 UTC sample.
The service reported success.

The script's defaults select `zpcachyos/ROOT/cos/home` when pool use exceeds 85 percent,
keeping at least the newest matching snapshot.
Its listing uses depth 1,
its fixed match is the full dataset name immediately followed by `@autosnap_`,
and its destroy line passes one snapshot name.
A child dataset and a clone origin cannot match that selection.
This inspection does not test a deletion.

A file comparison alone describes the script and installed unit.
An override can move the selector while leaving both unchanged.
For example an effective `DATASET` naming the checkout itself would put its hourly snapshots in scope.
A read-only `GetUnit` call and property reads can check the loaded command and overrides
without starting the guard or asking for authorization.
A missing unit,
a refused read,
an unknown script or an unresolved override leaves the live scope unknown.
The decision on [lost events](../decision/cli-git-zfs-lost-event-triggers-hook-nudge-and-cost-cap.md)
keeps the check for missed events off the service bus.
The [key loader check](../../package/git-policy/cli/SPEC.md) uses a read-only query for that separate purpose.
No change to either check follows from this observation.

### Restore the tracked tree and check the independent copy at 2026-12-12T20:08:54+00:00

Note 2026-12-15T18:54:01-05:00:
`toolchain.lock.json` is today `chromapm.lock.json` (renamed 2026-12-14 in `f6f0e0ef8b`).
This record keeps the name of its time.

Codex verified a disposable restore.
The workstation move remains unapproved.
This check changed no backup schedule or dataset policy.

The local `autosnap_2026-12-12_20:00:03_hourly` snapshot recorded `main` at `626d29a0d2`.
Codex took the list of tracked paths from that commit and restored their actual working files from the snapshot.
The restore never followed symbolic links.
A separate comparison read all 38,781 paths again and matched every byte,
link target and executable flag to the snapshot.
The content and link targets totalled 954,790,373 bytes.

The comparison with Git counted 34,371 ordinary blobs,
139 executable files,
2,521 symbolic links and 1,746 Git LFS payloads.
The SHA-256 and size of each LFS payload reproduced its committed pointer.
Four working files differed from the raw Git blobs.

- The two changed IDE files and `toolchain.lock.json` matched the live edits.
- The Markdown boundary fixture under `package/linter/monochromatic-lint.fuzz` matched after CRLF normalization.

Changing an ordinary file,
an LFS payload,
an executable flag or a link target in the restore made the corresponding check fail.
This check excluded `.git`,
untracked files,
ignored data and nested datasets.
It does not exercise a pool rollback or a full system restore.

The installed Kopia configuration names a filesystem at `/mnt/pcloud/rclone`.
That mount was absent.
Codex used the configured rclone remote in a private mount namespace.
The kernel reported a read-only mount,
Kopia reported `Read-only: true`,
and automatic maintenance and actions were disabled for these reads.
The backup timer remained disabled.

Across all hosts,
`kopia snapshot list --all --show-identical --incomplete --json` listed 51 checkout records.
The query checked the exact checkout,
the account's home directory and the filesystem root.
No newer backup of those paths appeared.
The newest checkout record ended at `2026-11-09T05:04:08.860282204Z`.
Its error and ignored error counters were zero.
Codex restored `AGENTS.md` and `package/git-policy/cli/Cargo.toml` to a private folder.
Their content matched Git at `eac193b07c` byte for byte.
The private mount,
temporary configuration,
cached index and restore copies were removed.

The independent sample establishes recovery of those older files only.
It does not protect the changes since November 9.
Keep the pre-migration snapshot and the original checkout until the checks in
[the migration procedure](zfs-checkout-migration-and-boot-setup.md) pass.

### Check the saved Git objects at 2026-12-12T20:15:08+00:00

Codex checked Git separately against the same hourly snapshot.
A disposable bare repository held copies of `HEAD`,
the loose and packed refs and then the index.
The test read the saved object directory directly without alternates or lazy fetching.
It used no hooks or saved local Git configuration.
With no object directory attached,
the connectivity check failed.
A [read rule](../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md)
let Git open the saved packs while AppArmor remained in enforce mode.

`git count-objects --verbose` found nine packs with 863,693 entries and 18 loose temporary files reported as garbage.
The saved index listed 38,781 entries and no unmerged paths.
`git fsck --connectivity-only --no-reflogs --no-dangling` passed with that index and 4,196 refs.
All 19,699 distinct nonzero object IDs in 47,076 reflog entries resolved to commits.
The test read only IDs from the logs.

`git fsck --full --strict --no-dangling --no-reflogs` reported one `treeNotSorted` error.
Both the saved bytes and the hash reproduce a historical tree.
It occurs only in [reflog history][saved-tree] among the roots tested.
The replacement revision on `main` preserves all names,
modes and blob IDs.
No history was rewritten and nothing was pruned.
A strict check of the entire saved object store therefore still fails.
Check any additional error separately.

[saved-tree]: ../troubleshooting/git-policy-cli-a-pathspec-commit-after-an-add-writes-a-broken-tree.md

## Steps

1.  Read the sections the route generates,
    which are the ones below,
    and paste them into `/etc/sanoid/sanoid.conf`
    after every section they depend on.

    ```ini
    # /etc/sanoid/sanoid.conf (the sections this route decides)
    # Use yes, not zfs. Every exclusion stands after the section of each dataset above it.

    [zpcachyos/ROOT/cos/home]
      use_template = home
      recursive = yes

    [zpcachyos/ROOT/cos/varcache]
      autosnap = no

    [zpcachyos/nosnap]
      autosnap = no

    [zpcachyos/nosnap/cargo-build]
      autosnap = no

    [zpcachyos/nosnap/cargo-registry]
      autosnap = no

    [zpcachyos/nosnap/npm]
      autosnap = no

    [zpcachyos/nosnap/user-cache]
      autosnap = no

    [zpcachyos/nosnap/libvirt-images]
      autosnap = no

    [zpcachyos/nosnap/git-worktree-probe]
      autosnap = no
    ```

    The probe dataset is the eighth exclusion
    (`doc/decision/cli-git-zfs-start-probe.md`,
    "Amendments made with this record").
    It stands outside the home subtree today,
    and it is named so a later recursive ancestor cannot silently include it.
    The owner has not created it on this machine yet,
    so step 3's comparison reports it as a dataset the pool does not hold,
    until the setup that decision names makes it.
    That decision is `doc/decision/cli-git-zfs-start-probe.md`,
    at the section whose own title asks whether a setup-time probe dataset exists.

2.  Set the marker on every exclusion,
    one command per dataset:

    ```sh
    zfs set com.sun:auto-snapshot=false zpcachyos/ROOT/cos/varcache
    zfs set com.sun:auto-snapshot=false zpcachyos/nosnap
    zfs set com.sun:auto-snapshot=false zpcachyos/nosnap/cargo-build
    zfs set com.sun:auto-snapshot=false zpcachyos/nosnap/cargo-registry
    zfs set com.sun:auto-snapshot=false zpcachyos/nosnap/npm
    zfs set com.sun:auto-snapshot=false zpcachyos/nosnap/user-cache
    zfs set com.sun:auto-snapshot=false zpcachyos/nosnap/libvirt-images
    zfs set com.sun:auto-snapshot=false zpcachyos/nosnap/git-worktree-probe
    ```

    The marker does not implement Sanoid's exclusion,
    which reads only the sections above,
    so both are set.

3.  Run `git monochromatic-git-policy-cli doctor` and read `zfs: sanoid:` on standard error.
    If the route cannot name the layout,
    address that first.
    The comparison reads the plain file `/etc/sanoid/sanoid.conf`,
    the datasets in the checkout pool and the resolved directory `$HOME/.local/share/pnpm/store`.
    The mount table and the dataset tree must agree about which ZFS dataset holds that directory.
    A finding can name a section to add,
    a value to change,
    a section to move after its ancestor,
    or a `zfs set` correction.
    An unknown names the missing evidence.
    Neither result changes a setting.
    Use the guard's actual service settings and program to check its scope separately.
    The snapshot comparison cannot prove retention,
    pruning or recovery.

4.  Ask Sanoid to prove the coverage before trusting it.
    A run in simulate mode prints what it would snapshot and changes nothing:

    ```sh
    sanoid --readonly --take-snapshots --verbose
    ```

    Every dataset under `zpcachyos/ROOT/cos/home` appears,
    except the eight exclusions.

## What the space guard does and does not free

`zfs-space-guard` prunes `<dataset>@autosnap_*` of its one configured dataset
and does not descend
(`/usr/local/sbin/zfs-space-guard`,
the configured dataset and the destroy line).
The project kept that scope
(`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
"Space-pressure pruning" under "Project decisions").
The Sanoid check in `git doctor` reads the snapshot configuration and the datasets.
It does not read the guard service and its overrides.
Until it does,
verify the installed service's effective `DATASET`,
the script it runs and that script's snapshot selector separately.
With the decided settings,
the following stay outside the guard's reach.

- the hourlies of every dataset under the home dataset,
  which includes the checkout's own dataset and every clone;
- the `git-worktree-clone-origin-` snapshots a living clone pins,
  whose blocks stay for as long as the clone lives;
- every snapshot whose name does not begin `autosnap_`.

In the wrapper's scope check,
a guard that descends,
targets a different dataset or selects a prefix other than `autosnap_` is a finding.
Any such change invalidates this list.
A recursive guard could prune a child's history.
A guard moved to the checkout itself could prune the very snapshots the list says it cannot reach.
A different prefix could select snapshots outside Sanoid's rotation.

## Recheck the backup sources at 2026-12-13T08:00:55+00:00

Codex used the installed Kopia executable and the repository's configured client identity.
The [live policy and isolated controls][checkout-policy] confirm the deliberate checkout exclusion.
The service's `--all` skips a manual-only source.
A direct request still honors the wildcard that excludes every entry.
The earlier off-machine sample therefore establishes no protection for current edits.
Keep the exclusion in place.

An isolated Kopia repository restored all 38,835 working paths selected by the saved Git tree
in the home snapshot from 2026-12-13T07:00:00+00:00.
Every byte and link target matched the saved source.
This test omitted Git administration and untracked files.
The [encrypted guest test][held-origin] checked a separate fixture's registration,
working tree and root configuration while its clone pinned the origin.
The published root service mounted that same clone again after shutdown.
The guest kept its trusted records and its existing checkout dataset.

The evidence is unapproved.
The workstation check below covers dataset snapshots separately.
No current off-machine copy was created or established by this test.

[checkout-policy]: ../troubleshooting/kopia-skips-the-checkout-and-an-explicit-snapshot-restores-no-files.md
[held-origin]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md

## Workstation coverage on 2026-12-13

The [checkout cutover](zfs-checkout-migration-and-boot-setup.md#workstation-cutover-on-2026-12-13)
installed the recursive home policy and preserved the prior file at `/etc/sanoid/.before-checkout-cutover-20261213`.
Only `zpcachyos/ROOT/cos/varcache` needed a new `com.sun:auto-snapshot=false` property.
Seven other exclusions already had the value locally or by inheritance.
The timer remained enabled and active.

After removal of the approved nested duplicates,
a forced cache refresh and read-only snapshot preview named exactly the checkout and clone parent.
The snapshot-only pass made `autosnap_2026-12-13_22:25:41_hourly` on both.
A later timer pass supplied `autosnap_2026-12-13_23:00:03_hourly` on each.
Both checkout snapshots survived the next test clone's removal.
The recovery original and the separate pre-migration snapshot remain available.
The Kopia exclusion still applies.
There is no confirmed remote backup of current checkout edits.

## What this page does not cover

- The retention template's own body.
  The route keeps `use_template = home` and the project's policy for checkout underlays,
  clone snapshots and pinned origins is measured in plan step 22.
- The values a run of Sanoid 2.3.0 with a zero hourly retention prunes.
  The joined modules share of `.github/workflows/git-wrapper-zfs-worktree-tests.yml` measures them
  when it is dispatched with `suite-only=zfs_sanoid_coverage_guest`
  (or `suite-only=joined-modules` for every joined module),
  and this page ships no number from it.
