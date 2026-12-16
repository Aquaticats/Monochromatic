# Git doctor reports a changed boot service on a fresh install

## Symptom in the encrypted guest on 2026-12-12T09:03:25+00:00

Codex tested `git monochromatic-git-policy-cli doctor` on a disposable checkout on an encrypted ZFS dataset.
The `0.6.1-alpha.70` wrapper reported `zfs: service-unit: finding: installed-file`
for line 4 of `/etc/systemd/system/reconcile-git-worktree-clone-mounts.service`.
That line read `Wants=zfs-mount.service`,
just as the installer's `--print` output showed.
The report expected `Requires=zfs-load-key@…service` instead.
No loader for that dataset was installed.

The same report included `zfs: zed-wiring: finding: enablement`.
In the guest,
`systemctl is-enabled zfs-zed.service` answered `enabled`
and `systemctl is-active zfs-zed.service` answered `active`.
Those commands check different things.
The first finding concerns the installed boot plan.
The second concerns how the ZFS Event Daemon (ZED) is enabled.

## Reproduce and diagnose

Run these read-only commands in the disposable checkout after installing the boot plan.

```sh
# In the checkout as its owner
git monochromatic-git-policy-cli doctor
systemctl cat reconcile-git-worktree-clone-mounts.service
systemctl cat zfs-zed.service
systemctl is-enabled zfs-zed.service
systemctl is-active zfs-zed.service
```

Compare the service file with the installer output for that checkout.
Look for an actual key-loading service for its encryption root.
The presence of an encryption root alone says nothing about installed systemd units.
In this guest the ZED service declares `WantedBy=zfs.target`.
The link in `/etc/systemd/system/zfs.target.wants/` resolves to the installed `zfs-zed.service`.

## Cause and correction

The wrapper derived a systemd service from the dataset name without checking the machine.
At `8eeaf7b8bd` it gained a read-only `GetUnitFileState` query to the system manager.
A missing or masked unit gives no usable loader.
A static or disabled unit can still be named as a dependency.
An unreadable answer leaves the check unknown.
Commit `e45a5e94a1` handled the typed bus error for an absent file.
Calling that reader from inside the runtime used by Git then returned a connection error about waiting inside itself.
Commit `bdf98ccd9b` completed the Git reads before calling the system reader.

Commit `88e564c7fa` checks the installed service's identity through the links in
`zfs.target.wants` and `multi-user.target.wants`.
A dangling link,
a plain file or a link to a different unit cannot establish enablement.
The report makes no claim about the running daemon.

There is a separate case when a loader exists.
Codex installed a temporary static template in the guest under `/run/systemd/system`.
It had an unsatisfied condition and remained inactive.
The installer still printed exactly the gate without key dependencies.
The old comparison again blamed a changed file.
Commit `eecad30d40` checks the file against the installer output
or the exact plan with the key dependency.
It checks the actual ordering separately.
A real difference in another line still gets the file diagnostic.

## Action and limits

Run the corrected wrapper.
A `key-unit` finding on an unchanged gate calls for checking boot order with the named loader.
Writing the same installer output again cannot add that ordering.
For an unknown result check the system bus and rerun the command.
Consult the [boot runbook](../runbook/zfs-checkout-migration-and-boot-setup.md)
before changing a working boot configuration.
Do not enable ZED solely to clear an old report.
Enabling ZED also runs the machine's other installed event handlers.

The absent-loader case and both enablement links were exercised in controls.
The guest confirmed the `zfs.target` link and the report with the loader missing.
All 397 selected library controls passed after the comparison changed.
Both Clippy configurations and all 28 focused boot controls passed at `151ac60a74`.
The template tests concern availability and ordering only.
They do not measure how a real loader obtains a key.
The defect was in the wrapper.
No upstream report was filed.
This record is unapproved.
