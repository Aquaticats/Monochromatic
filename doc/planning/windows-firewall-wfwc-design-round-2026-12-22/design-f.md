# wfwc second round designs F1 and F2

Two designs, written from [the second round brief](brief-second-round.md),
[how other firewalls do it](how-other-firewalls-do-it.md),
[the shortlist](shortlist.md) and [the first brief](brief.md).
No earlier design in this folder was read.
`package/windows-firewall` was read only to check what exists today.

## The honesty rule both designs obey

Every line on a screen is a fact the program can really know,
or words that tell the person what to do next.
Nothing is shown that no source on the PC can supply.
Each screen is followed by lines naming the source of its facts.

Screens use the brief's real values where the brief gives them.
Where the brief gives no value,
a concrete example shows the shape and the source lines name the field.
The shipped program fills such a line from that field at run time.

Facts are never merged from two sources into one claim.
A refusal log line says what was refused.
A rule line says what a stored rule says.
A check of the stored rules says what the stored rules decide,
not that a connection now works.

## Shared ground both designs stand on

Both designs use the same sources,
the same one minute undo slot and the same new code.
They differ in where a person answers and in what they type.

- A program in a rule is always one exact file path.
  The firewall rule itself can hold nothing else.
- A readable name comes from the file itself.
  The product name stored in the file is used when the file has one.
  Otherwise the file name is used, tidied only by removing `.exe`.
  `cargo.exe` therefore shows as `cargo`,
  because its file stores no product name, no company and no signature.
- A name a person types is a file name.
  It is matched against this PC's own records, in this order:
  programs in the refusal log,
  programs running now,
  the App Paths list,
  then Start menu shortcuts.
  Each match found is shown with its full path before anything changes.
- Several matches give a numbered choice inside the command.
  One match means one file.
  A folder is used only when the person gives that folder.
- `svchost.exe` is shown by its path only.
  The refusal record holds no service name,
  so neither design names the service behind a refused `svchost.exe`.
- A block rule beats an allow rule.
  After every change the stored rules are read back and checked again.
  Success is claimed only from that read back,
  and a competing block is named when one decides.
- Changing a rule Windows itself made asks first, in plain words.
  Any rule can be edited or deleted.
- There is no `lockdown`, no `enable` and no `disable`.
  A blocking rule in the way is removed, with undo,
  never switched off by a command.
- There is no list of past changes.
  One slot holds the last change for one minute.
  After that minute the slot is cleared and `wfwc undo` says so.
- Every change needs Windows' permission window.
  A change command asks for it, then proves its result from a new read.
  If permission is not given, the command says nothing was changed,
  because its elevated half reports back only after it ran.

### What the current package already has

- One rule concept with program path, direction, action,
  networks, ports and every finer restriction kept.
  Source: `package/windows-firewall/core-rust/src/model.rs`.
- Reading and writing rules through one backend interface,
  with a fake backend for tests.
  Source: `package/windows-firewall/core-rust/src/backend.rs`.
- Refusals read from the security log,
  folded by program, direction, port and protocol,
  keeping the newest address and a count of identical attempts.
  Source: `package/windows-firewall/core-rust/src/blocked.rs`.
- Programs waiting on ports, with the services inside `svchost.exe`
  listed for listening programs only.
  Source: `package/windows-firewall/core-rust/src/listeners.rs`.
- A verdict function that applies block first,
  then allow, then the default for that network kind.
  Source: `package/windows-firewall/core-rust/src/reach.rs`.
- A background service with file watching and a periodic sweep,
  which can add rules on its own.
  Source: `package/windows-firewall/windows-service/src/watcher.rs`.
- A place inside each wfwc made rule to store its own marker and time.
  Source: `package/windows-firewall/core-rust/src/identity.rs`.

### What the current package does not have yet

- No reader for the product name stored in a file.
- No check of a file's signature or signer.
- No reader for the App Paths list.
- No reader for Start menu shortcuts.
- No list of all running programs,
  only of programs waiting on ports.
- Its change record is a list of past changes.
  Both designs replace that list with the one minute slot.
- Removing a rule by name removes every rule with that name.
  Neither design uses that path to change one rule of two with one name.
  Both rely on deleting one exact rule object,
  and that behaviour must be proved on Windows before either design ships.

## Design F1, answer refusals where they appear

### The central idea

Bare `wfwc` is the home screen.
It shows what Windows refused lately,
one plain sentence per program, with the full path under it.
The person answers there, by number, in the same command.
Rules are the second screen, reached with `wfwc rules`.

F1 puts the decision at the moment the refusal is looked at.
The person never retypes a path they were just shown.
The risk is numbers from a list,
so numbers belong to the list last shown,
are never reused for something else in that list,
and the chosen line is repeated in full before any change.

### What F1 refuses to do

