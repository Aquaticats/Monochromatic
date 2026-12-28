# podman-shadow

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

Shadows `podman`.
Started as `podman`,
it deals with six Podman quirks for one call,
starts the automatic cleaning when podman can leave something behind,
then replaces itself with the real `podman`.
Standard output is the real podman's,
byte for byte,
and so is the exit status.
Its own words go to standard error,
one line when a person has to know about something,
and nothing on an ordinary call.

Why it exists:
terminals with stand-ins of `secret-store` need builds to start each step with its stand-in runtime,
and Podman 6.2.1 has faults that stop containers or copy an address that answers nowhere.
The design is in `doc/planning/a-podman-of-ours-in-front.md`.
It belongs into the tools of the whole account,
as `podman` in `~/.local/bin`,
because the folders of a checkout stand behind `/usr/bin` in a person's terminal
(see "Install").

## Modes

- Started as `podman` (a link to the binary,
  such as one in a folder first on `PATH`),
  it is the shadow described below,
  and a call that can leave something behind also starts the automatic cleaning service.
- Started under any other name,
  such as `podman-shadow`,
  it runs the `lean` subcommand,
  which runs one pass by hand or removes what Podman leaves behind after its age,
  or answers `--help` and `--version`.
  The artifact is deliberately not named `podman`,
  so a build output or a folder on `PATH` never shadows podman by accident.

## Install

It has to stand in front of the installed `podman` on `PATH`,
in every terminal and every folder.
`chromapm` puts it there:
this entry goes into the tools of the account,
`~/.config/monochromatic-dev/toolchain/chromapm.plan.jsonc`:

```json
"cargo:monochromatic-podman-shadow": {
  "request": "github:Aquaticats/Monochromatic@latest",
  "route": "archive",
  "bins": ["podman-shadow"],
  "os": ["linux"],
  "options": {
    "tagPrefix": "monochromatic-podman-shadow-v",
    "postinstall": {
      "when": "always",
      "link": { "sourceBin": "podman-shadow", "linkName": "podman" }
    }
  }
}
```

Then these two commands fetch it and link it as `podman` in `~/.local/bin`:

```sh
# in any folder, in fish, bash, zsh or PowerShell
chromapm update --global cargo:monochromatic-podman-shadow
chromapm install --global
```

`~/.local/bin` has to stand before `/usr/bin` on `PATH`.
Nothing else is installed:
the cleaning starts with the first call that can leave something behind,
and takes the units of an older install away.

Pants asks each `podman` on `PATH` for its version without handing it a `PATH`.
This program looks in `/usr/local/bin`,
`/usr/bin` and `/bin` then,
and answers as the installed `podman` does.

## How it hands over

It replaces itself with the real podman through `execve` in the same process and namespaces,
with `argv[0]` set to `podman`.
No wrapper stays resident to wait for signals or exit status,
so the terminal recorder sees a replacement,
and the first start in a session does not leave a pause process in a namespace of the shadow's own.

It finds the real podman as the first runnable `podman` on `PATH` that does not resolve to this program,
does not carry the shared shadow identity of an ELF file,
and does not lead to one through a `.launch` record.
A loop guard variable (`PODMAN_SHADOW_GUARD`) is bound to the process and stops a chain of starts
at eight hops with status `126`.

The six quirks run in this order:
the pause note is protected from a user namespace that cannot reach the pause process,
the lost conmon pid is repaired,
then a hidden folder,
an account-wide system command and the argument changes are decided,
then the process is replaced.
`podman --version` stays exactly as the real podman answers,
with nothing added on standard error,
from the ordinary user namespace and with its `XDG_RUNTIME_DIR` removed from a foreign one.

## The six quirks

### A call from a place that may not see Podman's own process

Our Pi runs live in a user namespace of their own.
Podman 6.2.1's rootless shortcut opens `/proc/<pid>/ns/user` and `/proc/<pid>/ns/mnt`
of the process named by `pause.pid`,
and when that fails it reads `/proc/<pid>/environ` and treats every error as "not a pause process" and deletes the file
(`pkg/rootless/rootless_linux.c`,
`check_stale_pause_pid` and `is_pause_process`).
From such a namespace Podman deletes the account's pause note and then fails with status `125`,
leaving the old pause process behind.
When this process's own user namespace is not the first one,
the pause process named by `pause.pid` is a pause process of this account,
and this process can neither open its `ns/user` and `ns/mnt` nor find its user namespace to be ours or below ours,
the shadow does not start the real program for a call that needs a pause process.
It leaves `pause.pid` and the pause process as they were,
prints one line on standard error that names the file and says to call the same command from outside
through the user manager,
`systemd-run --user --pipe --wait podman ...`,
and exits with Podman's own status `125`.
The calls that need no pause process go on:
the root `--version` and `--help`,
the help of `build`,
`run` and `create`,
`help`,
`version`,
`mount`,
`machine`,
`context`,
`compose`,
`container` and `image` mount or scp,
and `volume mount`.
`search` is not among them:
it passes over the C shortcut,
but Podman's Go code opens the note for it later.
`run alpine --help` is not among them,
because Podman reads `--help` after the image as the container's argument.
For the calls whose Podman C shortcut would still open `pause.pid`,
which are the root `--version` and `--help` and the help of `build`,
`run` and `create` and `help`,
the shadow starts the real Podman with `XDG_RUNTIME_DIR` removed,
so the shortcut finds no runtime folder and never opens the note;
the help text then names `/run/user/<uid>` as the default rather than a private runtime folder.
A call from the first user namespace pays one read of `/proc/self/uid_map`.
A call as root inside `podman unshare` (`geteuid() == 0`),
a pause process in a user namespace of ours or below ours (as in a container),
a missing `pause.pid`,
a `pause.pid` whose process is gone,
and a `pause.pid` that names another live process all start the real program as before,
so Podman's own cleaning is left to it.

