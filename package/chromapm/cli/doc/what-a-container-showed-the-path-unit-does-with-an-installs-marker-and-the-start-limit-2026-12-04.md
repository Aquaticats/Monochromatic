# What a container showed the path unit does with an install's marker, and what its start limit is

Status:
**unapproved and non-final**;
the owner declares completion.
This is the record of the run that the owner's answer of 2026-12-04 requires before the build
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The owner's answer on what starts `mpm-shadow`'s cleanup pass",
lines 8286 to 8364).
The run measured;
it built nothing,
and no line of `package/mpm-shadow/cli/src`,
of `package/mpm-shadow/cli/README.md` or of any test of the crate changed.

The unit names this record quotes are the pair an earlier release wrote,
`mpm-shadow-prune.path` and `mpm-shadow-prune.service`,
whose names carried no store word.
Since commit `0b1280d8f6` (2026-12-07T06:00:00-05:00) the pair is named for its store:
`mpm-shadow-prune-repo.path` and `mpm-shadow-prune-repo.service` for a checkout's,
`mpm-shadow-prune-global.path` and `mpm-shadow-prune-global.service` for the machine-wide one
(`package/mpm-shadow/cli/README.md`,
"Commands").
The quotations themselves are left as they were captured.

Work rests on `main` at `e2ad528e7792ddc8f48b99d95b099e544229e4cb`
(committed 2026-12-04T23:16:55-05:00).
The last of the six merges that made the pass apply the package's rules is `7b4ba49998`
(2026-12-04T22:56:43-05:00);
`main` moved twice more before this round's worktree was made.

## The answer, one line each

- **A marker file that exists when the path unit is enabled starts the service at once.**
  `systemctl --user enable --now` answered 0 and the manager logged
  `mpm-shadow-prune.path: Got triggered by '/work/store/an-install-finished'.`
- **A marker written during a pass makes the manager start the pass again as soon as the pass ends**,
  measured at 8.227 ms between the two passes' own journal lines.
- **A pass that fails with the marker in place stops at the service's start limit,
  and the path unit fails with it.**
  The manager's own line names the service's limit:
  `mpm-shadow-prune.service: Failed with result 'start-limit-hit'.`,
  and the path unit answers `Result=unit-start-limit-hit`.
  The path unit's own trigger limit (2 s,
  200 activations) is not the one that stopped it.
- **One pass leaves one journal line.**
  A pass whose stand-in prints one line left one journal line,
  with `Result=success` and `ExecMainStatus=0` beside it.
- **A `Type=oneshot` service has no start timeout by default**,
  so the manager never ends a long pass,
  and a typed `TimeoutStartSec=` is what would end one:
  a 100 s pass finished with `TimeoutStartUSec=infinity`,
  and the same pass with `TimeoutStartSec=90` typed in was killed at 90.081 s with
  `start operation timed out. Terminating.`
- **`systemctl --user enable --now <path unit>` does reload the manager**,
  and `enable --no-reload` followed by `start` does not:
  the manager refreshed its own unit-file cache when it was asked to start the unit,
  and the path unit started anyway.
  Either call starts the unit;
  the record's sentence about enabling "without a reload of the manager" fits only the second.

## The state this starts from, on `main`

`package/mpm-shadow/cli/README.md:3157-3164` says in its own words:

```text
`mpm-shadow prune --toolchain [--global] [--dry-run] [--lock <file>]...` deletes every copy the keep rules do not keep.
It runs only when asked;
`install` never deletes another tree's version folder.
A command someone runs starts the pass today,
and the owner chose on 2026-12-04 that a path unit starts it when an install leaves a marker file in the store,
which no release has built yet
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
the section "The owner's answer on what starts `mpm-shadow`'s cleanup pass").
```

