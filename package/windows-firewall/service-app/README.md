# windows-firewall service app

The background service `wfwc-svc.exe` of piece 5
([the build plan](../../../doc/planning/windows-firewall-wfwc-build-of-design-g.md)),
with its decisions separated from everything that touches Windows.

## What the service owns and keeps

One versioned state file under `%ProgramData%\wfwc`,
readable and writable only by the system account and administrators,
with the folder checked at every start:
the stored answers,
the undo of the last minute,
today's stopped list,
known program files,
the wanted Windows rules,
the owned rule names and the signature cache.

## What it does by itself

- Removes answers whose time passed,
  also after sleep,
  and whose BootId is another start.
- Scans each folder answer once when given,
  then watches it.
  A folder notice only names a place to look;
  a full check of each watched folder runs now and then,
  one folder at a time.
  A folder on a missing drive keeps its rules.
- Follows program updates across version folders when the valid signer is the same,
  and watches the place where version folders appear.
- Reads a file signature only where an answer depends on it and remembers it by path,
  size and change time.
- Reconciles its own Windows rules after every change,
  at start and now and then,
  repairing its own removed or changed rules and leaving other programs' rules
  and older `wfwc` rules without an answer id alone.
- Counts today's failed connections per program,
  direction and port from the log at start and as they arrive,
  hides refusals an answer explains,
  and lets a pop-up reader wait for one nobody decided on.
- Writes to the Windows event log only when it cannot do its work and otherwise stays quiet.

## The two channels

Both are local named pipes that reject remote clients:

- `\\.\pipe\wfwc-read` for whoever is signed in at this PC,
  answering state,
  recording state,
  stopped list,
  answers and word resolution.
- `\\.\pipe\wfwc-change` for administrators with raised rights only,
  accepting put,
  delete and change of an answer,
  opening a port,
  delete and change of another program's rule,
  undo and switching recording on.

Every message has a version,
a four-mebibyte size limit and a ten-second time limit.
A changing request carries what the person saw;
when that no longer holds nothing changes and the reply says so.

## Installing

Told on its command line by an administrator,
`wfwc-svc.exe` installs,
starts,
stops and removes itself as a Windows service,
refusing to run from a folder ordinary users can write to and saying so otherwise.
Windows restarts it after a failure.

The pure decision modules compile and run their branch tests on Linux:

```sh
# package/windows-firewall/service-app/
cargo nextest run
```

The Windows service and its pipe,
watcher and ACL code are built for Windows in the CachyOS container as described in the windows-access crate's README.