F1 refuses to ask the person to type a file path for anything
that is already in the refusal list or in a rule list.
F1 refuses to number rules permanently.
F1 refuses to follow an update silently
when the signer cannot be checked.
F1 refuses to claim a program can now connect.
It claims only what the stored rules now say.

### Commands

- `wfwc`, with nothing after it, shows refusals and waits for an answer.
- `wfwc refused` shows the same list and ends without waiting.
- `wfwc allow <name, path or port>`, to let traffic through.
- `wfwc block <name or path>`, to keep a program off the internet.
- `wfwc port <number>`, to ask why a port is or is not reachable.
- `wfwc rules [name]`, to see stored rules.
- `wfwc remove <number from the rules list>`, to delete one shown rule.
- `wfwc edit <number from the rules list>`, to change one shown rule.
- `wfwc folder allow <folder>` and `wfwc folder block <folder>`,
  for a folder the person gives.
- `wfwc undo`, within one minute of the last change.
- One time setup, service status, backups, `--json` and completions
  stay as they are today and are not part of the daily surface.

### Situation 1, just `wfwc`

```text
$ wfwc
Windows refused these lately.

1. cargo tried to reach the internet 655 times.
   C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
2. LenovoVantageService tried to reach the internet 48 times.
   C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe
3. ShareX tried to reach the internet 12 times.
   C:\Program Files\ShareX\ShareX.exe
4. svchost.exe tried to reach the internet 91 times.
   C:\Windows\System32\svchost.exe

wfwc cannot tell which Windows service svchost.exe was acting for.
The refusal record gives only the file path.

Type a number to choose one, then press Enter.
```

Where each line comes from:

- Each name and path comes from one folded refusal record.
- `cargo` is the file name because the file stores no product name.
- `ShareX` is the product name stored in its file.
- `LenovoVantageService` is the file name.
  Its signer is not shown in this list.
- Each count is the count of identical refusal records folded together.
- The `svchost.exe` line comes from the refusal record,
  which holds no service name.
- The honest limits of the refusal record are stated on screen,
  not left for the person to guess.

The person answers a refusal in place.

```text
(a person types: 1a)
cargo
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
tried to reach the internet and was refused.

Allow cargo.exe to reach the internet?
Windows will ask your permission, then wfwc checks the stored rules.

Press Enter to allow it, or type n and press Enter to leave it.
```

Where each line comes from:

- The name and path repeat the refusal record the person chose.
- "tried to reach the internet" is the direction in the refusal record,
  said in plain words.
- The permission line states what the program is about to do.
- No result is claimed yet.

```text
Windows asked for permission and a new rule was stored.
wfwc then read the stored rules again.
No stored rule blocks this file now.
That means the firewall rules let this traffic through.
It does not prove the other side answered.

If cargo.exe is still open, close it and start it again,
then try what you were doing.

Take this back within one minute with: wfwc undo
```

Where each line comes from:

- The new rule and its absence of a competing block
  come from reading the stored rules back after the change.
- The closing advice is an instruction, not a claim about the program.
- The one minute limit is the timestamp held in the undo slot.

### Situation 2, cargo cannot reach the internet

```text
$ wfwc allow cargo.exe
cargo.exe was refused lately, here:
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
refused 655 times.
Source for the path: the refusal log record for this file.
No other file called cargo.exe was found in the records below.
Source: running programs, the App Paths list, Start menu shortcuts.

Allow this exact file to reach the internet?
Press Enter to allow it, or type n and press Enter to leave it.
```

Where each line comes from:

- The path is the one refusal record whose file name is `cargo.exe`.
- The check of the other records found no second match.
- Each record checked is named on screen.
- No product name is shown, because the file stores none.

```text
Done. Windows stored a new allow rule for this exact file.
wfwc read the stored rules again and found no block rule for it.
Close cargo.exe and start it again, then try the same thing.
Take this back within one minute with: wfwc undo
```

Where each line comes from:

- Both result lines come from the read back of the stored rules.
- The verdict applies block rules first.
  A block for this file would have been named instead.

### Situation 3, a friend cannot reach the server on port 25565

```text
$ wfwc port 25565
java.exe is waiting for visitors on port 25565.
C:\Program Files\Java\jdk-21\bin\java.exe

Visitors cannot reach it because of this stored rule:
Java
blocks visitors, for java.exe, port 25565, on these networks:
home or work, public places, workplaces.
This rule was made by Windows, not by wfwc.

A block rule beats an allow rule,
so adding an allow rule would not help.

Remove the rule named Java?
Press Enter to remove it, or type n and press Enter to leave it.
```

Where each line comes from:

- The waiting program and port come from the list of ports
  programs on this PC are waiting on.
