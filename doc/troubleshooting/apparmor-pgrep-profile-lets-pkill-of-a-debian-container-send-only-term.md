# apparmor.d 0.4918.0 lets pkill in a Debian or Ubuntu container send only TERM, because pkill is a link to pgrep there

Measured on 2026-12-23 with apparmor.d 0.4918.0-2,
AppArmor 5.0.2 and `docker.io/library/ubuntu:26.04` under rootless Podman.

## Symptom

In the container,
as its root,
against a program the same root had started:

```text
pkill: killing pid 32 failed: Permission denied
```

`pkill` ends with status 1 and the program goes on.
The shell's own `kill -KILL` ends the same program.
The audit log held no line about it.

## Root cause

A container's program runs under the host profile whose path it matches.
In Debian's `procps` `/usr/bin/pkill` is a link to `pgrep`,
so the kernel attaches the profile `pgrep`,
which may send one signal:

```text
# /etc/apparmor.d/pgrep
signal send set=term,
```

On Arch `pkill` is matched by a profile of its own,
which has `signal send,` and `capability kill,`.

"Permission denied" is `EACCES`.
A signal refused for the user it comes from answers `EPERM`,
"Operation not permitted",
so the words alone point to a security module.

## Verification

```sh
# run from anywhere
podman run --rm docker.io/library/ubuntu:26.04 bash -c '
  apt-get update > /dev/null 2>&1; apt-get install -y procps > /dev/null 2>&1
  ls -l /usr/bin/pkill; sleep 60 & pkill -KILL -x sleep; echo "pkill $?"'
```

- Refused before the rule:
  `pkill -KILL -x sleep` and `pkill -KILL sleep`,
  status 1 both times.
- Worked before the rule:
  `kill -KILL <pid>` of bash.
- Works with the rule:
  `pkill -KILL -x sleep`,
  status 0.

## Verified workaround

```text
# /etc/apparmor.d/local/pgrep
signal send,
capability kill,
```

It costs what the profile of `pkill` already allows:
`pgrep` may send any signal,
which on Arch it never does.

## What does not work

- Starting the container with other rights:
  the profile is chosen by the program's path on the host's list,
  not by the container.

## Upstream filing decision

Nothing is filed.

1. **Is it really upstream's fault?**
   In part:
   the profile of `pgrep` is right for Arch and too narrow for Debian,
   which apparmor.d supports too.
2. **Can upstream fix it?**
   Yes,
   with the rule of this page.
3. **Are they supporting this use case?**
   Not looked up for programs in containers.
4. **Would the repo welcome our contribution?**
   Not looked up.
5. **Will they likely fix it?**
   Not looked up.
6. **Have we prototyped a minimal fix?**
   The local rule is the whole fix,
   and it is loaded.

`.out-of-scope/` has no entry for AppArmor.
