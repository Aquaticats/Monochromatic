# wfwc second round designs F1 and F2, revised

Revised after the owner added three requirements,
recorded in [the shortlist](shortlist.md):

- an interactive pop-up like OpenSnitch's,
- folder allowing and blocking as a main feature,
  with watching,
  because Firewall App Blocker lacked watching and was slow,
- one kind of rule for a file or a folder,
  the same commands,
  one list.

[The second round brief](brief-second-round.md) and
[how other firewalls do it](how-other-firewalls-do-it.md) were re-read.
No other design in this folder was read.
`package/windows-firewall` was checked only for what is possible.

Screens are short now,
for a glance in a terminal.
Each design has one list of where its screen facts come from,
instead of a source note after every screen.
Values the brief does not give are examples showing the shape.
Junie paths are the brief's paths,
`...` and all.

## Shared ground

### One rule, file or folder

The person types one target.
The program stats the path.
A file gives a file rule.
A folder gives a folder rule.
The commands are the same (`allow`,
`block`),
and `wfwc rules` is one list holding both kinds.

A firewall rule still names one exact file.
A folder rule is therefore stored as a watched folder,
and the service keeps one exact rule per program found in it.
Today that is 1,970 such rules for 49 folders,
among 2,483 rules in all,
and reading all of them took 281 ms.
The slow part is walking a folder:
listing `C:\Program Files\Adobe` took 12.5 seconds the first time.
So listing rules never walks a folder.
It groups the exact rules by the folder rule that made them.

A folder rule covers programs added later.
The service watches the folder,
debounces the burst of change events,
and adds the exact rule within about two seconds.
A five minute sweep remains as the backstop.
No pop-up is asked for a program a folder rule already covers.

An exception inside a folder rule must be real.
A block beats an allow,
so allowing one file inside a blocked folder does nothing
until the exact block rule for that file is removed,
that file is recorded as excluded from the folder rule,
and its own allow rule is stored.
The sweep then respects the exclusion and does not re-add the block.
The mirror case,
one blocked file in an allowed folder,
works the same way.

### The pop-up

The connection has already been refused when a pop-up appears.
Without a driver `wfwc` cannot hold it open,
so the program must try again after an allow.
The pop-up says so in one short line.
It never claims otherwise.

Both designs share the pop-up plumbing.
They differ only in what its buttons do at once.

- The service (LocalSystem) notices new refusals
  and folds them by program,
  direction,
  port and protocol,
  so one program retrying makes one pop-up,
  not one per attempt.
- One pop-up shows at a time.
  Others wait in a queue,
  counted on the pop-up (`3 more waiting`).
- The service cannot draw a window in the user's session.
  It starts a small helper in that session,
  at a higher integrity than ordinary programs,
  over its protected pipe.
  Until that is proved on Windows,
  the pop-up does not ship:
  ordinary programs may only send clicks to windows
  with equal or lower integrity,
  which is what keeps another program from pressing Allow.
- The helper sends only a choice and the alert's identity.
  The service derives the program from its own refusal record,
  applies the rule itself (it needs no permission window,
  being already privileged),
  and then reads the rules back.
- The window is created never-active.
  It does not take the keyboard from a full-screen program
  or a terminal being typed in.
  Clicking it is a deliberate act and may then focus it,
  after which its buttons work from the keyboard.
- Nobody answering is a normal state.
  There is no countdown and no answer given for the person.
  The traffic stays refused,
  the oldest waiting pop-up stays on screen,
  and pressing Later dismisses the window while the program
  stays in the pending list in the terminal.
  Later for one folded group does not pop again that session.
  With no user logged on,
  or the session locked,
  nothing shows and everything waits in that list.
- `svchost.exe` gets an extra line.
  Its path does not say which service was refused,
  and Allow or Block there covers every service in that file.
  Both designs show that warning in the pop-up itself.

### Already in the package, and missing

- One rule concept,
  the backend interface with a fake for tests,
  refusal folding,
  waiting-port list,
  block-first verdict,
  folder watches with file watching and sweep,
  and protected storage of folder rules:
  `package/windows-firewall/core-rust/src/`,
  `package/windows-firewall/windows-service/src/`.
