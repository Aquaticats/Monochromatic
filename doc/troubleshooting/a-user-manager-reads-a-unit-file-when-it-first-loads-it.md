# A user manager reads a unit file when it first loads that unit, and only a reload makes it read one it already holds

A unit file written after the manager started is read at the next load:
`systemctl --user enable --no-reload --now` writes the enablement symlink,
starts the unit,
and the manager runs the file's own words,
without a reload.
A unit file written while the manager already holds a copy of that unit is **not** read:
the manager runs the copy it holds,
and nothing short of letting it unload that copy (stop it,
and wait until it is gone) or a reload of the whole manager makes it read the file again.
A reload of this workstation's user manager once took 139770 ms,
timed out inside the manager,
and ended the graphical session with every application in it ([the record](plasma-session-ended-after-service-manager-timeouts.md)),
so the two units this package installs ask for none:
they make the manager let go instead,
and where it will not,
the install starts the watch again on the words that manager holds,
and says so in words a person can act on.
A manager that started with the path unit enabled never lets go of the copy it read,
because another loaded unit references it,
which the section "A manager that started with the unit enabled keeps it,
and no reload-free step makes it read the new file" measures.

This file holds the passages,
the measurements,
and the limits.
Measured on 2026-11-30 with systemd **262 (262.2-1-arch)** in a container whose user manager was its own,
and again on 2026-12-08 in the shape this account's manager has;
the workstation runs the same version (`systemctl --user --version`).

## The passages

`systemctl --user --version` answered `systemd 262 (262.2-1-arch)`.
The manual pages are the installed ones:
`/usr/share/man/man1/systemctl.1.gz`,
`/usr/share/man/man5/systemd.unit.5.gz` and `/usr/share/man/man5/systemd.path.5.gz`,
rendered by `man --pager=cat` and read from their roff source.

### A unit's configuration is loaded the first time it is referenced

systemd.unit(5),
under "UNIT GARBAGE COLLECTION":

> The system and service manager loads a unit's configuration automatically when a unit is referenced for the first time.

That load is a read of the file on disk,
at that moment.

### A unit already loaded keeps the configuration it read, until a reload

systemd.unit(5),
the same section:

> Use systemctl daemon-reload or an equivalent command to reload unit configuration while the unit is already loaded.
> In this case,
> all configuration settings are flushed out and replaced with the new configuration (which however might not be in effect immediately),
> however all runtime state is saved/restored.

The words "while the unit is already loaded" are the whole matter:
a manager that has a unit's configuration does not re-read the file on its own.

### What a reload is

systemctl(1),
`daemon-reload`:

> Reload the systemd manager configuration.
> This will rerun all generators (see systemd.generator(7)),
> reload all unit files,
> and recreate the entire dependency tree.

The whole manager's tree,
not one unit's file:
that is what is slow on this machine and what the incident record measured at 139770 ms.

### `enable` reloads, and `--no-reload` is what stops it

systemctl(1),
`enable`:

> After the symlinks have been created,
> the system manager configuration is reloaded (in a way equivalent to daemon-reload),
> in order to ensure the changes are taken into account immediately.

systemctl(1),
`--no-reload`:

> When used with enable,
> disable,
> preset,
> mask,
> or unmask,
> do not implicitly reload daemon configuration after executing the changes.

systemctl(1),
`disable`:

> This command implicitly reloads the system manager configuration after completing the operation.

systemctl(1),
`enable`,
on starting:

> Note that this does not have the effect of also starting any of the units being enabled.
> If this is desired,
> combine this command with the --now switch,
> or invoke start with appropriate arguments later.

So `enable --no-reload --now` writes the symlink (the file operation `enable` is),
starts the unit (the `--now`),
and reloads nothing.
The symlink is what a manager starting at a login reads with every other unit file,
and a lingering account's manager starts at a boot instead,
so skipping the reload costs the running manager's *knowledge* of the symlink and nothing else;
`--now` is what starts the watch for this session.

