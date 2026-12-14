# What a container showed the marker, the two units and the wheel a pass can take

Status:
**unapproved and non-final**;
the owner declares completion.
This is the record of the run `package/mpm-shadow/cli/README.md` cites for what this release builds,
made on 2026-12-05 in one container of this round's own,
with the branch's real `mpm-shadow` in place of the stand-in the earlier record used.

The unit names this record quotes are the pair an earlier release wrote,
`mpm-shadow-prune.path` and `mpm-shadow-prune.service`,
whose names carried no store word.
Since commit `0b1280d8f6` (2026-12-07T06:00:00-05:00) the pair is named for its store:
`mpm-shadow-prune-repo.path` and `mpm-shadow-prune-repo.service` for a checkout's,
`mpm-shadow-prune-global.path` and `mpm-shadow-prune-global.service` for the machine-wide one
(`package/mpm-shadow/cli/README.md`,
"Commands").
The quotations themselves are left as they were captured.

What it answers,
one line each.
The behaviours the owner's answer rests on were shown earlier by one run with a stand-in program in place of the
pass (`doc/what-a-container-showed-the-path-unit-does-with-an-installs-marker-and-the-start-limit-2026-12-04.md`);
this page adds what that run did not measure:
the real binary,
a manager logging to its journal at its own default level,
and two installs at once.

- **An install ends and leaves the marker;
  the enabled path unit starts the one-shot service;
  the pass removes the file first and then cleans.**
- **A second install that ends while the path unit is waiting starts one more pass**,
  which is the loop the answer describes,
  with one journal line per pass and its final status.
- **A pass that cannot run at all stops at the service's own start limit**,
  and the path unit then shows failed.
- **Two installs at once,
  with a wheel one of them has finished downloading and not yet opened,
  lose that wheel**:
  the pass removes it,
  and that install ends with its tool's own error,
  exactly as `README.md` states.

The manager this round measured is one version in one container,
`systemd 262 (262.2-1-arch)`,
started by hand as the earlier record starts one,
in the image `localhost/git-policy-native-test-base:b46f4fc3ea37-f3e4511027e0`
(`--user=0 --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10 --systemd=always --network=none`).
Its binary is this branch's `mpm-shadow 0.2.7-alpha.34`,
sha256 `1798ff500ca3911a75e104e16de2faea749e0cd5649e6ef4d4e6b0bab0a4bf2d`.

## The container

Its init was a system manager;
three of its own units were already failed before this round asked it anything,
which is the state the earlier record also found.
The account's user manager was started with its own private session bus:

```sh
# <a made-up machine id: thirty-two hexadecimal digits this round invented, no machine's own>
printf '%s\n' "<a made-up machine id>" > /etc/machine-id
systemctl restart systemd-journald
/usr/sbin/dbus-daemon --session --address=unix:path=/run/user/0/bus --nofork --nopidfile --syslog-only --fork
HOME=/work/home XDG_RUNTIME_DIR=/run/user/0 DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/0/bus \
  /usr/lib/systemd/systemd --user --log-target=journal --log-level=info
```

The first two lines are not optional and are this round's one addition to the earlier recipe:
the image ships `/etc/machine-id` as `uninitialized`,
systemd-journald then writes **no** journal file for the system manager,
and every `journalctl` in the container answers
`No journal files were opened due to insufficient permissions` or `No entries`
while the manager's own `status` command happily shows the last lines it holds.
That cost this round one restart of a fresh container,
and it is why the machine id is written and journald restarted **before** anything is started.
The value is made up for the container and is no machine's own:
this round invented it so journald would have an identifier to file under,
and it is written here in words rather than as digits,
because a string of thirty-two hexadecimal digits is what a branch scan reads as a machine's identifier.

Everything else lived under `/work`:
the home `work/home`,
the two checkouts `work/checkout-a` and `work/checkout-b`,
the wheels `work/wheels`,
the stand-ins `work/stand-in`,
the logs `work/logs`,
and the certificate authority the wheel server speaks with,
`work/tls`.

The journal at the manager's default log level (`LogLevel=info`,
`LogTarget=journal`) is what the arms below read:
the earlier record's manager logged to the console at debug level and its reader had to take the final status from
`systemctl show`.

## The units, as the command writes them

`mpm-shadow service-install`,
run in `/work/checkout-b`,
printed:

```text
toolchain service-install: wrote /work/home/.config/systemd/user/mpm-shadow-prune.path
toolchain service-install: wrote /work/home/.config/systemd/user/mpm-shadow-prune.service
toolchain service-install: enabled mpm-shadow-prune.path: the manager starts one pass when an install leaves
/work/home/.local/share/monochromatic-dev/toolchain/an-install-finished, the pass removes that file first and then
cleans, and an install that ends during a pass starts one more when it ends
```