- The LocalSystem service and its protected pipe exist.
  A per-session pop-up helper does not.
- Product name and signer readers,
  App Paths and shortcut readers,
  and a running-programs list do not exist yet.
  Their failure mode is the file name and no match shown.
- The change list becomes the one minute undo slot.
- Removing a rule limited to named network adapters
  still cannot be undone exactly today.
  Both designs refuse that removal and say why,
  instead of pointing at a removed command.

## Design F1, answer refusals where they appear

### The central idea

Bare `wfwc` is the inbox.
It shows refusals lately,
one sentence per program,
and the person answers there by number.
The pop-up is the same inbox arriving,
one program at a time,
with Allow,
Block and Later.
Rules are the second screen,
reached with `wfwc rules`.

### What F1 refuses to do

F1 refuses to make anyone retype a path just shown.
F1 refuses permanent rule numbers.
F1 refuses to follow an update the signer check cannot prove.
F1 refuses to claim a connection works.
It claims only what stored rules say after a read back.

### Commands

- `wfwc` shows refusals and waits for an answer.
- `wfwc refused` shows the same list and ends.
- `wfwc allow <file or folder>` lets traffic through.
- `wfwc block <file or folder>` keeps traffic out.
- `wfwc port <number>` asks about one port.
- `wfwc rules [name]` is the one list,
  file and folder rules together.
- `wfwc remove <number>` and `wfwc edit <number>` act on the listed rule.
- `wfwc undo` takes back the last change,
  within one minute.
- Setup,
  service status,
  backups,
  `--json` and completions stay as today.

### The pop-up in F1

```text
cargo wants to reach the internet.
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
Already refused. If you allow it, cargo must try again.

[Allow]  [Block]  [Later]        3 more waiting
```

One press applies it through the service and reads the rules back.
Later leaves the program in the bare `wfwc` inbox.
The queue then shows the next program,
or the window closes when the queue is empty.
An `svchost.exe` pop-up adds one line before the buttons:

```text
This file serves many Windows services.
Allow or Block here covers all of them.
```

### Situation 1, just `wfwc`

```text
$ wfwc
Refused lately:

1. cargo to the internet, 655 times
   C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
2. LenovoVantageService to the internet, 48 times
   C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe
3. ShareX to the internet, 12 times
   C:\Program Files\ShareX\ShareX.exe
4. svchost.exe to the internet, 91 times
   C:\Windows\System32\svchost.exe

svchost.exe: which service is not in the record.
Type a number, then a to allow or b to block.
```

Answering `1a` in the inbox,
or Allow in its pop-up,
gives:

```text
Allow cargo.exe to reach the internet?
Windows will ask permission, then wfwc checks the stored rules.
Press Enter, or n to leave it.
```

```text
Done. Stored rules now let this through.
No stored rule blocks this file.
Close and reopen cargo to retry.
Undo within one minute: wfwc undo
```

### Situation 2, cargo cannot reach the internet

```text
$ wfwc allow cargo.exe
One match, from the refusal log:
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe

Allow this exact file to reach the internet?
Press Enter, or n to leave it.
```

The result screen is the one in situation 1.

### Situation 3, a friend cannot reach port 25565

```text
$ wfwc port 25565
java.exe is waiting for visitors on port 25565.
C:\Program Files\Java\jdk-21\bin\java.exe

Refused by a stored rule:
Java, blocks visitors, java.exe, port 25565.
Made by Windows. A block beats an allow.
Adding an allow rule would not help.

Remove the rule named Java?
Press Enter, or n to leave it.
```

```text
Windows asked permission, as Windows made that rule.
Removed. Stored rules no longer block port 25565.
This checked this PC only, not your router.
Undo within one minute: wfwc undo
```

### Situation 4, keep Acrobat off the internet

```text
$ wfwc block acrobat.exe
Not refused lately.
One match, from Windows' App Paths list:
C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe

Block this exact file from the internet?
Other files in its folder are not blocked.
Press Enter, or n to leave it.
```

```text
Done. A block rule for this file is stored.
Close and reopen Acrobat.exe to use it offline.
Undo within one minute: wfwc undo
```