### Stand-ins in builds

In a terminal with stand-ins,
where `SECRET_SHELL` is set,
and for `podman build`,
`podman image build`,
`podman buildx build` (and the `builder` alias),
it adds the global option `--runtime /usr/local/lib/secret-store/crun-for-a-step-of-a-build`
before the command word.
It does that only when that file is there,
when no `--runtime` was named before or after the command,
and when the build is not `--network=none` (as `--network=none` or `--network none`).
It says nothing about it,
because it is the usual case there.
`podman-compose` and other programs that start `podman` by its name get it as well.
A command whose options it cannot read is left alone.

### The address of a proxy on this computer

When one of `http_proxy`,
`https_proxy`,
`ftp_proxy` (or its uppercase spelling) names a loopback address (`127.0.0.0/8`,
`::1` or `localhost`),
and no `--http-proxy` option was given,
and no containers.conf file sets `http_proxy` (a file that cannot be read counts as a choice),
it adds `--http-proxy=false` after the command word of `podman run`,
`podman create` and builds.
It leaves the proxy working with `--network=host`,
where `127.0.0.1` is this computer and answers.
A word after the image of `podman run` belongs to the container and is never read as a Podman option.

### A lost file of a running container

When Podman's pause process is gone (no `pause.pid`,
or its process is dead) and `ns_handles` is not there,
and a container's `userdata/conmon.pid` is missing,
it finds the one live process of this account named `conmon` whose command line carries
`--conmon-pidfile` with that same path,
and writes its process number into the file with no trailing newline.
It writes nothing when zero or several processes match,
or when another writer created the file first.
On an ordinary start with a live pause process this check only reads `pause.pid`.
A check that fails makes one line on standard error and never stops podman.

### `podman system migrate` and `podman system reset` by an agent

An agent is known by the same variables as `.cache/path.bash`:
`CLAUDECODE`,
`CLAUDE_CODE_ENTRYPOINT`,
`MONOCHROMATIC_PI_SUBAGENT_DRIVER_RUNNING`,
`PI_CODING_AGENT` or `CODEX_THREAD_ID`.
For an agent,
it asks the real podman,
with the same global options,
`ps --quiet` within 120 seconds.
While a container runs,
or while podman cannot say,
it refuses the command with one line on standard error and status `78`.
When no container runs,
or when a person runs it,
podman runs unchanged.

### A folder Podman cannot see

Before `podman build`,
`podman run` or `podman create` (not help),
when the pause process is live,
it compares the mount that covers the current folder in this process with the mount list of the
pause process in `/proc/<pause.pid>/mountinfo`.
If that mount point,
root and device are absent from the pause process's list,
it says so in one line,
names the folder and the ways out,
and goes on.
A container that does not use the folder works all the same,
and one that does would only see an empty folder.
The check is of the working directory only.
A missing or dead pause process,
`ns_handles`,
or an unreadable loopback mount list leaves podman running,
with one warning line on an unreadable file.

## Exit codes

- the real podman's own status after replacement;
- `126`:
  the real podman could not be started,
  or the loop guard reached its cap;
- `127`:
  no real podman was found on `PATH`,
  nor in `/usr/local/bin`,
  `/usr/bin` and `/bin`,
  where it is looked for last;