The brief that set this round named lines 3148 to 3155 for that passage.
The passage stands at 3157 to 3164 because `main` moved after the brief was written:
commit `271cbe6902` (2026-12-04T23:16:50-05:00,
"docs(mpm-shadow):
four sentences about the cleanup say what the code does") added lines above it.
The sentence is the same one the brief quoted.

No shipped line of the crate asks a manager for anything:

- `rg --line-number --fixed-strings 'systemctl' package/mpm-shadow/cli/src` prints no line and ends 1.
- `rg --line-number --fixed-strings 'WantedBy' package/mpm-shadow` prints no line and ends 1.
- `rg --line-number 'systemd' package/mpm-shadow/cli/src` prints one line,
  the text of a start failure at `package/mpm-shadow/cli/src/start_failure/cause_and_remedy.rs:340`:

  ```text
  wait for other work under the same user, service or container to finish, or raise the limit (`ulimit -u` for the user, `TasksMax` for a systemd unit, `--pids-limit` for a container), then run the command again; nothing was started, so there is nothing to clean up
  ```

## The container

The run's own container,
named `mpm-shadow-prune-path-proof-1796444800`,
of the image `localhost/git-policy-native-test-base:b46f4fc3ea37-f3e4511027e0`
(CachyOS Linux,
the base image the Git wrapper's native gate builds),
with its own machine id bound in,
no network,
and `--user=0 --cpus=2 --memory=2g --pids-limit=1024 --blkio-weight=10 --systemd=always`.

Its init was a system manager,
`systemd 262 (262.2-1-arch)`,
and its state was `degraded` before this round asked it for anything,
with three failed units of its own:
`dbus-broker.service`,
`systemd-machine-id-commit.service` and `dbus.socket`.
The machine id was bound read only;
what those three stopped on was not read,
and none of them touches the units below.

The manager this round measured is a **user manager** inside that container,
started by hand as the fixture in `package/git-policy/cli/bin/service-manager-machine.ts:429-526` starts one:

```sh
# inside the container, as its root (uid 0)
/usr/sbin/dbus-daemon --session --address=unix:path=/run/user/0/bus --nofork --nopidfile --syslog-only --fork
export XDG_RUNTIME_DIR=/run/user/0
export DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus
/usr/lib/systemd/systemd --user --log-target=console --log-level=debug >/run/user/0/manager.log 2>&1 &
```

It reported `systemd 262 (262.2-1-arch)` as well.
It was started with `--log-target=console --log-level=debug` because its own record is the evidence:
at the default level a hand-started user manager logs almost nothing,
and `journalctl --user` in that container answers for the system manager (see the second quirk below).

Where the container's files went:

- the two unit files:
  `/root/.config/systemd/user/mpm-shadow-prune.path` and `.service`,
  and the enabled symlink `/root/.config/systemd/user/default.target.wants/mpm-shadow-prune.path`;
- the stand-in program:
  `/work/stand-in/mpm-shadow-prune`;
- the store folder and the marker:
  `/work/store`,
  the marker being `/work/store/an-install-finished`;
- the stand-in's own state:
  `/work/mode` and `/work/sleep-seconds` under `/work/state`;
- the manager's record:
  `/run/user/0/manager.log`.

The container kept its work,
its home and its store under `/work`,
the only path this workstation's `git` AppArmor profile grants a container
(`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
section "Git inside a rootless podman container may make a repository only under `/work`").
This round ran no Git inside the container.

### The container that died, and why the second one was started

The first container of the round,
`mpm-shadow-prune-path-proof-1796444409`,
was started inside `systemd-run --user --scope ... --property=RuntimeMaxSec=300`,
and the manager,
the bus,
the units and arms 5 and 4a of the measurements below had all run in it.
It exited with status 255 at 23:25:17,
which is 301 s after the scope that started it began at 23:20:16,
and the host user manager's own journal says why:

```text
Dec 04 23:25:17.009560 systemd[2588]: run-p1752303-i60435106.scope: Scope reached runtime time limit. Stopping.
Dec 04 23:25:17.152894 systemd[2588]: run-p1752303-i60435106.scope: Failed with result 'timeout'.
```

The placement below was read on the **second** container of the round,
named `mpm-shadow-prune-path-proof-1796444800`;
no kept log of the round reads the cgroups of the container that died,
and nothing below is a reading of them.
The same placement was measured again for the question later on a container of its own,
with the scope's own state beside it,
in `doc/troubleshooting/a-detached-container-ends-when-the-scope-that-started-it-hits-runtimemaxsec.md`.
Read on that second container:

```text
container init pid: 1768178, its parent pid: 1768066
the parent's command name: conmon
the parent's cgroup: 0::/user.slice/user-1000.slice/user@1000.service/agent.slice/agent-work.slice/run-p1768036-i60483568.scope
the init's cgroup: 0::/user.slice/user-1000.slice/user@1000.service/user.slice/libpod-aaadef86....scope/container/init.scope
```

So `RuntimeMaxSec` on the scope that starts a `podman run --detach` ends the container when it fires.
The second container was started inside a scope whose `RuntimeMaxSec=1800` outlasts it,
and every measurement below was taken in that second container.
The whole of it is in `doc/troubleshooting/a-detached-container-ends-when-the-scope-that-started-it-hits-runtimemaxsec.md`.

## The two unit files, as written

`mpm-shadow-prune.path`,
five lines and nothing else:

```ini
# /root/.config/systemd/user/mpm-shadow-prune.path
[Path]
PathExists=/work/store/an-install-finished

[Install]
WantedBy=default.target
```

`mpm-shadow-prune.service`,
three lines and nothing else:

```ini
# /root/.config/systemd/user/mpm-shadow-prune.service
[Service]
Type=oneshot
ExecStart=/work/stand-in/mpm-shadow-prune prune --toolchain
```

What the owner's answer names,
and what these files add,
in one place:

- `[Path]` and `PathExists=<store>/an-install-finished` are the answer's words.
  The store is `/work/store` in the container.
- `[Service]`,
  `Type=oneshot` and `ExecStart=<mpm-shadow> prune --toolchain` are the answer's words,
  with `/work/stand-in/mpm-shadow-prune` in the place of `<mpm-shadow>`.
- `[Install] WantedBy=default.target` is **not** in the answer's text.
  `systemctl(1)` says `enable` "will create a set of symlinks,
  as encoded in the `[Install]` sections of the indicated unit files",
  and a path unit with no `[Install]` section gives it nothing to encode.
  The repository already wrote a path unit this way:
  the way back's `iwd-alone-copies.path` carries `[Install] WantedBy=paths.target`
  (`doc/planning/the-workstation-moves-from-networkmanager-to-iwd-alone.md:4777-4821`).
  The symlink this round's `enable` made was `/root/.config/systemd/user/default.target.wants/mpm-shadow-prune.path`.
- No `Unit=` appears in `[Path]`,
  so the manager takes the service of the same name:
  `systemd.path(5)` says the value "defaults to a service that has the same name as the path unit,
  except for the suffix",
  which is exactly the pairing the answer names.
- No duration,
  no burst and no limit is typed into either file.
  The `StartLimit*` and `TriggerLimit*` values the manager applied are its own defaults,
  read below.

### The stand-in

`ExecStart=` names a stand-in,
defined at `/work/stand-in/mpm-shadow-prune` in the container and nowhere else.
It stands for the program the build round will write,
`mpm-shadow prune --toolchain`,
only in the sense the answer gives the pass:
a program that removes the store's install-finished marker first and then cleans.
Its own header says so,
and **no claim about the real `mpm-shadow` rests on any line below it.**
It reads a mode file so that one unchanged unit text shows every behaviour:

```sh
# /work/stand-in/mpm-shadow-prune, the part that decides what it does
mode=$(cat /work/state/mode)
case "$mode" in
  clean)                 rm -f /work/store/an-install-finished; echo "..."; exit 0 ;;
  install-during-pass)   rm -f /work/store/an-install-finished
                         # one install finishes during the pass and writes the marker again, once
                         ...; exit 0 ;;
  fails-leaving-marker)  echo "..."; exit 1 ;;                    # leaves the marker where it is
  slow)                  rm -f /work/store/an-install-finished; sleep "$(cat /work/state/sleep-seconds)" ;;