### Situation 5, undo in time, and too late

```text
$ wfwc undo
Last change, 40 seconds ago: block Acrobat.exe.
Take it back?
Press Enter, or n to leave it.
```

```text
Taken back, and checked in the stored rules.
The undo slot is now empty.
```

```text
$ wfwc undo
That minute is up. The slot is cleared.
Nothing was changed, and no past changes are kept.
Change it back yourself, for example:
wfwc allow acrobat.exe
```

### Situation 6, two rules named "File sharing"

```text
$ wfwc rules "File sharing"
Two rules share this name. Numbers are for this list only.

1. File sharing, blocks visitors in, port 445
   No program file is named. Made by Windows.
2. File sharing, blocks this PC out, port 445
   C:\Program Files\ExampleShare\share.exe. Made by Windows.

Type a number for the one you mean.
```

Picking `2` repeats it in full,
asks first because Windows made it,
and expects Windows' permission window after that:

```text
You chose rule 2, the share.exe one, blocking out.
Remove only this rule?
Press Enter, or n to leave it.
```

```text
Removed. Rule 1 is still stored, checked again.
Undo within one minute: wfwc undo
```

### Situation 7, Junie moved

```text
$ wfwc
1. junie to the internet, 3 times
   ...\junie\versions\4327.10\junie\junie.exe

New version. The service covered it at 09:12:
only the version folder changed,
same signer (JetBrains), signature checked.
```

If the signer check fails or differs,
Junie stays an ordinary
inbox entry to answer,
and the screen says the check did not pass.

### Situation 8, no match, several matches, a mistyped command

```text
$ wfwc allow nosuchprog.exe
No file called nosuchprog.exe found.
Checked: refusal log, running programs,
App Paths, Start menu shortcuts.
Nothing was changed.
Start it once so a refusal is recorded,
then run wfwc again, or give its full path.
```

```text
$ wfwc block cargo.exe
Two files are called cargo.exe. One file only.

1. Refused 655 times lately
   ...nightly-x86_64-pc-windows-msvc\bin\cargo.exe
   Source: refusal log.
2. Running now
   ...stable-x86_64-pc-windows-msvc\bin\cargo.exe
   Source: running programs.

Type a number for one exact file.
```

```text
$ wfwc alow cargo.exe
No command called alow. Did you mean allow?
Nothing was changed.
```

```text
$ wfwc port 99999
Not a port. Use a whole number from 1 to 65535.
Nothing was changed.
```

### Situation 9, a whole folder

```text
$ wfwc block "C:\Program Files\Adobe"
Counting programs in the folder...
266 programs found.

Block all 266, and programs added later?
Press Enter, or n to leave it. Ctrl+C stops now.
```

```text
Done. Folder rule stored, service watching it.
Programs added later are blocked without asking.
Undo within one minute: wfwc undo
```

A new program arrives covered,
with no pop-up.
The next bare `wfwc` shows one short line:

```text
New in blocked folder C:\Program Files\Adobe:
...\AdobeNew.exe, blocked without asking.
```

One program inside must be allowed after all:

```text
$ wfwc allow "C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe"
This file is inside a blocked folder.
An allow alone would lose to the block.
Make it the exception?
Its block rule is removed and the folder stops covering it.
Press Enter, or n to leave it.
```

```text
Done. Acrobat.exe is allowed.
The folder block still covers the other 265 programs.
Undo within one minute: wfwc undo
```

### Where F1's screen facts come from

- Names,
  paths,
  directions in plain words,
  ports and counts:
  folded refusal records from the security log,
  newest first,
  folded by program,
  direction,
  port and protocol.
- `cargo`,
  not a product name:
  the file stores no product name,
  read from inside the file,
  falling back to the file name.
- `ShareX`:
  the product name stored in its file.
- Signer lines,
  and Junie's same signer:
  a signature check on the file,
  giving validity and signer subject.
  No valid signature means no signer is shown or compared.
- Path matches for typed names,
  in order:
  refusal records,
  a running-programs snapshot,
  the App Paths registry targets,
  Start menu shortcut targets.
  Each match carries the record that supplied it.
