# A user manager reads a unit file when it first loads that unit, and only a reload makes it read one it already holds

A unit file written after the manager started is read at the next load: `systemctl --user enable --no-reload --now`
writes the enablement symlink, starts the unit, and the manager runs the file's own words, without a reload.
A unit file written while the manager already holds a copy of that unit is **not** read: the manager runs the copy it
holds, and nothing short of letting it unload that copy (stop it, and wait until it is gone) or a reload of the whole
manager makes it read the file again. A reload of this workstation's user manager once took 139770 ms, timed out inside
the manager, and ended the graphical session with every application in it
([the record](plasma-session-ended-after-service-manager-timeouts.md)), so the two units this package installs ask for
none: they make the manager let go instead, and where it will not, the task says so in words a person can act on.

This file holds the passages, the measurements, and the limits. Measured on 2026-12-01 with systemd **262
(262.2-1-arch)** in a container whose user manager was its own; the workstation runs the same version
(`systemctl --user --version`).

## The passages

`systemctl --user --version` answered `systemd 262 (262.2-1-arch)`.
The manual pages are the installed ones: `/usr/share/man/man1/systemctl.1.gz`, `/usr/share/man/man5/systemd.unit.5.gz`
and `/usr/share/man/man5/systemd.path.5.gz`, rendered by `man --pager=cat` and read from their roff source.

### A unit's configuration is loaded the first time it is referenced

systemd.unit(5), under "UNIT GARBAGE COLLECTION":

> The system and service manager loads a unit's configuration automatically when a unit is referenced for the first
> time.

That load is a read of the file on disk, at that moment.

### A unit already loaded keeps the configuration it read, until a reload

systemd.unit(5), the same section:

> Use systemctl daemon-reload or an equivalent command to reload unit configuration while the unit is already loaded.
> In this case, all configuration settings are flushed out and replaced with the new configuration (which however might
> not be in effect immediately), however all runtime state is saved/restored.

The words "while the unit is already loaded" are the whole matter: a manager that has a unit's configuration does not
re-read the file on its own.

### What a reload is

systemctl(1), `daemon-reload`:

> Reload the systemd manager configuration. This will rerun all generators (see systemd.generator(7)), reload all unit
> files, and recreate the entire dependency tree.

The whole manager's tree, not one unit's file: that is what is slow on this machine and what the incident record
measured at 139770 ms.

### `enable` reloads, and `--no-reload` is what stops it

systemctl(1), `enable`:

> After the symlinks have been created, the system manager configuration is reloaded (in a way equivalent to
> daemon-reload), in order to ensure the changes are taken into account immediately.

systemctl(1), `--no-reload`:

> When used with enable, disable, preset, mask, or unmask, do not implicitly reload daemon configuration after
> executing the changes.

systemctl(1), `disable`:

> This command implicitly reloads the system manager configuration after completing the operation.

systemctl(1), `enable`, on starting:

> Note that this does not have the effect of also starting any of the units being enabled. If this is desired, combine
> this command with the --now switch, or invoke start with appropriate arguments later.

So `enable --no-reload --now` writes the symlink (the file operation `enable` is), starts the unit (the `--now`), and
reloads nothing. The symlink is what a later login reads with every other unit file, so skipping the reload costs the
running manager's *knowledge* of the symlink and nothing else; `--now` is what starts the watch for this session.

### `systemctl cat` cannot say what the manager holds

systemctl(1), `cat`:

> Note that this shows the contents of the backing files on disk, which might not match the system manager's
> understanding of these units if any unit files were updated on disk and the daemon-reload command was not issued
> since.

The files, never the manager's copy: it cannot answer the question.

### The watch fires when the watched file is closed after a write

systemd.path(5), `PathChanged=`:

> PathChanged= may be used to watch a file or directory and activate the configured unit whenever it changes. It is not
> activated on every write to the watched file but it is activated if the file which was open for writing gets closed.

Git appends its reflog line and closes the file, which is the shape that fires.

### Where the user's unit files are read from

systemd.unit(5), the table of user unit load paths:

> $XDG_CONFIG_HOME/systemd/user or $HOME/.config/systemd/user

"User configuration ($XDG_CONFIG_HOME is used if set, ~/.config otherwise)". The task writes
`<home>/.config/systemd/user` and never reads `$XDG_CONFIG_HOME`, so a `--home` on its command line names every path.

## The measurements

All of them ran in one rootless container per probe, whose **user manager was its own**: the CachyOS base image
(`docker.io/cachyos/cachyos-v4:latest`, systemd `262.2-1-arch`), started with
`podman run --detach --cpus=2 --memory=2g --pids-limit=1024 --network=none --security-opt label=disable --systemd=always --stop-signal SIGRTMIN+3 IMAGE /usr/lib/systemd/systemd`,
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