esac
```

Every line it prints ends with the arguments the unit gave it,
which is how `prune --toolchain` from the unit text reaches the program's own words.

## The behaviours, one command and one record each

Each of these ran inside the second container,
as its root.
The manager's lines below are its own record at debug level:
the default level logs the same operations and fewer of them,
and the reload and cache lines the enable question turns on are ones only the debug level writes.
Lines that a person would not see at the default level are marked where one appears.

### A marker that exists when the path unit is enabled starts the service

Command,
run with the store empty and the two unit files written,
the manager never having read them:

```sh
printf "clean\n" > /work/state/mode
: > /work/store/an-install-finished
systemctl --user enable --now mpm-shadow-prune.path
```

Status 0,
and what the manager said:

```text
Created symlink '/root/.config/systemd/user/default.target.wants/mpm-shadow-prune.path' -> '/root/.config/systemd/user/mpm-shadow-prune.path'.
Got message ... member=EnableUnitFiles ...
Got message ... member=Reload ...
Reload requested from client PID 410 ('systemctl') (unit init.scope)...
Reloading...
Modification times have changed, need to update cache.
Reloading finished in 20 ms.
Got message ... member=StartUnit ...
mpm-shadow-prune.path: Got triggered by '/work/store/an-install-finished'.
mpm-shadow-prune.service: About to execute: /work/stand-in/mpm-shadow-prune prune --toolchain
mpm-shadow-prune.service: Main process exited, code=exited, status=0/SUCCESS (success)
mpm-shadow-prune.service: Deactivated successfully.
mpm-shadow-prune.path: Changed running -> waiting
```

`mpm-shadow-prune.path` answered `ActiveState=active`,
`mpm-shadow-prune.service` answered `Result=success` and `ExecMainStatus=0`,
and the store was empty afterwards.
The pass's own journal line:

```text
2026-12-05T04:27:32+00:00 mpm-shadow-prune[415]: stand-in mpm-shadow: removed the marker, cleaned nothing, was given: prune --toolchain
```

This is the paragraph of `systemd.path(5)` the record's first link points at,
which the host's own pages of version 262 hold word for word:
"If a path already exists (in case of `PathExists=` and `PathExistsGlob=`) ... at the time the path unit is activated,
then the configured unit is immediately activated as well."

### A marker written during a pass makes the service start again as soon as the pass ends

Command,
run while the path unit was active and waiting,
with the stand-in in `install-during-pass` mode:

```sh
: > /work/store/an-install-finished
```

The stand-in of the first pass removes the marker and writes it again,
the way an install that ends during a pass leaves the file.
What the manager said,
in order:

```text
mpm-shadow-prune.path: Got triggered by '/work/store/an-install-finished'.
mpm-shadow-prune.service: About to execute: /work/stand-in/mpm-shadow-prune prune --toolchain
mpm-shadow-prune.service: Main process exited, code=exited, status=0/SUCCESS (success)
mpm-shadow-prune.service: Deactivated successfully.
mpm-shadow-prune.path: Got notified about unit deactivation.
mpm-shadow-prune.path: Got triggered by '/work/store/an-install-finished'.
mpm-shadow-prune.service: About to execute: /work/stand-in/mpm-shadow-prune prune --toolchain
mpm-shadow-prune.service: Main process exited, code=exited, status=0/SUCCESS (success)
mpm-shadow-prune.service: Deactivated successfully.
mpm-shadow-prune.path: Got notified about unit deactivation.
mpm-shadow-prune.path: Changed running -> waiting
```

No watchdog,
no timer and no other request stands between the two starts:
the second `Got triggered` follows the `Got notified about unit deactivation` of the first pass.
The two passes' own journal lines say how soon:

```text
Dec 05 04:27:38.587020 mpm-shadow-prune[436]: stand-in mpm-shadow: removed the marker, then an install finished during the pass and wrote it again, was given: prune --toolchain
Dec 05 04:27:38.595247 mpm-shadow-prune[440]: stand-in mpm-shadow: removed the marker, no install finished during this pass, was given: prune --toolchain
```

8.227 ms apart.
At the end the store was empty,
the stand-in's `one-install-finished` note was in place,
and the path unit answered `ActiveState=active`,
`Result=success`.

This is the paragraph the record's second link points at:
"When a service unit triggered by a path unit terminates (regardless whether it exited successfully or failed),
monitored paths are checked immediately again,
and the service accordingly restarted instantly."

### A pass that fails with the marker in place reaches a limit, and the path unit shows failed

Command,
run with the stand-in in `fails-leaving-marker` mode after eleven seconds with no start,
so that no start of the steps before it stood inside the manager's rate-limit window:

```sh
: > /work/store/an-install-finished
```

The limits the manager held,
with nothing typed into either file:

```text
# mpm-shadow-prune.service
StartLimitIntervalUSec=10s
StartLimitBurst=5
StartLimitAction=none
# mpm-shadow-prune.path
TriggerLimitIntervalUSec=2s
TriggerLimitBurst=200
```

The five passes that ran,
from the journal:

```text
Dec 05 04:28:08.114029 mpm-shadow-prune[465]: stand-in mpm-shadow: failing on purpose and leaving the marker where it is, was given: prune --toolchain
Dec 05 04:28:08.121853 mpm-shadow-prune[468]: stand-in mpm-shadow: failing on purpose and leaving the marker where it is, was given: prune --toolchain
Dec 05 04:28:08.129398 mpm-shadow-prune[471]: stand-in mpm-shadow: failing on purpose and leaving the marker where it is, was given: prune --toolchain
Dec 05 04:28:08.136699 mpm-shadow-prune[474]: stand-in mpm-shadow: failing on purpose and leaving the marker where it is, was given: prune --toolchain
Dec 05 04:28:08.143673 mpm-shadow-prune[477]: stand-in mpm-shadow: failing on purpose and leaving the marker where it is, was given: prune --toolchain
```

The sixth request,
and what the manager said about it:

```text
mpm-shadow-prune.service: Start request repeated too quickly.
mpm-shadow-prune.service: Failed with result 'start-limit-hit'.
mpm-shadow-prune.service: Service restart not allowed.
mpm-shadow-prune.service: Job 183 mpm-shadow-prune.service/start finished, result=failed
mpm-shadow-prune.path: Failed with result 'unit-start-limit-hit'.
mpm-shadow-prune.path: Changed running -> failed
```

The statuses the manager answered:

```text
# mpm-shadow-prune.service
ActiveState=failed
SubState=failed
Result=start-limit-hit
ExecMainStatus=1
# mpm-shadow-prune.path
LoadState=loaded
ActiveState=failed
SubState=failed
UnitFileState=enabled
Result=unit-start-limit-hit
# systemctl --user is-failed mpm-shadow-prune.service mpm-shadow-prune.path
failed
failed
```

**The limit that stopped the loop is the service's start limit,
not the path unit's trigger limit**,
and the manager's own words say so in two places:
`Failed with result 'start-limit-hit'` names the service's limit,
and the path unit's result,
`unit-start-limit-hit`,
is the manager's name for "the unit this path activates hit its start limit".
The path unit's own trigger limit never came near:
it allows 200 activations in 2 s,
while the first and the last of the five passes stand 29.644 ms apart.
Five passes ran,
the sixth was refused,
and the path unit stopped watching.
The marker was still in the store afterwards,
which is the state a person finds.

This is the paragraph the record's third link points at:
"Unlike other service failures,
the error condition that the start rate limit is hit is propagated from the service
unit to the path unit and causes the path unit to fail as well,
thus ending the loop."

The build therefore has a loop that ends by itself,
twice over:
the pass removes the marker first,
and a pass that fails without removing it stops at the manager's own start limit
after five attempts in 10 s.

### One pass leaves one journal line with its final status

What this shows is one journal line and,
beside it,
the manager's answer about the unit.
The line is the stand-in's own print;
the final status comes from `systemctl show` and `systemctl status`,
not from a journal line.
What a user manager at its default log level writes into the journal for one pass was **not measured**:
the manager here was started with `--log-target=console`,
so its own start and finish lines went to a file.

Command,
one pass started on its own with the stand-in in `clean` mode:

```sh
systemctl --user reset-failed mpm-shadow-prune.service mpm-shadow-prune.path
systemctl --user start mpm-shadow-prune.service
```

What the manager answered after it:

```text
ActiveState=inactive
SubState=dead
Result=success
ExecMainStatus=0
```

The manager's own report of that pass,
its last lines only:

```text
○ mpm-shadow-prune.service
     Loaded: loaded (/root/.config/systemd/user/mpm-shadow-prune.service; static)
     Active: inactive (dead) since Sat 2026-12-05 04:28:36 UTC; 1s ago
 Invocation: a590ef6c415c4b3791bc076c63e34588
