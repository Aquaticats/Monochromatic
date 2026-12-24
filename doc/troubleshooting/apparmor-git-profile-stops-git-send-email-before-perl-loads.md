# AppArmor's `git` profile on CachyOS stops `git send-email` before Perl can load its modules

## Symptom

2026-12-24T16:34 (-05:00),
Git 2.56.1,
this workstation,
a throwaway clone under `~/temp/agent`:

```text
# git send-email --dry-run --confirm=never --to=trial@example.invalid --suppress-cc=all --smtp-server=localhost <file>
Can't locate strict.pm:   /usr/share/perl5/core_perl/strict.pm: Permission denied at /usr/lib/perl5/5.44/core_perl/Config.pm line 9.
BEGIN failed--compilation aborted at /usr/lib/git-core/git-send-email line 3.
```

`perl -e 'use strict'` in the same shell works.

## Root cause

Inferred,
not read from the audit log (`/var/log/audit/` is not readable to the account that saw this):
`/etc/apparmor.d/git` attaches its profile `git` to `/usr/lib/git-core/git-*`,
`git-send-email` among them,
and nothing in it or in `/etc/apparmor.d/local/git` grants reading Perl's modules.

## Verification

The same command from a Git built in a container,
where no host profile attaches,
ends `Result: OK`.

## Workarounds

None applied:
widening the profile is a change of the host,
in `/etc/apparmor.d/local/git`,
for the session that started this work to make
and record in [the tuning record](cachyos-apparmor-enforcement-workload-tuning.md).
A rule likely to do it,
not tried:

```text
# /etc/apparmor.d/local/git
include <abstractions/perl>
```

## What does not work

Nothing else was tried.

## Upstream filing decision

Not for upstream yet:
the denial is not confirmed from the audit log,
and the profile's own project was not searched.
