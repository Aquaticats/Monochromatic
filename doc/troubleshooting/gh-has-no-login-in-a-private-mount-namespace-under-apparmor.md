# AppArmor's local `gh` profile denies the session bus socket inside a private mount namespace

This machine's own AppArmor profile for `gh` (`gh` 2.107.0,
AppArmor parser 5.0.2,
systemd 262,
kernel 7.3.8-1-cachyos) refuses the
connect to `/run/user/<uid>/bus` when the `gh` process is in a private mount namespace,
which is the namespace a systemd user unit
with `ReadOnlyPaths=` or `ReadWritePaths=` gets.
`gh` cannot reach its keyring,
asks GitHub without a login,
and answers HTTP 401.
The remedy is to widen the profile with a reattached path for that socket,
not to run `gh` outside its profile.
The change was made on the workstation on 2026-12-16 at 17:58:28-05:00,
after the owner answered "Change it now (Recommended)".

## Symptom

Inside a run's unit,
which carries `ReadOnlyPaths=` and `ReadWritePaths=`:

```sh
gh api user --jq .type
```

prints `gh: Requires authentication (HTTP 401)` and exits 1.
The same command prints `User` and exits 0 in a unit without a path
property and in the account's own session outside the unit.

The same denial on this workstation is reproducible without a unit:

```sh
unshare --user --map-current-user --mount --propagation private -- gh api user --jq .type
# gh: Requires authentication (HTTP 401)

unshare --user --map-current-user --mount --propagation private -- \
  git credential fill
# fatal: could not read Password for 'https://Aquaticat@github.com': terminal prompts disabled
```

The account's `credential.https://github.com.helper` is `!/usr/bin/gh auth git-credential`,
so an enclosed `git` that needs a
GitHub password goes through the same `gh` binary,
the same AppArmor profile,
and the same keyring lookup.
Outside the namespace the
same `git credential fill` answers a password;
the value was reduced to `password_present=True` and never printed.
The commit
service's own earlier refusal was not inspected from inside its process,
so whether that service's push failed by this exact cause
was not shown;
the credential-helper path an enclosed `git` takes is shown by the two commands above.

## Root cause

The audit record from a guest that enforced AppArmor (Ubuntu 24.04 cloud image,
kernel `6.8.0-147-generic`,
`apparmor_parser` from the guest image,
`/sys/module/apparmor/parameters/enabled` = `Y`) is:

```text
audit: type=1400 audit(1797460983.648:159): apparmor="DENIED" operation="connect" class="file" info="Failed name lookup - disconnected path" error=-13 profile="gh" name="run/user/1000/bus" pid=1357 comm="gh" requested_mask="wr" denied_mask="wr" fsuid=1000 ouid=1000
```

The guest used a copy of this workstation's `/etc/apparmor.d/gh` and its abstractions,
with a Python client installed at
`/usr/bin/gh` in place of the real `gh`,
and a Unix stream server at `/run/user/1000/bus` running under a profile named
`dbus-session` as the peer.
The client sent the D-Bus auth bytes after a one-byte `sendmsg` with `SCM_CREDENTIALS`,
as the Go client
does.
No login and no token was in the guest.

Outside the private mount namespace,
as uid 1000,
the client connected and wrote:

```text
uid=1000
connect=ok
sendmsg=1
send=24
send2=12
```

In `unshare --mount --propagation private`,
the same client under the same profile was refused at `connect`:

```text
uid=1000
connect_error=[Errno 13] Permission denied
```

The installed `/etc/apparmor.d/gh:9` profile has no `attach_disconnected` flag,
and `/etc/apparmor.d/abstractions/bus-session:21`
gives `owner @{run}/user/@{uid}/bus rw`.
In a private mount namespace the socket is a disconnected path,
shown by AppArmor as
`name="run/user/1000/bus"` with `info="Failed name lookup - disconnected path"`,
so the profile's path rules never match it.
The
bus,
the keyring keeper,
and the uid mapping all saw the same account;
the refusal is AppArmor's path mediation alone.

## Verification in the guest

Versions under test:
guest Ubuntu kernel `6.8.0-147-generic`,
host `gh` profile copied unchanged,
host abstractions copied,
guest
`/sys/module/apparmor/parameters/enabled` = `Y`,
host systemd 262 and AppArmor parser 5.0.2 for the reference readings.
The guest was
destroyed after the measurements.
The account used inside the guest was uid 1000 (`ubuntu`);
the positive-control file was
`/opt/ghprofile-refused.txt`,
mode 0644,
readable by that account outside the profile.