### `systemctl cat` cannot say what the manager holds

systemctl(1),
`cat`:

> Note that this shows the contents of the backing files on disk,
> which might not match the system manager's understanding of these units if any unit files were updated on disk and the daemon-reload command was not issued since.

The files,
never the manager's copy:
it cannot answer the question.

### The watch fires when the watched file is closed after a write

systemd.path(5),
`PathChanged=`:

> PathChanged= may be used to watch a file or directory and activate the configured unit whenever it changes.
> It is not activated on every write to the watched file but it is activated if the file which was open for writing gets closed.

Git appends its reflog line and closes the file,
which is the shape that fires.

### Where the user's unit files are read from

systemd.unit(5),
the table of user unit load paths:

> $XDG_CONFIG_HOME/systemd/user or $HOME/.config/systemd/user

> User configuration (`$XDG_CONFIG_HOME` is used if set,
> `~/.config` otherwise)

The task writes `<home>/.config/systemd/user` and never reads `$XDG_CONFIG_HOME`,
so a `--home` on its command line names every path.

## The measurements

All of them ran in one rootless container per probe,
whose **user manager was its own**:
the CachyOS base image (`docker.io/cachyos/cachyos-v4:latest`,
systemd `262.2-1-arch`),
started with `podman run --detach --cpus=2 --memory=2g --pids-limit=1024 --network=none --security-opt label=disable --systemd=always --stop-signal SIGRTMIN+3 IMAGE /usr/lib/systemd/systemd`,
and the user manager started inside it as a detached process:

```sh
# inside the container, once; its own session bus, its own manager, nothing of the host's
mkdir --parents /etc/systemd/user/dbus-broker.service.d /root/.config/systemd/user /run/user/0
chmod 700 /run/user/0
# dbus-broker-launch cannot run in a rootless container ("Package not installed"), the same stand-in
# doc/troubleshooting/systemd-scope-adopting-an-exiting-pid-stays-running-empty.md used for the system bus
cat > /etc/systemd/user/dbus-broker.service.d/probe.conf <<'EOF'
[Service]
Type=notify
ExecStart=
ExecStart=/usr/bin/dbus-daemon --session --address=systemd: --nofork --nopidfile --systemd-activation --syslog-only
EOF
sh -c 'exec env XDG_RUNTIME_DIR=/run/user/0 /usr/lib/systemd/systemd --user > /user-manager.log 2>&1' &
```

Every `systemctl` inside the container was run as `env XDG_RUNTIME_DIR=/run/user/0 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus systemctl --user --no-ask-password ...`.
The two unit files were the package's own templates with their placeholders filled,
and the service's interpreter was a stand-in (`@NODE@` `/bin/sh`,
`@PROGRAM@` a script that records its own start clock and the words it was given),
because the image has no node.

The fixture checkout lived on this machine and was bind-mounted in (`--volume <folder>:/fixture:Z`),
so every move of `main` was a real commit by this machine's git and both clocks were one kernel clock.
The container's own git cannot create a directory in it (`/fixture/repo/.git: Permission denied`,
from `git init`,
while `mkdir` from the shell succeeds,
with AppArmor unconfined as well as with it,
on the container's own `fuse-overlayfs` layer as well as on the bind mount);
the cause was not established and is not this record's subject.

### A file written after the manager started is read when the unit is first loaded

The two files were written into `/root/.config/systemd/user` and nothing about them was asked before the enable (`systemctl cat` reads the files,
and it printed them).
Then:

```sh
# the install the task now issues; 64 to 101 ms in the container
systemctl --user --no-ask-password enable --no-reload --now pi-plugins-refresh.path   # exit 0
systemctl --user --no-ask-password is-enabled pi-plugins-refresh.path                 # enabled
systemctl --user --no-ask-password is-active pi-plugins-refresh.path                  # active
systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain 'pi-plugins-refresh.*'
```

