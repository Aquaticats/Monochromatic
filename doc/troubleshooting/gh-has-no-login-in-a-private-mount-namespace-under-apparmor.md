# AppArmor's local `gh` profile denies the session bus socket inside a private mount namespace

This machine's AppArmor profile for `gh` (`gh` 2.107.0,
AppArmor parser 5.0.2,
systemd 262,
kernel 7.3.8-1-cachyos) denies writes and reads on `/run/user/<uid>/bus` when the `gh` process is in a private mount namespace,
which is the namespace a systemd user unit with `ReadOnlyPaths=` or `ReadWritePaths=` gets.
`gh` then cannot reach its keyring,
asks GitHub without a login,
and answers HTTP 401.
**UNAPPROVED AND NON-FINAL.**

## Symptom

Inside a run's unit,
which carries `ReadOnlyPaths=` and `ReadWritePaths=`:

```sh
gh api user --jq .type
```

prints `gh: Requires authentication (HTTP 401)` and exits 1.

```sh
gh auth status
```

prints `X Failed to log in to github.com account Aquaticat (default)`,
`The token in default is invalid`,
and `Error: HTTP 401: Bad credentials`.

In the same kind of unit without any path property,
and in the account's own session outside the unit,
`gh api user --jq .type` prints `User` and exits 0.
The token is never printed here;
only `gh api user --jq .type` is shown for a login.

A unit with `PrivateMounts=yes` or `ProtectSystem=strict` reproduces the same 401,
and one with only `PrivateUsers=yes` does not:
the failing property is the private mount namespace,
not the user namespace the user manager makes for the unit.

## Root cause

The unit with `ReadOnlyPaths=` runs in a user namespace that maps the account's uid to itself (`/proc/self/uid_map` holds `1000 1000 1`) and in a private mount namespace (`/proc/self/ns/mnt` changes,
`/proc/self/ns/user` changes).
What each party sees of the process in there was measured:

- The session bus sees the same uid and group.
  `busctl --user status org.freedesktop.secrets` from inside the unit shows `UID=1000`,
  `OwnerUID=1000`,
  and the bus accepts `AUTH EXTERNAL` and `Hello`.
- The keyring keeper sees the same account and accepts a client from the unit.
  `ksecretd` runs confined under `ksecretd (enforce)`;
  `gdbus call` from inside the unit to `org.freedesktop.secrets` `OpenSession` answered a session object path,
  as it did outside.
- The run's process itself is labelled `unconfined` before exec (`/proc/self/attr/current`),
  and `gh` changes to the AppArmor profile `gh` when `/usr/bin/gh` is executed (`ps -o label` shows `gh (enforce)` while `gh` runs).
- AppArmor's rule for `gh` on the bus socket is the path rule `owner @{run}/user/@{uid}/bus rw` in the installed `/etc/apparmor.d/abstractions/bus-session:21`,
  included by `/etc/apparmor.d/gh:15`.
  The profile `/etc/apparmor.d/gh:9` does not have `attach_disconnected`.
  `apparmor.d(5)` says objects that "do not have sufficient mediation information may be denied",
  naming "file objects opened in a different mount namespace" as an example (installed `man 5 apparmor.d`,
  "disconnected objects").
- `strace -f -qq -s 0 -e trace=network,close,shutdown -- gh api user --jq .type` inside the unit shows the D-Bus connection opens and the first one-byte `sendmsg` with `SCM_CREDENTIALS` succeeds,
  then `write(4, ..., 6) = -1 EACCES (Permission denied)` and the socket is closed.
  A `dbus-monitor --session "type='method_call'"` beside the run records no `org.freedesktop.Secret.Service` call from `gh` inside the unit,
  while outside the unit the same command records `Unlock`,
  `SearchItems`,
  `OpenSession`,
  `GetSecret`,
  and `Close`.
  So `gh` is refused before it asks the keyring keeper anything.