- The rule lines repeat one stored rule in plain words.
- "made by Windows" comes from the rule's origin marker.
- The block first order is the order the stored rules are judged in.
- The networks are the networks the rule itself names.

```text
Windows asked for permission, as this is a rule Windows made.
The rule named Java is removed.
wfwc read the stored rules again.
No stored rule blocks java.exe on port 25565 now.
That checks this PC's firewall only.
wfwc has not checked your router.
If your friend still cannot connect, the router may be the reason.

Take this back within one minute with: wfwc undo
```

Where each line comes from:

- The extra permission ask comes from the rule's Windows origin.
- The verdict after removal comes from reading the stored rules again.
- The router sentence states a limit of the program,
  because the program holds no router information.
- Removal is used because this design has no switch off command.

### Situation 4, keep Acrobat off the internet

```text
$ wfwc block acrobat.exe
Acrobat.exe has not been refused lately.
This exact file was found in Windows' own App Paths list:
C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe
Source: the App Paths entry for Acrobat.

Block this exact file from reaching the internet?
Other files, even in the same folder, are not blocked by this.
Press Enter to block it, or type n and press Enter to leave it.
```

Where each line comes from:

- "has not been refused" is the absence of this path
  in the refusal records.
- The path is the target of the App Paths entry.
- The folder sentence states the limit of one exact file rule.
- No folder, product or family of programs is claimed.

```text
Done. Windows stored a new block rule for this exact file.
wfwc read the stored rules again and the block rule is there.
A block rule beats any allow rule for this file.
Acrobat.exe may still show screens and work offline,
but its outgoing traffic is refused by this rule.
Close it and start it again to use it that way.
Take this back within one minute with: wfwc undo
```

Where each line comes from:

- The stored block comes from the read back.
- The block first order is how the stored rules are judged.
- The last advice lines are instructions,
  not claims about open connections.

### Situation 5, undo within a minute, and undo too late

```text
$ wfwc undo
The last change was made less than one minute ago:
block Acrobat.exe from reaching the internet,
at 21:04:12.
Take it back now?
Press Enter to take it back, or type n and press Enter to leave it.
```

Where each line comes from:

- The change, its time and its age come from the one undo slot.
- The slot holds the rules removed and added by that one change.

```text
Windows asked for permission.
The block on Acrobat.exe is taken back.
wfwc read the stored rules again to check.
Take back is done. There is nothing left to take back.
```

Where each line comes from:

- The result comes from writing the removed rules back
  and removing the added ones, then reading the store again.
- The slot is cleared by the undo itself, and the screen says so.

An hour later, with the slot cleared:

```text
$ wfwc undo
That minute is up.
wfwc keeps how to take back a change for one minute only,
and that minute has passed, so the slot is empty.
Nothing was changed.
To change it back, run the opposite command yourself,
such as: wfwc allow acrobat.exe
```

Where each line comes from:

- The empty slot and its expired time are read from the slot file.
- No past change is listed, because none is kept.
- The example command uses the exact path rule,
  not a folder and not a name pair.

### Situation 6, change one of two rules named "File sharing"

```text
$ wfwc rules "File sharing"
Two stored rules are named File sharing.
A name alone never chooses between them.

1. File sharing
   visitors coming in, port 445
   no program file is named in this rule
   made by Windows
2. File sharing
   this PC reaching out, port 445
   C:\Program Files\ExampleShare\share.exe
   made by Windows

Type the number of the one you mean, then press Enter,
or type q to leave both alone.
```

Where each line comes from:

- The shared name, direction in plain words, ports,
  program path or its absence, and origin all repeat
  the two stored rules.
- The numbers belong to this list only.

```text
(a person types: 2 )
You chose rule 2:
File sharing
this PC reaching out, port 445
C:\Program Files\ExampleShare\share.exe
made by Windows

This is a rule Windows made, so removing it asks first.
Windows will also ask your permission after this.
Press Enter to remove only this rule, or type n to leave it.
```

Where each line comes from:

- Every distinguishing line repeats the chosen stored rule.
- The Windows origin marker is why the extra ask appears.
- Deleting uses the one exact rule,
  never the shared name alone.

```text
Only rule 2 was removed. Rule 1 is still stored,
as wfwc read the stored rules again and found it unchanged.
Take this back within one minute with: wfwc undo
```

Where each line comes from:

- The read back shows rule 1 still present.
- Undo restores the removed rule as it was,
  because every field of it was kept in the slot.

### Situation 7, Junie updates into a new version folder

```text
$ wfwc
Windows refused these lately.

1. junie tried to reach the internet 3 times.
   C:\Users\user\AppData\Local\JetBrains\junie\versions\4327.10\junie\junie.exe

This file is new.
The stored allow rule covers the same file name in this path:
C:\Users\user\AppData\Local\JetBrains\junie\versions\4231.2\junie\junie.exe
Only the version folder changed, and the signer is the same.
Signed by JetBrains s.r.o., checked just now.
The background service added a rule for the new file at 09:12:40.
Until it did, the new file was refused.

Type a number to choose one, then press Enter.
```