TriggeredBy: ○ mpm-shadow-prune.path
    Process: 494 ExecStart=/work/stand-in/mpm-shadow-prune prune --toolchain (code=exited, status=0/SUCCESS)
   Main PID: 494 (code=exited, status=0/SUCCESS)
```

The whole of what the pass left in the journal:

```text
Dec 05 04:28:36.168285 mpm-shadow-prune[494]: stand-in mpm-shadow: removed the marker, cleaned nothing, was given: prune --toolchain
lines the pass left in the journal: 1
```

One pass,
one line,
and the final status beside it.
The `Invocation:` value changed between passes,
which is how one pass's lines are told from the next one's.

### The default start timeout does not end a pass, and a typed one does

This is the one step where a line was written into the service file,
because a line is what the step is about.
It is the only difference between the two arms.

Arm one,
with the service file as quoted above,
a pass that sleeps 100 s started on its own:

```sh
printf "100\n" > /work/state/sleep-seconds
systemctl --user start mpm-shadow-prune.service
```

The timeout the manager held for the unit as written,
and the same property for a unit that is not oneshot:

```text
# mpm-shadow-prune.service
Type=oneshot
TimeoutStartUSec=infinity
TimeoutStopUSec=1min 30s
# dbus-broker.service
Type=notify-reload
TimeoutStartUSec=1min 30s
```

The pass ran to its end:

```text
Dec 05 04:29:13.252247 mpm-shadow-prune[515]: stand-in mpm-shadow: removed the marker, now sleeping 100 s, was given: prune --toolchain
Dec 05 04:30:53.254244 mpm-shadow-prune[515]: stand-in mpm-shadow: slept and returned, was given: prune --toolchain
```

`Result=success`,
`ExecMainStatus=0`,
and the manager's own count of it:
`mpm-shadow-prune.service: Consumed 9ms CPU time over 1min 40.042s wall clock time, 3.6M memory peak.`
Nothing killed it,
and nothing in the record names a timeout.

Arm two,
the same 100 s pass,
with `TimeoutStartSec=90` appended to the service file and the manager reloaded:
the number is the one the manager itself holds for `dbus-broker.service`,
read in arm one,
not a number this round invented.

```sh
printf 'TimeoutStartSec=90\n' >> /root/.config/systemd/user/mpm-shadow-prune.service
systemctl --user daemon-reload
systemctl --user show mpm-shadow-prune.service --property=TimeoutStartUSec   # 1min 30s
systemctl --user start mpm-shadow-prune.service
```

```text
Job for mpm-shadow-prune.service failed because a timeout was exceeded.
start status: 1
mpm-shadow-prune.service: start operation timed out. Terminating.
mpm-shadow-prune.service: Main process exited, code=killed, status=15/TERM
mpm-shadow-prune.service: Failed with result 'timeout'.
mpm-shadow-prune.service: Changed stop-sigterm -> failed
mpm-shadow-prune.service: Consumed 8ms CPU time over 1min 30.081s wall clock time, 4.2M memory peak.
```

`Result=timeout`,
`ExecMainStatus=15`,
and the pass's own journal holds the line that says it was still sleeping:
no `slept and returned` line exists for that pass.

Arm two is also the control of arm one:
it shows the probe can show a kill,
so arm one's silence is the manager not killing a pass rather than the probe not looking.

`systemd.service(5)` says why,
in the sentence the manager's `TimeoutStartUSec=infinity` rests on:
"Defaults to `DefaultTimeoutStartSec=` set in the manager,
except when `Type=oneshot` is used,
in which case the timeout is disabled by default."

## The enable call the build rests on

The record says the command "enables its unit without a reload of the manager" (line 8357),
and `systemctl(1)` says of `enable`:
"After the symlinks have been created,
the system manager configuration is reloaded (in a way equivalent to daemon-reload),
in order to ensure the changes are taken into account immediately",
with `--no-reload` to skip that.

Both arms ran against a user manager that had never read either unit file:
the files were taken out of the unit path,
the manager was asked to quit and a fresh one started,
the files were written back,
and the manager's record held no line naming them.

### Arm one: `enable --now`

`systemctl --user enable --now mpm-shadow-prune.path` answered 0,
and the record shows a reload of the manager,
requested by `systemctl` itself,
before the start:

```text
Got message ... member=EnableUnitFiles ...
Got message ... member=Reload ...
Reload requested from client PID 410 ('systemctl') (unit init.scope)...
Reloading...
Modification times have changed, need to update cache.
Reloading finished in 20 ms.
Got message ... member=StartUnit ...
mpm-shadow-prune.path: Got triggered by '/work/store/an-install-finished'.
```

So this call **does** reload the manager.
The path unit started,
and the marker that existed started the service.

### Arm two: `enable --no-reload` then `start`

```sh
systemctl --user enable --no-reload mpm-shadow-prune.path
systemctl --user start mpm-shadow-prune.path
```

`enable --no-reload` answered 0 and created the symlink.
Its record,
from the `EnableUnitFiles` call to the next message,
holds no reload line at all:

```text
Got message ... member=EnableUnitFiles ...
Sent message ... member=UnitFilesChanged ...
Sent message ... method_return ...
Got disconnect on private connection.
```

`start` answered 0 with a warning on its own standard error:

```text
Warning: The unit file, source configuration file or drop-ins of mpm-shadow-prune.path changed on disk. Run 'systemctl --user daemon-reload' to reload units.
```

and the manager then refreshed its own unit-file cache inside the start request:

```text
Got message ... member=StartUnit ...
Modification times have changed, need to update cache.
unit_file_build_name_map: normal unit file: /root/.config/systemd/user/mpm-shadow-prune.path
unit_file_build_name_map: normal unit file: /root/.config/systemd/user/mpm-shadow-prune.service
...
mpm-shadow-prune.path: Changed dead -> waiting
```

and the units answered `LoadState=loaded`,
`ActiveState=active`,
`UnitFileState=enabled`.
No reload of the manager happened in this arm:
a reload is `member=Reload` / `Reloading...` / `Reload requested from client`,
and none of those appears.

### Which call the build can use

Either,
and the record's sentence decides between them.
`enable --now` is one call and reloads the manager;
`enable --no-reload` plus `start` is two calls,
reloads nothing,
and still starts a unit file the manager had never read,
because the manager refreshes its cache when a client asks it to load a unit.
The record's "enables its unit without a reload of the manager" is true only of the second,
and of it it is true.

The build's command also runs where `install` may run as a user with a live user manager.
The manager's answer to a start is what tells the two apart in the field:
a manager that will not start a unit file it has not loaded refuses with a message naming the unit as not found,
and the manager here did not refuse.

**What no reading settled.**
Whether every manager version behaves this way.
This round read one version,
`systemd 262 (262.2-1-arch)`,
inside one container,
on this machine's kernel.
The cache refresh on a load request is a property of that manager,
not of the manual:
`systemctl(1)` still tells a person to run `daemon-reload` after writing a unit file by hand,
which the warning in arm two repeats,
while the manager in arm two started the unit without one.
A build that writes the unit files and enables them on a manager of another version should keep
`daemon-reload` reachable as its fallback,
and the record's sentence is about a call the build makes once,
not about what happens if the manager refuses.

## What this settles for the build

- **The two unit files the answer names work as the answer says,
  with one line added and one default understood.**
  `[Install] WantedBy=` is the added line;
  a `Type=oneshot` service needs no `TimeoutStartSec=`.
- **The path unit starts the pass from a marker that exists at enable time,
  and again as soon as a pass that found the marker in place ends** (8.227 ms in this container).
- **A pass that fails without removing the marker stops at the service's start limit** and leaves the path unit
  `failed` with `Result=unit-start-limit-hit`;
  the manager's default is 5 starts in 10 s,
  and nothing in either file types it.
- **`enable --now` reloads the manager and `enable --no-reload` followed by `start` does not**,
  and both start the unit here.
- **A pass may take as long as it needs**:
  nothing ends a `Type=oneshot` service by default,
  and a typed `TimeoutStartSec=` is the only thing that would.
- **The path unit's trigger limit (200 in 2 s) is far above what a failing pass reaches before the service's own
  start limit stops it**,
  so it is not the limit the build must reason about.

## What this does not settle

- **Nothing about the real `mpm-shadow`.**
  Every pass here was the stand-in.
  The cost the marker write adds to `install`,
  and the pass's own success and failure modes,
  are not measured here;
  the record leaves the marker write to be measured against `main` with an interleaved control.
- **Nothing about a machine that has no checkout of this repository**,
  which the record leaves open with the scope question:
  the option's `ExecStart=` names `prune --toolchain` and no scope.
- **Nothing about the names**:
  the answer calls the unit names proposals,
  and this round wrote the ones it proposed.
  A different name changes nothing measured here,
  as long as the path unit and the service share it.
- **Nothing about how a person learns the path unit failed.**
  It shows as `failed` in `systemctl --user`,
  and the marker stays in the store;
  whether `install` or the next pass should say so is the build's to decide.
- **Nothing about a manager of another version**,
  as above.
- **Nothing about a store on a filesystem where inotify does not report**:
  `systemd.path(5)` says path units cannot watch what another machine changes on NFS,
  and this round measured one local folder.

## What failed, and where its whole output is kept

Three steps of the round failed and each has its whole output kept,
under a name of its own,
in the round's scratch folder `keep/`:

- `step-4b-diagnose-the-killed-exec.log` and `step-4b-why-the-container-exited.log`:
  behaviour 4b's first attempt ended with the exec's status 137 and the container gone.
  This is what led to the `RuntimeMaxSec` finding above;
  the behaviour was measured again in the second container,
  and that log is the one quoted here.
- `step-5-arm-without-a-reload.log`:
  the first attempt at the enable question.
  It was thrown away because the query the script ran first (`systemctl --user show`) made the manager load the units,
  which is the second quirk below.
  The arm was measured again against a manager that had never been asked,
  and that log is the one quoted.
- `step-3-2-setup-inside-the-container.log` (first line of it):
  `podman cp` into a container whose `/work` did not exist yet said
  `Error: "/work/setup.sh" could not be found on container ...`.
  `/work` was made first and the copy ran.

The round's own scratch folder was first made under the name without the `pi-` prefix the brief gives
(`.../agent/git-policy-cli-...-scratch`).
It was copied to the brief's folder and every later command wrote there;
the folder with the wrong name and the machine id inside it were removed after the container was gone.

## The quirks, and the records written for them

Two behaviours of these programs were met on the way and are recorded where the repository keeps a
troubleshooting note:

- `doc/troubleshooting/a-detached-container-ends-when-the-scope-that-started-it-hits-runtimemaxsec.md`:
  a container started with `podman run --detach` inside a `systemd-run --user --scope` ends when that scope's
  `RuntimeMaxSec` fires,
  because its monitor stays in the scope's cgroup while the container's init does not.
- `doc/troubleshooting/reading-a-user-manager-started-by-hand-inside-a-container.md`:
  `journalctl --user-unit=` finds nothing for such a manager's units,
  because journald records them with `_SYSTEMD_UNIT=` and no `_SYSTEMD_USER_UNIT=`;
  and asking such a manager about a unit it has not read (`systemctl show`) makes it read that unit,
  so the observation has to come after the measurement,
  not before it.

## What was run, and what was not

- The container ran on this workstation inside `systemd-run --user --scope --slice=agent-work.slice` scopes,
  with `MemoryMax`,
  `CPUQuota`,
  `TasksMax`,
  `IOWeight=1` and `RuntimeMaxSec` on each.
- Nothing on this workstation was written,
  enabled,
  started,
  stopped,
  masked or reloaded:
  no `systemctl` of this account changed anything,
  `~/.config/systemd/user` was not touched,
  and no unit of this account was asked for anything but a read.
- The `systemctl` and `journalctl` calls above all ran **inside** the container,
  against that container's own system manager and its own hand-started user manager.
- Both containers were removed when the round's measurements were over,
  and `podman ps --all` holds neither of their names.
- The repository's linter ran on this file and on the two troubleshooting files,
  and each was rendered once with `pandoc --from=gfm --to=html5` and read.