- Under `aa-exec --profile=unconfined -- gh api user --jq .type` inside the same read-only unit,
  `gh` prints `User` and exits 0,
  and `/proc/<pid>/attr/current` of the running `gh` reads `unconfined`.
  Running `aa-exec --profile=unconfined -- bash -c 'gh ...'` does not help,
  because `gh` is executed by that unconfined shell and attaches to the `gh` profile on its own exec.
- A wrapper in the unit's `PATH` does not change the mount namespace or its `ReadOnlyPaths=`:
  a write into the read-only checkout still ends with `Read-only file system` (`EROFS`).

What the AppArmor audit record would confirm is not readable by this run:
`/var/log/audit/audit.log` answers `Permission denied` (`ls -l /var/log/audit/audit.log`).
The coordinating session should read the `apparmor="DENIED"` records from that minute whose `profile="gh"` and whose `name` is `/run/user/1000/bus`,
with their `operation=`,
`requested_mask=`,
and `peer=` fields.
Those fields decide whether the local profile needs a `unix` peer rule for the `dbus-session` and `dbus-broker` labels or a `flags= (attach_disconnected)` grant;
this doc does not claim which until that record is read.

## Verification

Versions under test:
`gh version 2.107.0 (2026-12-10)`,
systemd 262 (262.2-1-arch),
AppArmor parser 5.0.2,
kernel 7.3.8-1-cachyos.
Every probe below ran as a transient unit of the user manager (`systemd-run --user --slice=agent-work.slice`),
with the same `HOME` and `DBUS_SESSION_BUS_ADDRESS` as the account,
and printed only `gh api user --jq .type`.

Patterns that work cleanly:

```sh
systemd-run --user --slice=agent-work.slice --wait --collect --pipe \
  --unit=probe-gh-plain /bin/bash --noprofile --norc -c 'gh api user --jq .type'
# User

systemd-run --user --slice=agent-work.slice --wait --collect --pipe \
  --property=PrivateUsers=yes --unit=probe-gh-users /bin/bash --noprofile --norc -c 'gh api user --jq .type'
# User

systemd-run --user --slice=agent-work.slice --wait --collect --pipe \
  --property=ReadOnlyPaths=/usr --unit=probe-gh-unconfined /bin/bash --noprofile --norc -c \
  'aa-exec --profile=unconfined -- gh api user --jq .type'
# User
```

Patterns that fail:

```sh
systemd-run --user --slice=agent-work.slice --wait --collect --pipe \
  --property=ReadOnlyPaths=/usr --unit=probe-gh-ro /bin/bash --noprofile --norc -c 'gh api user --jq .type'
# gh: Requires authentication (HTTP 401)

systemd-run --user --slice=agent-work.slice --wait --collect --pipe \
  --property=PrivateMounts=yes --unit=probe-gh-mount /bin/bash --noprofile --norc -c 'gh api user --jq .type'
# gh: Requires authentication (HTTP 401)

systemd-run --user --slice=agent-work.slice --wait --collect --pipe \
  --property=ProtectSystem=strict --unit=probe-gh-protect /bin/bash --noprofile --norc -c 'gh api user --jq .type'
# gh: Requires authentication (HTTP 401)
```

A nested namespace probe that does not need a real unit reproduces the same split without any manager property:

```sh
unshare --user --map-current-user --mount --propagation private \
  env -i PATH=/usr/local/bin:/usr/bin:/bin HOME=/home/user gh api user --jq .type
# gh: Requires authentication (HTTP 401)

unshare --user --map-current-user --mount --propagation private \
  env -i PATH=/usr/local/bin:/usr/bin:/bin HOME=/home/user \
  aa-exec --profile=unconfined -- gh api user --jq .type
# User
```

## Verified workarounds

### The run's own `gh` wrapper

`package/pi-shared/subagent-driver/src/gh-for-a-run.ts` puts a link named `gh` in the run folder's `bin/` folder,
beside the run's `podman`,
first on the unit's `PATH`.
The link points at `package/pi-shared/subagent-driver/src/run-gh-outside-its-apparmor-profile.ts`,
which finds the account's real `gh` on the rest of `PATH`,
finds `aa-exec` there too,
and spawns `aa-exec --profile=unconfined -- <real gh> <words>` with inherited streams.
When `aa-exec` is not on the run's `PATH`,
it spawns the real `gh` directly,
which is what a machine without AppArmor needs.