Patterns that work cleanly:

```sh
# Outside the namespace, original profile: the bus socket works.
su -s /bin/sh ubuntu -c /usr/bin/gh
# uid=1000
# connect=ok
# sendmsg=1
# send=24
# send2=12
```

Patterns that fail with the original profile:

```sh
# Inside the namespace: the socket connect is denied.
unshare --mount --propagation private -- su -s /bin/sh ubuntu -c /usr/bin/gh
# uid=1000
# connect_error=[Errno 13] Permission denied

# A file the profile refuses today, outside and inside the namespace.
su -s /bin/sh ubuntu -c '/usr/bin/gh --open /opt/ghprofile-refused.txt'
unshare --mount --propagation private -- su -s /bin/sh ubuntu -c '/usr/bin/gh --open /opt/ghprofile-refused.txt'
# open=/opt/ghprofile-refused.txt DENIED_OR_ERROR=[Errno 13] Permission denied: '/opt/ghprofile-refused.txt'
```

### The rule in `local/gh`

A rule in `/etc/apparmor.d/local/gh` alone did not help.
Both of these were loaded with
`apparmor_parser --replace /etc/apparmor.d/gh` and left the `connect` denial in place:

```apparmor
unix (connect, send, receive) type=stream peer=(label=dbus-session),
```

```apparmor
unix,
```

Even the bare `unix,` rule left this audit record:

```text
operation="connect" class="file" info="Failed name lookup - disconnected path"
```

The peer rule cannot match until the disconnected file path is mediated,
so a `local/gh` rule alone is not the remedy.

### `attach_disconnected` without `attach_disconnected.path`

Changing the profile line to `flags=(attach_disconnected)` let the bus socket work inside the namespace,
and left `/opt/ghprofile-refused.txt` refused both outside and inside:

```text
FLAG-INSIDE-SOCKET
connect=ok
sendmsg=1
send=24
send2=12
FLAG-REFUSED-FILE-INSIDE
open=/opt/ghprofile-refused.txt DENIED_OR_ERROR=[Errno 13] Permission denied
```

What else it allows:
every disconnected object is attached to the root of the task's namespace and matched by the profile's ordinary
path rules.
The `getattr` denials on `dev/null` with `info="Failed name lookup - disconnected path"` disappeared from the audit log
under this flag,
and the profile's rules for paths in another mount namespace (not only the bus socket) can now match.
The
installed `apparmor.d(5)` manual warns that this mode "is unsafe and can result in aliasing and access to objects that should not be
allowed.
Its intent is a debug and policy development tool."
This works,
but it widens more than the socket.

### `attach_disconnected` with `attach_disconnected.path`

With `flags=(attach_disconnected,attach_disconnected.path=/run/user/1000)` the socket was attached at a doubled path and remained
refused:

```text
apparmor="DENIED" operation="connect" class="file" profile="gh" name="/run/user/1000/run/user/1000/bus" ... denied_mask="wr"
```

The disconnected name already carries the full `run/user/1000/bus` path without its leading slash,
so attaching at
`/run/user/1000` prefixes it twice.
`attach_disconnected.path=/` worked,
giving the same root attachment and the same breadth as
`attach_disconnected` alone.

The narrow form uses the `@{att}` variable the profile already defines.
Set it to `/att/gh/`,
use `flags=(attach_disconnected,attach_disconnected.path=@{att})`,
and allow the reattached bus path in `local/gh`:

```apparmor
# /etc/apparmor.d/gh
@{att} = /att/gh/
profile gh /{,usr/}bin/gh flags=(attach_disconnected,attach_disconnected.path=@{att}) {
```

```apparmor
# /etc/apparmor.d/local/gh
owner @{att}@{run}user/@{uid}/bus rw,
```

Measured in the guest:
the socket works outside and inside the namespace,
and `/opt/ghprofile-refused.txt` is still refused outside
and inside:

```text
NARROW-INSIDE-SOCKET
uid=1000
connect=ok
sendmsg=1
send=24
send2=12
NARROW-REFUSED-FILE-OUTSIDE
open=/opt/ghprofile-refused.txt DENIED_OR_ERROR=[Errno 13] Permission denied
NARROW-REFUSED-FILE-INSIDE
open=/opt/ghprofile-refused.txt DENIED_OR_ERROR=[Errno 13] Permission denied
```