```text
pi-plugins-refresh.path    loaded active   waiting Start the rebuild (first words) of Pi's built plugin files when main of /fixture/repo moves
pi-plugins-refresh.service loaded inactive dead    Rebuild the built files (first words) Pi loads, for the commit main of /fixture/repo stands at
```

The description in that listing is the one the manager read from the file,
and a real commit to the fixture checkout started the service,
whose run recorded the words of the file's own `ExecStart` (`--repository /fixture/repo`).
The delay from the commit's return to the program's own start clock:
**8.6 ms**,
**10.3 ms**,
**12.0 ms**,
**15.1 ms** and **17.9 ms** across the arms (the commit itself took 74.0 ms).
No arm's manager logged a reload line.

### The control: a reload does show up in the manager's own log

```sh
systemctl --user --no-ask-password enable --now probe-control.path   # the words the task issued before this change
```

```text
Reload requested from client PID 243 ('systemctl') (unit init.scope)...
Reloading...
Reloading finished in 21 ms.
```

Three reload lines,
where every `--no-reload` arm logged none.
So the absence of reload lines is a measurement and not a missing feature of the log.

### A file changed under a manager that holds the unit is not read

The two files were overwritten with other words (another `Description`,
another program) while the path unit was active:

```sh
systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain 'pi-plugins-refresh.*'
# still both units, with the FIRST description: the manager holds what it read
```

A real commit then started the service and it ran the **first** program,
6.5 ms after the commit:
the manager's copy,
not the file.
This is the state an install over an older install meets.

### The reload-free route: stop it, wait until the manager lists neither, then enable

```sh
# the service's last run: refused with `not loaded` when the manager holds no such unit
systemctl --user --no-ask-password reset-failed pi-plugins-refresh.service
# the watch: 150 to 239 ms
systemctl --user --no-ask-password stop pi-plugins-refresh.path
# what the manager holds now, which is empty
systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain \
  pi-plugins-refresh.service pi-plugins-refresh.path
systemctl --user --no-ask-password enable --no-reload --now pi-plugins-refresh.path
```

The manager listed **neither unit at the first question after the stop**,
68 to 152 ms after it across the arms (one question every time),
and the following commit started the **second** program,
10.9 to 17.9 ms after the commit:
the file's own words.

### The failed run keeps its unit loaded until the install clears it

A run whose program exits 1 leaves `LoadState=loaded ActiveState=failed Result=exit-code`,
and a failed unit is not garbage-collected.
With the reset done first,
the stop,
the wait (112 ms,
one question) and the enable ran the next file's own words 10.9 ms after a commit;
without it,
the wait below is what an install reports.

### A run that is going cannot be made to let go

A service whose program sleeps 12 s is `activating start` and its unit stays loaded.
The reset-failed is accepted and the stop of the path unit ends the watch,
but the manager listed the service on every one of **41 questions over 5 s**,
still `loaded activating start`.
So the install cannot reach the file's own words while a rebuild runs:
that is the case the task reports rather than waits out.
After the run ended (the second wait found the manager had let go 5.2 s later),
a second install's enable started the next file's own words 9.3 ms after a commit.

### `list-units` is the question that does not load a unit

```sh
# two files written, nothing else asked:
systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain 'pi-plugins-refresh.*'   # empty
systemctl --user --no-ask-password show --property=LoadState pi-plugins-refresh.path                        # LoadState=loaded
systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain 'pi-plugins-refresh.*'   # empty again
```

`show` loads the unit from the file it finds,
and the copy is gone once the question ends,
so `show` answers `loaded` whatever the manager held before.
`list-units` names only what the manager holds without loading anything,
which is why the install and the removal ask it.

### `NeedDaemonReload` is not a question about the file's text

Right after a fresh `enable --no-reload --now`,
both units answered `NeedDaemonReload=yes`,
although the manager had just read those files.
systemd 262.2,
`src/core/unit.c:3884`,
`unit_need_daemon_reload` returns true first when the manager's unit-file-state cache is outdated:

```c
bool unit_need_daemon_reload(Unit *u) {
        assert(u);
        assert(u->manager);

        if (u->manager->unit_file_state_outdated)
                return true;
```

and `src/core/dbus-manager.c:2438` sets that flag when `enable`,
`disable`,
`mask` or `unmask` changed something on disk without a reload since (`manager_unit_files_changed`).
So after any reload-free `enable` the property is `yes` for every unit,
whatever its text,
and it cannot say whether the manager holds older words.
Nothing else in the manager's D-Bus surface answers that either:
`FragmentPath`,
`LoadState` and the description are what the manager holds,
not what it read.
That is a limit of `--check` (see section `NeedDaemonReload is not a question about the file's text`).

### What each command answers when there is nothing to act on

A step has to tolerate a machine where the units were never installed,
and these are the exact answers:

```text
systemctl --user stop pi-plugins-refresh.path                    exit 5  Unit pi-plugins-refresh.path not loaded.
systemctl --user disable --no-reload --now pi-plugins-refresh.path  exit 1  Failed to disable unit: Unit pi-plugins-refresh.path does not exist
systemctl --user reset-failed pi-plugins-refresh.service         exit 1  ... Unit pi-plugins-refresh.service not loaded.
systemctl --user is-enabled pi-plugins-refresh.path              exit 4  not-found          (a unit file that is not there)
systemctl --user is-enabled pi-plugins-refresh.path              exit 1  disabled           (the file is there, nothing enabled)
systemctl --user list-units --all ... pi-plugins-refresh.*       exit 0  nothing
```

`disable --no-reload --now` answers exit 0 when the file is there and nothing is enabled,
and 190 ms when the path unit was enabled and active,
after which `is-enabled` answers `disabled` and `list-units` names neither unit.

### The removal

```sh
systemctl --user --no-ask-password is-enabled pi-plugins-refresh.path                  # enabled
systemctl --user --no-ask-password disable --no-reload --now pi-plugins-refresh.path   # exit 0, 157 to 190 ms
rm --force <unit folder>/pi-plugins-refresh.path <unit folder>/pi-plugins-refresh.service
systemctl --user --no-ask-password reset-failed pi-plugins-refresh.service              # refused: not loaded
systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain 'pi-plugins-refresh.*'   # empty
systemctl --user --no-ask-password show --property=LoadState --property=FragmentPath pi-plugins-refresh.path pi-plugins-refresh.service
# LoadState=not-found, FragmentPath= (for each)
```

After that,
a move of main started **nothing** within 10 s,
and no reload line reached the manager's log.
The removal therefore reaches the state it wants on its own;
the questions above are what let it say so,
and what make it say the opposite when a manager keeps a copy.

## A manager that started with the unit enabled keeps it, and no reload-free step makes it read the new file

Every measurement in section `A manager that started with the unit enabled keeps it, and no reload-free step makes it read the new file` was taken where the account's manager started **without** the path unit enabled,
and the install's `enable` came afterwards.
The account this package serves is the other shape:
its manager starts with the unit enabled,
because a login reads the symlink an earlier install wrote
(a boot on an account that lingers).
That shape behaves differently,
and on 2026-12-08 it cost a merge to a plugin:
from 14:45 until 14:47:22 nothing watched `main`.

### What the incident met, 2026-12-08T14:45

A merge had changed `pi-plugins-refresh.service` with two new properties.
The coordinating session ran the install,
and it ended 1 with this line,
which is the whole of what it printed:

```text
the manager still holds 2 units as it read them, so it runs those words and not the ones this install wrote: pi-plugins-refresh.path    loaded inactive dead Start the rebuild of Pi's built plugin files when main of /home/user/Monochromatic moves | pi-plugins-refresh.service loaded inactive dead Rebuild the built files Pi loads, for the commit main of /home/user/Monochromatic stands at. Nothing this command runs makes it read a file it has already loaded. Two steps reach that state, and each is yours: run this install again once whatever holds them has ended (a service run that is going keeps its unit loaded until it ends), or ask the manager to reload its unit files yourself with `systemctl --user daemon-reload`. On this workstation a reload of that manager once took 139770 ms, the manager's own reload operation timed out, and the graphical session ended with every application in it (doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md), so the reload is a step you take, never one this command runs.
```