and the two files it wrote are:

```ini
# /work/home/.config/systemd/user/mpm-shadow-prune.path
# A marker an install leaves in the store starts the cleanup pass of that store.
# Written and enabled by `mpm-shadow service-install`; see `mpm-shadow prune --toolchain`.
[Path]
PathExists=/work/home/.local/share/monochromatic-dev/toolchain/an-install-finished

[Install]
WantedBy=default.target
```

```ini
# /work/home/.config/systemd/user/mpm-shadow-prune.service
# The cleanup pass of one store, started by the marker an install leaves in it.
# Written and enabled by `mpm-shadow service-install`; one pass runs, prints to the journal, and ends.
[Service]
Type=oneshot
WorkingDirectory=/work/checkout-b
ExecStart=/work/checkout-b/.cache/toolchain-bin/mpm-shadow prune --toolchain
```

The measured facts about them,
in this container:

- `Type=oneshot` answers `TimeoutStartUSec=infinity` with nothing typed.
- The service's own limits with nothing typed are `StartLimitIntervalUSec=10s` and `StartLimitBurst=5`.
- The path unit's trigger limit is `TriggerLimitIntervalUSec=2s` and `TriggerLimitBurst=200`,
  and it is not the limit a failing pass meets.
- `UnitFileState=enabled`,
  and the manager started the path unit from `enable --no-reload` followed by `start`,
  which is what the command calls.

## Arm 5a: one install, the marker, the pass, the statuses

`install` in `/work/checkout-b` ended 0,
left `/work/home/.local/share/monochromatic-dev/toolchain/an-install-finished`,
and printed no line about it.
`service-install` then wrote and enabled the pair above with the marker already in the store,
and the manager's record at its default level holds,
for that one pass:

```text
Dec 05 05:50:46 systemd[144]: Started mpm-shadow-prune.path.
Dec 05 05:50:46 systemd[144]: Starting mpm-shadow-prune.service...
Dec 05 05:50:46 mpm-shadow[174]: mpm-shadow: no lock this run reads names the tool folder .../toolchain/uv, so a copy in it that only another repository's lock names can be deleted; `--lock <the lock of that repository>` keeps it
Dec 05 05:50:46 mpm-shadow[174]: deleted /work/home/.local/share/monochromatic-dev/toolchain/an-install-finished
Dec 05 05:50:46 systemd[144]: Finished mpm-shadow-prune.service.
```

The statuses:

```text
# the service
ActiveState=inactive
SubState=dead
Type=oneshot
TimeoutStartUSec=infinity
Result=success
ExecMainStatus=0
# the path unit
ActiveState=active
SubState=waiting
UnitFileState=enabled
Result=success
```

