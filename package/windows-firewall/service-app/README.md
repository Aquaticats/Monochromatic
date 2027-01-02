# windows-firewall service app

`wfwc-svc.exe`,
the background service of [`wfwc`](../command-app/README.md).
It alone changes Windows Firewall,
keeps folders and updates covered,
and starts [the window that asks](../pop-up-app/README.md).
Its decisions are separated from everything that touches Windows.

[What was measured on Windows and how to measure it again](doc/what-was-measured-on-windows.md)
has the numbers this service relies on.

## What the service owns and keeps

One versioned state file under `%ProgramData%\wfwc`,
whose folder Windows names through `SHGetKnownFolderPath` rather than the `ProgramData` environment variable,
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
The owner and rights reader,
the trusted accounts and what counts as writing stand once in `windows-access-rust`,
and the service's data folder,
state file,
program folder and ancestors use that one decision.
Above the program folder only inherit-only entries and reading accounts are harmless;
`FILE_DELETE_CHILD`,
delete,
write-DAC,
write-owner and generic-all on an ancestor still refuse.
Inside the program folder unknown read-only accounts are harmless,
while writing,
replacing,
deleting children and inherited writing entries still refuse.
Install repairs a wrong folder,
takes it back with the protected owner and rights,
renames every old entry inside it untouched (not deleting it) and says which names were kept;
a link or file at the data folder path is moved aside with `.untrusted` appended and a fresh folder is made.
A trusted folder is left alone at every later install.

## What it does by itself

- Removes answers whose time passed,
  also after sleep,
  and whose BootId is another start.
- Searches each decided folder once when it is decided on,
  then watches it.
  A notice about a program,
  or about a folder that appeared,
  leads to a look at that place and nowhere else;
  notices about other files end at the watcher.
  After a look that changed the rules notices are gathered for two seconds,
  so many programs that come together lead to few changes of the rules.
  A folder watched for a single program is not searched:
  only the program's own path and the folders of its other versions are looked at.
- Checks every watched folder in full every five minutes,
  one at a time,
  because Windows can lose notices and reports nothing about a folder behind a link.
  A folder whose search takes longer than three seconds rests a hundred times as long as it took,
  so no folder uses more than one percent of one processor core
  (`FULL_FOLDER_CHECK_SECONDS` and `REST_FOR_EACH_SECOND_OF_SEARCHING` in `data.rs`).
  A stopped program in a decided folder that has no rule yet is looked at after its first try.
  A folder that was replaced by another one at the same path is watched anew.
  A folder on a missing drive keeps its rules,
  an unreadable subfolder is named and keeps what was known below it,
  and it is watched and checked again when the drive returns.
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
  `System` is observed as no file with no signature or path lookup and no watched folder,
  and its answer stores a present row naming System.
  Each stored program path is spelled as Windows writes it on disk without following links,
  remembered so one program is read from disk only once,
  and kept unchanged when its file is gone;
  path comparisons ignore letter case.
  Incoming scans of many ports of one program are one entry with a port count,
  and the list stops at a fixed limit and reports how many rows were left out.
  Our own blocking answer that covers the port or address hides a refusal.
  A refusal matched against a cached Windows or policy rule by the event's `FilterOrigin` or a rule search keeps that rule's name and policy flag on the row and opens no question,
  checking the rule's port,
  address,
  network and service limits;
  when a limit cannot be checked it asks.
  Cached rules refresh at reconciliation and after a new rule origin,
  and when Windows lets unknown programs out a refusal is always a rule cause.
  A rule added while a pop-up is open is checked again before an answer or the countdown stores anything.
  An allow answer takes the refusals from before it off the list,
  because the list says that nothing allows them yet;
  one that happens after it is listed,
  since another rule of Windows still stops the program then.
  Reading the log again at start leaves out what is allowed now.
  An open question is kept inside the service,
  only for outgoing refusals with no answer covering that program,
  port and address,
  never asked for `svchost.exe` or `System`,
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
  the last change with its time,
  whether undo can still take it and what undo brings back,
  stopped list,
  answers,
  word resolution and the programs waiting on a port.
  The waiting-program answer comes from the service's system account,
  so it names programs of the system account that an ordinary person cannot open,
  and it carries only the port,
  the program path when Windows tells it and the Windows service names in its process.
  A listener whose program Windows will not name stays a row with no program path.