Where each line comes from:

- The refusal and its path come from the refusal log.
- The old path comes from the stored allow rule.
- "only the version folder changed" compares the two full paths.
- The signer and its validity come from checking the new file's
  signature in the shipped program.
- The time and the service's action come from the rule the service stored,
  read back from the rule store.
- The refused until sentence joins those two stored facts in time order.

If the signer cannot be checked, or differs, the screen instead shows
the new file as an ordinary refusal to answer,
and says the signer check did not pass.
No follow up rule is added in that case.
Source: the signature check result for the new file.

### Situation 8, no match, several matches and a mistyped command

```text
$ wfwc allow nosuchprog.exe
wfwc found no file called nosuchprog.exe.
Checked, in this order:
the refusal log, programs running now,
Windows' App Paths list, Start menu shortcuts.
Nothing was changed.

Start the program once and let Windows refuse it,
then run wfwc again.
Or give the full path of the file, such as:
wfwc allow "C:\path\to\nosuchprog.exe"
```

Where each line comes from:

- Each record named was searched and returned no match.
- The advice is an instruction for creating a record,
  not a claim that one exists.

```text
$ wfwc block cargo.exe
Two files are called cargo.exe.
wfwc will block only one exact file, never both by this name.

1. cargo.exe, refused 655 times lately
   C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
   Source: the refusal log.
2. cargo.exe, running now
   C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe
   Source: a program running now.

Type a number to choose one exact file, then press Enter.
```

Where each line comes from:

- Each path comes from the record named under it.
- The count belongs to the refusal record only.
- The running claim belongs to the program list only.

```text
$ wfwc alow cargo.exe
wfwc has no command called alow.
Did you mean: allow?

Nothing was changed.
```

Where each line comes from:

- The suggestion comes from the program's own command list.
- No usage tree is printed.

A wrong value is refused before Windows is asked.

```text
$ wfwc port 99999
99999 is not a port number wfwc accepts.
A port number is a whole number from 1 to 65535.
Nothing was changed.
Try again: wfwc port 25565
```

Where each line comes from:

- The limit is the program's own check on the typed value,
  applied before any stored rule is touched.
- The example uses the port from situation 3.

### What F1 is bad at

F1 trusts a number typed against a list.
A person who answers while another window changed the list
can pick the wrong line.
The repeat of the full chosen line before the change is the guard,
and it costs a reading.

Numbers cannot be written down and used tomorrow.
A saved terminal scroll is not a safe way to refer to a rule.
Anyone scripting wfwc must use names and paths, not list numbers.

The home screen mixes programs that need an answer
with a program, `svchost.exe`, that cannot be understood from its path.
It is shown, because it was refused,
and then it can only be left alone or given a path wide rule
which the screen cannot explain well.

Following updates without asking again is quiet.
A person may not notice that a new version was let through,
even though signer and version folder checks passed.

### How F1 would be built

F1 reuses the one rule concept, the backend interface,
the refusal reader, the listeners list and the verdict function.
Bare `wfwc` becomes the refusal reader plus a short prompt loop.
Rule numbers exist only inside one command run
and are never stored.

The service follow up extends the marker stored inside each
wfwc made rule with a template path holding one version folder
and the signer subject from the checked signature.
The existing watcher and sweep look for files matching a template.
A match is checked for a valid signature by the same signer,
then one exact rule is added for the new path.
An unsigned file, or a signer change, adds nothing.

New Windows only code is needed for the product name reader,
the signature and signer check, the App Paths reader,
the Start menu shortcut reader and the running program list.
Each has a plain fallback to the file name or to no match.

Existing folder watches stay.
The service already turns a watched folder into one exact rule
per file found, and F1 keeps that behaviour behind
`wfwc folder allow` and `wfwc folder block`.

The one minute slot replaces the change list file.
It holds one change, its time, and the rules before and after.
Every new change overwrites it.
Reading it after its minute clears it.

Migration keeps every stored rule as it is.
Folder watches keep working.
Only the old list of past changes stops being read.

Hardest first: prove that deleting one exact rule object
cannot delete a same named neighbour,
and prove that the named adapter limit on a rule
can either be written back or must refuse removal.
Measure both on a real PC before the screens above are promised.

## Design F2, every change is a full sentence you can reread

### The central idea

F2 has no answering inside a list.
Bare `wfwc` reports and points,
and every change is a complete command
that names its target in words or by full path.
The command can be read again, copied and checked
before Enter asks Windows for permission.
Lists show facts and never act as targets.

