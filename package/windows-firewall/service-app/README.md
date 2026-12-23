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

An existing folder is trusted only when its owner is the system account,
administrators or TrustedInstaller,
its DACL is protected,
and only those accounts may touch it;
links and junctions are refused.
Install repairs a wrong folder,
takes it back with the protected owner and rights,
renames every old entry inside it untouched (not deleting it) and says which names were kept;
a trusted folder is left alone at every later install.

## What it does by itself

- Removes answers whose time passed,
  also after sleep,
  and whose BootId is another start.
- Scans each folder answer once when given,
  then watches it.
  A folder notice only names a place to look;
  a full check of each watched folder runs now and then,
  one folder at a time.
  A folder on a missing drive keeps its rules,
  an unreadable subfolder is named and keeps what was known below it,
  and its watch is armed again when the drive returns.
  A watcher error or lost notices queues every folder for a check.
- Follows program updates across version folders when the valid signer is the same,
  and treats a file checked and unsigned differently from one not checked.
- Reads a file signature only where an answer depends on it and remembers it by path,
  size and change time.
- Reconciles its own Windows rules after every change,
  at start and now and then,
  repairing its own removed or changed rules and leaving other programs' rules
  and older `wfwc` rules without an answer id alone.
  Rules of others change only on request.
  A change whose state cannot be saved is taken back on Windows too.
- Makes an unlimited program or folder block as two Windows rules per program,
  one outgoing and one incoming on all networks,
  while allows and port or address limited blocks stay outgoing-only;
  opening a port a blocked program listens on succeeds and returns the block as a conflict notice.
- Records the last failed start reason in the service's own registry Parameters key,
  never in the data folder,
  so a user-made folder,
  link or hard link is untouched and an ordinary user can read the reason.
- Counts today's failed connections per program,
  direction,
  protocol and port from the log at start or from the state file,
  never both.
  Incoming scans of many ports of one program are one entry with a port count,
  and the list stops at a fixed limit and reports how many rows were left out.
  Only our own blocking answer that covers the port or address hides a refusal;
  an allow answer never hides one.
  An open question is kept inside the service,
  only for outgoing refusals with no answer covering that program,
  port and address,
  never asked for `svchost.exe`,
  never asked for visitors or refusals from before the start,
  and only one question is open at a time.
  Each trouble writes one event log line when it begins and one when it ends.
- Writes to the Windows event log only when it cannot do its work and otherwise stays quiet.

## The two channels

Both are local named pipes that reject remote clients,
keep one instance waiting until the stop event,
and the first instance carries the first-instance flag so a pipe made first by another program is refused and logged.
The read pipe grants only data read and write,
attribute read and write,
control and synchronize,
so an ordinary user cannot make a further instance.

- `\\.\pipe\wfwc-read` for whoever is signed in at this PC,
  answering state,
  recording state,
  the last change with its time and whether undo can still take it,
  stopped list,
  answers and word resolution.
- `\\.\pipe\wfwc-change` for administrators with raised rights only,
  accepting put,
  delete and change of an answer,
  opening a port,
  opening a port over a blocking rule as one change,
  delete and change of another program's rule,
  undo,
  switching recording on and confirming a pending pop-up question.

Every message has a version,
a four-mebibyte size limit and a ten-second time limit.
All connects,
reads and writes are overlapped and bounded by the time limit,
with every timed-out operation cancelled and awaited to completion,
and one user may use only a few connection places with a guard that releases exactly what it acquired.
A client that hides its identity is still keyed by the user of its process,
read as the system account through the client process number,
and gets a small cap apart from honest clients;
when even that is unknown all such clients share one small key.
A slow folder search or signature read runs off the state thread,
reports `still searching` with the number found so far,
and keeps answering other clients;
a client that leaves before the change begins leaves nothing changed.

## The pop-up window

When one outgoing connection is refused and no stored answer covers it,
the service asks one question at a time in `wfwc-popup.exe`,
started from the service's own program folder with a clean environment
as the system account on the interactive desktop of the administrator at the console.
The administrator check reads the token's Administrators group and its linked token,
never a user name,
so an administrator working without raised rights still gets the window;
nobody signed in,
a locked screen,
an ordinary user,
an inactive remote session and several active sessions get no window,
and the refused program stays stopped and listed.
Visitors,
refusals recorded before the service started and `svchost.exe` are never asked about.

A person's answer is checked for size,
shape,
the asked question,
and the program file's size,
change time,
real path and signer are read again before anything changes;
a file that changed meanwhile receives no change.
A person's answer applies through the same changing path with the one-minute undo,
while a countdown answer stores a block marked as decided by the countdown with no undo and never displaces a person's undo.
An undo record stores what the change added and what it replaced or removed,
so taking it back removes only that rule and restores only those rules,
leaving answers that arrived in between such as a countdown block.
A question with an answer is not asked again until that answer ends.
A window that cannot be shown,
fails or answers unusably is not an answer:
the program stays undecided,
its destination stays quiet for one minute,
and the trouble is written to the event log once.
The pop-up's own countdown gives up after thirty seconds without interaction;
the service ends any window still standing after five minutes,
and also ends it when the service stops,
the user signs out,
the screen locks or the answer arrives another way.

An answer whose click came from input Windows does not call hardware is marked `needs_permission`.
The service then starts `wfwc.exe` itself in that user's session with that person's token,
hidden,
as `wfwc.exe --confirm-popup-question <number>`.
`wfwc.exe` accepts the hidden word `--confirm-popup-question` and one numeric question number
without putting either in its help text,
raises itself through `ShellExecuteExW` with the `runas` verb and the same two arguments,
and in the raised copy sends `ConfirmPendingQuestion { number }` on the changing pipe.
It exits with code zero after the answer was applied,
code two when the person said no or closed the permission window,
and code three when it could not ask or could not apply the answer;
the service checks the file again and applies the stored answer as a person's change.
Codes zero and two are no trouble,
while code three or another code is logged once as trouble.
A closed or refused permission window decides nothing.

## Undo of the last change

`Request::Undo` carries `asked_at_unix_seconds`,
the moment `wfwc undo` was typed,
and `seen_made_at_unix_seconds`,
the `undo_made_at_unix_seconds` returned in the `Changed` reply of the change the person was shown.
`ReadState` gives the last change as `last_change`,
with what changed,
when it was made,
and whether the one-minute window still allows undo.
The service accepts the undo when that typed moment lies within the minute after the change,
is not in the future,
is not older than five minutes,
and the change is still the last one;
otherwise it replies `UndoTooLate` or `NotAsSeen`.
Everything a person is shown still says one minute,
while the record is kept until six minutes after the change so a slow permission window still lets a timely typed undo pass.

## Installing

Told on its command line by an administrator,
`wfwc-svc.exe` installs,
starts,
stops and removes itself as a Windows service,
depends on the base filtering engine and the event log,
refuses to run from a folder ordinary users can write to,
and says so otherwise.
Install refuses an older wfwc installation before changing anything
when the older watch list exists or the installed wfwc service runs another program.
Windows restarts it after a failure,
and start reports progress until the runtime is up;
it reconciles every five minutes and sleeps until a real deadline or event
so an idle service stays below a third of a percent of one core.

The pure decision modules compile and run their branch tests on Linux:

```sh
# package/windows-firewall/service-app/
cargo nextest run
```

The Windows service and its pipe,
watcher and ACL code are built for Windows in the CachyOS container as described in the windows-access crate's README.