- `java.exe` waiting,
  and its full path:
  the waiting-ports list.
- Rule lines,
  the two "File sharing" rules,
  origin:
  stored rules read through the backend,
  including the marker that says Windows made a rule.
- Allowed or refused verdicts:
  stored rules judged block first,
  then allow,
  then the network default.
- Network kinds on rules:
  the profiles stored on each rule itself.
- Folder counts,
  coverage and new programs:
  the stored folder rule,
  its generated exact rules grouped by
  the folder marker inside them,
  minus stored exceptions,
  the service's watcher event,
  and the time stored in the exact rule the service added.
  Listing rules groups stored rules and never walks the folder.
- "266 programs found":
  the one walk made for this command before anything was stored.
  Ctrl+C during it stores nothing.
- The exception in situation 9:
  the folder rule covering the path,
  the exact block rule
  generated for the file,
  and the exclusion then stored under the folder rule.
- Service state,
  recording state:
  queried from the service and its protected pipe.
- Pop-up text,
  queue count and unanswered state:
  the service's own folded refusal queue.
  The service,
  not the pop-up helper,
  holds the target paths.
- Undo screens:
  the one slot holding one change,
  its time,
  and the rules and folder rules before and after it.
  An empty or expired slot is read from that file.
- Mistyped command and its suggestion:
  the program's own command list.
- Port range refusal:
  the program's own check of the typed value,
  before any change.
- "Not your router":
  the program holds no router information,
  and says so.

### What F1 is bad at

F1 trusts a number against a list.
The full repeat before the change is the guard,
and it still costs a reading.

Its pop-up,
pressed too fast,
recreates the security fatigue TinyWall warns about.
One sentence and two answers limit that,
but cargo's long path still goes unread on the tenth pop-up.

F1 follows signed updates without asking again.
That is the simplewall answer and the right one for GlassWire's
years of complaints,
but a person may never notice a silent let-through.

### How F1 would be built

F1 reuses the rule concept,
backend and fake,
refusal reader,
waiting-port list,
verdict,
folder watches,
watcher and sweep,
and the protected pipe.

New,
Windows only:
product name and signer readers,
App Paths,
shortcut and running-programs readers,
a service refusal watcher feeding the pop-up queue,
and the elevated per-session pop-up helper.
In the rule marker,
a folder rule records its folder and exclusions.
An update template records the path with one version segment masked,
plus the signer subject.
The service adds exact rules for matching new files.

The change list is replaced by the one minute slot.
Migration keeps all stored rules and folder watches.
Folder rules already stored become entries in the one list,
grouped by their marker,
with no folder walk at listing time.

Prove first,
on Windows:
the helper's integrity and the click protection,
one exact rule deletion among same-name rules,
and exact restore of named-adapter rules or their refusal.

## Design F2, every change is a full sentence you can reread

### The central idea

F2 has no answering inside a list.
Bare `wfwc` reports and points.
Every change names its target in full,
so it can be reread,
copied and checked before Enter.
The pop-up is the one exception,
and even there a second pane repeats the file in full
before a press applies anything.

### What F2 refuses to do

F2 refuses to act on a list number.
F2 refuses to guess between files with one name.
It shows them,
ends,
and asks for a full path.
F2 refuses silent update following it was not told to do,
and refuses to claim a connection works.

### Commands

- `wfwc` reports status and refusal counts,
  and ends.
- `wfwc refused` lists refused programs,
  one sentence each.
- `wfwc find <file name>` shows matches with their sources,
  and ends.
- `wfwc allow <file or folder>` lets traffic through.
- `wfwc block <file or folder>` keeps traffic out.
- `wfwc allow visitors on port <number>` opens a port for visitors.
- `wfwc port <number>` asks about one port,
  and changes nothing.
- `wfwc rules [name]` is the one list,
  file and folder rules together.
- `wfwc remove rule "<name>" <words that pick one rule>` deletes one rule.
- `wfwc edit rule "<name>" <words that pick one rule>` changes one rule.
- `wfwc undo` takes back the last change,
  within one minute.
- Setup,
  service status,
  backups,
  `--json` and completions stay as today.

