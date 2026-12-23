# Git 2.98.0 in a rootless Podman container cannot open a checkout in `/home/tester` or make a repository under `/tmp` under the host's AppArmor `git` profile

## Symptom

A container that builds and tests OdyTTY keeps the clone in its own user's home,
`/home/tester/odytty`.
Git answered as if there were no repository:

```text
fatal: not a git repository (or any of the parent directories): .git
```

Two of OdyTTY's tests in `tests/provenance.rs` make a repository in a temporary folder,
and failed with:

```text
/tmp/otl-gsmeitdc/odytty-prov-config22685-0-131867/.git: Permission denied
```

The folder `.git` was in the clone,
and the user that ran Git owned every folder named here,
so nothing inside the container explains either message.

## Root cause

A rootless Podman container's processes are unconfined on this workstation,
so a program they start gets a host profile by its path.
`/etc/apparmor.d/git:16` attaches the `git` profile to `/usr/bin/git`,
also inside the container.
The profile names the folders Git may use,
and no rule named `/home/tester` or these folders under `/tmp`.
`/var/log/audit/audit.log` has the refusals of the probe in section `Verification`:

```text
apparmor="DENIED" operation="open" profile="git" name="/home/tester/odytty/.git/HEAD" requested_mask="r"
apparmor="DENIED" operation="mkdir" profile="git" name="/tmp/otl-probe/a/.git/" requested_mask="c"
apparmor="DENIED" operation="mkdir" profile="git" name="/tmp/odytty-prov-probe/.git/" requested_mask="c"
```

Git reports a `HEAD` it may not open as a missing repository,
which is why the first message does not mention permission.

The log held nothing for the first failures,
because auditd had stopped writing it when the drive was full
([the auditd record](auditd-stays-silent-after-a-full-drive-until-told-to-resume.md)).
Its silence was no evidence until `auditctl --signal resume`.

## Verification

Versions under test:
`apparmor 5.0.2-2`,
`apparmor.d 0.4918.0-2`,
`podman 6.2.1-1.1`,
and Git 2.98.0 in an image built on `docker.io/cachyos/cachyos-v4:latest` as pulled on 2026-12-22,
whose user `tester` has the user ID 1000 and owns a clone in `/home/tester/odytty`.

```bash
# inside the container, as tester
cd /home/tester/odytty
git ls-files | wc --lines
mkdir --parents /tmp/otl-probe/a /tmp/odytty-prov-probe /tmp/ungranted-probe
git init --quiet --template= /tmp/otl-probe/a
git init --quiet --template= /tmp/odytty-prov-probe
git init --quiet --template= /tmp/ungranted-probe
python3 scripts/production-file-guard.py --baseline scripts/production-file-baseline.tsv
```

### Patterns that fail

- Every line of the probe before the rules were loaded:
  `git ls-files` listed nothing,
  each `git init` exited 1,
  and the guard,
  which calls `git ls-files`,
  exited 2.
- `/tmp/ungranted-probe`,
  which no rule names,
  after the rules were loaded:
  `/tmp/ungranted-probe/.git: Permission denied`,
  and the one new denial in the audit log.

### Patterns that work

- The clone in `/home/tester/odytty` after the rules were loaded:
  `git ls-files` listed the tree and the guard exited 0.
- `/tmp/otl-probe/a` and `/tmp/odytty-prov-probe` after the rules were loaded:
  `git init` exited 0.

## Verified workarounds

The owner requested "Widen apparmor.".
Rules in the profile's local file,
loaded at 2026-12-23T15:15:39-05:00:

```text
# /etc/apparmor.d/local/git
owner /home/tester{,/**} rwlk -> /home/tester{,/**},
owner @{tmp}/otl-*{,/**} rwlk -> @{tmp}/otl-*{,/**},
owner @{tmp}/odytty-*{,/**} rwlk -> @{tmp}/odytty-*{,/**},
```

```bash
# host shell
sudo --non-interactive apparmor_parser --skip-kernel-load --skip-read-cache /etc/apparmor.d/git
sudo --non-interactive apparmor_parser --replace --skip-read-cache --write-cache /etc/apparmor.d/git
```

The file from before the rules is
`/etc/apparmor.d/local/git.before-the-container-test-home-rule-2026-12-23`.

Tradeoffs:
Git may now read,
write,
lock and link what its own user owns under those folders,
in every container and on the host.
`/home/tester` does not exist on the host.
The two `/tmp` patterns do apply to the host's own `/tmp`.
The rules let Git start no program from there,
so a repository hook in those folders still has no grant.
A container user with another name still needs its own rule.

## What does not work

- Moving the clone to `/checkout`,
  which the profile already names.
  It gets Git past the refusal and leaves `/home/tester` refused for the next container.
- Reading an empty audit log as "AppArmor denied nothing" without looking at its last write time.

## Upstream filing decision

Nothing to file:
the missing grant is in this workstation's own profile file.

1. **Is it really upstream's fault?**
   No.
   The profile confines Git to the folders it names,
   as it is meant to.
2. **Can upstream fix it?**
   Not reached,
   because the fault is not upstream's.
3. **Are they supporting this use case?**
   Not reached.
4. **Would the repo welcome our contribution?**
   Not reached.
5. **Will they likely fix it?**
   Not reached.
6. **Have we prototyped a minimal fix?**
   The local rules are the whole fix,
   and they are loaded.