Where F1 asks "which number?",
F2 asks "say it in full, then confirm it".
The price is typing.
The gain is that no number, scroll position or open window
can quietly change what a command means.

### What F2 refuses to do

F2 refuses to act on a list number.
F2 refuses to follow an update
unless the person said yes at the moment of the original allow.
F2 refuses to guess between two files with one name.
It shows both, ends, and asks for a full path.
F2 refuses to claim a connection works.
Its verdicts speak only of the stored rules.

### Commands

- `wfwc`, with nothing after it, reports status and refusal counts in words.
- `wfwc refused`, lists refused programs, one sentence per program.
- `wfwc find <file name>`, shows every exact file matching that name,
  with the record each path came from.
- `wfwc allow <file name or full path>`, to let a program out.
- `wfwc block <file name or full path>`, to keep a program off the internet.
- `wfwc allow visitors on port <number>`, to open a port for incoming traffic.
- `wfwc port <number>`, to ask why a port is or is not reachable.
- `wfwc rules [name]`, to see stored rules, with nothing acting on them.
- `wfwc remove rule "<name>" <distinguishing words or full path>`,
  to delete one rule, described in full.
- `wfwc edit rule "<name>" <distinguishing words or full path>`,
  to change one rule, described in full.
- `wfwc watch folder allow <folder>` and
  `wfwc watch folder block <folder>`, for a folder the person gives.
- `wfwc undo`, within one minute of the last change.
- One time setup, service status, backups, `--json` and completions
  stay as they are today and are not part of the daily surface.

### Situation 1, just `wfwc`

```text
$ wfwc
Windows' firewall is on for home or work networks.
Windows refused traffic lately for 4 programs.
The background service that follows updates is running.
Refusals are being recorded.

See them with: wfwc refused
Let one through with its full path, after: wfwc find cargo.exe
```

Where each line comes from:

- The firewall state and network kinds come from the stored policy.
- The count of programs is the number of folded refusal records.
  No program is named here, because this screen only reports.
- The service line comes from asking the service for its state.
- The recording line comes from whether refusal recording is on.
- The two suggested commands name the next step,
  rather than telling the person to discover it.

```text
$ wfwc refused
Windows refused these lately. Nothing was changed by listing them.

cargo tried to reach the internet 655 times.
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe

LenovoVantageService tried to reach the internet 48 times.
C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe
Signed by Lenovo.

ShareX tried to reach the internet 12 times.
C:\Program Files\ShareX\ShareX.exe
Product name stored in the file: ShareX.

svchost.exe tried to reach the internet 91 times.
C:\Windows\System32\svchost.exe
wfwc cannot tell which Windows service this was acting for.
The refusal record gives only this file path.

To allow one, copy its full path after: wfwc allow
To block one, copy its full path after: wfwc block
```

Where each line comes from:

- Each name, path, direction and count comes from
  one folded refusal record.
- `cargo` is the file name, because its file stores no product name.
- The signer line comes from checking that file's signature.
- The product name line comes from inside that file.
- The `svchost.exe` limit is stated because
  the refusal record holds no service name.

### Situation 2, cargo cannot reach the internet

```text
$ wfwc find cargo.exe
Two files are called cargo.exe.
wfwc will not choose between them for you.

1. Refused 655 times lately.
   C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
   Source: the refusal log.
2. Running now, waiting on no port.
   C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe
   Source: a program running now.

Copy the full path of the one you mean into your allow command,
for example:
wfwc allow "<the full path from line 1>"
Nothing was changed.
```

Where each line comes from:

- Each path and its source line come from the record that supplied it.
- The refusal count belongs to the refusal record only.
- The waiting claim belongs to the running program list only.
- This screen ends without a prompt, by design.

```text
$ wfwc allow "C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\
cargo.exe"
cargo
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
This file stores no product name and no company name,
so only its file name is shown.

Allow this exact file to reach the internet?
Follow later versions of this file automatically
if only the version folder changes and the signer stays the same?
That question does not apply here, because this file is not signed.
Press Enter to allow this exact file, or type n to leave it.
```

Where each line comes from:

- The absence of product and company names comes from reading inside the file.
- The follow up question is skipped because the signature check
  found no signer to compare later versions against.
- The path repeated in the command is the path the rule will hold.
- An unsigned file at a path with no version folder,
  such as this one, stays covered when it is replaced in place,
  because the rule names the path, not the file contents.

```text
Windows asked for permission and a new allow rule was stored.
wfwc read the stored rules again.
No stored block rule for this file decides against it.
So the stored rules let this traffic through.
That does not prove the other side will answer.
Close cargo.exe, start it again, then try the same thing.
Take this back within one minute with: wfwc undo
```

Where each line comes from:

- Both result lines come from the read back and the block first verdict.
- The closing lines are instructions, not connection claims.

### Situation 3, a friend cannot reach the server on port 25565