### The pop-up in F2

```text
cargo wants to reach the internet.
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
Already refused. If you allow it, cargo must try again.

[Allow]  [Block]  [Later]        3 more waiting
```

Allow or Block opens the reread pane.
Nothing is applied from the first pane.

```text
Allow this exact file to reach the internet?
cargo.exe
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe

[Yes, allow this file]  [Back]
```

Yes applies it through the service and reads the rules back.
Back returns to the queue.
Later,
nobody answering,
many waiting,
focus and the
`svchost.exe` warning are exactly as in the shared ground.
In the terminal,
pending programs wait in `wfwc refused`,
and answering there still takes the full command.

### Situation 1, just `wfwc`

```text
$ wfwc
Firewall is on. Service running. Refusals recorded.
4 programs were refused lately.
See them: wfwc refused
Find one: wfwc find cargo.exe
```

```text
$ wfwc refused
cargo to the internet, 655 times
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
```

```text
LenovoVantageService to the internet, 48 times
C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe
Signed by Lenovo.
```

```text
ShareX to the internet, 12 times
C:\Program Files\ShareX\ShareX.exe
Product name in file: ShareX.
```

```text
svchost.exe to the internet, 91 times
C:\Windows\System32\svchost.exe
Which service is not in the record.

To allow one, copy its full path after: wfwc allow
```

### Situation 2, cargo cannot reach the internet

```text
$ wfwc find cargo.exe
Two files are called cargo.exe. Nothing was changed.

Refused 655 times lately.
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
Source: refusal log.

Running now.
C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe
Source: running programs.

Copy one full path into: wfwc allow "<path>"
```

```text
$ wfwc allow "C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\
cargo.exe"
cargo.exe, to the internet.
No product name in file. Not signed.

Allow this exact file?
Press Enter, or n to leave it.
```

```text
Done. Stored rules now let this through.
No stored rule blocks this file.
Close and reopen cargo to retry.
Undo within one minute: wfwc undo
```

Junie in F2 differs.
At allow time the person was asked about following updates,
and answered no.
The new Junie version is therefore refused until allowed.

### Situation 3, a friend cannot reach port 25565

```text
$ wfwc port 25565
java.exe waits for visitors on port 25565.
C:\Program Files\Java\jdk-21\bin\java.exe
Source: waiting ports list.

Refused by rule Java, blocks visitors,
java.exe, port 25565, made by Windows.
A block beats an allow, so add no allow rule.

Remove it in full:
wfwc remove rule "Java" java.exe port 25565 visitors
Nothing was changed here.
```

```text
$ wfwc remove rule "Java" java.exe port 25565 visitors
One rule matches every word:
Java, blocks visitors, java.exe, port 25565.
Made by Windows, so this asks first.
Windows will ask permission too.

Remove only this rule?
Press Enter, or n to leave it.
```

```text
Removed, and checked in the stored rules.
This PC's firewall only. Your router was not checked.
Undo within one minute: wfwc undo
```

### Situation 4, keep Acrobat off the internet

```text
$ wfwc block acrobat.exe
One match, source App Paths:
C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe
Not in the refusal log.

Block this exact file from the internet?
Not other files in its folder.
Press Enter, or n to leave it.
```

```text
Done. Block rule stored and read back.
Outgoing only. Close and reopen to use it offline.
Undo within one minute: wfwc undo
```

### Situation 5, undo in time, and too late

```text
$ wfwc undo
Last change, 40 seconds ago: block Acrobat.exe.
Take it back?
Press Enter, or n to leave it.
```

```text
Taken back, and checked in the stored rules.
The undo slot is now empty.
```

```text
$ wfwc undo
That minute is up. The slot is cleared.
Nothing was changed, and no past changes are kept.
Make a fresh change, for example:
wfwc allow acrobat.exe
```

### Situation 6, two rules named "File sharing"

```text
$ wfwc rules "File sharing"
Two stored rules share this name. Nothing acts on a name alone.

First: blocks visitors in, port 445,
no program file named, made by Windows.

Second: blocks this PC out, port 445,
C:\Program Files\ExampleShare\share.exe,
made by Windows.

Pick one in full, for example:
wfwc remove rule "File sharing" share.exe port 445 outgoing
```

