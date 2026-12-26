# monochromatic-podman-lean

`podman-lean` removes what Podman leaves behind after its age:
stopped containers,
the working containers of ended builds,
images and volumes that nothing uses,
and pause processes nobody needs.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE.
Its releases are alphas and are on GitHub as archives,
in no registry.
No timer runs it until somebody runs `podman-lean service-install`.

It works as the account that starts it,
never as root.
It was the Podman part of `cargo-shadow lean run` until `cargo-shadow` was left with what its own builds leave
(issue 7277).

## Use

```sh
# package/podman/lean/README.md
podman-lean --dry-run
podman-lean --repository ~/Monochromatic
podman-lean --deadline-minutes 30
podman-lean end-pause-process --runtime-folder /path/to/a/runtime/folder
podman-lean --repository ~/Monochromatic service-install
```

- `--dry-run` removes nothing,
  ends no process,
  takes no lock and names what a pass would remove.
  It does write the clock record.
- `--repository` is a folder of the repository whose sources name the images and volumes to keep;
  without it,
  the current folder is used.
  The main checkout of that repository is read.
- `--deadline-minutes` starts no removal after that many minutes (300 without it).
- `--help` and `--version`.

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

## A pass

1. It reads its clock record and weighs every age against the clock the machine's own boot clock bears out
   (`package/old-leftover-removal/core-rust`).
   The record is `clock` in `$XDG_STATE_HOME/podman-lean`,
   or `~/.local/state/podman-lean`.
   A record that is there and cannot be read stops the whole pass.
2. It asks `podman info`.
   Where Podman is missing or refuses,
   that is said once and no container,
   image or volume is judged.
3. It judges containers,
   images and volumes by the rules in the sections that follow.
4. It ends the pause processes shown to be dead.
   This step needs neither Podman nor a repository.

Each removal line goes to standard error before the removal,
and the summary goes to standard output;
both start with `podman-lean:`.

## Running it from a timer

```sh
# package/podman/lean/README.md
podman-lean --repository ~/Monochromatic service-install
systemctl --user list-timers podman-lean.timer
journalctl --user --unit=podman-lean.service
```

`service-install` writes `podman-lean.service` and `podman-lean.timer` into `~/.config/systemd/user`
and enables the timer,
so one pass runs each hour.
The journal command shows the passes and what each printed.
It refuses when the installed program,
`.cache/chromapm-bin/podman-lean` of the main checkout,
is not there.

- `--no-enable` writes the units and enables and starts nothing.
- `--unit-directory` writes them somewhere else.
- It exits 0 when the units are written and,
  without `--no-enable`,
  the timer is enabled,
  and 1 when not.
  `--dry-run` and `--deadline-minutes` are refused with it (exit 2).

The service is `Type=oneshot`:
its `ExecStart` names the program and `--repository` whole,
in quotes and with `:` in front so that no character of a folder's name is read as anything else,
and its `PATH` holds `%h/.local/bin`,
`%h/.cargo/bin`,
`/usr/local/bin`,
`/usr/bin` and `/bin`,
where `git` and `podman` are looked for.
A pass needs nothing from a terminal:
every program it starts gets an empty input and is waited for within a bound.
The limits and what they were measured from stand beside them in the unit.

The timer runs on the clock hour.
An hour that comes while a pass still runs starts no second pass beside it;
one more starts when that pass ends,
however many hours came meanwhile.
`Persistent=true` makes up the hours missed while the machine was off or nobody was logged in by one pass,
not one for each.
Without lingering (`loginctl enable-linger`) the timer runs only while the account is logged in.

### Installing again

The install never reloads the user manager
(`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
A manager that already holds one of the units is made to let go of it:
the failed state of the service is cleared,
the timer is stopped,
and the install waits up to five seconds.
The service is never stopped,
so a pass that is running is not cut.
A manager that started with the timer enabled,
which is every login or boot after an install,
never lets go of it,
and so does one whose pass is running.
The install then starts the timer again when it was running,
says which of the two the manager holds as an older copy,
and exits 1.
The files are written all the same.
What a manager does with a unit it holds is measured in
`doc/troubleshooting/a-user-manager-reads-a-unit-file-when-it-first-loads-it.md`.

### The pause process and `KillMode=process`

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
one by the timer and one a person starts,
do no harm:
a removing pass holds a lock on `pass.lock` in its state directory until it ends,
and a second one says so and does nothing.
The kernel frees the lock when the process ends,
also when it is killed.
Without a state directory there is no lock,
and the pass says so;
two such passes could then both ask for one removal,
and Podman answers the second with a refusal that is printed as a failure.

## What goes and what stays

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
(`src/podman_real.rs`).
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
(`src/podman_cleanup/running_builds.rs`):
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
`podman volume rm` is given no `--force` (`src/podman_real.rs`),
so only a volume no container mounts goes,
and what it goes for is its creation time and nothing else
(Low 2 of the second-pass read of `0.1.5-alpha.32`,
issue 6891).
The names that protect a volume or an image are read from the main checkout and from no other folder:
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
(`src/container_references.rs`,
`collect_references`,
`READ_EXTENSIONS`,
`LARGEST_FILE_BYTES` and `SKIPPED_DIRECTORIES`;
`src/pass.rs`,
`leftovers`).
A file a symbolic link names is not read at all,
because the scan asks each entry what kind of entry it is and follows no link,
so a name a Markdown page,
a JSON file or a script under `doc` spells out protects nothing,
and a volume nothing else names goes once its creation time is past the grace period
(Low 2 of the second-pass read of `0.1.5-alpha.33`,
issue 6895).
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
Measured 2026-11-12 with a stand-in Podman that sleeps 20 s per `rmi` over five unused old images under `--deadline-minutes 1`:
without the bound the removals started at 1.9,
21.9,
41.9,
61.9 and 81.9 s,
two of them after the 60 s deadline,
and the run lasted 101.9 s;
with it they started at 0.1,
20.1 and 40.1 s,
the run ended at 60.1 s and the cut line was printed.

## Podman pause processes that nobody needs

Rootless Podman keeps a pause process for every runtime folder it was given,
and nothing ends one whose folder is gone or whose number was written over
(`doc/troubleshooting/rootless-podman-leaves-a-pause-process-for-each-runtime-folder.md` of the repository).
Each holds a user namespace and a mount namespace with a copy of the mounts.
Each pass ends the ones shown to be dead
(`src/pause_processes.rs`).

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

The hour (`PAUSE_PROCESS_MINIMUM_AGE_SECONDS` in `src/age_bars.rs`) is there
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

`podman-lean end-pause-process --runtime-folder &lt;folder&gt;` is for a program that made a runtime folder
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

## What the first timer passes did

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

## Speed test

`tests/how_fast_a_cleanup_pass_is.rs` starts the built program for one `--dry-run` pass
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
