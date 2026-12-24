# AppArmor's `git` profile on CachyOS stops `git send-email` before Perl can load its modules

Mended on this workstation at 2026-12-24T17:01:50-05:00.

## Symptom

Git 2.56.1:

```text
# git send-email --dry-run --to=trial@example.invalid --smtp-server=localhost <file>
Can't locate strict.pm:   /usr/share/perl5/core_perl/strict.pm: Permission denied at /usr/lib/perl5/5.44/core_perl/Config.pm line 9.
BEGIN failed--compilation aborted at /usr/lib/git-core/git-send-email line 3.
```

`perl -e 'use strict'` in the same shell works.

## Root cause

`/etc/apparmor.d/git` attaches its profile `git` to `/usr/lib/git-core/git-*`,
`git-send-email` among them,
which is a Perl program.
Nothing in the profile or in `/etc/apparmor.d/local/git` granted reading Perl's modules.
`/var/log/audit/audit.log` had it at the same second:

```text
# /var/log/audit/audit.log, one record, shortened
apparmor="DENIED" operation="open" profile="git" name="/usr/share/perl5/core_perl/strict.pm" comm="git-send-email" requested_mask="r"
```

## Verified workaround

One line at the end of `/etc/apparmor.d/local/git`,
then `apparmor_parser --replace /etc/apparmor.d/git`:

```text
# /etc/apparmor.d/local/git
include <abstractions/perl>
```

What it opens:
programs that run under the `git` profile may read Perl's modules and start `perl`,
which then runs under the same profile.
To undo it,
put back `/etc/apparmor.d/local/git.before-send-email-2026-12-24` and load the profile again.

## Verification

- On the workstation the dry run starts and asks for an address as it should.
- The whole way was tried in a container of `cachyos/cachyos-v4`,
  whose `/usr/bin/git` runs under the workstation's profile,
  with `perl-io-socket-ssl` and `perl-authen-sasl`
  and a small mail server inside the container that speaks TLS and asks for a password.
  A report and a patch with `--cc-cmd` and `--in-reply-to` both ended `Result: 250`.
  The server had the right password and both recipients.
- The profile lets Git write only in the folders it names.
  A clone in another one ends with `fatal: cannot mkdir`;
  `~/Projects` is one that works.
- A certificate named by `sendemail.smtpSSLCertPath` outside the folders the profile names cannot be read.
  Certificates in the system's store can.

## What does not work

Starting `git-send-email` by its own path:
the profile attaches to that path too.

## Upstream filing decision

Nothing was filed.
The profile comes from [`roddhjav/apparmor.d`](https://github.com/roddhjav/apparmor.d).
On 2026-12-24 its `apparmor.d/profiles-g-l/git` at `5c86da22a0b4` named neither Perl nor `send-email`,
and `gh search issues` and `gh search prs` there for `send-email` and `git perl` found no report of it.
The checks a filing needs were not made,
because the local line is enough here.