```text
$ wfwc remove rule "File sharing" share.exe port 445 outgoing
Exactly one rule matches every word.
It is the second rule above, in full.
Made by Windows, so this asks first.

Remove only this rule?
Press Enter, or n to leave it.
```

```text
Removed. The first File sharing rule is still stored.
Undo within one minute: wfwc undo
```

Matches nothing,
or matches both,
ends the command
with both rules shown and nothing changed.

### Situation 7, Junie moved

```text
$ wfwc refused
junie to the internet, 3 times
...\junie\versions\4327.10\junie\junie.exe
Signed by JetBrains.

Allowed already, older file:
...\junie\versions\4231.2\junie\junie.exe
Only the version folder differs.
Follow-up was not turned on for that rule,
so the new file is not covered.
Source: that stored rule.
```

### Situation 8, no match, several matches, a mistyped command

```text
$ wfwc allow nosuchprog.exe
No file called nosuchprog.exe found.
Checked: refusal log, running programs,
App Paths, Start menu shortcuts.
Nothing was changed.
Start it once, then: wfwc find nosuchprog.exe
```

```text
$ wfwc block cargo.exe
Two files are called cargo.exe. Stopping here.
Nothing was blocked.
Run: wfwc find cargo.exe
Then copy one full path into the command.
```

```text
$ wfwc alow cargo.exe
No command called alow. Closest: allow
Nothing was changed.
Try: wfwc allow cargo.exe
```

```text
$ wfwc allow visitors on port 99999
99999 is not a port. Use 1 to 65535.
Nothing was changed.
```

### Situation 9, a whole folder

```text
$ wfwc block "C:\Program Files\Adobe"
Counting programs in the folder...
266 programs found.

Block all 266, and programs added later?
Press Enter, or n to leave it. Ctrl+C stops now.
```

```text
Done. One folder rule stored in the one list.
The service watches the folder for new programs.
Undo within one minute: wfwc undo
```

The new program is covered without a pop-up,
because the folder rule already decided it.
It shows in `wfwc refused` as refused,
with no question attached.

One program inside must be allowed after all:

```text
$ wfwc allow "C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe"
Inside blocked folder C:\Program Files\Adobe.
An allow alone loses to the block.

Make it the exception?
Its block is removed, the folder stops covering it,
and the folder rule keeps covering the rest.
Press Enter, or n to leave it.
```

```text
Done. Exception stored, Acrobat.exe allowed.
Folder block covers the other programs, still watched.
Undo within one minute: wfwc undo
```

### Where F2's screen facts come from

- Names,
  paths,
  directions in plain words,
  ports and counts:
  folded refusal records from the security log,
  folded by program,
  direction,
  port and protocol.
- `cargo` and "no product name in file":
  the file stores no product name,
  read from inside the file,
  falling back to the file name.
- `ShareX`,
  "Signed by Lenovo",
  "Signed by JetBrains":
  the product name stored in the file,
  and a signature check on the file giving validity and signer.
  No valid signature means no signer is shown or compared.
- `find` matches and their source lines:
  refusal records,
  a running-programs snapshot,
  App Paths registry targets,
  Start menu shortcut targets.
- `java.exe` waiting and its path:
  the waiting-ports list.
- Rule lines,
  "made by Windows",
  both "File sharing" rules:
  stored rules read through the backend,
  including the origin marker and every stored restriction.
- Verdicts ("now let through",
  "no longer blocked"):
  stored rules judged block first,
  then allow,
  then network default.
- The remove matcher in situation 6:
  each typed word compared against the stored fields
  of the rules with that name.
  Zero and two matches stop.
- Folder count and coverage:
  the one walk for this command,
  the stored folder rule,
  and its generated exact rules grouped by their folder marker.
  `wfwc rules` groups stored rules and never walks a folder,
  which is why the list stays at the measured reading time.
- New programs in a covered folder:
  the service watcher event,
  debounced,
  and the stored exact rule the service then added.
- The situation 9 exception:
  the covering folder rule read from storage,
  the generated block for the file,
  and the exclusion stored under the folder rule on confirmation.
