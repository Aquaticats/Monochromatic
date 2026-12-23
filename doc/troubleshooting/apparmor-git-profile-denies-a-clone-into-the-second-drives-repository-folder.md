# Git 2.56.1 cannot clone into `/mnt/encrypted/repository` under this workstation's AppArmor `git` profile

## Symptom

A clone into the second drive's folder for repositories stopped at once:

```text
fatal: could not create work tree dir 'linux-corecycler': Permission denied
```

The account owns `/mnt/encrypted/repository` with mode `0700`,
and the drive is mounted read-write,
so file permissions do not explain the refusal.

## Root cause

`/etc/apparmor.d/git` confines `/usr/bin/git` to the folders it names.
It names project folders through `@{user_projects_dirs}`,
and `/etc/apparmor.d/local/git` adds others,
among them `/mnt/encrypted/temp/agent`.
No rule named `/mnt/encrypted/repository`.
`/var/log/audit/audit.log` has the refusal:

```text
apparmor="DENIED" operation="mkdir" class="file" profile="git" name="/mnt/encrypted/repository/linux-corecycler/" comm="git" requested_mask="c" denied_mask="c" fsuid=1000 ouid=1000
```

The Git wrapper on `PATH` is not the cause:
it runs unconfined and starts `/usr/bin/git`,
which gets the profile by its path.

## Verification

Versions under test:
`apparmor 5.0.2-2`,
`apparmor.d 0.4918.0-2` and `git 2.56.1-2`.

```bash
# host shell
cd /mnt/encrypted/repository
git clone https://github.com/Daaboulex/linux-corecycler.git
git init /mnt/encrypted/apparmor-refusal-check
```

### Patterns that fail

- The clone before the rules were loaded,
  with the message in section `Symptom`.
- `git init` in a new folder directly under `/mnt/encrypted`,
  which no rule names,
  after the rules were loaded:
  `fatal: cannot mkdir /mnt/encrypted/apparmor-refusal-check-2026-12-23: Permission denied`,
  with its own line in the audit log.

### Patterns that work

- The same clone after the rules were loaded:
  exit 0,
  and `git status` reports a clean `main`.
- `git init`,
  `git add`,
  `git commit` and `git gc` in a new repository there:
  exit 0.

## Verified workarounds

The owner requested "Widen apparmor.".
The rules are the profile's own three for project folders,
repeated for this folder in the local file,
and were first loaded at 2026-12-23T15:44:40-05:00:

```text
# /etc/apparmor.d/local/git
owner /mnt/encrypted/repository/ rw,
owner /mnt/encrypted/repository/** rwlk -> /mnt/encrypted/repository/**,
owner /mnt/encrypted/repository/**/.git/hooks/* rix,
```

```bash
# host shell
sudo --non-interactive apparmor_parser --skip-kernel-load --skip-read-cache /etc/apparmor.d/git
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/git
```

The file from before the rules is
`/etc/apparmor.d/local/git.before-the-second-drives-repository-folder-rule-2026-12-23`.

Tradeoffs:
Git may now read,
write,
lock and link everything the account owns under `/mnt/encrypted/repository`,
and may start a repository's own hooks there.
The hook rule has not been exercised:
the Git wrapper starts Git with `core.hooksPath=/dev/null/cli-git-no-hooks`,
so a hook runs only when a program starts `/usr/bin/git` without the wrapper.
The rest of `/mnt/encrypted` stays refused.

## What does not work

- Changing the folder's owner or mode.
  Both already allow the account to write.
- Cloning directly into `/mnt/encrypted`.
  The audit log has the same refusal for `/mnt/encrypted/linux-corecycler/`.

## Upstream filing decision

Nothing to file:
the missing grant is for a folder only this workstation has.

1.  **Is it really upstream's fault?**
    No.
    The profile confines Git to the folders it names,
    as it is meant to.
2.  **Can upstream fix it?**
    Not reached,
    because the fault is not upstream's.
3.  **Are they supporting this use case?**
    Not reached.
4.  **Would the repo welcome our contribution?**
    Not reached.
5.  **Will they likely fix it?**
    Not reached.
6.  **Have we prototyped a minimal fix?**
    The local rules are the whole fix,
    and they are loaded.

`.out-of-scope/` has no entry for AppArmor.