- `\\.\pipe\wfwc-change` for administrators with raised rights only,
  accepting put,
  delete and change of an answer,
  putting a program allow answer over blocking rules as one change,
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
and keeps answering other clients.
A request the runtime loop does not take within five seconds is refused and withdrawn,
so it never runs later.
A taken request that stays quiet for two seconds hears that it is still being worked on,
and hears it again every two seconds until its real answer arrives however long that takes;
`wfwc` shows that word once as a line,
keeps waiting,
and ends only when the service says nothing at all for its ten-second bound or the person presses Ctrl+C.
A client that leaves before its change is applied cancels the look and leaves the firewall unchanged,
and from the moment the change is applied it runs to its end although its client has gone.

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
refusals recorded before the service started,
`svchost.exe` and `System` are never asked about.

A person's answer is checked for size,
shape,
the asked question,
and the program file's size,
change time,
real path and signer are read again before anything changes;
a file that changed meanwhile receives no change.
A person's answer applies through the same changing path with the one-minute undo,
while a countdown answer stores a block marked as decided by the countdown with no undo and never displaces a person's undo.
Changing a countdown answer's action or duration through `wfwc rules` clears that mark,
so it counts as the person's own answer.
An undo record stores what the change added and what it replaced or removed,
so taking it back removes only that rule and restores only those rules,
leaving answers that arrived in between such as a countdown block.
An answer edit also stores what applied to its program,
folder or port before the change,
whether an earlier answer with its action and expiry or that nobody had decided,
so the command says what undo truly brings back;
older records without that part fall back to a sentence true in every case.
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
whether the one-minute window still allows undo,
and what undo brings back.
For an answer edit the service resolves the stored earlier decision or nobody-decided result
against the PC's current Windows outbound setting,
so an answer given in the pop-up window counts like one given with a command.
An older record without that part is reported as not recorded,
which the command renders as a sentence true in every case.
The service accepts the undo when that typed moment lies within the minute after the change,
is not in the future,
is not older than five minutes,
and the change is still the last one;
otherwise it replies `UndoTooLate` or `NotAsSeen`.
An allow over blocking rules stores every deleted rule's properties,
so undo puts them all back together with the earlier decision.
A rule marked as managed by whoever manages the PC is refused before anything changes.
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
when the older watch list exists,
when the installed wfwc service runs another program,
or when it runs the same program without the base filtering engine and event log dependencies.

The service configuration is read into a buffer aligned for `QueryServiceConfigW`.
Fresh install and takeover write one shared configuration:
display name `wfwc directory firewall`,
dependencies `BFE` and `EventLog`,
one `RESTART` failure action after `5000` milliseconds with reset period `86400` seconds,
non-crash failure actions enabled,
and the `wfwc` event log source registered.
Windows restarts it after a failure,
and start reports progress until the runtime is up;
it reconciles every five minutes and sleeps until a real deadline or event
so an idle service stays below a third of a percent of one core.

## Taking over an older installation

`wfwc-svc.exe` runs the takeover from an administrator command prompt;
`takeover-plan` also runs as an ordinary user:

```powershell
# package/windows-firewall/service-app/README.md
wfwc-svc.exe takeover-plan
wfwc-svc.exe takeover --yes --progress json
wfwc-svc.exe takeover-rollback --yes --progress json
```