- `78`:
  this shadow refused a command (`EX_CONFIG`,
  also used by the driver's own podman guard).

## Keeping what Podman leaves behind lean

`podman-shadow lean` removes what Podman leaves behind after its age:
stopped containers,
the working containers of ended builds,
images and volumes that nothing uses,
and pause processes nobody needs.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
Its releases are alphas and are on GitHub as archives,
in no registry.
A call of `podman` that can leave something behind starts the automatic cleaning service,
and a person can still run one pass by hand with `podman-shadow lean`.

It works as the account that starts it,
never as root.
It was the Podman part of `cargo-shadow lean run` until `cargo-shadow` was left with what its own builds leave
(issue 7277).

### Use

```sh
# package/podman-shadow/cli/README.md
podman-shadow lean --dry-run
podman-shadow lean --repository ~/Monochromatic
podman-shadow lean --deadline-minutes 30
podman-shadow lean end-pause-process --runtime-folder /path/to/a/runtime/folder
```

- `--dry-run` removes nothing,
  ends no process,
  takes no lock and names what a pass would remove.
  It does write the clock record.
- `--repository` is a folder of the repository whose sources name the images and volumes to keep,
  in addition to every remembered checkout.
  Without it,
  only the remembered checkouts are read.
  The main checkout of that repository is read.
- `--deadline-minutes` starts no removal after that many minutes (300 without it).
- `--help` and `--version`.

### Which checkouts a call remembers

A call of `podman` that can leave something behind remembers the main checkout of the folder it runs in:
the folder found by walking upward to `.git`,
and from a worktree by its `commondir` file to the main checkout when that common folder is named `.git`.
A worktree of a bare repository has the repository itself as its common folder,
which holds no sources,
so its own folder is remembered.
A submodule has no `commondir` file,
so the folder that holds its `.git` file is remembered.
A `.git` file that names its `gitdir` through relative paths is followed as Git writes it.
Commands that can leave something behind include `run`,
`create`,
`build`,
`pull`,
`load`,
`import`,
`commit`,
`volume create`,
`kube play`,
`pod create` and `compose`,
and the other commands that make or change local objects.
`podman --version`,
`podman ps` and the like remember nothing.

Only a call that works on the person's own storage is remembered.
A call is not remembered when:

- it runs as root;
- it stands in a user namespace that is not the first one;
- `HOME` is not the home folder of the account in the user database;
- `XDG_DATA_HOME`,
  `XDG_CONFIG_HOME`,
  `XDG_STATE_HOME` or `XDG_RUNTIME_DIR` differs from what the account's user manager uses
  (asked over the manager's own socket within 200 ms;
  when it cannot be told or does not answer,
  the usual places are used);
- `CONTAINERS_CONF` or `CONTAINERS_CONF_OVERRIDE` names a file that cannot be read whole
  (up to 64 KiB) or that sets a key moving storage or naming a remote Podman.
  The keys read are the ones of Podman 6.2.1's `containers.conf(5)` and `containers-storage.conf(5)`:
  `[engine]` `static_dir`,
  `tmp_dir`,
  `volume_path`,
  `image_copy_tmp_dir`,
  `remote`,
  `active_service`,
  `service_destinations`,
  `remote_identity` and any `[engine.service_destinations.*]` table;
  `[storage]` `driver`,
  `graphroot`,
  `rootless_storage_path`,
  `imagestore`,
  `runroot`,
  `transient_store`,
  `driver_priority`,
  `additionalimagestores` and `additionallayerstores`;
  and `[storage.options]` `additionalimagestores`,
  `additionallayerstores` and `mount_program`.
  A value of `false`,
  an empty string or an empty list moves nothing.
  The file `secret-store` names in a terminal with stand-ins sets `http_proxy = false`,
  and a file that also names `hooks_dir` moves no storage either,
  so it is allowed.
- any other `CONTAINERS_*` variable,
  `CONTAINER_*`,
  `STORAGE_DRIVER` or `STORAGE_OPTS` is set;
  `CONTAINERS_STORAGE_CONF` and `CONTAINERS_REGISTRIES_CONF` are never allowed;
- or an option moves or changes storage or names a remote Podman:
  `--root`,
  `--runroot`,
  `--imagestore`,
  `--volumepath`,
  `--storage-driver`,
  `--storage-opt`,
  `--tmpdir`,
  `--transient-store`,
  `--module`,
  `--remote`,
  `--url`,
  `--connection` or `--identity`,
  in any form Podman accepts them.
  The long options count before the command word and after it,
  up to the image of `run` or `create` or to the end of the options of another command;
  a word after the image belongs to the container's own command.
  `-r` and `-c` are Podman's remote and connection options only before the command word,
  so `podman run IMAGE sh -c '...'` is remembered.

In doubt nothing is remembered.
A checkout whose record was touched within the day is remembered without asking the manager anything;
the manager is asked only when it was not.
The question waits at most 200 ms over the manager's private socket
(twenty real questions in a container on 2026-12-27 took 0.803 to 1.678 ms,
median 0.953 ms,
and after the 1 ms pause that lets systemd read the login line first the whole Rust question took 1.957 to 2.273 ms);
a manager that does not answer by then counts as one that cannot be told.
The record is one small file per main checkout below `checkouts` in `$XDG_STATE_HOME/podman-lean`,
or in `~/.local/state/podman-lean`,
named by the hash of the checkout path and holding the checkout path,
the mount point under which it stood,
and a header line for the form of the content.
It is staged in the state folder beside `checkouts` and renamed into place,
so a process killed while writing leaves nothing below `checkouts`,
and it is touched at most once a day.
A record that is empty,
of an older form or otherwise not what it has to be is not read as a record,
and the next call writes it anew.
Only names of sixteen lowercase hexadecimal digits are read as records;
a staged file or other leftover there is left alone until it is older than a day,
and is then removed.
A failure to write it is silent and never stops or delays the call.
A hundred worktrees of one repository make one record.

Exit status:

- 0:
  the pass ran,
  also when it kept everything or when another pass held the lock.
- 1:
  Podman could not be used,
  no repository was found,
  the clock record could not be read,
  the lock could not be taken,
  or Podman refused a listing or a removal.
- 2:
  the arguments were refused.

### A pass

1. It reads its clock record and weighs every age against the clock the machine's own boot clock bears out
   (`package/old-leftover-removal/core-rust`).
   The record is `clock` in `$XDG_STATE_HOME/podman-lean`,
   or `~/.local/state/podman-lean`.
   The folder keeps the name `podman-lean` so the record and lock are shared with an older installed
   `podman-lean` and its timer.
   A record that is there and cannot be read stops the whole pass.
2. It asks `podman info`.
   Where Podman is missing or refuses,
   that is said once and no container,
   image or volume is judged.
3. It collects the names from every remembered checkout,
   and from the main checkout of `--repository` when given.
   A source file that is not UTF-8 is read with what is not text replaced,
   so its names count.
   A file or folder that vanished between the listing and the reading is passed over.
   A checkout that cannot be read now,
   wholly or in part,
   keeps every named image and volume in that pass and the pass says which checkout it was.
   When a remembered checkout's folder is not there,
   the pass walks upward to the nearest folder still there,
   and compares the mount point covering that folder with the mount point recorded for the checkout.
   The same mount point means the disk is there and the checkout was deleted,
   so its record is forgotten.
   Another mount point means the disk is not mounted,
   so every named image and volume stays.
   A checkout folder that still exists on another mount point now,
   such as an empty mount point folder after its disk went,
   also keeps everything named.
   A record of a disk that never comes back is forgotten once it was untouched for longer than the pass's longest age.
   A record that is empty or malformed is no record:
   it is ignored rather than failing the whole list,
   and removed once it is older than a day.
   With no checkout remembered,
   nothing with a name goes.
4. It judges containers,
   images and volumes by the rules in the sections that follow.
5. It ends the pause processes shown to be dead.
   This step needs neither Podman nor a repository.

Each removal line goes to standard error before the removal,
and the summary goes to standard output;
both start with `podman-lean:`.

### The automatic service

Nothing is installed.
A call of `podman` that can leave something behind and works on the person's own storage:

1. records when podman was last used in `last-use` in `$XDG_STATE_HOME/podman-lean`,
   or `~/.local/state/podman-lean`;
2. asks the account's user manager for a transient service unit,
   named `podman-shadow-lean-<pid>-<nanoseconds>.service`,
   with `systemd-run --user` when no service holds the lifetime lock `service.lock`.
   The call does not wait for the unit and prints nothing about it.
   Without a user manager,
   or when it does not answer,
   the call goes on without a word.
   A call that works on another storage,
   such as one with a throwaway `HOME` or other XDG folders,
   starts neither the service nor a record.
   `podman --version`,
   `podman ps` and the like start nothing.

The service runs under the manager of the account,
so the end of a terminal or of an agent's run does not end it.
It runs only one at a time:
its process holds an exclusive lock on `service.lock` until it ends.
The transient unit carries the limits of the old installed unit beside their measurements:
`MemoryMax`,
`TasksMax`,
`CPUQuota`,
`IOWeight=5`,
`Nice=15`,
`IOSchedulingClass=idle`,
and `KillMode=process`.
It gets only the manager's own environment and starts the program by its whole path.
Its first pass runs soon after its start when the last pass is an hour old,
missed hours make one pass,
and after that a pass runs when the last one is an hour old.
The end waits for a pass that runs.
Three hours after the last recorded use it releases its lifetime lock and ends.
A pass calls the real `/usr/bin/podman` and never the shadow,
so a pass does not count as a use.

A call in the moment of the service's end finds the service or starts a new one.
The order on both sides is:

- the call sets `last-use` first,
  then takes `service-change.lock`,
  then tries `service.lock`,
  then checks the start marker `service-starting`,
  writes it,
  and releases `service-change.lock` before it starts the unit;
- the service checks `last-use` without the lock while the hour is not passing,
  and when the three hours are old it takes `service-change.lock`,
  reads `last-use` again under it,
  drops `service.lock` while it still holds the change lock,
  clears the start marker,
  and releases the change lock.

Thus a call that set `last-use` before the service read it keeps the service alive,
and a call that set it after that read waits for the change lock and then finds `service.lock` free.
The start marker is trusted for ten seconds only:
if a call stops between marking and starting the unit its marker expires,
and the next call starts the service.
A start that races another is harmless:
only one service can hold `service.lock`,
and the other unit exits at once.

Where to read what it did:

```sh
# package/podman-shadow/cli/README.md
journalctl --user --unit='podman-shadow-lean-*.service'
```

Each pass prints its removal lines on standard error and its summary on standard output,
both starting with `podman-lean:`,
as a manual pass does.

To stop it now:

```sh
# package/podman-shadow/cli/README.md
systemctl --user stop 'podman-shadow-lean-*.service'
```

The next call of podman that can leave something behind starts it again.
To keep it from starting:

```sh
# package/podman-shadow/cli/README.md
touch "${XDG_STATE_HOME:-$HOME/.local/state}/podman-lean/no-automatic-cleaning"
systemctl --user stop 'podman-shadow-lean-*.service'
```

Remove that file to allow it again.
`podman-shadow lean` still runs one pass by hand at any time.

#### The old installed units

An older install wrote `podman-lean.service` and `podman-lean.timer` into the user's systemd folder.
The service takes them away once when their first line says this program or `podman-lean` wrote them,
without a reload of the manager and without stopping a pass that runs:
it clears the failed state of the old service,
stops and disables only the old timer,
waits up to five seconds for the manager to let go,
and removes the two files.
A file whose first line is something else is left untouched,
and a second start finds nothing and changes nothing.

#### The pause process and `KillMode=process`

The first `podman` command after a login or boot starts a pause process
that holds the user namespace all later `podman` commands share.
Podman 6.2.1 moves it into a scope of its own (`podman-pause-<hex>.scope`).
Where that move fails it stays in the control group of the service,
and systemd's default `KillMode=control-group` ends it with the pass;
the unit therefore says `KillMode=process`,
which signals only the pass.
The price:
a `podman` command a killed pass left behind is not ended by systemd either,
and runs on until it ends.

Two passes at once,
one by the automatic service and one a person starts,
do no harm:
a removing pass holds a lock on `pass.lock` in its state directory until it ends,
and a second one says so and does nothing.
The kernel frees the lock when the process ends,
also when it is killed.
Without a state directory there is no lock,
and the pass says so;
two such passes could then both ask for one removal,
and Podman answers the second with a refusal that is printed as a failure.

### What goes and what stays

A stopped container,
a named image and a volume go after seven days,
a stopped container counted from its end;
an image with no name and the working container of an ended build go after a day.

A container in any state uses its image,
so an image a container holds is kept,
and that includes a Buildah working container,
which only `podman ps --external` lists.
A Buildah working container from a build that ended is the exception:
one older than the day of the build folders is removed when no running build of this account holds it,
and it then stops counting as a user of its image.
`podman ps --all --external --format json` lists the image id,
creation time,
state and command of every container:
a working container is the row whose state is `storage` and whose command is `buildah`,
and every other row is not a working container.
A working container stays when it is within that day,
when a build of this account is running,
or when that cannot be told,
and it is removed with `podman rm --force` because a leftover can stay mounted after its build ended
while Podman's plain `rm` refuses a mounted container.

A container Podman itself made goes once it has ended and its end is older than `GRACE_SECONDS`,
whoever made it,
also one this repository did not make
(the owner's answer of 2026-12-24:
"A:
Seven days after they ended").
Its files go with it,
so a container somebody wants to start again after more than a week is gone.
The end is the one Podman records and not the time the container was made.
What Podman calls each state,
in `podman ps --format json` and `podman container inspect`
(`libpod/define/containerstate.go` of Podman 6.2.1),
and what a pass does:

- `exited` and `stopped`:
  started and ended,
  judged by the age of the end.
- `running`,
  `paused`,
  `stopping` and `removing`:
  never touched.
- `created` (made and never started) and `initialized` (handed to the runtime and not started):
  never touched.
- any other word:
  never touched.
  Podman has no state called restarting:
  a container its restart policy starts again is `running`.

The infra container of a pod is not asked for,
because Podman removes it only with its pod.
An end that cannot be read keeps the container,
and one line of the pass names every such container.
That is a container with no `ExitedAt`,
or with `Exited` false:
Podman keeps the end of an earlier run when it starts a container again and only clears `Exited`,
so a container the computer restarted under reads as `exited` with an end that is not the end of its last run.
Such a container stays until a person removes it or it runs to an end again.

Just before a removal the state,
the start and the end are asked again,
and a container that differs from the listing stays.
The removal is a plain `podman rm`,
never `--force` and never `--volumes`,
so Podman itself refuses a container that runs or is paused by then,
and one another container depends on.
A container that is started and ends again between that question and the removal is still removed.
The image of a removed container no longer counts as used,
so the same pass judges it.
Each removal line names the container,
its image,
its end and the size of the files it wrote itself
(`SizeRw`),
and the summary counts the other containers Podman made by the reason each stays.
A volume a removed container mounted is judged by the volume rule in the same pass,
and that rule counts from the volume's creation:
a volume made more than seven days ago that no other container mounts goes in the pass that removes its container.
A dry run names such a volume too:
it asks which containers mount each volume and names one that only containers it would remove mount.
An image is asked for by every tag it carries,
because Podman refuses an image with more than one tag when it is named by its id,
and a refusal that says the image is not known counts it as gone,
because removing one image also removes an ancestor that only it referenced.
An image's age is its own creation time,
and `podman images --format json` reports that time in an image's `Created` field
(`src/lean/podman_real.rs`).
For an image built here that is when it was built,
and for an image pulled from a registry it is when that image was built upstream,
not when it arrived here:
a named image pulled today that was built a month ago is past the grace period the moment it is pulled,
and is removed if no container holds it,
no current source names a tag of it,
and a newer image of its repository exists.
An image with no name is judged apart from the named ones,
because nothing but a rebuild brings it back and it costs nobody else's bandwidth
(until 2026-12-24 it waited the seven days too,
and on that day 821 images of 137 GB stood here,
71 of them with no name and no child,
and a pass removed none).
It goes once it is older than `BUILD_LEFTOVER_AGE_SECONDS` and no container uses it,
and while free room on the drive of Podman's storage,
which `podman info --format {{.Store.GraphRoot}}` names,
is below the bound of the build-folder step,
it goes within the day too,
the oldest first,
until there is room again;
a dry run frees nothing and so names every such image.
The room a removal gives back is counted as the image's listed size less its parent's,
and the drive is read again before each further one.
An image with no name that an image that stays is built on is not asked for:
Podman refuses to remove such a parent,
so the pass reads who is built on whom from the listing's `ParentId`,
says nothing about it,
counts it,
and asks for a chain from its newest end.
No image,
named or not,
is removed while a build of this account is running or that cannot be told,
and the question is asked again before each removal.
A build takes a layer of its cache by the image's id and holds no container on it meanwhile,
and `podman rmi` takes the unnamed parents of an image with it,
so the absence of a build is what shows that a layer is free.
A build is seen as a `buildah` process or a `podman` process with a build subcommand
(`src/lean/podman_cleanup/running_builds.rs`):
one a `podman system service` runs for a client of its socket is not seen,
and one that starts between the question and the `rmi` it precedes is not protected from that one removal.
An image with no name is also asked for its names again just before it goes,
so one a build has tagged since the listing stays.

The summary says how many images,
working containers and volumes stay for each kind of reason,
and how many images within the day went for room.

A volume's age is when it was created and never when anything last used it:
the account keeps no access times,
so a data volume an occasional `--rm` container mounts looks dangling between two runs,
and the line that removes one names its creation time and says that creation and not last use is what was read
(Medium 4 of the alpha.20 read,
amended 2026-11-28).
A removed volume takes its contents with it,
and nothing makes those again:
a volume is Podman's own record of a folder that holds whatever a container wrote into it,
so what it holds is the one thing of this pair whose loss a rebuild does not undo,
where an image is a build or a pull that a command makes again.
`podman volume rm` is given no `--force` (`src/lean/podman_real.rs`),
so only a volume no container mounts goes,
and what it goes for is its creation time and nothing else
(Low 2 of the second-pass read of `0.1.5-alpha.32`,
issue 6891).
The names that protect a volume or an image are read from each remembered main checkout,
and from `--repository` when given,
and from no other folder:
every file below it whose extension is `toml`,
`ts`,
`rs`,
`sh`,
`yml` or `yaml`,
and every file whose name begins `Containerfile` or `Dockerfile`,
none larger than 512 KiB,
and none inside a folder named `node_modules`,
`target`,
`.git`,
`dist`,
`.claude`,
`.cache`,
`doc`,
`.pnpm-store` or `LICENSES`
(`src/lean/container_references.rs`,
`collect_references`,
`READ_EXTENSIONS`,
`LARGEST_FILE_BYTES` and `SKIPPED_DIRECTORIES`;
`src/lean/pass.rs`,
`leftovers`).
A file a symbolic link names is not read at all,
because the scan asks each entry what kind of entry it is and follows no link,
so a name a Markdown page,
a JSON file or a script under `doc` spells out protects nothing,
and a volume nothing else names goes once its creation time is past the grace period
(Low 2 of the second-pass read of `0.1.5-alpha.33`,
issue 6895).
A file that is not UTF-8 is read with what is not text replaced,
so its names count;
a file or folder that vanished between the listing and the reading is passed over,
while any other file or folder that cannot be read keeps every named image and volume.
Every reference of an image is asked again with `podman image inspect` just before a line about it is printed,
and only the references that still name the judged id are asked for:
the listing a judgement is made from may be up to `LIST_LIMIT` old,
and a build that moved a tag in between would have made `rmi repo:tag` remove the fresh image
(Low 9 of the alpha.20 read).
The question reads and changes nothing,
so a dry run asks it too:
its image lines are the ones the real pass prints for the same listing,
and an image whose tag moved is named as kept rather than as one the pass would remove
(Low 7 of the alpha.21 read).
`podman rmi` also removes the untagged parents of an image,
so the pass first asks `podman image exists` for each judged image.
One that is gone by then gets no line and is only counted:
the summary's removed (or would-be removed),
kept and gone images add up to the images Podman listed.
A question that fails for another reason,
and a removal Podman refuses while the image is still there,
keep the image and say why.
A pass whose list Podman could not be asked for says so in its summary and removes nothing of that kind,
rather than counting nought as though it had looked.
The removal loop stops at the run's deadline before it starts another removal,
and the summary says so:
a removal already begun is allowed to finish,
because Podman is asked plainly and a call cut in the middle leaves its own storage part done,
and the next run judges the rest again from Podman's own lists.
Measured 2026-11-12 with a stand-in Podman that sleeps 20 s per `rmi` over five unused old images
under `--deadline-minutes 1`:
without the bound the removals started at 1.9,
21.9,
41.9,
61.9 and 81.9 s,
two of them after the 60 s deadline,
and the run lasted 101.9 s;
with it they started at 0.1,
20.1 and 40.1 s,
the run ended at 60.1 s and the cut line was printed.

### Podman pause processes that nobody needs

Rootless Podman keeps a pause process for every runtime folder it was given,
and nothing ends one whose folder is gone or whose number was written over
(`doc/troubleshooting/rootless-podman-leaves-a-pause-process-for-each-runtime-folder.md` of the repository).
Each holds a user namespace and a mount namespace with a copy of the mounts.
Each pass ends the ones shown to be dead
(`src/lean/pause_processes.rs`).

A process counts as a pause process only by what the kernel says of it:
its four user ids are this account's,
and it is either `catatonit` with exactly the arguments `catatonit -P`,
running the system's `catatonit`,
or a process named `podman pause` with the one argument `podman`,
running the system's `podman`,
which is what Podman leaves when no `catatonit` is installed.
A program that an upgrade removed still counts by the path it was removed from.
The infra container of a pod runs `/catatonit -P`,
so it does not count.
Anything not read keeps the process.

Processes that share a user namespace or a mount namespace are judged together,
directly or through others,
and a user namespace below one of theirs ties its processes to them.
All of a group's pause processes go,
or none.
A group is dead when all of this holds in one look:

- No `pause.pid` that was found names one of its processes.
- Nothing but pause processes stands in its namespaces,
  so no `conmon`,
  container,
  build,
  `fuse-overlayfs` helper or `podman` command.
- No `podman` or `buildah` command of this account stands in the run's own user namespace,
  where it may be about to join any group.
  While one does,
  every group stays.
- No process of it stands in the run's own user or mount namespace.
- Every process of it is at least an hour old.

No process's environment is read.
The `pause.pid` files asked are those of `/run/user/&lt;uid&gt;`,
`/tmp/storage-run-&lt;uid&gt;`,
the run's own `XDG_RUNTIME_DIR`,
and of every folder at or above a path that a process of this account refers to:
its working directory,
its open files,
the paths among its arguments
(a `conmon` names its runtime folder there),
and the bound sockets of `/proc/net/unix`.
What this cannot find is a runtime folder that no running process refers to,
known only to a variable of some environment,
a shell between two commands for one,
or a folder seen only inside another mount namespace.
Its pause process is ended once it is an hour old and alone;
the next Podman command there finds the number of a process that is gone,
removes the file and makes a new pause process and namespace.
A mount that `podman unshare` or `podman mount` left in the old namespace is then gone.
Where `/proc` hides the processes of other user ids (`hidepid`),
the processes of a container are not seen;
its `conmon` runs as this account and still keeps the group.

The hour (`PAUSE_PROCESS_MINIMUM_AGE_SECONDS` in `src/lean/age_bars.rs`) is there
for the moment between two Podman commands of one program,
when its pause process stands alone and looks dead.
It counts from the start of the pause process and not from its last use,
so it covers that moment only in the first hour:
an older one in a folder the pass cannot find is ended between two commands all the same.
No sign better than age was found for that moment.
The age is the process's start time against `/proc/uptime`,
so setting the clock does not change it.

Just before the signal the pass takes a pidfd on every process of the group,
looks at the whole computer again,
and signals through the pidfds only when the same processes,
with the same start times,
are still dead.
A number given to another process in between is never hit.
What remains possible is a command that joins between that second look and the signal.
It keeps running in the old namespace,
which lives as long as it does,
and the next command finds no pause process and makes another namespace,
so the two do not see each other's later mounts.

A running container does not end with its pause process:
in a guest the container stayed up,
and `podman exec`,
`podman stop` and `podman rm` still worked,
because Podman joins the namespace of the container's `conmon`
(the troubleshooting page,
"What goes wrong when a live one is ended").
The next command makes a new pause process and may not see the old mounts.

A mount left in such a namespace,
the overlay of a finished build for one,
goes with the namespace once nothing stands in it,
except that a file a process outside holds open on it keeps its file system until that process closes it.
Shown in a container with Podman 6.2.1:
a `tmpfs` of 200 MiB and an overlay on it,
mounted with `podman unshare` and referred to by nothing else,
were still charged to the container while the pause process lived,
and were freed (200 MiB of the container's shared memory) when the `end-pause-process` command ended it.

The summary counts the processes ended and those kept for each reason,
and with `--dry-run` prints one line for each that would be ended.
Once the run's deadline has passed,
no further signal is sent.

`podman-shadow lean end-pause-process --runtime-folder &lt;folder&gt;` is for a program that made a runtime folder
and is about to delete it.
It judges only the group of the process that folder's `pause.pid` names,
by the same conditions,
except that this one file does not count as naming it and its age is not asked.
`bin/test-suite.ts` calls it before it deletes the runtime folder it made.

Podman can also be told to make no pause process:
`PODMAN_NO_PAUSE_PROCESS` set to other than `0` makes it keep handles of the namespaces in files instead.
That needs a kernel that can open a namespace from such a handle
(Linux 6.18 by the upstream commit);
on a kernel without it Podman makes a pause process all the same,
measured on 6.8 in the troubleshooting page.
In a container on Linux 7.3 with Podman 6.2.1 it made `ns_handles` and no `pause.pid` or pause process.
This package does not set it.

### What the first timer passes did

- `podman-lean` `0.1.0-alpha.2` was installed on 2026-12-24 at 20:04,
  its user timer was enabled at 20:05,
  and its first pass ran at 21:00.
  That pass removed the two containers and two images its dry run had named.
- The first pass left 280 of 816 images and 2 of 114 pause processes,
  and Podman's images take 88.5 GB instead of 137.4.
- The `fuse-overlayfs` processes that share a namespace with some pause processes
  are `profile-sync-daemon` holding the owner's browser profiles in memory:
  they are in use and nothing ends them.
- Four containers that ended days or weeks ago stood at 7.4 GB;
  stopped containers now go seven days after they ended
  ([the owner's answer](../../../doc/decision/owner-answers-of-2026-12-24-on-the-file-index-containers-test-builds-and-the-report-to-git.md)).

### Speed test

`tests/how_fast_a_cleanup_pass_is.rs` starts the built `podman-shadow` program with `lean` for one `--dry-run` pass
against `/usr/bin/true`,
on a fixture repository,
home and state folder of its own,
with a stand-in `podman` first on its search path that answers an empty store.
A pass is a command a person waits for,
so the ratio of processor time is compared in turns.
The bound is 48.58 times `true`,
one and a half times the highest of five measured ratios (31.409 to 32.383) on 2026-12-25
on a rented Google Cloud machine (4 vCPUs,
c3-standard-4,
16 GiB,
Intel Xeon Platinum 8481C CPU @ 2.70 GHz);
the control against itself ranged 1.006 to 1.041 and is allowed 1.25.

## Tests and measurements

The package tests start the built binary as `podman` behind a fake real `podman` that records its arguments.
They cover:
passing through output and status,
replacing the process,
passing over a copy of the shadow,
the loop guard cap,
both argument changes and their conditions,
the lost conmon pid repair with a real named process,
the agent refusal,
the line about a mounted folder in a private mount namespace,
and the pause note guard with the real Podman and a private runtime folder,
which lives in `tests/pause_note_from_a_foreign_user_namespace.rs`.
The `lean` subcommand's pass and pause process step have their tests in `src/lean` and `tests/program.rs`.
The automatic cleaning's start and end protocol,
the one service and the steps stopped at every point,
is tested in `src/lean/automatic_cleaning/protocol_tests.rs`;
its pass schedule and the transient unit's arguments with the measured limits and `KillMode=process`
in `src/lean/automatic_cleaning/service_loop_tests.rs`;
the removal of the old installed units in `src/lean/automatic_cleaning/old_installed_units_tests.rs`;
and the measured limits in `src/lean/service_units_tests.rs`.
The cleaning against a real service manager is tested in `tests/automatic_cleaning_in_a_real_manager.rs`:
the test starts one bounded rootless container whose systemd user manager is its own,
never this computer's manager,
and runs inside it the call-side step that starts a transient unit,
its first pass,
missed hours making one pass,
a pass not counting as a use,
the service ending after three idle hours,
a call in the moment of the end leaving one service,
the old installed units taken away without cutting a running old pass,
two passes at once,
and a stop of the service mid first podman call leaving its pause process alive.
That last scenario uses a stand-in podman whose first call starts a sleeping child in the service's control group,
not real Podman;
the unit's `KillMode=process` is what the scenario checks.
A call from a throwaway home starting no service and writing no state is tested in `tests/remembered_checkouts.rs`.
The server of that test's fake `systemd-run` is a stand-in written for the test.
The storage question is tested for each way of another storage in `src/storage_of_the_person_tests.rs`,
for the files `CONTAINERS_CONF` and `CONTAINERS_CONF_OVERRIDE` name in
`src/storage_of_the_person_containers_conf_tests.rs` and `src/containers_conf_file_that_moves_storage_tests.rs`,
and for the option words in `src/storage_of_the_person_arguments_tests.rs` and
`src/arguments_that_move_storage_tests.rs`.
The main checkout of each Git layout with real git in throwaway folders is tested in
`src/remembered_checkouts_git_layout_tests.rs`,
remembering a call,
including that a record within the day asks the manager nothing,
in `src/remembered_call_on_the_persons_storage_tests.rs`,
and a manager that never answers in `src/manager_xdg_folders_tests.rs`.
Reading a source file with non-text bytes and passing over one that vanished is tested in
`src/lean/container_references_tests.rs`,
the pass over remembered checkouts in `src/lean/pass_tests.rs`,
the mount point recorded and judged for a gone folder,
a disk not mounted,
a disk below another one,
an empty mount point folder,
escape sequences in mountinfo and old records in `src/remembered_checkout_on_its_mount_tests.rs`,
the same with a real bind mount in a private namespace in `src/remembered_checkout_on_its_real_mount_tests.rs`,
leftover and malformed records in `src/remembered_checkouts_tests.rs`,
and a call from a test's own home leaving no trace in `tests/remembered_checkouts.rs`.

The call-side state step is compared in turns of thread processor time against recording the last use alone,
which every qualifying call writes anyway,
in `tests/how_much_the_running_service_costs.rs`.
Measured on 2026-12-27 on this machine:
with a service holding its lifetime lock `service.lock`,
ratios `2.436`,
`2.447` and `2.422`,
allowed `3.68`;
with no service running,
ratios `2.689`,
`2.628` and `2.624`,
allowed `4.04`.
Each turn ran the step fifty times;
the near-fastest turns were `0.84` to `0.86` ms against `0.34` to `0.35` ms.
The real-manager scenario also checks that a call while a service runs asks for no second unit.

The speed test compares `podman --version` and one `podman run` that can leave a container behind
through the shadow with the same fake podman without it,
in turns of processor time.
Measured on 2026-12-27 on this machine under host load:
for `podman --version`,
ratios `1.680`,
`1.817`,
`1.738` and `1.778`;
near-fastest turns `1.18` to `1.29` ms against `0.70` to `0.74` ms,
and in the test run here `4.02` ms against `2.26` ms;
for `podman run`,
ratios `2.896`,
`3.163` and `2.997`.
The tests allow `2.73` and `4.75` times the control,
one and a half times the highest measured ratio rounded up.
The `podman run` test uses a test home,
so its storage check leaves before asking the manager and writes no record.
The fake podman is a shell script,
so the absolute times are not real podman's.
All three quirks that change arguments or repair a file rest on real invocations of the built binary
with a stand-in real podman,
not on the Python prototypes.