- Follow-up was not turned on,
  situation 7:
  the marker stored inside that allow rule,
  holding the no answer given at allow time.
- Pop-up panes,
  queue count,
  pending state:
  the service's folded refusal queue.
  The helper holds no target paths of its own.
  Only the reread pane differs from F1 before anything applies.
- Service and recording state:
  queried from the service over its protected pipe.
- Undo screens:
  the one slot with one change,
  its time,
  and the rules
  and folder rules before and after it.
- Typo suggestion and corrected example:
  the program's own command list and the words already typed.
- Port refusals:
  the program's own range check before any change.
- "Your router was not checked":
  the program holds no router information,
  and says so.

### What F2 is bad at

F2 is slower at the exact moment a person is already frustrated:
find,
copy a long path,
quote it,
confirm.
Paths with spaces,
such as Acrobat's,
invite quoting errors.

Its follow-up question at allow time is one pressed key
with consequences at the next update.
Asking again after updates is the fault other firewalls are
still being complained about for years.

Describing a rule in full is brittle.
One word off matches nothing,
and the person compares their words with the listing by eye.

### How F2 would be built

F2 reuses the same rule concept,
backend and fake,
refusal reader,
waiting-port list,
verdict,
folder watches,
watcher,
sweep and protected pipe.

New,
Windows only:
the same readers as F1,
the per-session pop-up helper,
and the service refusal watcher.
In the rule marker,
folder rules record folder and exclusions,
exactly as in F1,
because the one list needs them.
Update following is stored per allow rule,
only when the person answered yes and a signer was checked.

The resolver is F2's centre:
zero matches and several matches both end the command,
each with its sources shown.
The one minute slot replaces the change list in both designs.

Migration keeps stored rules and folder watches.
Old allow rules have no follow-up marker,
so they read as follow-up no,
and situation 7's refusal screen says that plainly.

Prove first,
on Windows:
the helper's integrity and click protection,
one exact deletion among same-name rules,
and named-adapter restore or refusal.
Then measure how often `find` returns several matches,
because that sets how often F2 stops its user.

## Limits both designs share

- A rule limited to named network adapters
  is readable but not writable today.
  Removing it cannot be undone exactly,
  so both designs refuse and name the adapters from the rule.
- Deleting one exact rule among same-name rules
  must be proved before situation 6 ships in either design.
- The pop-up helper at higher integrity,
  launched by the LocalSystem service into a user session,
  has not been tried yet.
  The research notes say the same,
  in so many words.
- Service detection of new refusals,
  by subscription or by polling the log,
  needs a measured choice,
  because polling decides how quickly a pop-up can appear.
- Neither design checks a router or the other side.
  Screens say so where a person might believe otherwise.
- Folder walks stay slow first time.
  Both designs count once,
  with Ctrl+C meaning nothing stored,
  and then never walk a folder to list rules.

## The pick

Pick F1,
still.

The pop-up removes F2's worst cost,
being summoned by a refusal with no fast answer.
What remains is where the terminal answer lives.
F1 answers where the refusal already is,
in the pop-up and in the inbox,
with the full line repeated.
F2 asks a frustrated person to copy a long path
and keeps one pressed key's worth of Junie trouble in reserve.

Take from F2 into F1,
whichever is chosen:
the `find` command as a read-only resolver,
the full-description remove syntax,
and "nothing was changed" on every read-only screen.

## What could not be decided here

- Whether the elevated helper can be launched into the
  active session reliably,
  and what happens when the
  console user is not an administrator.
- Whether deleting one exact rule is safe among same-name rules,
  and whether named-adapter limits can be written back.
- How fast new refusals can be noticed without polling load,
  and whether the log subscription survives a service restart.
- Whether a 12.5 second first folder walk,
  with progress and Ctrl+C,
  is acceptable,
  or whether the count should come from a cache built at setup.
- Whether `svchost.exe` in a pop-up should offer Allow and Block
  at all,
  given that both cover every service in that file.
- Whether people trust a silent folder exception
  enough to find it again later in the one list.

Each is a probe or a small prototype on a real PC.
None needs another design round.