The takeover record `%ProgramData%\wfwc\takeover-state.json` is checked for owner,
rights and links before it is read by `takeover-plan`,
`takeover` and `takeover-rollback`,
also when no older version exists.
A trusted record must name the installed service folder or `%ProgramFiles%\wfwc`,
where Program Files is the folder Windows names through `SHGetKnownFolderPath`.
An untrusted record is refused with its reasons when an older version exists,
and the message tells the person to remove the untrusted record and data folder by hand or ask an administrator,
then try again.
Without an older version the plan only names what would be put aside in `put_aside` and exits 0;
it changes no file and needs no rename permission.
Install and takeover then put the untrusted record and folder aside with administrator rights,
like `repair_data_folder` does with old entries,
and setup goes on.
`takeover-plan` prints JSON counts and kept reasons without changing anything.
It sets `unfinished: true` when the trusted record of an earlier take-over has not reached done or a finished rollback,
so a done record whose marker is not final is still unfinished.
It sets `rolling_back: true` when the record says the older version is being put back;
the plan command returns that plan normally instead of an error.
It refuses an installed `wfwc` service that runs another program,
naming that program in one problem.
It refuses an older watch list or data folder that is a link or junction,
not a regular file or directory,
owned by another account,
inheriting its folder's permissions,
writable or re-permissionable by an ordinary account,
or granting no account access,
with `trusted: false` and one problem for each fault.
When an ordinary user cannot open the service,
planning falls back to the readable service registry key;
anything else unreadable is named in `unreadable` instead of failing.
Untrusted record items a plan would put aside without an older version are named in `put_aside`;
the plan itself changes nothing.
The watch list is opened without following links and checked again after opening,
and it must be valid version 1 JSON with readable watch and manual metadata.

`takeover` prints the same numbers first,
asks for `y`,
or takes `--yes` for a non-interactive run.
`--progress json` writes one JSON object per line with `what`,
`count` and `of`,
including phases such as `{"what":"prepared","count":1,"of":8}` and rule progress such as
`{"what":"added","count":100,"of":1906}`;
without it the human lines stay as before.
Every run ends with a line of its own carrying `what: "ending"` and `ending` one of `done`,
`declined`,
`rolled_back`,
`plan_changed`,
`failed` or `rollback_failed`,
including failed runs that still exit with an error;
the names come from `TakeoverEnding` in rule-core-rust.
After confirmation the plan is measured once more and counts of folders,
programs or kept rules that changed stop before anything is written or changed.
The phases are `prepared`,
`staged`,
`stopped`,
`rules_applied`,
`binaries_swapped`,
`service_configured`,
`files_kept` and `done`.
The service start type is set to manual before the old service stops,
new service settings keep it manual until the end,
and only then is automatic start written and the new service started.
A kill or restart at any phase resumes from the recorded phase on the next `takeover`;
a manually started service is stopped and rules are applied again before continuing.
The end checks the running service program path and its SHA-256 file fingerprint against the staged new program before writing `done`.
A caught failure records `rolling_back` and restores the older version,
except while Windows is shutting down:
then every step failure stops at the saved step,
nothing is put back,
and the next `wfwc` continues with one question and one permission window.
Starting the service waits while Windows reports it starting,
counts the wait in the progress line up to a reasoned limit,
and fails at once when the service stops.
New rules exist before covered old rules are removed,
and an old rule is removed only when its fields match a new answer.
Rule progress prints values such as `adding 0 of N rules`,
`added 100 of N rules`,
`removing 0 of N rules`,
`removed 100 of N rules` and the final counts.
The service prints the rules step line before its rule counts;
a resumed rules step stays in that same step.
`--pause-at-phase <phase>` exists only in a build with Cargo feature `test-hooks` and is absent from normal builds;
`--pause-at-phase done` stops after the done record is written and before the final marker is written.

Each older folder becomes one answer with the same action when the watch is enabled,
recursive,
has no exceptions or depth limit,
watches only `.exe`,
covers all networks,
has an id and covers outgoing traffic.
Otherwise its rules stay untouched and `kept_folders` names the reason:
switched off,
exceptions,
depth limit,
top folder only,
files other than `.exe`,
some networks only,
incoming only,
no direction,
duplicate folder,
or no id.
Each expressible outgoing single-program rule becomes one answer with its looked-up signer;
conflicting decisions stay with their reason in `kept`,
and absent programs stay covered in `present` from folder scans and older watch rules.
Service-tied,
disabled,
network-scoped,
incoming-only,
unexpressible,
non-program,
uncovered,
changed and orphan-watch rules stay untouched with a reason in `kept`.
The service reads `takeover-report.json` with the same owner,
rights and link checks as its own record and hands each kept rule and folder reason over the read pipe,
translated to plain reason kinds,
with every program and folder path spelled as Windows writes it on disk;
a missing,
unreadable or made-up report gives no reasons and never stops the service.