```text
$ wfwc port 25565
java.exe is waiting for visitors on port 25565.
C:\Program Files\Java\jdk-21\bin\java.exe
Source: the list of ports programs on this PC are waiting on.

Visitors are refused by a stored rule:
name Java, blocks visitors,
for java.exe on port 25565,
on home or work, public places and workplaces.
Source: that stored rule.
Made by Windows, not by wfwc.

Adding an allow rule would not fix this,
because a block rule beats an allow rule.
Source: how the stored rules are judged, block first.

To fix it, remove that one rule by describing it in full:
wfwc remove rule "Java" java.exe port 25565 visitors
Nothing was changed by this screen.
```

Where each line comes from:

- The waiting program comes from the waiting ports list.
- Every rule fact repeats the one stored rule that decides.
- The Windows origin comes from the rule's origin marker.
- The suggested remove command repeats those same facts.
- This screen changes nothing and says so.

```text
$ wfwc remove rule "Java" java.exe port 25565 visitors
One stored rule matches every word you gave:
Java, blocks visitors,
for java.exe on port 25565,
on home or work, public places and workplaces.
Made by Windows, not by wfwc.

This is a rule Windows made, so removing it asks first.
Windows will ask your permission as well.
Press Enter to remove only this rule, or type n to leave it.
```

Where each line comes from:

- The match is found by comparing each given word
  against the stored rules.
- Every line repeats the matched stored rule.
- No match, or two matches, would end the command
  with nothing changed and both cases shown.

```text
Windows asked for permission.
That one rule is removed.
wfwc read the stored rules again.
No stored rule blocks java.exe on port 25565 now.
This checks this PC's firewall rules only.
wfwc has not checked your router,
so ask your friend to try again now.
Take this back within one minute with: wfwc undo
```

Where each line comes from:

- The verdict comes from the read back.
- The router sentence states the limit of what the program knows.
- "ask your friend to try again" is an instruction, not a result.

### Situation 4, keep Acrobat off the internet

```text
$ wfwc block acrobat.exe
One file matches that name.
C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe
Source: Windows' App Paths list.
This file does not appear in the refusal log,
so nothing shows whether it has tried to connect lately.

Block this exact file from reaching the internet?
It does not block other files in the same folder.
Press Enter to block it, or type n to leave it.
```

Where each line comes from:

- The single match and its path come from the App Paths entry.
- The refusal sentence is the absence of this path
  in the refusal records.
- The folder sentence states the limit of an exact file rule.

```text
Windows asked for permission.
Done. A block rule for this exact file is stored,
as wfwc read the stored rules again and found it.
A block rule beats any allow rule for this file.
This blocks outgoing traffic to the internet.
It does not block visitors coming in,
because no such rule was asked for.
Close Acrobat.exe and start it again to use it offline.
Take this back within one minute with: wfwc undo
```

Where each line comes from:

- The stored block comes from the read back.
- The outgoing only limit repeats the rule that was asked for.
- Nothing is claimed about connections already open.

### Situation 5, undo within a minute, and undo too late

```text
$ wfwc undo
The last change, made 40 seconds ago, was:
block Acrobat.exe from reaching the internet.
Take it back now?
Press Enter to take it back, or type n to leave it.
```

Where each line comes from:

- The change and its age come from the one undo slot.
- The slot holds the rules removed and added by that change,
  and nothing after that one change.

```text
Windows asked for permission.
The block on Acrobat.exe is taken back.
wfwc read the stored rules again and confirmed it.
The undo slot is now empty, so there is nothing more to take back.
```

Where each line comes from:

- The result comes from restoring the removed rules,
  deleting the added ones, and reading the store again.
- The empty slot is read back after the undo cleared it.

Too late looks like this.

```text
$ wfwc undo
wfwc can take back only the last change,
and only within one minute of it.
That minute is up, and the slot has been cleared.
Nothing was changed, and no list of past changes is kept.
Make the change yourself with its own command,
for example: wfwc allow acrobat.exe
```

Where each line comes from:

- The expired, cleared slot is read from the slot file.
- The one minute limit is the slot's own rule.
- The example command is a fresh command,
  not a replay of a stored past change.

### Situation 6, change one of two rules named "File sharing"

```text
$ wfwc rules "File sharing"
Two stored rules are named File sharing.
wfwc cannot act on the name alone.

First:
File sharing, blocks visitors coming in,
no program file named, port 445,
on home or work networks.
Made by Windows.

Second:
File sharing, blocks this PC reaching out,
C:\Program Files\ExampleShare\share.exe, port 445,
on home or work networks.
Made by Windows.

Describe the one you mean in full, for example:
wfwc remove rule "File sharing" share.exe port 445 outgoing
Nothing was changed by this screen.
```

Where each line comes from:

- The name, actions in plain words, program path or its absence,
  ports, networks and origin all repeat the two stored rules.
- The example command repeats only facts shown for the second rule.

```text
$ wfwc remove rule "File sharing" share.exe port 445 outgoing
Exactly one stored rule matches every word you gave:
File sharing, blocks this PC reaching out,
C:\Program Files\ExampleShare\share.exe, port 445,
on home or work networks.
Made by Windows, not by wfwc.

Removing it asks first, because Windows made it.
Windows will ask your permission as well.
Press Enter to remove only this rule, or type n to leave it.
```

Where each line comes from:

- The match compares each word against the stored fields.
- Every displayed fact repeats the matched rule.
- Had the words matched both rules, the command would stop,
  show both, and change nothing.

```text
Windows asked for permission.
Only that rule was removed.
wfwc read the stored rules again.
The first File sharing rule is still stored, unchanged.
Take this back within one minute with: wfwc undo
```

Where each line comes from:

- Survival of the first rule is checked in the read back.
- Undo restores the removed rule from every field kept in the slot.

### Situation 7, Junie updates into a new version folder

The person who allowed Junie was asked the follow up question
and pressed Enter for no at that time.
That answer is stored inside Junie's allow rule.
The new version is therefore refused until the person allows it.

```text
$ wfwc refused
Windows refused these lately. Nothing was changed by listing them.

junie tried to reach the internet 3 times.
C:\Users\user\AppData\Local\JetBrains\junie\versions\4327.10\junie\junie.exe
signed by JetBrains.

An allow rule exists for an older file with the same name:
C:\Users\user\AppData\Local\JetBrains\junie\versions\4231.2\junie\junie.exe
Only the version folder differs between the two paths.
Follow up was not turned on for that allow rule,
so the new file is not covered by it.
Source: that stored rule, and the two paths compared.

To allow the new file, copy its full path after: wfwc allow
```

Where each line comes from:

- The refusal, count and path come from the refusal log.
- The signer comes from checking the new file's signature.
- The older path comes from the stored allow rule.
- "only the version folder differs" compares the two full paths.
- The not turned on line comes from the stored rule's marker,
  which records the no answer given at allow time.
- No rule was added by the service, and the screen does not claim one was.

Had the person answered yes at allow time,
this screen would instead say the service added a rule
for the new path, with its time,
read back from the stored rules.
Until that rule existed, the new file would show here as refused.

### Situation 8, no match, several matches and a mistyped command

```text
$ wfwc allow nosuchprog.exe
No file called nosuchprog.exe was found.
wfwc checked, in this order:
the refusal log,
programs running now,
Windows' App Paths list,
Start menu shortcuts.
Nothing was changed.

Start the program once so Windows records a refusal for it,
then run: wfwc find nosuchprog.exe
Or use its full file path in your command.
```

Where each line comes from:

- Each record named was searched and returned nothing.
- The advice describes how to create a record,
  it does not invent one.

Several files with one name end the command, by design.

```text
$ wfwc block cargo.exe
Two files are called cargo.exe, so this command stops here.
Nothing was blocked.

Refused 655 times lately.
C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
Source: the refusal log.

Running now.
C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe
Source: a program running now.

Run wfwc find cargo.exe again any time to see this list,
then copy one full path into a block or allow command.
```

Where each line comes from:

- Each path carries the record that supplied it.
- The count belongs to the refusal record only.
- The refusal to guess is stated as the reason for stopping.

```text
$ wfwc alow cargo.exe
wfwc has no command called alow.
The closest command is: allow

Nothing was changed.
Try: wfwc allow cargo.exe
```

Where each line comes from:

- The suggestion comes from the program's own command list.
- The corrected example repeats the words the person already typed.
- No internal usage tree is printed.

A wrong value stops the command before anything changes.

```text
$ wfwc allow visitors on port 99999
99999 cannot be a port on this PC.
wfwc accepts whole numbers from 1 to 65535.
Nothing was changed.
Try: wfwc allow visitors on port 25565
```

Where each line comes from:

- The range is the program's own check on the typed number,
  done before any rule is read for a change.
- The example corrects only the number.

### What F2 is bad at

F2 makes the common case slower.
Allowing a refused program takes a find,
a copy of a long path,
a second command and a confirmation.
On a PC where the path has spaces, such as Acrobat's,
quoting mistakes are likely and are the person's to fix.

Watching nothing happen after `wfwc` is weaker help
than F1's list.
A person who does not know the word `find`
must read the two suggested commands carefully.

The follow up question at allow time is easy to answer wrongly
while thinking about something else.
Years of other firewalls asking again after each update
show what that answer costs when it is no:
a refused new version, and a person summoned to fix it.

Describing a rule in full to remove it is safe
and also brittle.
One wrong word, such as `incoming` for `visitors`,
matches nothing, and the person must compare
their words against the listing by eye.