No rebuild was running.
Both units stayed `loaded inactive dead`,
and the manager went on answering `UnitFileState=enabled`,
`WantedBy=paths.target` and `NeedDaemonReload=yes` about them.
The install had stopped the watch and started nothing,
so `--check` then said `pi-plugins-refresh.path is not active, so no move of main starts the rebuild`,
and that was the only place the state showed:
a merge to a plugin between 14:45 and 14:47:22 would have reached no run.
At 14:47:22 the session started the watch by hand with
`systemctl --user --no-ask-password start pi-plugins-refresh.path`,
which runs the words the manager holds.

### The passage that explains it

The manager keeps a unit loaded while a loaded unit references it,
and systemd.unit(5),
"UNIT GARBAGE COLLECTION",
names that mechanism first:

> A unit may be referenced through a number of different mechanisms:
>
> 1. Another loaded unit references it with a dependency such as
>    After=,
>    Wants=,
>    ...
>
> 2. The unit is currently starting,
>    running,
>    reloading or stopping.
>
> 3. The unit is currently in the
>    failed
>    state.
>    (But see section `The passage that explains it`.)

The reference that matters here is the one `[Install] WantedBy=paths.target` writes:
a manager that starts with the symlink in `paths.target.wants` reads that symlink as a `Wants=` dependency,
which is a dependency `paths.target` holds,
and `paths.target` is itself kept loaded by the active `basic.target`,
which wants it.
So `paths.target` references the path unit for as long as that manager lives,
and the path unit references the service (`Triggers=`,
`Before=` and `After=`),
which is why neither is collected after a `stop`,
and why `disable --no-reload` changes nothing:
the symlink it removes is read by the manager only at a reload.

### What the container measured, 2026-12-08