Every `systemctl` inside the container was run as
`env XDG_RUNTIME_DIR=/run/user/0 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus systemctl --user --no-ask-password ...`.
The two unit files were the package's own templates with their placeholders filled, and the service's interpreter was a
stand-in (`@NODE@` `/bin/sh`, `@PROGRAM@` a script that records its own start clock and the words it was given), because
the image has no node.

The fixture checkout lived on this machine and was bind-mounted in (`--volume <folder>:/fixture:Z`), so every move of
`main` was a real commit by this machine's git and both clocks were one kernel clock. The container's own git cannot
create a directory in it (`/fixture/repo/.git: Permission denied`, from `git init`, while `mkdir` from the shell
succeeds, with AppArmor unconfined as well as with it, on the container's own `fuse-overlayfs` layer as well as on the
bind mount); the cause was not established and is not this record's subject.

### A file written after the manager started is read when the unit is first loaded

The two files were written into `/root/.config/systemd/user` and nothing about them was asked before the enable
(`systemctl cat` reads the files, and it printed them). Then:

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

The description in that listing is the one the manager read from the file, and a real commit to the fixture checkout
started the service, whose run recorded the words of the file's own `ExecStart` (`--repository /fixture/repo`). The
delay from the commit's return to the program's own start clock: **8.6 ms**, **10.3 ms**, **12.0 ms**, **15.1 ms** and
**17.9 ms** across the arms (the commit itself took 74.0 ms). No arm's manager logged a reload line.

### The control: a reload does show up in the manager's own log

```sh
systemctl --user --no-ask-password enable --now probe-control.path   # the words the task issued before this change
```

```text
Reload requested from client PID 243 ('systemctl') (unit init.scope)...
Reloading...
Reloading finished in 21 ms.
```

Three reload lines, where every `--no-reload` arm logged none. So the absence of reload lines is a measurement and not
a missing feature of the log.

### A file changed under a manager that holds the unit is not read

The two files were overwritten with other words (another `Description`, another program) while the path unit was
active:

```sh
systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain 'pi-plugins-refresh.*'
# still both units, with the FIRST description: the manager holds what it read
```

A real commit then started the service and it ran the **first** program, 6.5 ms after the commit: the manager's copy,
not the file. This is the state an install over an older install meets.

### The reload-free route: stop it, wait until the manager lists neither, then enable

```sh
systemctl --user --no-ask-password reset-failed pi-plugins-refresh.service   # clearing the last run's state; refused with
                                                                            # `not loaded` when the unit is not held
systemctl --user --no-ask-password stop pi-plugins-refresh.path             # 150 to 239 ms
systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain \
  pi-plugins-refresh.service pi-plugins-refresh.path                        # empty
systemctl --user --no-ask-password enable --no-reload --now pi-plugins-refresh.path
```

The manager listed **neither unit at the first question after the stop**, 68 to 152 ms after it across the arms (one
question every time), and the following commit started the **second** program, 10.9 to 17.9 ms after the commit: the
file's own words.

### The failed run keeps its unit loaded until the install clears it

A run whose program exits 1 leaves `LoadState=loaded ActiveState=failed Result=exit-code`, and a failed unit is not
garbage-collected. With the reset done first, the stop, the wait (112 ms, one question) and the enable ran the next
file's own words 10.9 ms after a commit; without it, the wait below is what an install reports.

### A run that is going cannot be made to let go

A service whose program sleeps 12 s is `activating start` and its unit stays loaded. The reset-failed is accepted and
the stop of the path unit ends the watch, but the manager listed the service on every one of **41 questions over 5 s**,
still `loaded activating start`. So the install cannot reach the file's own words while a rebuild runs: that is the
case the task reports rather than waits out. After the run ended (the second wait found the manager had let go 5.2 s
later), a second install's enable started the next file's own words 9.3 ms after a commit.

### `list-units` is the question that does not load a unit

```sh
# two files written, nothing else asked:
systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain 'pi-plugins-refresh.*'   # empty
systemctl --user --no-ask-password show --property=LoadState pi-plugins-refresh.path                        # LoadState=loaded
systemctl --user --no-ask-password list-units --all --no-pager --no-legend --plain 'pi-plugins-refresh.*'   # empty again
```

`show` loads the unit from the file it finds, and the copy is gone once the question ends, so `show` answers `loaded`
whatever the manager held before. `list-units` names only what the manager holds without loading anything, which is
why the install and the removal ask it.

