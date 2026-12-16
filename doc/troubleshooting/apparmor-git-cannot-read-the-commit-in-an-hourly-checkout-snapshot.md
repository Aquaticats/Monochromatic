# Git cannot identify the commit in the hourly home snapshot

Codex verified the saved commit read at 2026-12-13T07:48:24+00:00
and extended it to connectivity checks at 2026-12-13T20:10:40+00:00.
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

### Linked worktree connectivity at 2026-12-13T20:10:40+00:00

The original metadata grant let Git identify the commit.
With the same grant,
the connectivity check stopped at `fatal: .git/index: index file open failed: Permission denied`.
Git also reads the saved reference and log directories,
worktree indexes and the files connecting the worktrees to the shared repository.
Check Git's exit and the audit records for its process even if the output only lists dangling objects.

```bash
# Monochromatic, use the retained hourly checkout in the saved variable
/usr/bin/git --no-optional-locks -C "$saved" fsck --connectivity-only --no-progress
```

After the permanent change,
Codex saw exit zero for both retained hours.
Each complete tree manifest matched the live store at its own saved commit.

- At 2026-12-13T20:00:05+00:00 the saved commit `4b1c3ec8a8` had 38,923 entries.
- At 2026-12-13T19:00:00+00:00 the saved commit `f7aaf50e66` had 38,917 entries.

Both checks listed only dangling objects.
There were no new audit denials for either process.
The same comparison read the saved copies of `AGENTS.md`,
the Git and Cargo package manifests and the migration runbook byte for byte against each commit.
This checks connectivity and selected file contents.
A complete restore and a separate copy outside this pool remain unverified.

## Verified workaround

Keep these owner reads in the installed include alongside the object rule.

```apparmor
# /etc/apparmor.d/local/git
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/ r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/{HEAD,ORIG_HEAD,AUTO_MERGE,config,index,packed-refs} r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/{refs,logs}/{,**} r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/worktrees/{,*/} r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/worktrees/*/{HEAD,ORIG_HEAD,AUTO_MERGE} r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/worktrees/*/{index,gitdir,commondir} r,
owner /home/.zfs/snapshot/autosnap_????-??-??_??:??:??_hourly/user/Monochromatic/.git/worktrees/*/{refs,logs}/{,**} r,
```

Check the profile and reload with a fresh cache.

```bash
# /etc/apparmor.d/git
sudo --non-interactive apparmor_parser --skip-kernel-load --skip-read-cache /etc/apparmor.d/git
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache --show-cache /etc/apparmor.d/git
sudo --non-interactive rg --fixed-strings 'git (enforce)' /sys/kernel/security/apparmor/profiles
```

The added reads cover only the owner's Git metadata in hourly snapshots of this checkout.
Loose references and logs can reveal other branch names,
commit messages and author addresses.
The indexes and pointers can name other worktrees and files.
There is no added permission to write or execute a hook.
The include remained `root:root` mode `0644`.
To undo the connectivity extension,
replace the metadata block with the saved commit rules recorded at 2026-12-13T07:48:24+00:00 in the
[workload log](./cachyos-apparmor-enforcement-workload-tuning.md).
Keep the object rule and all unrelated changes.
Repeat the parser checks and reload.

## What does not work

An object check against a supplied revision cannot show that the saved checkout identifies its own revision.
The successful listing with the directory denial also rules out relying on the exit code alone.
Do not widen this into a recursive grant for an entire saved home directory.

## Upstream filing

Nothing to add upstream.
This was local workstation profile coverage.