and the store held no marker afterwards.
One pass leaves its own lines in the journal (the pass's report) and the manager's own three about the start,
the finish and the trigger;
the final status is `Result=success` beside `ExecMainStatus=0`.

A **second** `install` eleven seconds later wrote the file again and the manager started one more pass,
which removed it again:

```text
Dec 05 05:51:01 systemd[144]: Starting mpm-shadow-prune.service...
Dec 05 05:51:01 mpm-shadow[195]: mpm-shadow: no lock this run reads names the tool folder .../toolchain/uv, ...
Dec 05 05:51:01 mpm-shadow[195]: deleted /work/home/.local/share/monochromatic-dev/toolchain/an-install-finished
Dec 05 05:51:01 systemd[144]: Finished mpm-shadow-prune.service.
```

## Arm 5a, the failing case: the start limit with the real binary

This arm was made the way a person meets it:
an install of a plan that declares no `mpm-shadow` row takes the farm link out of the exposure folder,
because that link is the running program's and no row of the lock declares it.
The unit's `ExecStart=` then names a path that is not there,
the marker stays where it is,
and the manager's own limit ends the loop:

```text
Dec 05 05:55:31 (mpm-shadow)[571]: mpm-shadow-prune.service: Failed at step EXEC spawning /work/checkout-b/.cache/toolchain-bin/mpm-shadow: No such file or directory
Dec 05 05:55:31 systemd[144]: mpm-shadow-prune.service: Main process exited, code=exited, status=203/EXEC
Dec 05 05:55:31 systemd[144]: mpm-shadow-prune.service: Failed with result 'exit-code'.
Dec 05 05:55:31 systemd[144]: mpm-shadow-prune.service: Start request repeated too quickly.
Dec 05 05:55:31 systemd[144]: mpm-shadow-prune.service: Failed with result 'start-limit-hit'.
Dec 05 05:55:31 systemd[144]: mpm-shadow-prune.path: Failed with result 'unit-start-limit-hit'.
```

```text
# the service
ActiveState=failed
SubState=failed
StartLimitIntervalUSec=10s
StartLimitBurst=5
Result=start-limit-hit
ExecMainStatus=203
# the path unit
ActiveState=failed
SubState=failed
Result=unit-start-limit-hit
TriggerLimitIntervalUSec=2s
TriggerLimitBurst=200
```

and the marker was still in the store.
So a person sees this as `mpm-shadow-prune.path` failed with `Result=unit-start-limit-hit`,
and the service's `Result=start-limit-hit`,
which `systemctl --user status mpm-shadow-prune.service mpm-shadow-prune.path` names in one command.

## Arm 5b: two installs at once, and the wheel one of them has not opened yet

The shape:
`install` in `/work/checkout-a` declares a `pipx:` row whose wheel comes from a server this container runs on its
own loopback,
and a stand-in `uv` waits 20 s inside `tool install` before it opens the wheel.
That wait **is** the instant the pass may take the file in:
it is defined inside the stand-in,
`/work/stand-in/uv`,
and stands for the interval between the wheel being renamed into `<store>/downloads` and a program opening it.
While it waited,
`install` in `/work/checkout-b` ended and left the marker.

What happened,
from the journal:

```text
Dec 05 05:55:01 systemd[144]: Starting mpm-shadow-prune.service...
Dec 05 05:55:01 mpm-shadow[492]: mpm-shadow: no lock this run reads names the tool folder .../toolchain/uv, ...
Dec 05 05:55:01 mpm-shadow[492]: deleted /work/home/.local/share/monochromatic-dev/toolchain/an-install-finished
Dec 05 05:55:01 mpm-shadow[492]: deleted /work/home/.local/share/monochromatic-dev/toolchain/downloads/slopo-1.2.3-py3-none-any.whl
Dec 05 05:55:01 systemd[144]: Finished mpm-shadow-prune.service.
```

The wheel **was removed**,
20 s before the stand-in `uv` opened it.
What that install then printed:

```text
mpm-shadow: still waiting for `.../uv/0.9.0/uv tool install --force .../downloads/slopo-1.2.3-py3-none-any.whl` to answer, 2.0 s after this command started it; no deadline ends that wait
toolchain install: platform linux-x64, root /work/home/.local/share/monochromatic-dev/toolchain, exposure /work/checkout-a/.cache/toolchain-bin
toolchain install: 0 installed, 1 unchanged, 1 failed
toolchain install: left the uv tool slopo 1.2.3 alone: this run's install of its row failed, so what is there is not removed this time
toolchain install: pipx:slopo failed: uv tool install failed for pipx:slopo: error: failed to install: /work/home/.local/share/monochromatic-dev/toolchain/downloads/slopo-1.2.3-py3-none-any.whl: No such file or directory (os error 2)
toolchain install: pipx:slopo counts as not installed: the plan declares the bin `slopo` for it, the exposure folder links none of them, and this run's install of it did not finish
```

The install ended **1**,
with its tool's own error,
and nothing of the wheel was left:

```text
## what is left in the store's flat downloads
.
..
```

So this is what `README.md` states:
a wheel downloaded,
not yet opened,
removed by the pass,
and that install ends with its tool's own error and is run again.
Nothing that lasts is lost.

### The wheel server has to speak https

The client refuses any URL that is not `https://`
(`src/toolchain/http/one_request_and_its_redirects.rs`,
`require_https`:
"only https URLs are fetched;
this URL is refused"),
so the server on loopback is a TLS one.
A self-signed certificate is **not** enough:
the client loads the system's roots through `rustls-native-certs` and refuses a self-signed certificate that is
also a CA as an end entity,
with `the request failed: client error (Connect)`.
What worked is a small authority and a server certificate it signs,
with `subjectAltName=IP:127.0.0.1`,
and the install told which file to trust:

```sh
openssl req -x509 -newkey rsa:2048 -sha256 -nodes -keyout ca-key.pem -out ca.pem -days 2 \
  -subj "/CN=a wheel server this container made"
openssl req -newkey rsa:2048 -sha256 -nodes -keyout key.pem -out server.csr -subj "/CN=127.0.0.1"
openssl x509 -req -in server.csr -CA ca.pem -CAkey ca-key.pem -CAcreateserial -days 2 -sha256 \
  -extfile server.ext -out cert.pem          # server.ext: subjectAltName=IP:127.0.0.1,...
SSL_CERT_FILE=/work/tls/ca.pem SSL_CERT_DIR=/work/tls mpm-shadow install
```

Adding the certificate to `/etc/ssl/certs` and rehashing did not make the client accept it,
which is why the two `SSL_CERT_*` variables are the recipe this page keeps.

## A store whose path holds a space and a percent sign

A second container of this round,
`mpm-shadow-unit-grammar-and-the-bounds-1796600000`,
of the same image and with `--user=0 --cpus=2 --memory=3g --pids-limit=1024 --blkio-weight=10 --systemd=always
--network=none`,
carried a store under `/work/data with space %25 here` and a checkout under `/work/checkout with space %25 here`.
The command wrote the pair for those paths,
and the two files hold:

```ini
[Path]
PathExists=/work/data with space %%25 here/monochromatic-dev/toolchain/an-install-finished
```

```ini
[Service]
Type=oneshot
WorkingDirectory=/work/checkout with space %%25 here
ExecStart="/work/checkout with space %%25 here/.cache/toolchain-bin/mpm-shadow" prune --toolchain
```

The manager's own reading of those two lines is the evidence:

```text
$ systemctl --user show mpm-shadow-prune.service --property=ExecStart --property=WorkingDirectory
ExecStart={ path=/work/checkout with space %25 here/.cache/toolchain-bin/mpm-shadow ; argv[]=/work/checkout with space %25 here/.cache/toolchain-bin/mpm-shadow prune --toolchain ; ignore_errors=no ; ... }
WorkingDirectory=/work/checkout with space %25 here
$ systemctl --user show mpm-shadow-prune.path --property=PathExists
PathExists=/work/data with space %25 here/monochromatic-dev/toolchain/an-install-finished
```

The program is one word of the command line,
with the space in it,
and the doubled percent signs became one percent sign in both paths.
With the marker in that store the pass ran,
and the program it started printed the path it was given and the folder it started in:

```text
stand-in mpm-shadow: started as [/work/checkout with space %25 here/.cache/toolchain-bin/mpm-shadow] with arguments [prune --toolchain] in the working folder [/work/checkout with space %25 here]
```

That stand-in is this round's,
at `/work/stand-in-program` in that container,
and it exits 0 without removing the marker,
so the manager started it again until the service's own start limit stopped the path unit,
which is the same limit the arm above shows.

**`systemd-analyze --user verify` could not read any unit file in that container**:
it answered `Failed to open "/work", ignoring: Permission denied` and `Unit … not found` for a file it had just been
given,
and a trivial unit written for the control failed the same way,
so the manager's own parse of the loaded units above is what this round has instead.
That is a property of that image and that container,
not of the unit files,
and `doc/troubleshooting/reading-a-user-manager-started-by-hand-inside-a-container.md` now says so.

## What ends each call to the manager

The first run of this round gave each `systemctl --user` call a bound of its own and said beside the value that
neither a measurement nor an owner decision stood there.
This run measured what ends each call,
in the same container,
on the same pair of calls the command makes,
one call at a time and with no other work in the container:

- **the manager answering**,
  five rounds of each:
  `enable --no-reload` took 0.008,
  0.008,
  0.006,
  0.006 and 0.006 s,
  and `start` took 0.009,
  0.008,
  0.007,
  0.006 and 0.006 s,
  every one status 0
  (each `start` also printed its own warning that the unit file had changed on disk,
  which is expected and is not
  read as an error);
- **no user manager at all**,
  after `systemctl --user exit`:
  each call ended in 0.004 and 0.005 s with status 1 and
  `Failed to connect to user scope bus via local transport: Connection refused`;
- **the manager frozen by `SIGSTOP`**:
  each call ended **by itself** after 90.096 s and 90.087 s with status 1 and
  `Transport endpoint is not connected`.

So the client ends every call by itself,
and this tool types no number for the wait.
Which wait that is belongs to the client:
`sd_bus_set_method_call_timeout(3)` says that when nothing else sets one,
"the implementation falls back to a predefined method call timeout of 25 seconds",
and the same frozen manager ended a call after 90.080 s with `SYSTEMD_BUS_TIMEOUT=3` in that call's environment,
so the end measured here is not that method timeout.
Which timeout it is,
this round did not establish;
what it did establish is that no call of this command outlived the client's own end.

## What this page does not cover

One manager version,
one container,
this machine's kernel.
Whether another manager version starts a unit file it has never read from `enable --no-reload` followed by
`start` is the earlier record's open question and is not answered here either;
the command's refusal is what a person meets when it does not.
No claim about the real `uv` rests on the stand-in,
which opens a file and names a version and does nothing else.

## Where the quoted lines come from

Every line quoted above was copied from this round's own log of the arm it stands in:
the bring-up,
the three arms of 5a and the two-install arm of 5b were each written to a log of their own outside the repository,
and a failed or surprising arm kept its whole output there.
A reader who needs the raw log rather than the lines this page quotes asks the coordinating session for the round
that made it.