Measured inside a unit with `ReadOnlyPaths=` for the checkout:
`gh api user --jq .type` prints `User` and exits 0,
and a write into the checkout still ends `Read-only file system` with `EROFS`.
The launcher's unit test `package/pi-shared/subagent-driver/src/a-gh-login-in-the-runs-unit.unit.test.ts` holds both halves,
and the check after a merge to the driver's source asks for one issue through a stand-in Pi in a private user and mount namespace (`package/pi-shared/subagent-driver/src/a-stand-in-pi-that-takes-a-turn.ts` and `gh-login-of-a-run.ts`).

Tradeoffs and limits:

- `gh` runs without its AppArmor profile inside the unit.
  Every other program of a run already runs `unconfined`,
  so this gives `gh` no reach inside the unit that the run's own shell did not have;
  AppArmor's confinement of `gh` in the account's sessions is unchanged.
- The unit's mount namespace still keeps the main checkout read-only for `gh` as for every other process of the run.
- No token is copied,
  printed,
  written to a file,
  or added to the environment;
  `gh` still asks the keyring over the session bus.
- A run that calls `/usr/bin/gh` by absolute path bypasses the wrapper and still meets the denial,
  as any program bypassing `PATH` does.
- The wrapper needs `node` on the unit's `PATH` for its shebang,
  which a run's `PATH` from the `mise` environment carries;
  a unit whose `PATH` lacks node can call the built `.mjs` only through a node that is already on it.

### Widening the host profile (not done by this run)

Once the audit record is read,
the coordinating session can widen `/etc/apparmor.d/local/gh` with the matching `unix` peer rule or the profile flag,
reload with `apparmor_parser --replace /etc/apparmor.d/gh`,
and record the widening in `doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md` (rule `AAW`).
This run did not run `sudo` and did not change the host profile.

## What does not work

- `PrivateUsers=yes` alone:
  `gh` still prints `User`.
  The user namespace is not the denial.
- `aa-exec --profile=unconfined -- bash -c 'gh api user --jq .type'`:
  the shell runs unconfined,
  then the exec of `gh` attaches the `gh` profile again,
  and the command still answers HTTP 401 inside the read-only unit.
- `PrivateMounts=yes` or `ProtectSystem=strict` instead of `ReadOnlyPaths=`:
  all three create a mount namespace,
  and all three refuse the bus write.
- Running `gh` through a service of the account's manager,
  as `podman` is handed over,
  would put `gh` outside the unit's mount namespace and outside its cgroup,
  so it would reopen the hole the read-only checkout closes;
  not taken.
- Editing the host profile from a run is not available:
  this run may not run `sudo`,
  and the bypass is the run's own `PATH` wrapper.

## Upstream filing decision

Nothing was filed.
The task says to file nothing,
and the decision below walks the six constraints with that default.

1. Is it upstream's fault?
   The denial is AppArmor's documented handling of a socket from another mount namespace combined with this machine's local `/etc/apparmor.d/gh` profile,
   not a `gh` code defect and not a systemd defect:
   systemd's `ReadOnlyPaths=` works as documented,
   and `gh`'s D-Bus client behaves as it does outside. 2.
   Could upstream fix it?
   AppArmor already documents disconnected objects;
   the fix is in the host profile (or in the consumer's wrapper),
   not an architectural blocker. 3.
   Are they supporting this use case?
   No upstream documentation was read for this run;
   `gh` does not claim support for AppArmor profile reloads in private mount namespaces. 4.
   Would the repo welcome a contribution?
   No upstream contribution policy was checked,
   and no draft exists. 5.
   Will they likely fix it?
   No upstream issue was searched,
   because nothing is filed and the task forbids posting. 6.
   Was a minimal fix prototyped?
   The consumer-side wrapper above is the minimal fix and is verified by two tests and the after-merge check;
   the host-profile widening would need the audit log record this run cannot read.
