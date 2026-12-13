# Git cannot identify the commit in the hourly home snapshot

Codex verified the workstation fix at 2026-12-13T07:48:24+00:00.
This report is unapproved.
Reload and cache checks passed in this boot.
A new boot remains untested.

## Symptom

With Git `2.56.1` through `monochromatic-git-policy-cli 0.6.1-alpha.90`,
`git rev-parse --verify HEAD` reported `fatal: not a git repository` on an hourly ZFS copy.
The snapshot already held readable Git objects.
Granting individual reads exposed further failures.

- Git warned `unable to access '.git/config': Permission denied`.
- Git reported `fatal: couldn't read .git/packed-refs: Permission denied`.
- `git ls-tree` exited successfully even though AppArmor denied listing `.git/refs/`.

## Root cause

The previous local AppArmor include let Git read saved object files.
Git also checked repository metadata to interpret the saved `HEAD`.
In `/var/log/audit/audit.log` the events named `profile="git"` and `apparmor="DENIED"`.
They covered `HEAD`,
`config`,
`packed-refs` and the `refs/` directory.
The saved `HEAD` contained `ref: refs/heads/main`.
The [workload log](./cachyos-apparmor-enforcement-workload-tuning.md) records the audit event numbers.

## Verification

Run the comparison from the live checkout with the snapshot path adjusted to a retained hour.

```bash
# Monochromatic, saved checkout from the hourly home snapshot
saved="/home/.zfs/snapshot/autosnap_2026-12-13_07:00:00_hourly/$(id --user --name)/Monochromatic"
set -o pipefail
saved_commit="$(git -C "$saved" rev-parse --verify HEAD)" &&
  git -C "$saved" ls-tree --full-tree --long -r -z HEAD |
    cmp - <(git ls-tree --full-tree --long -r -z "$saved_commit")
```

Check the status of both Git commands and inspect fresh audit events for that path.
Codex compared separate manifests at `d4aa19b9736f5a3ed54bf7446aa5ba9aafce92a8`.
They were byte-identical across 38,835 entries.
Repeating the saved tree read after the directory rule produced no further matching denial.
This checks tree identity.
Working file bytes can differ from the commit.

## Verified workaround

Keep these owner reads in the installed include alongside the object rule.

```apparmor
# /etc/apparmor.d/local/git
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/HEAD r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/refs/heads/main r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/config r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/packed-refs r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/refs/ r,
```

Check the profile and reload with a fresh cache.

```bash
# /etc/apparmor.d/git
sudo --non-interactive apparmor_parser --skip-kernel-load --skip-cache --replace /etc/apparmor.d/git
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/git
sudo --non-interactive rg --fixed-strings 'git (enforce)' /sys/kernel/security/apparmor/profiles
```

The rule intentionally covers future hourly copies of this checkout on `main`.
Saved configuration may contain remote URLs and packed refs may describe other branches.
There is no grant here for writing,
executing a hook or reading every loose ref.
Remove only these lines and reload to undo the change.
The include remained `root:root` mode `0644`.

## What does not work

An object check against a supplied revision cannot show that the saved checkout identifies its own revision.
The successful listing with the directory denial also rules out relying on the exit code alone.
Do not widen this into a recursive grant for an entire saved home directory.

## Upstream filing

Nothing to add upstream.
This was local workstation profile coverage.