### How F2 would be built

F2 reuses the same rule concept, backend interface,
refusal reader, listeners list and verdict function.
Its centre is a resolver that turns a file name
into exact paths from the four records,
and a matcher that turns the words of a remove command
into one stored rule or refuses to choose.

The resolution step ends the command on zero matches
and on several matches.
Only one match, or a full path typed by the person, proceeds.
Every screen in F2 states which record supplied each path.

The follow up choice is stored in the marker
inside each allow rule the person approved.
The marker gains a template path with one version folder
and a signer subject, only when the answer was yes
and a valid signature supplied a signer.
The service checks new files against those markers
through its existing watcher and sweep.

New Windows only code is the same list as in F1:
product name reader, signature and signer check,
App Paths reader, shortcut reader, running program list.
Existing folder watches stay behind
`wfwc watch folder allow` and `wfwc watch folder block`,
because a folder the person gives is the only folder used.

The one minute slot replaces the change list file,
exactly as in F1.
Each change overwrites the slot and stamps its time.
Undo reads it, restores or removes, clears it and reports
only from the read back.

Migration keeps every stored rule.
Folder watches keep working.
Old allow rules carry no follow up marker,
so they behave as follow up no,
and the first `wfwc refused` after an update says so,
rather than guessing on the owner's behalf.

Hardest first: the same two proofs as in F1,
deleting one exact rule among same named rules,
and the named network adapter limit on restore.
After those, measure how often the find step
returns several matches for common file names,
because that count sets how often F2 stops the person.

## When the service is not running

Both designs say so on the home screen and change nothing silently.

```text
$ wfwc
The background service is not running.
wfwc cannot follow updates for signed programs,
and refusals may not be recorded while it is stopped.
Source: asking the service for its state.
Stored rules can still be listed.
No update will be followed until the service runs again.
```

Where each line comes from:

- The service state comes from querying the service.
- The limits named are the service's two jobs,
  following updates and the recording refusals depend on.
- Listing rules is offered because it needs no service,
  only a read of the stored rules.

## Limits both designs share

- A rule limited to named network adapters
  can be read but today is not written back.
  A design that cannot restore it in one minute
  must refuse to remove or replace it and say why,
  naming the adapters from the rule.
  The current build points at a command this round removes,
  so that pointer must go.
  Whether the firewall interface can write the limit back
  is the first thing to prove on Windows.
- Deleting one rule object among same named rules
  must be proved, because the by name path deletes them all.
  Until that proof exists, situation 6 is a promise neither design can keep.
- The product name and signer readers are new.
  Their failure mode is the file name and no signer,
  which the screens already handle.
- The running program list is new.
  Its failure mode is fewer matches,
  never an invented match.
- Neither design checks a router, a server on the other side,
  or whether a program behaves after its rule changes.
  Screens say so where a person might otherwise believe it.
- Undo is one minute because nothing older is kept.
  A person who needs the change back after that minute
  makes a fresh command, guided by the rules listing.

## The pick

Pick F1.

The embarrassment test is a person who has never used a terminal
standing in front of a refusal.
F1 meets that person where the problem already is,
in one sentence per program, and lets them answer there.
F2 is safer to reread and easier to script,
and its find step is the better resolver,
but it asks that same person to copy a whole long file path,
keep the command words in order, and return later
when an update was not followed because of one pressed key.

F1's danger, a number aimed at the wrong line,
is guarded by repeating the full chosen line before the change.
F2's dangers, quoting errors and forgotten follow up answers,
have no equally small guard inside the command.

Take from F2 into F1, whichever is chosen:
the find step as a read only command,
the rule description words as the remove syntax,
and the habit of ending a read only screen
by saying nothing was changed.

## What could not be decided here

- Whether deleting one exact rule object is safe among
  same named rules on a real PC.
  This decides situation 6 in both designs.
- Whether a rule limited to named network adapters
  can be stored back exactly after removal.
  If it cannot, both designs refuse and lose a promised removal.
- How reliably the signer of a file can be read
  on the owner's PC for the programs in situation 1 and 7,
  including expired and multiple signatures.
- Whether reading refusals needs the background service running,
  or only the audit that records them.
  The screens above follow the brief,
  and the shipped wording must follow the probe result.
- Whether App Paths covers enough everyday programs
  to carry situation 4 without the shortcut reader.
- How the person at home describes a rule in F2,
  `visitors` or `incoming`, will only be known from a real user,
  not from this folder.
- Whether the follow up question in F2,
  or the silent follow up in F1, annoys less in practice.
  That needs an update happening to a real program
  while a new user is watching.

These are listed as unknowns, not as reservations to be waved away.
Each one is a probe or a small prototype,
and none needs a design round to settle.
