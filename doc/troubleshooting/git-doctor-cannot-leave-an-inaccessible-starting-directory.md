# Git wrapper 0.6.1-alpha.73 doctor could not leave an inaccessible directory with an absolute `-C`

## Symptom

Codex saw exit 2 in a disposable CachyOS guest on 2026-12-12T12:25:04+00:00.
This record is unapproved.
An unprivileged caller had inherited a working directory it could no longer enter.
The checkout in the first nonempty `-C` argument was accessible.

```text
git monochromatic-git-policy-cli doctor: git rev-parse --path-format=absolute --git-common-dir could not start: Permission denied (os error 13)
```

## Root cause

The doctor asks for the Git common directory in `doctor_locating_the_hooks.rs`.
It passes the caller's starting directory and global flags separately.
In [the command builder][start],
`build_command` unconditionally set the child working directory to the supplied path.
Reentering an inaccessible folder by name can fail before Git reads the absolute `-C`.
Ordinary forwarding could start from the inherited directory without that extra change.

## Verification

The test used build `b9fb6c55d6` with no test switches,
on the `0.6.1-alpha.73` line.
In a disposable Linux guest run as root,
choose the absolute path of an installed wrapper,
the account that owns the test checkout,
and its absolute checkout path.
The account must lack search permission on the inherited root directory.
The default Git installation in the guest provided `/usr/bin/git`.
Keep the real executable after the wrapper on the account's `PATH`.

```bash
# Reproduce from a disposable guest root shell.
cd -- /root
runuser --user ubuntu -- /usr/bin/git -C "$checkout" rev-parse --path-format=absolute --git-common-dir
runuser --user ubuntu -- "$wrapper" -C "$checkout" rev-parse --path-format=absolute --git-common-dir
runuser --user ubuntu -- "$wrapper" -C "$checkout" monochromatic-git-policy-cli doctor
```

Both common directory queries printed the checkout's `.git` path.
The doctor alone returned the error.
From the accessible filesystem root and the checkout,
both common directory queries worked and the doctor exited zero.

## Comparison in one guest boot at 2026-12-12T12:51:21+00:00

Codex reproduced the failure with the published `0.6.1-alpha.74` executable.
From `/root` the unprivileged account got status 2 with that executable and 0 with the build of `b2daab5310`.
Both returned 0 from `/` and the checkout.
The same direct `rev-parse` worked with both wrappers and with Git from all three locations.
The fixed build also handled a configuration value ending in `-C`,
an empty directory change,
an absolute one and a relative one in order.
The clone's files and trusted records passed their checksum checks afterwards.

The [command builder][start] leaves the child in its inherited directory
only when the request names that same directory and passes Git an absolute first nonempty `-C`.
A different requested directory,
a relative first change or a command sent without the prefix still uses the requested working directory.
The old builder failed the absolute directory control while the ordinary control passed.
The Kubernetes job then passed all 65 selected tests and both Clippy configurations.

## Published comparison at 2026-12-12T13:03:50+00:00

Codex ran the x86-64 download of `0.6.1-alpha.75` beside `0.6.1-alpha.74` without changing the guest service.
Only the older executable returned 2 when the account inherited `/root`.
The released fix returned 0 there,
in the filesystem root,
in the checkout and with the mixed prefix.
Both wrappers and Git resolved the same common directory in each location.
Both trusted records and the saved files were unchanged.

## Verified workarounds

Start from an accessible directory and use an absolute checkout path.

```bash
# Run in the same disposable guest.
cd -- /
runuser --user ubuntu -- "$wrapper" -C "$checkout" monochromatic-git-policy-cli doctor
```

That changes the base for any relative paths supplied to the command.
Starting in the checkout and omitting `-C` also worked.

## What does not work

Repeating the absolute `-C` invocation from the inaccessible directory still failed.
The mounted ZFS worktree and both saved identities passed their separate checks throughout.
Changing mount settings would not address the failed child start.

## Upstream filing

This repository owns the command builder.
The comparison with the system Git executable does not call for an upstream report.

[start]: ../../package/git-policy/cli/src/running_the_real_git_program/the_decisions_records_and_answer_of_one_git_step/transaction_git_step_about_to_start.rs