Old files are renamed with `.older-wfwc` appended and named in `old_files_kept`:
`watches.json`,
`policy-backup.json`,
`logs`,
`wfwc.exe`,
`wfwc-popup.exe` and `wfwc-svc.exe`.
The new answers and rules live in `service-state.json`,
the plan is copied to `takeover-report.json`,
and the journal is `takeover-state.json`.
The same phase stages and swaps `wfwc-popup.exe` beside `wfwc.exe`,
tracked by the journal's `installed_popup_binary` flag so a rollback restores both.
While the older version's place is being taken the program folder carries `wfwc.layout` containing `design-g-taking-over`.
After the record says `done` the marker changes to `design-g` through a temporary file;
a cut in between leaves an unfinished record and the take-over text,
and `takeover-plan` reports a done record as unfinished while the marker is not final.
The temporary file replaces the existing marker by rename without deleting the old marker first,
so a cut leaves one of the two texts.
A rollback attempts the take-over marker before its record says `rolling_back`
and ignores a marker that cannot be written,
because putting the older version back matters more than the marker hint;
a finished rollback moves the marker and its temporary file aside with the other new files.
Setup looks at `takeover-plan` only for the take-over marker text,
so a healthy install never starts a second program.

`takeover-rollback` stops the new service only after the old program was kept,
puts back the old rules before removing the new ones,
restores the old data files,
programs,
rights,
service display name,
start type,
failure actions and flag,
dependencies and binary path,
deletes the new pop-up program,
state and report files,
layout marker,
staged `.new` files and old `.new-wfwc` leftovers,
and restarts the older service when it was running.
Only the older installation and the takeover journal remain while putting back is unfinished;
the journal records whether an older `wfwc-popup.exe` existed (`old_popup_binary`).
A leftover that cannot be deleted because it is held open is ignored and does not fail going back.
A killed rollback resumes on the next `takeover-rollback` or `takeover`,
and repeating a finished rollback from any state leaves the same files.

`wfwc` integrates through the same command line:

- Install the new service with `wfwc-svc.exe install` after an ordinary-user `takeover-plan` shows no older installation;
  an untrusted record and folder without an older version are put aside first.
- When `takeover-plan` returns `older: true` and `trusted: true`,
  `wfwc` shows its numbers and asks once.
  The confirmed setup plan holds `SetupStep::TakeOverOlder` with the numbers the person saw,
  and `wfwc` runs `takeover --yes --progress json` in the same raised setup run.
- Roll back with `wfwc-svc.exe takeover-rollback --yes --progress json`,
  ending its JSON progress lines with an `ending` line whose `ending` is `rolled_back`
  and whose `old_service_was_running` says whether the old service ran before the take-over.
- A plan command example is
  `{"trusted":true,"problems":[],"unreadable":[],"put_aside":[],"older":true,"unfinished":false,"rolling_back":false,"folders":49,"folder_answers":46,"folders_kept":3,"single_programs":6,"programs":1856,"answers":52,"old_rules":2009,"new_rules":1906,"rules_to_remove":1856,"rules_kept":153,...}`.

The pure decision modules compile and run their branch tests on Linux.
The built-program test in `tests/` starts the built `wfwc-svc` and expects a refusal that reports a failure.
The Linux growth test in `tests/time_grows_with_rules_and_programs.rs`
times a `ReadAnswers` reply while stored folder answers and known programs grow,
and holds its time to linear growth.
The Windows speed test in `tests/how_fast_the_wfwc_service_answers.rs`
starts the built `wfwc-svc` from a trusted temporary folder under Program Files,
waits until it answers one `ReadState` question on the read channel,
counts the processor cycles it used,
and holds it to a bound set from five measurements on GitHub's Windows runner against an empty Rust program.

The Windows service and its pipe,
watcher and ACL code are built for Windows in the CachyOS container as described in the windows-access crate's README.