The harness is the same as the measurements in section `What the container measured, 2026-12-08`:
one rootless container per arm of `docker.io/cachyos/cachyos-v4:latest`
(`systemd 262 (262.2-1-arch)`,
the workstation's own version),
started with
`podman run --detach --cpus=2 --memory=3g --pids-limit=1024 --network=none --security-opt label=disable --systemd=always --stop-signal SIGRTMIN+3 IMAGE /usr/lib/systemd/systemd`,
with the user manager started inside it by hand on its own session bus,
exactly as "The measurements" describe.
The two unit files were the package's own templates rendered for a fixture checkout at `/fixture`,
with `/bin/sh` as the interpreter and a stand-in program that records its own name and clock,
because the image has no node.
A move of `main` was a line appended to the fixture's reflog of the branch,
which is the shape Git leaves and what `PathChanged=` fires on;
this round made no real commit in the container,
unlike the arms above.

#### Arm A: the manager starts with the path unit enabled

The symlink was written before the manager started,
as a login leaves it
(and as a boot leaves it on an account that lingers).
The manager came up with the path unit `loaded active waiting`,
and `paths.target` answered this:

```text
$ systemctl --user --no-ask-password show paths.target --property=Wants --property=ActiveState
Wants=pi-plugins-refresh.path
ActiveState=active
```

A move started the service on the file's words (`record-the-run.sh`).
The service's file was then overwritten with other words:
another program,
`MemorySwapMax=2G`,
`TasksMax=512` and `OOMPolicy=stop`,
and the same `Description`.
The manager went on answering the copy it had read:

```text
$ systemctl --user --no-ask-password show pi-plugins-refresh.service --property=NeedDaemonReload --property=Description --property=ExecStart --property=MemorySwapMax --property=TasksMax --property=OOMPolicy
Description=Rebuild the built files Pi loads, for the commit main of /fixture stands at
NeedDaemonReload=yes
OOMPolicy=continue
ExecStart={ path=/bin/sh ; argv[]=/bin/sh /probe/record-the-run.sh --repository /fixture ; ignore_errors=no ; start_time=[Tue 2026-12-08 19:53:08 UTC] ; stop_time=[Tue 2026-12-08 19:53:08 UTC] ; pid=151 ; code=exited ; status=0 }
MemorySwapMax=3221225472
TasksMax=1024
```

The install's steps then ran:
`reset-failed pi-plugins-refresh.service` (exit 0),
`stop pi-plugins-refresh.path` (exit 0,
with systemctl's own
`Warning: The unit file, source configuration file or drop-ins of pi-plugins-refresh.path changed on disk`),
and the wait:

```text
the wait asked 48 times over 5010 ms and its last answer held:
pi-plugins-refresh.path    loaded inactive dead Start the rebuild of Pi's built plugin files when main of /fixture moves
pi-plugins-refresh.service loaded inactive dead Rebuild the built files Pi loads, for the commit main of /fixture stands at
```

The same wait in arm C ended where it did here (48 questions over 5015 ms),
and in arm D (48 questions over 5046 ms).
No arm of this shape ever listed neither unit.

The step this round added then ran:
`start pi-plugins-refresh.path` (exit 0),
`is-active` answered `active`,
and the next move ran the words the manager holds (`record-the-run.sh`),
so the watch is running again and the older words are what it runs.

#### Arm B, the control: the manager starts without the unit

The same steps against a manager that started with no unit file and was given
`enable --no-reload --now pi-plugins-refresh.path` afterwards,
which is the shape every measurement in section `Arm B, the control: the manager starts without the unit` used.
`paths.target` answered this:

```text
$ systemctl --user --no-ask-password show paths.target --property=Wants --property=ActiveState
Wants=
ActiveState=active
```

The file was overwritten with the second words,
and the install's steps ran:

```text
the wait asked 1 times over 5 ms and its last answer held:

$ systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain pi-plugins-refresh.*
[exit 0]
```

The manager listed neither unit at the first question,
and the `enable --no-reload --now` that followed ran the file's own words at the next move
(`record-the-run-B.sh`).
So the question this measurement asks can be answered both ways,
and the difference between the arms is one line:
`Wants=pi-plugins-refresh.path` against `Wants=`.

#### Arm C and arm D: what holds the chain

Stopping the referrer does not free the unit either.
After the failed wait above,
arm C ran `stop paths.target`,
and the wait found both units still listed (47 questions over 5014 ms).
Arm D asked what holds the target:

```text
$ cat /usr/lib/systemd/user/basic.target
...
Wants=sockets.target timers.target paths.target
After=sockets.target timers.target paths.target
```

```text
$ systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain basic.target
basic.target loaded active active Basic System
[exit 0]
$ systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain paths.target
paths.target loaded inactive dead Paths
[exit 0]
```

So the chain is `basic.target` (active) wants `paths.target`,
which stays loaded although it is inactive,
and `paths.target` wants the path unit,
which references the service.
`stop paths.target` takes the target out of service and leaves it loaded,
so nothing in the chain is collected.

#### The reload-free routes, and what each one does

The install's own steps,
which no longer leave the watch stopped,
are these three:

```sh
systemctl --user --no-ask-password reset-failed pi-plugins-refresh.service
systemctl --user --no-ask-password stop pi-plugins-refresh.path
# the wait above, then, because it did not let go:
systemctl --user --no-ask-password start pi-plugins-refresh.path
```

Measured in arm A:
the watch is active again and the next move runs the words the manager holds,
which are not the file's.
The machine is where it was before the install,
with the files it wrote waiting for the manager's next read of them.

The candidate this round measured second was to take the enablement away and put it back without a reload:

```sh
systemctl --user --no-ask-password disable --no-reload --now pi-plugins-refresh.path
systemctl --user --no-ask-password enable --no-reload --now pi-plugins-refresh.path
```

Measured in arm A:
`disable --no-reload --now` removed the symlink (exit 0,
with its own warning that the file changed on disk),
`list-units` still named both units,
`show paths.target --property=Wants` still answered `Wants=pi-plugins-refresh.path`,
and after the `enable --no-reload --now` the next move ran **the words the manager holds**
(`record-the-run.sh`),
not the file's.
So this route does not make this manager read the file either.

The one step that does make it read is `systemctl --user daemon-reload`,
which reloads every unit file of the manager
(the passage in section `The reload-free routes, and what each one does`,
"What a reload is"),
and on this workstation that has the recorded failure:
139770 ms,
the manager's own reload operation timed out,
and the graphical session ended with every application in it
([the record](plasma-session-ended-after-service-manager-timeouts.md)).
No step of the task runs it.

### A lingering account reads no unit file at a login

`loginctl(1)`,
`enable-linger`:

> If enabled for a specific user,
> a user manager is spawned for the user at boot and kept around after logouts.

A manager kept around after a logout is the manager the next login meets again,
and a manager reads a unit file only when it first loads that unit,
or at a reload,
so on such an account a logout and a login reads nothing,
and only a boot or a reload a person runs makes it read the files again.
This workstation's account is that shape:
`loginctl show-user <account> --no-ask-password --property=Linger` answered `Linger=yes` on 2026-12-08,
and the answer's page is the one the passages in section `A lingering account reads no unit file at a login` come from
(`systemd 262 (262.2-1-arch)`).
An account that does not linger gets a manager at its first login and loses it when its last session ends,
so there the next login after every session has ended reads the files as well.
The install and the check ask that question of the login manager and print the words their answer gives,
which is why no sentence of either says "a login or a boot" without the account's own answer beside it.

### What a person can do

Nothing a command may run makes this manager read a unit file it already holds,
so what makes it read the files is the manager's own next read of them,
which is a boot or a reload a person runs on an account that lingers,
as this workstation's account does,
and on an account that does not linger a boot or a login after every session of it has ended.
Three steps stand,
and each is a person's own:

- Do nothing.
  The watch runs on the older words,
  which is the state it was in before the install,
  and the file the install wrote is read at the next boot.
  A move of `main` reaches a rebuild in the meantime.
- Run `systemctl --user daemon-reload` yourself,
  with [the record](plasma-session-ended-after-service-manager-timeouts.md) of what a reload did on
  this workstation beside it.
  It reads every unit file of the manager at once,
  so every other pending change of it lands at that moment too.
- Log out and in again,
  which starts a manager that reads every unit file as it finds it.
  This reads the files on an account that does not linger,
  whose manager ends with its last session;
  on a lingering account the manager survives the logout and reads nothing again,
  so there the boot is what reads them.

## What the task does now

`installTheUnits` writes both files,
verifies them with `systemd-analyze --user verify`,
asks the manager which of the two it lists,
and:

- holds neither:
  `enable --no-reload --now pi-plugins-refresh.path`,
  which starts the watch with the file's own words.
- holds one:
  `reset-failed` the service,
  `stop` the path unit,
  and wait,
  bounded at 5 s,
  until the manager lists neither,
  then the same enable.
- still holds one after the bound:
  start the path unit again,
  which runs the words the manager holds,
  report one sentence saying that the watch runs on those older words,
  and that the file this install wrote is read at the manager's next read of its files,
  whose moment depends on whether the account lingers:
  the next boot on an account that lingers,
  and the next login after every session of it has ended on one that does not,
  or after a reload a person runs either way,
  and end one.

  Two states end here,
  and the sentence covers both:
  a rebuild that is going,
  whose unit the manager keeps until it ends,
  and a manager that started with the path unit enabled,
  whose `paths.target` references the copy for as long as that manager lives.
  The watch is the one thing an install must not take away,
  so it is started again on the words the manager holds rather than left stopped.

`removeTheUnits` asks `is-enabled` (a unit file that is not there is never disabled),
runs `disable --no-reload --now`,
removes both files,
clears the service's last run,
and asks what the manager still lists;
where it holds a copy,
the report names it and the two steps.

`checkTheUnits` asks `is-enabled`,
`is-active`,
the service's last `Result`,
and,
about each unit,
the settings the manager holds for the copy it has loaded,
which it compares with the settings the file on disk makes.
That comparison is what tells a running watch's words from the file's,
and it reads the settings that decide what a move runs and what it may use:
`Description`,
`ExecStart`,
`MemoryMax`,
`MemorySwapMax`,
`OOMPolicy` and `TasksMax` of the service,
and `Description`,
`PathChanged` and `Unit` of the path unit.
A size is read as the bytes the manager answers (`3G` is `3221225472`),
and a program as the `argv[]` of the `ExecStart` struct.
`Description` alone would not do:
the file the 2026-12-08 merge changed kept its description and changed four other settings.
So it says one of three things:

- the watch runs with the words on disk,
  as far as those settings say,
  and names them;
- the watch runs with **older** words than the file on disk,
  naming each setting the manager holds differently,
  and says when the file counts:
  the manager's next read of its files,
  which is the next boot on an account that lingers and the next login after every session of it has ended on one that does not,
  or a reload a person runs;
- the watch does not run,
  naming `--install` as the mend.

It asks the manager for no reload,
and a setting outside that list is not compared.

The five-second bound is sized from the 68 to 152 ms the manager took to let go above,
and from what a run that is going costs:
it takes as long as its own `TimeoutStartSec=360s` allows,
which no terminal should wait for.
On a manager that started with the path unit enabled the wait ends at its bound every time,
as arm A measured:
what holds the copy there is a reference from another loaded unit,
and no longer wait ends it.

## The limits

- `--check` compares the settings it names and no others,
  and it reads each of them in the form the manager answers it in,
  where the table beside `COMPARED_SETTINGS` says how.
  `CPUQuota=400%` and `TimeoutStartSec=360s` are not compared,
  which the manager answers as `CPUQuotaPerSecUSec=4s` and `TimeoutStartUSec=6min`,
  and neither is `Environment`,
  `WorkingDirectory`,
  `Nice` or `IOWeight`,
  so a file that changes one of those and nothing else reads as the words on disk.
  `systemctl show` answers about the copy the manager holds,
  which is what makes the comparison possible at all.
- `--check` answering that the words on disk are the manager's says what those settings say,
  not that the manager read the file after its last write:
  a setting whose value did not change cannot show a stale copy.
- The service's interpreter in every arm was `/bin/sh`,
  not node:
  the image has no node and the package's program was not run inside the container.
  What the arms measured is the manager's reading of the file's `ExecStart` words,
  which is what the interpreter question is about.
- The incident's 139770 ms reload was not reproduced:
  this record measures what a reload is,
  and what the task does instead of asking for one.
- Nothing here was run against this workstation's own manager:
  no `systemctl` verb that changes anything ran on the host,
  and its manager was never reloaded.
  The version match was checked with `systemctl --user --version` alone.
- The container's git could not create a directory (`/fixture/repo/.git: Permission denied`),
  so the fixture checkout and its commits were this machine's.
  That is a difference from a checkout the container made itself.
- The arms of 2026-12-08 made no real commit:
  a move was a line appended to the fixture's reflog of `main`,
  which is the shape Git leaves and what `PathChanged=` fires on.
  Every arm there started from a reflog of one line.
- The first attempt at arm A wrote the unit files before the directory they live in existed,
  so the manager started with a dangling symlink and read nothing.
  Its log was thrown away and the arm was run again.
  What it showed meanwhile,
  that the manager makes a stub for a unit a target wants,
  is not used here.
- The 2026-12-08 arms ran in one container each,
  and each container's user manager was started by hand inside it,
  as the measurements in section `The limits` were.
- Nothing here measured a manager that started with the unit enabled and whose `paths.target` is
  stopped before it is started again,
  which is the one shape where a reload-free route could exist.
  An install that stopped `paths.target` would stop every other path unit of the account,
  so no install may do it.
