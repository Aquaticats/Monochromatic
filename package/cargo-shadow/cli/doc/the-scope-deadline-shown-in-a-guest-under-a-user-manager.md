# The scope's deadline, shown in a guest against a user manager

**Unapproved and non-final.**
The owner declares completion.
Written by an agent in the Pi harness on 2026-11-30,
in the worktree of the branch
`feat/cargo-shadow-cli-every-scope-carries-a-deadline-the-user-manager-enforces-shown-in-a-guest-against-a-user-manager`.
It answers one request of the owner's answer of 2026-11-30
("Deadline on the scope",
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "What clears a scope a `cargo-shadow` run leaves"),
whose text ends
"so a guest proof against a user manager comes before any release":
rented machine,
ordinary account,
its own user manager,
the state the page records made and shown ending at the deadline.

The property itself rests on the manuals installed on this machine
(`systemd.scope(5)`,
`systemd.resource-control(5)`,
`systemd-run(1)` at systemd 262.2-1-arch),
on this host's own manager for the value's spelling and its parser's ceiling,
and on the guest below for the end it produces.
Nothing here says the deadline replaces the recovery or the sweep:
the owner chose the three together.

## What was run

Two programs,
both kept verbatim below:

- `guest-evidence.sh`,
  pushed into the guest and run there through `ssh` as the ordinary account,
  with its standard output and standard error in one log;
- the same account's own manager,
  `systemd 259 (259.5-0ubuntu3)` on Ubuntu 26.04,
  kernel `7.0.0-28-generic`,
  cgroup v2,
  `fs.inotify.max_user_watches` 62062 before the third arm lowered it and 62062 restored after,
  2 vCPUs and 8000 MiB (the size `b3-8-flex`),
  which `mvm` created and destroyed inside the same rental hour.

The machine was made at 2026-11-30T09:11:52-05:00 and destroyed at 2026-11-30T09:26:19-05:00,
and the project's listing held no machine of that name when the run read it after the delete.
The command below has the key's own path and the guest's address replaced by `<...>`,
because neither may stand in a committed file,
and every other word of it is the command that ran.
It was pushed into the guest with `mvm push` first,
which failed twice with `ssh: connect to host ... port 22: Connection timed out`
while `ssh` and `scp` with the same key and address answered at once from this host;
the run therefore handed the script to `ssh` on standard input instead,
which needs no copy:

```text
ssh -i <the account's own key> -o StrictHostKeyChecking=no ubuntu@<guest> 'sh -s' < guest-evidence.sh
```

## What the log shows, arm by arm

Each arm's whole output is in the log below.
What it establishes:

- **A,
  the value the package ships.**
  The launcher gives a cargo call's scope `--property=RuntimeMaxSec=1810s`
  (the call's own `CARGO_CALL_SECONDS` of 1800 s plus the ten seconds its stop may spend),
  and the manager read it back as `RuntimeMaxUSec=30min 10s`.
  So the text the code builds is a span this manager parses and holds,
  not only one this host's manager does.
- **B,
  a healthy run beside it.**
  The same launcher shape with a 30 s deadline and `/bin/sleep 3`:
  the unit stood `loaded active running` with one task,
  the launcher answered 0 at 14:25:35,
  and the unit read `not-found` at 14:25:36,
  twenty-six seconds before its deadline,
  with one journal line (`Started`) and no timeout in it.
  A run that ends inside its bound is ended by the manager's empty notification and the deadline never reaches it.
- **C,
  the state the page records,
  ended by the deadline.**
  With 40 inotify watches held by the account and `fs.inotify.max_user_watches` lowered to 16,
  the manager failed to add its watch on the new scope's control group
  (`Failed to add control inotify watch descriptor ... No space left on device`,
  twice:
  the control watch and the memory watch),
  and a scope whose program had ended one second before stood `LoadState=loaded`,
  `ActiveState=active`,
  `SubState=running`,
  `TasksCurrent=0`,
  with `cgroup.events` reading `populated 0`,
  `pids.peak` 1,
  and an empty `cgroup.procs`.
  That is the page's second road:
  a group that held a process and was never heard to empty.
  Restoring the quota changed nothing (the look after it read the same four values).
  At 14:26:08,
  thirty seconds after the unit started at 14:25:38,
  the manager wrote its own two lines,
  `Scope reached runtime time limit. Stopping.` and `Failed with result 'timeout'.`,
  and at 14:26:09 the unit read `not-found`,
  `systemctl --user list-units --all` listed no unit of that name,
  and its control group's directory was gone.
  The deadline was the only thing left that could end it:
  the account held no thread in it,
  the run that started it had ended normally,
  and the quota was back where it started.

The third arm is the one this record exists for:
a scope left `active (running)` with no member,
which nothing in the package cleared before this change,
lives now until the deadline its launcher gave it and no longer.

## What was not shown

- The page's first road in the guest:
  a launcher that never became a member,
  which leaves `pids.peak` 0.
  Two attempts at it here left nothing to look at:
  a launcher killed at once leaves no unit (the manager never made one),
  and `/usr/bin/true` was collected in the same instant the manager made it,
  because systemd 259 unloads a never-populated scope faster than the page's systemd 262 did
  (the page's control arm read such a unit `active running` for about a second).
  The deadline does not depend on which road the leftover came by:
  `RuntimeMaxSec=` is armed when the unit starts and does not read `cgroup.events` at all,
  which is what arm C shows and arm A's value carries.
  A guest proof of that first road is open.
- A `cargo-shadow` release run against the guest.
  The arm runs the launcher's own shape,
  not the installed binary,
  because a released binary that carries the deadline does not exist yet:
  the field the owner's answer names is built on this branch and not on `alpha.27`.
  The binary's own path is the compiled control in the package's tests
  (`bound_and_error_tests.rs`),
  which reads the argument the launcher builds.
- Whether a deadline ends a *program* left in a scope whose shadow was killed alone.
  The page records that a program keeps running in the scope when only the shadow dies,
  and the README now says the deadline ends it;
  the guest arm C's program had already ended,
  so what was shown is the empty unit.
  The program case follows from the same timer and is not separately shot.

## The log as it was printed

Copied from the run's own log,
unchanged.

```text
MARK 2026-11-30T14:25:31+00:00 evidence run starts
MARK 2026-11-30T14:25:31+00:00 account=ubuntu uid=1000 runtime_dir=/run/user/1000
MARK 2026-11-30T14:25:31+00:00 systemd=systemd 259 (259.5-0ubuntu3)
MARK 2026-11-30T14:25:31+00:00 kernel=7.0.0-28-generic
MARK 2026-11-30T14:25:31+00:00 user_manager=active
MARK 2026-11-30T14:25:31+00:00 max_user_watches=62062
MARK 2026-11-30T14:25:31+00:00 max_user_instances=128
MARK 2026-11-30T14:25:31+00:00 max_queued_events=16384
MARK 2026-11-30T14:25:31+00:00 A: starting cargo-shadow-guest-shipped-value-3597.scope with --property=RuntimeMaxSec=1810s, the text the launcher builds for a cargo call
MARK 2026-11-30T14:25:32+00:00 A: what the manager holds
    LoadState=loaded
    ActiveState=active
    RuntimeMaxUSec=30min 10s
MARK 2026-11-30T14:25:32+00:00 A: after the stop, the unit and its group
    LoadState=not-found
    ActiveState=inactive
    SubState=dead
    ActiveEnterTimestamp=
    InactiveEnterTimestamp=
    Result=success
    TasksCurrent=[not set]
MARK 2026-11-30T14:25:32+00:00     no group directory is there
MARK 2026-11-30T14:25:32+00:00 B: starting cargo-shadow-guest-healthy-3597.scope with RuntimeMaxSec=30s and a program that ends after 3s
MARK 2026-11-30T14:25:33+00:00 B: the look and the listing while its program runs
    LoadState=loaded
    ActiveState=active
    SubState=running
    ActiveEnterTimestamp=Mon 2026-11-30 14:25:32 UTC
    InactiveEnterTimestamp=
    Result=success
    TasksCurrent=1
      UNIT                                  LOAD   ACTIVE SUB     DESCRIPTION
      cargo-shadow-guest-healthy-3597.scope loaded active running [systemd-run] /bin/sleep 3

    Legend: LOAD   → Reflects whether the unit definition was properly loaded.
            ACTIVE → The high-level unit activation state, i.e. generalization of SUB.
            SUB    → The low-level unit activation state, values depend on unit type.

    1 loaded units listed.
    To show all installed unit files use 'systemctl list-unit-files'.
MARK 2026-11-30T14:25:35+00:00 B: the launcher ended with status 0
MARK 2026-11-30T14:25:36+00:00 B: the look and the listing after its program ended, well before the deadline
    LoadState=not-found
    ActiveState=inactive
    SubState=dead
    ActiveEnterTimestamp=
    InactiveEnterTimestamp=
    Result=success
    TasksCurrent=[not set]
      UNIT LOAD ACTIVE SUB DESCRIPTION

    0 loaded units listed.
    To show all installed unit files use 'systemctl list-unit-files'.
MARK 2026-11-30T14:25:36+00:00 B: its journal, which says nothing of a deadline
    Nov 30 14:25:32 systemd[3521]: Started cargo-shadow-guest-healthy-3597.scope - [systemd-run] /bin/sleep 3.
watcher: holding 40 watches
MARK 2026-11-30T14:25:38+00:00 C: lowering fs.inotify.max_user_watches from 62062 to 16 while this account holds 40 watches
    fs.inotify.max_user_watches = 16
MARK 2026-11-30T14:25:38+00:00 C: max_user_watches is now 16
MARK 2026-11-30T14:25:38+00:00 C: starting cargo-shadow-guest-lost-notification-3597.scope with RuntimeMaxSec=30s and a program that ends after 1s
MARK 2026-11-30T14:25:39+00:00 C: the launcher answered 0
MARK 2026-11-30T14:25:40+00:00 C: the look one second after the program ended, which is the recorded state
    LoadState=loaded
    ActiveState=active
    SubState=running
    ActiveEnterTimestamp=Mon 2026-11-30 14:25:38 UTC
    InactiveEnterTimestamp=
    Result=success
    TasksCurrent=0
MARK 2026-11-30T14:25:40+00:00 C: the listing one second after the program ended
      UNIT                                            LOAD   ACTIVE SUB     DESCRIPTION
      cargo-shadow-guest-lost-notification-3597.scope loaded active running [systemd-run] /bin/sleep 1

    Legend: LOAD   → Reflects whether the unit definition was properly loaded.
            ACTIVE → The high-level unit activation state, i.e. generalization of SUB.
            SUB    → The low-level unit activation state, values depend on unit type.

    1 loaded units listed.
    To show all installed unit files use 'systemctl list-unit-files'.
MARK 2026-11-30T14:25:40+00:00 C: the kernel's own words for its group
MARK 2026-11-30T14:25:40+00:00     cgroup.events=populated 0 frozen 0
MARK 2026-11-30T14:25:40+00:00     pids.peak=1
MARK 2026-11-30T14:25:40+00:00     cgroup.procs lines=0
MARK 2026-11-30T14:25:40+00:00 C: the manager's own words while the quota was low
    Nov 30 14:25:38 systemd[3521]: cargo-shadow-guest-lost-notification-3597.scope: Failed to add control inotify watch descriptor for control group /user.slice/user-1000.slice/user@1000.service/app.slice/cargo-shadow-guest-lost-notification-3597.scope: No space left on device
    Nov 30 14:25:38 systemd[3521]: cargo-shadow-guest-lost-notification-3597.scope: Failed to add memory inotify watch descriptor for control group /user.slice/user-1000.slice/user@1000.service/app.slice/cargo-shadow-guest-lost-notification-3597.scope: No space left on device
    Nov 30 14:25:38 systemd[3521]: Started cargo-shadow-guest-lost-notification-3597.scope - [systemd-run] /bin/sleep 1.
    fs.inotify.max_user_watches = 62062
MARK 2026-11-30T14:25:40+00:00 C: quota restored to 62062; the look again, which changes nothing
    LoadState=loaded
    ActiveState=active
    SubState=running
    ActiveEnterTimestamp=Mon 2026-11-30 14:25:38 UTC
    InactiveEnterTimestamp=
    Result=success
    TasksCurrent=0
MARK 2026-11-30T14:25:40+00:00 C: watcher stopped; waiting at most 70s for the manager's own end
MARK 2026-11-30T14:26:09+00:00 C: the unit is no longer loaded, 29s after the look before it
MARK 2026-11-30T14:26:09+00:00 C: the look after its deadline
    LoadState=not-found
    ActiveState=inactive
    SubState=dead
    ActiveEnterTimestamp=
    InactiveEnterTimestamp=
    Result=success
    TasksCurrent=[not set]
MARK 2026-11-30T14:26:09+00:00 C: the listing after its deadline
      UNIT LOAD ACTIVE SUB DESCRIPTION

    0 loaded units listed.
    To show all installed unit files use 'systemctl list-unit-files'.
MARK 2026-11-30T14:26:09+00:00 C: the journal after its deadline, which is the manager's own account of the end
    Nov 30 14:25:38 systemd[3521]: cargo-shadow-guest-lost-notification-3597.scope: Failed to add control inotify watch descriptor for control group /user.slice/user-1000.slice/user@1000.service/app.slice/cargo-shadow-guest-lost-notification-3597.scope: No space left on device
    Nov 30 14:25:38 systemd[3521]: cargo-shadow-guest-lost-notification-3597.scope: Failed to add memory inotify watch descriptor for control group /user.slice/user-1000.slice/user@1000.service/app.slice/cargo-shadow-guest-lost-notification-3597.scope: No space left on device
    Nov 30 14:25:38 systemd[3521]: Started cargo-shadow-guest-lost-notification-3597.scope - [systemd-run] /bin/sleep 1.
    Nov 30 14:26:08 systemd[3521]: cargo-shadow-guest-lost-notification-3597.scope: Scope reached runtime time limit. Stopping.
    Nov 30 14:26:08 systemd[3521]: cargo-shadow-guest-lost-notification-3597.scope: Failed with result 'timeout'.
MARK 2026-11-30T14:26:09+00:00 C: the group directory after its deadline
MARK 2026-11-30T14:26:09+00:00     no group directory is there
MARK 2026-11-30T14:26:09+00:00 C: every scope of this run that is still loaded
MARK 2026-11-30T14:26:09+00:00 evidence run ends after 38s
```

## What this host's own manager said of the property

The value's spelling and the parser's ceiling were taken from this machine's manager
(systemd 262.2-1-arch) on 2026-11-30,
each probe one `systemd-run --user --scope` inside a capped scope of the round's own:

```text
value=1810s status=0 output=
value=1810.000000s status=0 output=
value=1810000000us status=0 output=
value=500000us status=0 output=
value=9223372036854775807us status=0 output=
value=9223372036854775808us status=1 output=Failed to parse RuntimeMaxSec= value '9223372036854775808us': Numerical result out of range
value=18446744073709s status=1 output=Failed to parse RuntimeMaxSec= value '18446744073709s': Numerical result out of range
```

and a scope of this host that outlived its deadline ended with the manager's own two lines,
the failed unit unloaded by the `--collect` every run passes:

```text
started=2026-11-30T09:30:21-05:00
Done                       timeout 60 systemd-run --user --scope --quiet --collect --property=Delegate=yes --property=RuntimeMaxSec=4000ms --unit=cargo-shadow-probe-host-end --slice=app.slice -- /bin/sleep 60 2>&1 | sed 's/^/launcher: /'
launcher_status=143
ended=2026-11-30T09:30:25-05:00
look:
  LoadState=not-found
  ActiveState=inactive
  Result=success
journal:
  Nov 30 09:30:21 systemd[2588]: Started [systemd-run] /bin/sleep 60.
  Nov 30 09:30:25 systemd[2588]: cargo-shadow-probe-host-end.scope: Scope reached runtime time limit. Stopping.
  Nov 30 09:30:25 systemd[2588]: cargo-shadow-probe-host-end.scope: Failed with result 'timeout'.
```

## The script the guest ran

```sh
#!/bin/sh
# The guest's evidence run, in one pass, as the ordinary account `ubuntu` on its own user manager.
#
# Three arms:
#   A. the value the package ships, read back from the manager (`RuntimeMaxSec=1810s` is what the launcher
#      builds for a cargo call's 1800 s bound plus the ten seconds its own stop spends);
#   B. a healthy run beside it, whose program ends well inside the deadline: the manager ends and unloads it on
#      the empty notification, and nothing about a deadline touches it;
#   C. the state the page records, made with the inotify watch quota lowered while this account holds watches:
#      the manager cannot watch the new scope's control group, so the unit stands `active (running)` with no
#      member until the deadline the launcher gave it, when the manager ends and unloads it.
#
# Every fact is one line beginning MARK, with the guest's clock in ISO 8601.

set -u

MARK() {
    printf 'MARK %s %s\n' "$(date --iso-8601=seconds)" "$*"
}

SHOW() {
    systemctl --user --no-ask-password show "$1" \
        --property=LoadState,ActiveState,SubState,TasksCurrent,ActiveEnterTimestamp,InactiveEnterTimestamp,Result \
        2>&1 | sed 's/^/    /'
}

LIST() {
    systemctl --user --no-ask-password list-units --all "$1" --no-pager 2>&1 | sed 's/^/    /'
}

GROUP_OF() {
    systemctl --user --no-ask-password show "$1" --property=ControlGroup --value 2>/dev/null
}

FACTS_OF_GROUP() {
    if [ -n "$1" ] && [ -e "/sys/fs/cgroup$1" ]; then
        MARK "    cgroup.events=$(cat "/sys/fs/cgroup$1/cgroup.events" 2>&1 | tr '\n' ' ')"
        MARK "    pids.peak=$(cat "/sys/fs/cgroup$1/pids.peak" 2>&1 | tr '\n' ' ')"
        MARK "    cgroup.procs lines=$(wc --lines < "/sys/fs/cgroup$1/cgroup.procs" 2>&1 | tr -d ' ')"
    else
        MARK "    no group directory is there"
    fi
}

DEADLINE_SECONDS=30
SHIPPED_SECONDS=1810
SUDO="sudo -n --"
STARTED=$(date +%s)

MARK "evidence run starts"
MARK "account=$(id -un) uid=$(id -u) runtime_dir=${XDG_RUNTIME_DIR:-}"
MARK "systemd=$(systemctl --version | head -1)"
MARK "kernel=$(uname -r)"
MARK "user_manager=$(systemctl --user is-active default.target 2>&1)"
MARK "max_user_watches=$(sysctl --values fs.inotify.max_user_watches 2>&1)"
MARK "max_user_instances=$(sysctl --values fs.inotify.max_user_instances 2>&1)"
MARK "max_queued_events=$(sysctl --values fs.inotify.max_queued_events 2>&1)"

# ------------------------------------------------------- A. the value the package ships, read back
SHIPPED_UNIT="cargo-shadow-guest-shipped-value-$$"
MARK "A: starting ${SHIPPED_UNIT}.scope with --property=RuntimeMaxSec=${SHIPPED_SECONDS}s, the text the launcher builds for a cargo call"
systemd-run --user --scope --quiet --collect --property=Delegate=yes \
    --property=RuntimeMaxSec="${SHIPPED_SECONDS}s" \
    --unit="$SHIPPED_UNIT" --slice=app.slice -- /bin/sleep 300 &
SHIPPED_LAUNCHER=$!
sleep 1
MARK "A: what the manager holds"
systemctl --user --no-ask-password show "${SHIPPED_UNIT}.scope" \
    --property=LoadState,ActiveState,RuntimeMaxUSec 2>&1 | sed 's/^/    /'
systemctl --user --no-ask-password stop "${SHIPPED_UNIT}.scope" 2>&1 | sed 's/^/    /'
wait "$SHIPPED_LAUNCHER" 2>/dev/null
MARK "A: after the stop, the unit and its group"
SHOW "${SHIPPED_UNIT}.scope"
FACTS_OF_GROUP "$(GROUP_OF "${SHIPPED_UNIT}.scope")"

# ------------------------------------------------------- B. the healthy run beside it
HEALTHY_UNIT="cargo-shadow-guest-healthy-$$"
MARK "B: starting ${HEALTHY_UNIT}.scope with RuntimeMaxSec=${DEADLINE_SECONDS}s and a program that ends after 3s"
systemd-run --user --scope --quiet --collect --property=Delegate=yes \
    --property=RuntimeMaxSec="${DEADLINE_SECONDS}s" \
    --unit="$HEALTHY_UNIT" --slice=app.slice -- /bin/sleep 3 &
HEALTHY_LAUNCHER=$!
sleep 1
MARK "B: the look and the listing while its program runs"
SHOW "${HEALTHY_UNIT}.scope"
LIST "${HEALTHY_UNIT}.scope"
wait "$HEALTHY_LAUNCHER"
MARK "B: the launcher ended with status $?"
sleep 1
MARK "B: the look and the listing after its program ended, well before the deadline"
SHOW "${HEALTHY_UNIT}.scope"
LIST "${HEALTHY_UNIT}.scope"
MARK "B: its journal, which says nothing of a deadline"
journalctl --user --no-pager --no-hostname --since "-3 min" --lines 20 --unit "${HEALTHY_UNIT}.scope" 2>&1 | sed 's/^/    /'

# ------------------------------------------------------- C. the recorded state, ended at the deadline
QUOTA_BEFORE=$(sysctl --values fs.inotify.max_user_watches)
HELD=40
python3 - "$HELD" <<'PY' &
import ctypes
import os
import sys
import time

count = int(sys.argv[1])
folder = '/home/ubuntu/watched'
os.makedirs(folder, exist_ok=True)
libc = ctypes.CDLL('libc.so.6', use_errno=True)
fds = []
for index in range(count):
    path = f'{folder}/{index}'
    open(path, 'w').close()
    fd = libc.inotify_init1(0)
    if fd < 0 or libc.inotify_add_watch(fd, path.encode(), 0x2) < 0:
        print(f'watcher: stopped at {len(fds)} watches', flush=True)
        break
    fds.append(fd)
print(f'watcher: holding {len(fds)} watches', flush=True)
time.sleep(600)
PY
WATCHER=$!
sleep 2
MARK "C: lowering fs.inotify.max_user_watches from $QUOTA_BEFORE to 16 while this account holds $HELD watches"
$SUDO sysctl --write fs.inotify.max_user_watches=16 2>&1 | sed 's/^/    /'
MARK "C: max_user_watches is now $(sysctl --values fs.inotify.max_user_watches)"

LOST_UNIT="cargo-shadow-guest-lost-notification-$$"
MARK "C: starting ${LOST_UNIT}.scope with RuntimeMaxSec=${DEADLINE_SECONDS}s and a program that ends after 1s"
systemd-run --user --scope --quiet --collect --property=Delegate=yes \
    --property=RuntimeMaxSec="${DEADLINE_SECONDS}s" \
    --unit="$LOST_UNIT" --slice=app.slice -- /bin/sleep 1 2>&1 | sed 's/^/    /'
MARK "C: the launcher answered $?"
sleep 1
GROUP=$(GROUP_OF "${LOST_UNIT}.scope")
MARK "C: the look one second after the program ended, which is the recorded state"
SHOW "${LOST_UNIT}.scope"
MARK "C: the listing one second after the program ended"
LIST "${LOST_UNIT}.scope"
MARK "C: the kernel's own words for its group"
FACTS_OF_GROUP "$GROUP"
MARK "C: the manager's own words while the quota was low"
journalctl --user --no-pager --no-hostname --since "-4 min" --lines 30 --unit "${LOST_UNIT}.scope" 2>&1 | sed 's/^/    /'
$SUDO sysctl --write fs.inotify.max_user_watches="$QUOTA_BEFORE" 2>&1 | sed 's/^/    /'
MARK "C: quota restored to $(sysctl --values fs.inotify.max_user_watches); the look again, which changes nothing"
SHOW "${LOST_UNIT}.scope"
kill "$WATCHER" 2>/dev/null
wait "$WATCHER" 2>/dev/null
MARK "C: watcher stopped; waiting at most $((DEADLINE_SECONDS + 40))s for the manager's own end"
BEFORE=$(date +%s)
WAITED=0
while [ "$WAITED" -lt $((DEADLINE_SECONDS + 40)) ]; do
    if ! systemctl --user --no-ask-password show "${LOST_UNIT}.scope" --property=LoadState --value 2>/dev/null | grep -q loaded; then
        MARK "C: the unit is no longer loaded, $(( $(date +%s) - BEFORE ))s after the look before it"
        break
    fi
    sleep 1
    WAITED=$((WAITED + 1))
done
MARK "C: the look after its deadline"
SHOW "${LOST_UNIT}.scope"
MARK "C: the listing after its deadline"
LIST "${LOST_UNIT}.scope"
MARK "C: the journal after its deadline, which is the manager's own account of the end"
journalctl --user --no-pager --no-hostname --since "-10 min" --lines 40 --unit "${LOST_UNIT}.scope" 2>&1 | sed 's/^/    /'
MARK "C: the group directory after its deadline"
FACTS_OF_GROUP "$GROUP"
MARK "C: every scope of this run that is still loaded"
systemctl --user --no-ask-password list-units --all --plain --no-legend 'cargo-shadow-guest-*' 2>&1 | sed 's/^/    /'
MARK "evidence run ends after $(( $(date +%s) - STARTED ))s"
```