What else it allows:
disconnected objects are attached under `/att/gh/`,
and the profile has no rule under that prefix except this
bus socket rule,
so other disconnected paths still match nothing.
It still uses `attach_disconnected`'s path-aliasing machinery,
so the manual's warning applies to the `/att/gh/` prefix;
the widening is limited to the one bus path.

## The change on the workstation, made 2026-12-16

Changing the host profile needs root,
so a run never makes it.
The text that was changed:

1. In `/etc/apparmor.d/gh`,
   change `@{att} = ""` to `@{att} = /att/gh/`.
2. In the same file,
   change `profile gh /{,usr/}bin/gh {` to
   `profile gh /{,usr/}bin/gh flags=(attach_disconnected,attach_disconnected.path=@{att}) {`.
3. Append to `/etc/apparmor.d/local/gh`:

```apparmor
# Added for issue 6998: gh reaches its session bus socket from a private mount namespace.
owner @{att}@{run}user/@{uid}/bus rw,
```

Commands in order:

```sh
# 1. Keep the originals for the undo.
sudo mkdir --parents --mode=0700 /var/lib/apparmor-profile-backups/gh-2026-12-16-issue-6998/local
sudo cp --archive /etc/apparmor.d/gh /var/lib/apparmor-profile-backups/gh-2026-12-16-issue-6998/gh
sudo cp --archive /etc/apparmor.d/local/gh /var/lib/apparmor-profile-backups/gh-2026-12-16-issue-6998/local/gh
# 2. Apply the two edits to /etc/apparmor.d/gh and the rule to /etc/apparmor.d/local/gh (for example with sudoedit).
# 3. Reload the profile.
sudo apparmor_parser --replace /etc/apparmor.d/gh
```

The copies stand outside of `/etc/apparmor.d` on purpose:
at boot the parser loads every file of that folder whose name it does not know as a leftover,
so an old copy beside the profile would load the old text over the new one.

The one command that proves it,
after step 3:

```sh
unshare --user --map-current-user --mount --propagation private -- gh api user --jq .type
```

It printed `gh: Requires authentication (HTTP 401)` before the change and prints `User` since.
Outside of a namespace `gh` has its login as before.
A file the profile does not name (`gh api --input` on one directly under `~/temp`) is refused as before,
outside and inside.
The rule is logged in
[the record of the workload tuning](cachyos-apparmor-enforcement-workload-tuning.md).

To undo it:

```sh
sudo cp --archive /var/lib/apparmor-profile-backups/gh-2026-12-16-issue-6998/gh /etc/apparmor.d/gh
sudo cp --archive /var/lib/apparmor-profile-backups/gh-2026-12-16-issue-6998/local/gh /etc/apparmor.d/local/gh
sudo apparmor_parser --replace /etc/apparmor.d/gh
```

The backup folder can go once the enclosure of the runs has worked with the new profile for a while.

## Rejected ways and what does not work

- **The wrapper that ran `gh` under the unconfined profile.**
  It worked,
  but the project answers an AppArmor denial by widening the
  profile,
  never by going around it (rule `AAW`);
  it was removed from the driver.
  Its tradeoff was to give `gh` no AppArmor
  confinement inside the unit at all.
- **A rule in `local/gh` alone.**
  `unix (connect, send, receive) type=stream peer=(label=dbus-session)` and even `unix,` did not help:
  the denial is `class="file"` on a disconnected path before peer mediation.
- **`attach_disconnected` alone.**
  It works but attaches every disconnected object to the profile's roots;
  the manual calls it unsafe
  and a debug tool.
  Not chosen while the `@{att}` form limits the widening to the bus path.
- **`attach_disconnected.path=/run/user/1000`.**
  It attaches the socket at the doubled path `/run/user/1000/run/user/1000/bus` and
  still refuses it.
  `attach_disconnected.path=/` is the same breadth as `attach_disconnected` alone.
- **Handing `gh` to the account's manager service.**
  That would leave the unit's mount namespace and cgroup,
  reopening the confinement hole the read-only checkout closes.

## Upstream filing decision

Nothing was filed.
The task says to file nothing.
The denial is AppArmor's documented handling of a disconnected path in a private
mount namespace combined with this machine's local `/etc/apparmor.d/gh` profile,
which is the project's own and not a packaged
profile.
`gh`,
systemd and AppArmor behave as their documentation says.
The fix is the local profile text above,
verified in a guest
and left for the coordinating session to apply;
there is no upstream issue or comment to post.