### `NeedDaemonReload` is not a question about the file's text

Right after a fresh `enable --no-reload --now`, both units answered `NeedDaemonReload=yes`, although the manager had
just read those files. systemd 262.2, `src/core/unit.c:3884`, `unit_need_daemon_reload` returns true first when the
manager's unit-file-state cache is outdated:

```c
bool unit_need_daemon_reload(Unit *u) {
        assert(u);
        assert(u->manager);

        if (u->manager->unit_file_state_outdated)
                return true;
```

and `src/core/dbus-manager.c:2438` sets that flag when `enable`, `disable`, `mask` or `unmask` changed something on
disk without a reload since (`manager_unit_files_changed`). So after any reload-free `enable` the property is `yes` for
every unit, whatever its text, and it cannot say whether the manager holds older words. Nothing else in the manager's
D-Bus surface answers that either: `FragmentPath`, `LoadState` and the description are what the manager holds, not what
it read. That is a limit of `--check` (see below).

### What each command answers when there is nothing to act on

A step has to tolerate a machine where the units were never installed, and these are the exact answers:

```text
systemctl --user stop pi-plugins-refresh.path                    exit 5  Unit pi-plugins-refresh.path not loaded.
systemctl --user disable --no-reload --now pi-plugins-refresh.path  exit 1  Failed to disable unit: Unit pi-plugins-refresh.path does not exist
systemctl --user reset-failed pi-plugins-refresh.service         exit 1  ... Unit pi-plugins-refresh.service not loaded.
systemctl --user is-enabled pi-plugins-refresh.path              exit 4  not-found          (a unit file that is not there)
systemctl --user is-enabled pi-plugins-refresh.path              exit 1  disabled           (the file is there, nothing enabled)
systemctl --user list-units --all ... pi-plugins-refresh.*       exit 0  nothing
```

`disable --no-reload --now` answers exit 0 when the file is there and nothing is enabled, and 190 ms when the path unit
was enabled and active, after which `is-enabled` answers `disabled` and `list-units` names neither unit.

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

After that, a move of main started **nothing** within 10 s, and no reload line reached the manager's log. The removal
therefore reaches the state it wants on its own; the questions above are what let it say so, and what make it say the
opposite when a manager keeps a copy.

## What the task does now

`installTheUnits` writes both files, verifies them with `systemd-analyze --user verify`, asks the manager which of the
two it lists, and:

- holds neither: `enable --no-reload --now pi-plugins-refresh.path`, which starts the watch with the file's own words.
- holds one: `reset-failed` the service, `stop` the path unit, and wait, bounded at 5 s, until the manager lists
  neither, then the same enable.
- still holds one after the bound (a rebuild that is going): report the manager's own lines for what it holds, name the
  two steps that are the person's (run the install again once that run has ended, or reload the manager yourself) with
  [the record](plasma-session-ended-after-service-manager-timeouts.md), and start nothing.

`removeTheUnits` asks `is-enabled` (a unit file that is not there is never disabled), runs
`disable --no-reload --now`, removes both files, clears the service's last run, and asks what the manager still lists;
where it holds a copy, the report names it and the two steps.

`checkTheUnits` asks `is-enabled`, `is-active`, the service's last `Result`, and names `--install` as the mend for the
two manager states, because the install is the step that makes the manager let go and read the files. It asks the
manager for no reload.

The five-second bound is sized from the 68 to 152 ms the manager took to let go above, and from what a run that is
going costs: it takes as long as its own `TimeoutStartSec=360s` allows, which no terminal should wait for.

## The limits

- `--check` cannot tell that a **running** path unit's copy is older than the file. It reads what the manager holds
  (`is-active` answers `active` for a unit whose `Description` is the one it read before the file changed), and no
  property answers the text question, as measured above. Its report line says what its questions do and do not cover;
  `--install` is the step that settles it.
- The service's interpreter in every arm was `/bin/sh`, not node: the image has no node and the package's program was
  not run inside the container. What the arms measured is the manager's reading of the file's `ExecStart` words, which
  is what the interpreter question is about.
- The incident's 139770 ms reload was not reproduced: this record measures what a reload is, and what the task does
  instead of asking for one.
- Nothing here was run against this workstation's own manager: no `systemctl` verb that changes anything ran on the
  host, and its manager was never reloaded. The version match was checked with `systemctl --user --version` alone.
- The container's git could not create a directory (`/fixture/repo/.git: Permission denied`), so the fixture checkout
  and its commits were this machine's. That is a difference from a checkout the container made itself.
