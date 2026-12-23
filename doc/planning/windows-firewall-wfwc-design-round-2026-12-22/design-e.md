# wfwc second round designs E1 and E2

Two designs for the second round of `wfwc`,
written from [the second brief](brief-second-round.md),
[how other firewalls do it](how-other-firewalls-do-it.md),
[the shortlist](shortlist.md),
and [the first brief](brief.md).
Each screen fits in 90 columns.
Words a person types sit outside each screen block.
Both designs have one kind of rule.
A rule covers a file or a folder,
and allow,
block,
edit,
delete,
and the single rule list treat both the same way.
Every changing command shows its plan and a single confirmation,
then Windows shows its own permission window.
A notification answer is the one exception:
the background service applies it without a Windows permission window.
A screen after a command shows the result after wfwc reads the rules back.

## Sources the screens draw on

- **Refusal log**:
  Security event log events with id 5157 for Filtering Platform Connection failures,
  read through the Windows Event Log API.
  Each event gives the time,
  the full program path,
  the direction,
  the port,
  and the other side's address.
  Reading it needs the background service or an elevated reader,
  and failure recording must be switched on.
  A refusal event has no field naming a Windows service.
- **Windows rules**:
  every firewall rule read through the Windows Firewall API,
  with each rule's unique `InstanceID` read from the firewall's management provider,
  WMI class `MSFT_NetFirewallRule`.
  The API gives the display name,
  group,
  program path,
  action,
  direction,
  protocols,
  ports,
  addresses,
  profiles,
  enabled state,
  and description.
- **File details**:
  the executable's version resource gives ProductName,
  FileDescription,
  and CompanyName.
  Authenticode verification says whether Windows trusts the signature and who signed it.
- **Listeners and processes**:
  the TCP and UDP listener tables give local port,
  protocol,
  listening address,
  and owning process id.
  The process list gives each process's full image path.
  The service manager gives active service names running in a process.
- **Networks and policy**:
  NetworkListManager gives connected networks and their category.
  The firewall API gives each profile's default inbound and outbound action and the firewall on or off state.
- **App Paths**:
  registry keys under `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths` and `HKCU`.
  A key named for an executable has the program path as its default value.
- **Start menu shortcuts**:
  shortcut files in the current user's and all users' Start menu folders.
  Their targets are read through the Windows shell link API.
- **Service state and recording**:
  the Service Control Manager says whether wfwc's background service is
  installed and running.
  An audit policy query says whether refused connections are being recorded.
- **Clock and event times**:
  the current system time and each event's own timestamp.
- **wfwc's last change**:
  the single snapshot file in `%ProgramData%\wfwc` written by a changing command.
  It holds the time and the rules that command changed.
  There is no other change history.
- **Folder contents**:
  the folder path from the command or rule and the program files found by walking
  that folder through the file system.
  Each candidate file is checked for a valid Windows executable header.
  The wall clock supplies creation times.
- **Folder updates**:
  filesystem notifications delivered to the background service,
  a slow periodic check by the service for missed notifications,
  and the service's own record of the last program it added to each folder rule.
- **wfwc's saved rules** (E2 only):
  the file in `%ProgramData%\wfwc` holding the rules wfwc created.
  A saved rule holds its path,
  coverage,
  scope,
  signer,
  follow condition,
  folder membership when it covers a folder,
  and the single path it last moved from.
- **wfwc's own text**:
  command names,
  prompts,
  option labels,
  examples,
  advice,
  and wfwc's own rules such as the one minute undo window.
  These come from the program,
  not from a reading of the PC.

## Folder work and measured cost

Windows needs one rule for every program file,
so a rule that covers a folder becomes one Windows rule per program file under it.
Measured on the owner's PC today:
there are 2483 rules,
1970 of them created by wfwc for 49 folders,
and reading all those rules takes 281 ms.
Listing the 266 programs under `C:\Program Files\Adobe` took 12.5 seconds the first time.
Both designs walk a folder once when its rule is created,
and never walk a folder in an everyday command.
Everyday commands read rules only.
New programs reach the background service through filesystem notifications,
with a slow service check for missed notifications.
A notification carries one new file,
the service checks that it is a finished Windows executable and adds one Windows rule for it.
If the service is not installed or not running,
new programs in a folder are not covered,
and the top of `wfwc` says so and names `wfwc setup`.

## E1: one question, one change, no second record

### Central idea

E1 answers one spoken question at a time and changes only Windows' own rules.
Windows' rules are the only rule truth.
wfwc keeps no list of choices.
Its only state is the single undo snapshot,
the follow condition stored inside each rule it creates,
and the service installation.
A rule that covers a folder is represented by the Windows rules it creates,
each carrying the folder path in its metadata,
so one rule list can group them back into a folder line.
Every action names the exact file or the exact Windows rule before changing it.
After every change wfwc reads the rules back and claims only what the read-back shows.
When the service is not installed,
or Windows is not recording refusals,
the first line of `wfwc` says so and names the command that fixes it.

E1 refuses to guess between files whose names match,
refuses to infer a folder from a program name,
and uses a folder only when the person types its path.
It refuses to change a Windows rule without naming it as Windows' and asking first.
It never claims a block or allow worked without checking for a competing rule.

### E1 commands

- `wfwc` shows what Windows refused in the last 7 days and any service or recording problem.
- `wfwc allow <target> internet|visitors` adds an allow rule or reports that the rule already exists.
- `wfwc block <target> internet|visitors` adds a block rule or reports that the rule already exists.
- `wfwc why <name|port>` names the listening program and every rule that decides the traffic,
  then offers the smallest change.
- `wfwc rules [text]` lists rules matching text.
  With no text it shows the rule count and asks for a word instead of printing thousands of rows.
- `wfwc edit <name|text>` finds matching rules,
  shows them,
  lets the person pick one,
  then changes it.
- `wfwc delete <name|text>` finds matching rules,
  shows them,
  lets the person pick one,
  then deletes it.
- `wfwc undo` takes back the last change made by a wfwc command when it is under one minute old.
- `wfwc setup` installs or repairs the background service and turns on refusal recording.

A target is a bare name,
a full file path,
a folder path,
or a port number.
A bare name is looked up in the PC's own records,
first in refused programs,
then in running programs,
then in App Paths and Start menu shortcuts.
Several matches at one level become a numbered choice.
A folder path covers every program in that folder,
including programs added to it later,
with the same rule commands as a file.

### E1 notification for a refused program

When Windows refuses a program that no wfwc rule covers,
the background service shows one notification.
Windows has already refused the connection when the notification appears.
wfwc has no driver,
so it cannot hold that connection open;
the program has to try again after an answer.

Notification for an outgoing refusal:

```text
Windows refused cargo.exe 12 times.

C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
no product name, not signed
It was trying to reach the internet.

Windows already refused the connection. If you allow it, try it again.
The background service applies your choice. No Windows permission window appears.
Your choice is a normal rule for this exact file.

[Allow internet]  [Block internet]  [Later]
2 more programs were refused.
```

For an incoming refusal,
the direction line is:

```text
A visitor tried to reach this program on port 25565.
```

The two choice buttons then read `[Allow visitors]` and `[Block visitors]`.
The notification is created by the background service as a non-activating window,
so it never takes the keyboard from what the person is typing.
There is no countdown and no default key that answers it.
The person clicks a button when and if they choose.

The notification answers work as follows:

- `Allow` or `Block` makes a normal rule for the exact file and direction shown.
  It lasts until the person edits or deletes it,
  or takes it back with `wfwc undo` within one minute of the click.
  A signed program that later moves to a new version folder follows the same update rule as any other rule.
- `Later` adds no rule and quiets that exact file and direction until the next sign-in.
  The refusal stays in `wfwc`.
- If nobody answers,
  no rule is added.
  The notification stays in the Windows notification area without a countdown or a keyboard grab.
  Closing it without choosing counts as `Later`,
  and the same file and direction does not raise another notification until the next sign-in.
- When many programs are refused at once,
  repeated refusals of one file and direction collapse into one notification with a higher count.
  Only one notification is visible at a time,
  the newest refused program first,
  and the line `2 more programs were refused.` says how many others wait.
  The next notification appears after the current one is answered or dismissed,
  and each answer applies only to the file and direction it names.
- A refusal already explained by a rule that covers a folder raises no notification.
  The file is inside that rule's coverage,
  and the service adds the missing Windows rule itself if the file is new.
- The background service applies a notification answer because it runs with administrator rights from `wfwc setup`.
  Windows therefore shows no permission window for that answer.
  The notification runs at the service's integrity level,
  and Windows User Interface Privilege Isolation blocks lower-integrity programs from sending it input.
  The answer returns only over a private pipe the service creates,
  checked against the notification process id and a fresh random token.
  No command,
  file,
  or public service message accepts a notification answer.
  A rule change started through the `wfwc` command still gets Windows' permission window.

Sources of each fact:

- `Windows refused cargo.exe 12 times`:
  refusal log events for that file grouped in the last 7 days,
  counted by the service.
- The path and file details:
  the refusal event's program path,
  the file's version resource,
  and Authenticode verification.
- `It was trying to reach the internet`:
  the refusal event's direction field.
  An incoming event supplies the port for the visitor line.
- `Windows already refused the connection`:
  the event is Windows' record of a refused connection.
- `If you allow it, try it again`:
  wfwc's own text,
  from the fact that wfwc has no driver and cannot hold the connection.
- The buttons:
  the direction field picks the word internet or visitors,
  and the rest is wfwc's own text.
- `2 more programs were refused`:
  the service's queue of distinct refused files from the refusal log.
- The promise about Windows' permission window and the update rule:
  wfwc's own behavior and service rights.
- The quiet period,
  collapse,
  one at a time order,
  and no notification for folder coverage:
  wfwc's own service state and rules.

### E1 situation 1: just wfwc

The person types `wfwc`.

```text
Refused in the last 7 days:
  cargo.exe                         655 times
    C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
    no product name, not signed
  svchost.exe                        91 times
    C:\Windows\System32\svchost.exe
    many Windows services share this file; the refusal did not name one
  LenovoVantageService.exe           48 times
    C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe
    signed by Lenovo
  ShareX.exe                         12 times
    C:\Program Files\ShareX\ShareX.exe
    ShareX

To act on one, type what you want, for example:
  wfwc allow cargo internet
  wfwc allow ShareX visitors
```

Sources of each fact:

- `Refused in the last 7 days`:
  the refusal log searched for events newer than seven days,
  using each event's time and the system clock.
- Each count:
  the number of refusal log events with that exact program path in that window.
- Each program name and full path:
  the refusal log application path,
  converted from a kernel path to a drive-letter path and grouped by exact path.
- `no product name, not signed`:
  the file's version resource has no ProductName,
  and Authenticode verification finds no trusted signer.
- `signed by Lenovo`:
  the Authenticode signer name on that file.
- `ShareX`:
  the ProductName from the file's version resource.
- `many Windows services share this file; the refusal did not name one`:
  the service manager lists
  multiple active services from that `svchost.exe`,
  and refusal events have no service field.
- The example commands:
  wfwc's command syntax and the short names shown in this list.

### E1 situation 2: a program cannot reach the internet

The person types `wfwc allow cargo internet`.

```text
Windows refused cargo.exe 655 times in the last 7 days:
  C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
  no product name, not signed

Let this program reach the internet?
wfwc will add one Windows rule allowing outgoing connections from this exact
file on all networks.
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Allowed cargo.exe to reach the internet.
Added an allow rule for this exact file on all networks:
  C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
No other rule blocks cargo.exe from the internet.
If Cargo is open now, close it and open it again.
wfwc undo within one minute takes this rule back.
```

Sources of each fact:

- The name,
  path,
  count,
  and file details:
  the refusal log and file details as in E1 situation 1.
- `cargo` resolving to this one file:
  the name lookup found one matching file in the PC's records.
- The plan lines:
  the direction,
  profiles,
  and exact program path the new rule will carry.
- `Allowed` and `Added`:
  read-back of the rule through the Windows Firewall API.
- `No other rule blocks cargo.exe from the internet`:
  a full rule read after the add found no
  enabled outbound block rule covering this file.
- `If Cargo is open now`:
  advice built into wfwc;
  the line makes no claim about whether the program is running.
- `undo within one minute`:
  the snapshot's time and the system clock.

### E1 situation 3: a friend cannot reach a server

The person types `wfwc why 25565`.

```text
Port 25565 (TCP) has java.exe waiting for visitors:
  C:\Program Files\Java\jre1.8.0_431\bin\java.exe

Incoming connections are blocked unless a rule allows them, and no rule
allows java.exe on port 25565 now.
Windows' own rule "Java" blocks visitors on port 25565:
  block, incoming, TCP port 25565, all networks

To let visitors on your home network reach it:
  remove Windows' rule "Java"
  add an allow rule for java.exe on port 25565 from home networks

Do these two changes?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Removed Windows' rule "Java".
Added an allow rule for java.exe: home and work networks, TCP port 25565.
No rule blocks visitors on port 25565 now.
This covers visitors on your home network only.
Visitors from outside your home also need your router to forward port 25565.
wfwc undo within one minute takes both changes back.
```

Sources of each fact:

- `Port 25565 (TCP)` and the `java.exe` path:
  the TCP listener table and the full image path of the owning process.
- `waiting for visitors`:
  the listener table shows a TCP listener on that local port on a non-loopback address.
- `Incoming connections are blocked unless a rule allows them`:
  the firewall API's default inbound
  action for the active profile is block.
- `no rule allows java.exe on port 25565 now`:
  a full rule read found no enabled inbound allow rule
  covering that program and port.
- `Windows' own rule "Java"`,
  its action,
  direction,
  port,
  and profiles:
  the rule's fields from the
  Windows Firewall API.
  Its group field references a Windows resource rather than wfwc.
- Which exact rule is meant:
  the rule's `InstanceID` from the firewall's management provider.
- The plan lines:
  that rule's fields and the allow rule wfwc will add.
  `home networks` names the rule's LocalSubnet remote address and private and domain profiles.
- `Removed` and `Added`:
  read-back through the Windows Firewall API after the change.
- `No rule blocks visitors on port 25565 now`:
  a full rule read after the change found no matching
  inbound block rule.
- `This covers visitors on your home network only`:
  the added rule's LocalSubnet remote scope and
  private and domain profiles.
- The router line:
  a general network fact about the LocalSubnet scope;
  wfwc read no router.
- `undo within one minute`:
  the snapshot's stored change and time,
  and the system clock.

### E1 situation 4: keep a program off the internet

The person types `wfwc block acrobat internet`.

```text
Acrobat has not been refused in the last 7 days.
I found Acrobat.exe in Windows' App Paths list:
  C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe

Keep this program off the internet?
wfwc will add one Windows rule blocking outgoing connections from this exact
file on all networks.
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Blocked Acrobat.exe from reaching the internet.
Added a block rule for this exact file on all networks:
  C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe
Only this exact file is covered.
If Acrobat is open now, close it and open it again.
wfwc undo within one minute takes this rule back.
```

Sources of each fact:

- `Acrobat has not been refused in the last 7 days`:
  the refusal log has no event for that program path in that window.
- `found Acrobat.exe in Windows' App Paths list`:
  the App Paths registry key whose key name matches `acrobat`.
- The full path:
  the default value of that App Paths key,
  checked to exist as a file on disk.
- The plan lines:
  the direction,
  profiles,
  and exact program path the new rule will carry.
- `Blocked` and `Added`:
  read-back of the rule through the Windows Firewall API.
- `Only this exact file is covered`:
  the added rule's program field names one file,
  and wfwc added no other rule for this command.
- `If Acrobat is open now`:
  advice built into wfwc with no claim about running state.
- `undo within one minute`:
  the snapshot's time and the system clock.

### E1 situation 5: undo

Within a minute of the block in E1 situation 4,
the person types `wfwc undo`.

```text
The last change was 24 seconds ago:
  Added a block rule for Acrobat.exe
  C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe

Take it back?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Took back the last change.
Removed the block rule for Acrobat.exe.
  C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe
```

Three minutes after the change,
`wfwc undo` shows:

```text
The last change was 3 minutes ago.
wfwc takes back a change only during the first minute.
To remove the block on Acrobat.exe now:
  wfwc delete acrobat
```

Sources of each fact:

- `24 seconds ago` and `3 minutes ago`:
  the snapshot's stored time subtracted from the system clock.
- `Added a block rule for Acrobat.exe` and its path:
  the rule fields stored in the snapshot,
  with the label derived from the exact file name.
- The undo prompt and the minute limit:
  wfwc's own behavior.
- `Took back`,
  `Removed`:
  read-back of the rules after the undo.
- `wfwc delete acrobat`:
  the command built from the snapshot's stored rule and the file name.
  The snapshot is the single last change,
  not a history list.

### E1 situation 6: two rules with one name

The person types `wfwc edit "File sharing"`.

```text
Two rules are named "File sharing". They are different:

  1  allows visitors on TCP port 445, home and work networks
     not made by wfwc
  2  allows visitors on TCP port 139, all networks
     Windows' own rule

Type 1 or 2 to choose one, or press Enter to stop.
```

The person types `2`.
wfwc shows:

```text
You chose rule 2, a Windows' own rule.
What do you want to change?
  1  block instead of allow
  2  delete this rule
  3  stop
```

The person types `1`.
wfwc shows:

```text
Windows' own rule 2, "File sharing", will change:
  from: allows visitors on TCP port 139, all networks
  to:   blocks visitors on TCP port 139, all networks
This rule was made by Windows, not by wfwc.

Change it?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Changed Windows' rule "File sharing" to block visitors on TCP port 139.
A block rule wins over an allow rule in Windows.
wfwc undo within one minute changes it back.
```

Sources of each fact:

- `Two rules are named "File sharing"`:
  a full rule read found two rules with the same display name
  but different `InstanceID`s.
- Each rule's action,
  direction,
  port,
  and profiles:
  that rule's fields from the Windows Firewall API.
- `not made by wfwc`:
  the group field and description carry no wfwc tag.
- `Windows' own rule`:
  the group field references a Windows resource.
- The choice prompt:
  wfwc's own prompt over the two distinct rules.
- The `from` and `to` lines:
  the chosen rule's fields before the change and the fields after the planned change.
- `This rule was made by Windows`:
  the chosen rule's group field.
- `Changed`:
  read-back of the same `InstanceID` through the firewall management provider.
- `A block rule wins over an allow rule in Windows`:
  Windows firewall rule precedence,
  also used by `wfwc why`.
- `undo within one minute`:
  the snapshot of the rule before the change and the system clock.

### E1 situation 7: a program moves to a new version

Junie's background service saw the new file in the version folder,
checked the path pattern and the signer,
and edited the existing rule in place.
The person types `wfwc rules junie`.

```text
Rule for Junie: internet allowed, signed by JetBrains
  C:\Users\user\junie\versions\4327.10\junie\junie.exe

This rule followed Junie to a new version folder:
  from C:\Users\user\junie\versions\4231.2\junie\junie.exe
  to   C:\Users\user\junie\versions\4327.10\junie\junie.exe
Only the version folder 4231.2 changed to 4327.10.
The signer is JetBrains, the same as when this rule was made.
wfwc will follow the next version in this folder signed by JetBrains.
```

Sources of each fact:

- `Rule for Junie`:
  the rule's program path,
  with the label taken from the file name `junie.exe`.
- `internet allowed`:
  the rule's outbound direction and allow action.
- The current path:
  the rule's program field from the Windows Firewall API.
- The `from` path:
  the single previous-path field stored in the rule record by the service when it moved the rule.
  The field is overwritten at each move and is not a history list.
- `Only the version folder 4231.2 changed to 4327.10`:
  a comparison of the previous path and the current path,
  with both version strings read from those paths.
- `signed by JetBrains`:
  the signer stored when the rule was created,
  and Authenticode verification of the new file now.
- `will follow the next version`:
  the follow condition stored in the rule's record,
  meaning the same parent folder and the same signer.

### E1 situation 8: no match, several matches, a typo

The person types `wfwc allow notepadplusplus internet`.

```text
I looked for a program named "notepadplusplus" in:
  programs Windows refused lately
  programs running now
  Windows' App Paths list
  Start menu shortcuts
No program there has that name.

To allow it anyway:
  start it once and let Windows refuse it, then run this command again
  or paste its full path:
    wfwc allow "C:\Program Files\App\app.exe" internet
```

The person types `wfwc block cargo internet`.

```text
"cargo" matches two programs:
  1  C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
     Windows refused it 655 times
  2  C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe
     it is running now

Type 1 or 2, or press Enter to stop.
```

The person types `wfwc alow cargo internet`.

```text
I do not know the command "alow".
Did you mean "allow"?
  wfwc allow cargo internet

Press Enter to run that, or press n to stop.
```

Sources of each fact:

- The searched places in the first screen:
  the refusal log,
  the process list,
  the App Paths registry keys,
  and Start menu shortcuts,
  each read with no match for that name.
- `start it once` and the path example:
  wfwc's own advice and command syntax.
- `matches two programs` and each path:
  the name lookup matched two files named `cargo.exe`.
- `Windows refused it 655 times`:
  the refusal log count for the nightly path.
- `it is running now`:
  the process list has a running process whose full image path is the stable path.
- The command suggestion `allow`:
  a spelling comparison against wfwc's built-in command names,
  keeping the rest of the typed words.
- The prompt lines:
  wfwc's own text.

### E1 situation 9: a folder of programs

A rule covers a folder the same way it covers a file:
same `allow`,
`block`,
`edit`,
and `delete`,
and the same rule list.

#### E1 blocking a folder

The person types `wfwc block "C:\Program Files\Adobe" internet`.

```text
C:\Program Files\Adobe is a folder.
Windows needs one rule for each program file in a folder.
wfwc will read this folder once now,
then add a rule for every program file in it.
New programs in the folder are covered later by the background service.

Keep every program in this folder off the internet?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Looking through C:\Program Files\Adobe for programs.
This happens once, when the folder is added to a rule.
Found 266 programs. Adding one Windows rule for each one ...
```

Then:

```text
Blocked the programs in C:\Program Files\Adobe from using the internet.
One rule now covers the folder: C:\Program Files\Adobe
Windows has 266 rules, one for each program file.
The background service covers new programs in this folder by itself.
```

Sources of each fact:

- The path and that it is a folder:
  the command and the file system.
- `Windows needs one rule for each program file in a folder`:
  the Windows Firewall rule model,
  where a rule names one exact program file.
- `read this folder once`:
  wfwc's folder add behavior and the file system walk.
- The count 266:
  the file system walk of that folder finding finished Windows executable files.
- `Blocked`,
  `One rule now covers the folder`,
  and `Windows has 266 rules`:
  read-back of the Windows
  rules through the firewall API,
  grouped by the folder path carried in their metadata.
- `The background service covers new programs`:
  the installed service state and its filesystem notification design.

#### E1 allowing a folder

The person types `wfwc allow "C:\Program Files\Adobe" internet`.

```text
C:\Program Files\Adobe is a folder.
Windows needs one rule for each program file in a folder.
wfwc will read this folder once now,
then add a rule for every program file in it.
New programs in the folder are covered later by the background service.

Let every program in this folder reach the internet?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows the same reading lines,
then:

```text
Allowed the programs in C:\Program Files\Adobe to reach the internet.
One rule now covers the folder: C:\Program Files\Adobe
Windows has 266 rules, one for each program file.
The background service covers new programs in this folder by itself.
```

Sources of each fact:

- The path,
  folder check,
  per-program Windows rule need,
  one-time walk,
  and count:
  the same sources
  as E1 blocking a folder.
- `Allowed` and the rule lines:
  read-back of the allow rules through the firewall API.
- The service coverage line:
  the installed service state and its filesystem notification design.

#### E1 a new program appears in a folder

Nobody types a command and no notification appears.
The background service receives a filesystem notification for the new file,
checks that it is a finished Windows executable,
and adds one Windows rule for it with the folder rule's action and scope.
The person then types `wfwc rules adobe`.

```text
C:\Program Files\Adobe
  267 programs, blocked from the internet
  Windows has one rule for each program file.
  Newest program added: C:\Program Files\Adobe\Acrobat\AcroTray.exe
```

Sources of each fact:

- `267 programs`:
  the count of Windows rules carrying this folder path in their metadata after the
  service added the new file.
- `blocked from the internet`:
  the action and direction fields of those Windows rules.
- `Windows has one rule for each program file`:
  a read-back count of the Windows rules.
- `Newest program added`:
  the program path in the rule whose creation time in its metadata is the newest.
  The path is one field,
  not a history list.
- No notification and automatic coverage:
  the service's notification rule and filesystem notification design.
- The service's check of the new file:
  the file header check and the file system event.

#### E1 one program inside a folder differs

The folder rule from the blocking screen covers `C:\Program Files\Adobe` and blocks internet.
The person types `wfwc allow "C:\Program Files\Adobe\Acrobat\Acrobat.exe" internet`.

```text
C:\Program Files\Adobe\Acrobat\Acrobat.exe is inside a rule for:
  C:\Program Files\Adobe (blocked from the internet)

A rule for this file takes precedence over the folder that contains it.
Allow Acrobat.exe to reach the internet?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Allowed Acrobat.exe to reach the internet with its own rule.
C:\Program Files\Adobe   265 programs, blocked from the internet
  not covered by this rule: C:\Program Files\Adobe\Acrobat\Acrobat.exe
    it has its own rule: allowed to reach the internet
```

Sources of each fact:

- That the file is inside the folder rule:
  the file path lies under the folder path of the rule found
  in the Windows rules.
- The folder's action and scope:
  the folder rule's Windows rule fields.
- Precedence of a file rule over the folder that contains it:
  wfwc's rule coverage order.
- The plan and result lines:
  read-back of the Windows rules after wfwc removed the folder's rule for
  that exact file and added one rule for that file alone.
- `265 programs`:
  the count of Windows rules still carrying this folder path.
- `not covered by this rule` and `it has its own rule`:
  the file rule's path,
  its fields,
  and the folder metadata on the remaining rules.
- Windows' one rule per program file:
  the firewall API rule count after the change stays one rule for each program.

#### E1 a folder with hundreds of programs

The person types `wfwc rules "Program Files"`.

```text
C:\Program Files\Adobe
  266 programs, blocked from the internet
  Windows has one rule for each program file.
C:\Program Files\ShareX\ShareX.exe
  blocked from the internet
```

Sources of each fact:

- The folder row and the file row in one list:
  Windows rules read through the firewall API,
  with rules carrying one folder path grouped into one row and rules naming one file shown on their own row.
- `266 programs` and `Windows has one rule for each program file`:
  the grouped rule count from that read.
- `blocked from the internet`:
  the action and direction fields of the grouped rules.
- No folder walk in this command:
  wfwc's rule list reads Windows rules only.
  Reading all 2483 rules measured 281 ms.

## E2: saved rules wfwc keeps, Windows rules it keeps in step

### Central idea

E2 keeps its own saved copy of every rule wfwc creates,
and Windows rules are kept in step with those saved rules.
A saved rule covers one file or one folder with the same commands and the same list as any other rule.
For a folder,
the saved rule holds the program files found by the one-time folder walk,
so everyday commands can compare that list with Windows rules without walking the folder again.
Windows rules are made from the saved rules,
one exact program file per rule,
and the background service keeps them in step when a signed program moves to a new version folder
or a new program appears in a folder the saved rule covers.
When Windows has its own rule in the way,
E2 shows that rule as Windows' and asks before touching it.
An edit to a Windows rule outside the saved rules changes only that rule and creates no saved rule.
After every change E2 reads both its saved rules and the Windows rules back,
and it says when the two disagree instead of silently recreating a missing rule.

E2 refuses to treat a Windows rule as one of its saved rules,
refuses to infer a folder from a name,
and refuses to claim a rule covers more than its fields say.
When the service is not running or refusal recording is off,
the first line of `wfwc` says so and names the command that fixes it.

### E2 commands

- `wfwc` shows what Windows refused in the last 7 days with any saved rule beside each program.
- `wfwc allow <target> internet|visitors` saves an allowing rule and keeps its Windows rules.
- `wfwc block <target> internet|visitors` saves a blocking rule and keeps its Windows rules.
- `wfwc why <name|port>` names the listening program and the rules that decide the traffic,
  then offers the smallest change.
- `wfwc rules [text]` lists rules matching text,
  both saved rules and Windows' own rules,
  and shows a folder rule as one line.
  With no text it shows the rule count and asks for a word instead of printing thousands of rows.
- `wfwc edit <name|text>` finds matching rules,
  shows them,
  lets the person pick one,
  then changes it.
- `wfwc delete <name|text>` finds matching rules,
  shows them,
  lets the person pick one,
  then deletes it.
- `wfwc undo` takes back the last change made by a wfwc command when it is under one minute old.
- `wfwc setup` installs or repairs the background service and turns on refusal recording.

A target is a bare name,
a full file path,
a folder path,
or a port number.
A bare name is looked up in the same PC records as in E1.
A folder is used only when the person types its path.
A folder path covers every program in that folder,
including programs added later,
with the same rule commands as a file.

### E2 notification for a refused program

When Windows refuses a program that no saved rule covers,
the background service shows one notification.
Windows has already refused the connection when the notification appears.
wfwc has no driver,
so it cannot hold that connection open;
the program has to try again after an answer.

Notification for an outgoing refusal:

```text
Windows refused cargo.exe 12 times.

C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
no product name, not signed
It was trying to reach the internet.

Windows already refused the connection. If you allow it, try it again.
The background service applies your choice. No Windows permission window appears.
wfwc saves this rule and keeps its Windows rule for this exact file.

[Save allow rule]  [Save block rule]  [Later]
2 more programs were refused.
```

For an incoming refusal,
the direction line is:

```text
A visitor tried to reach this program on port 25565.
```

The two choice buttons then read `[Save allow rule]` and `[Save block rule]`.
The notification is created by the background service as a non-activating window,
so it never takes the keyboard from what the person is typing.
There is no countdown and no default key that answers it.
The person clicks a button when and if they choose.

The notification choices work as follows:

- `Save allow rule` or `Save block rule` saves a normal rule for the exact file and direction shown,
  and adds its Windows rule.
  It lasts until the person edits or deletes it,
  or takes it back with `wfwc undo` within one minute of the click.
  A signed program that later moves to a new version folder follows the same update rule as any other saved rule.
- `Later` adds no rule and quiets that exact file and direction until the next sign-in.
  The refusal stays in `wfwc`.
- If nobody answers,
  no rule is added.
  The notification stays in the Windows notification area without a countdown or a keyboard grab.
  Closing it without choosing counts as `Later`,
  and the same file and direction does not raise another notification until the next sign-in.
- When many programs are refused at once,
  repeated refusals of one file and direction collapse into one notification with a higher count.
  Only one notification is visible at a time,
  the newest refused program first,
  and the line `2 more programs were refused.` says how many others wait.
  The next notification appears after the current one is answered or dismissed,
  and each choice applies only to the file and direction it names.
- A refusal already explained by a rule that covers a folder raises no notification.
  The file is inside that rule's coverage,
  and the service adds the missing Windows rule itself if the file is new.
- The background service applies a notification choice because it runs with administrator rights from `wfwc setup`.
  Windows therefore shows no permission window for that choice.
  The notification runs at the service's integrity level,
  and Windows User Interface Privilege Isolation blocks lower-integrity programs from sending it input.
  The answer returns only over a private pipe the service creates,
  checked against the notification process id and a fresh random token.
  No command,
  file,
  or public service message accepts a notification answer.
  A rule change started through the `wfwc` command still gets Windows' permission window.

Sources of each fact:

- `Windows refused cargo.exe 12 times`:
  refusal log events for that file grouped in the last 7 days,
  counted by the service.
- The path and file details:
  the refusal event's program path,
  the file's version resource,
  and Authenticode verification.
- `It was trying to reach the internet`:
  the refusal event's direction field.
  An incoming event supplies the port for the visitor line.
- `Windows already refused the connection`:
  the event is Windows' record of a refused connection.
- `If you allow it, try it again`:
  wfwc's own text,
  from the fact that wfwc has no driver and cannot hold the connection.
- The buttons:
  the direction field picks the word internet or visitors,
  and the rest is wfwc's own text.
- `2 more programs were refused`:
  the service's queue of distinct refused files from the refusal log.
- `wfwc saves this rule` and the permission window line:
  the saved-rule design and the service rights.
- The quiet period,
  collapse,
  one at a time order,
  and no notification for folder coverage:
  wfwc's own service state and rules.

### E2 situation 1: just wfwc

The person types `wfwc`.

```text
Windows refused these programs in the last 7 days:

  cargo.exe                         655 times
    C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
    no product name, not signed
    saved rule: none

  svchost.exe                        91 times
    C:\Windows\System32\svchost.exe
    many Windows services share this file; the refusal did not name one
    saved rule: none

  LenovoVantageService.exe           48 times
    C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe
    signed by Lenovo
    saved rule: none

  ShareX.exe                         12 times
    C:\Program Files\ShareX\ShareX.exe
    ShareX
    saved rule: none

To save a rule for one:
  wfwc allow cargo internet
  wfwc block acrobat internet
```

Sources of each fact:

- `Refused in the last 7 days`,
  each count,
  each path,
  and each file detail:
  the refusal log,
  the file version resource,
  and Authenticode,
  as in E1 situation 1.
- `many Windows services share this file; the refusal did not name one`:
  the service manager and the
  absence of a service field in refusal events.
- `saved rule: none`:
  the wfwc saved-rules file has no rule matching that program path.
- The example commands:
  wfwc's command syntax and the short names in this list.

### E2 situation 2: a program cannot reach the internet

The person types `wfwc allow cargo internet`.

```text
Windows refused cargo.exe 655 times in the last 7 days:
  C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
  no product name, not signed

Save this rule?
  cargo.exe may reach the internet.
wfwc will keep one Windows rule for this exact file.
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Saved this rule for cargo.exe: internet allowed.
Windows rule added for:
  C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
No Windows rule blocks cargo.exe from the internet now.
If Cargo is open now, close it and open it again.
wfwc undo within one minute takes the saved rule and Windows rule back.
```

Sources of each fact:

- The name,
  path,
  count,
  and file details:
  the refusal log and file details as in E1 situation 1.
- `cargo` resolving to this one file:
  the name lookup found one matching file in the PC's records.
- The plan lines:
  the rule scope and the exact program path its Windows rule will carry.
- `Saved this rule`:
  read-back of the wfwc saved-rules file.
- `Windows rule added`:
  read-back of the rule through the Windows Firewall API.
- `No Windows rule blocks cargo.exe from the internet now`:
  a full rule read after the add found no
  enabled outbound block rule covering this file.
- `If Cargo is open now`:
  advice built into wfwc;
  the line makes no claim about whether the program is running.
- `undo within one minute`:
  the snapshot of the saved rule and Windows rule and the system clock.

### E2 situation 3: a friend cannot reach a server

The person types `wfwc why 25565`.

```text
Port 25565 (TCP) has java.exe waiting for visitors:
  C:\Program Files\Java\jre1.8.0_431\bin\java.exe

Incoming connections are blocked unless a rule allows them, and no rule
allows java.exe on port 25565 now.
Windows' own rule "Java" blocks visitors on port 25565:
  block, incoming, TCP port 25565, all networks
wfwc keeps no saved rule for this port.

To let visitors on your home network reach it:
  remove Windows' rule "Java"
  save a rule allowing java.exe visitors on port 25565 from home networks

Do these changes?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Removed Windows' rule "Java".
Saved a rule for java.exe: visitors allowed on port 25565
from home networks.
Windows rule added for:
  C:\Program Files\Java\jre1.8.0_431\bin\java.exe
No rule blocks visitors on port 25565 now.
This covers visitors on your home network only.
Visitors from outside your home also need your router to forward port 25565.
wfwc undo within one minute takes both changes back.
```

Sources of each fact:

- The port,
  program path,
  and waiting state:
  the TCP listener table and the owning process's full image path.
- `Incoming connections are blocked unless a rule allows them`:
  the firewall API's default inbound action.
- `no rule allows java.exe on port 25565 now`:
  a full rule read found no matching inbound allow rule.
- `Windows' own rule "Java"`,
  its fields,
  and its `InstanceID`:
  the Windows Firewall API and the
  firewall management provider.
- `wfwc keeps no saved rule for this port`:
  the wfwc saved-rules file has no rule covering that program and port.
- The plan lines:
  that Windows rule's fields and the rule wfwc will save.
- `Removed`,
  `Saved a rule`,
  and `Windows rule added`:
  read-back of the Windows rules and the
  saved-rules file after the change.
- `No rule blocks visitors on port 25565 now`:
  a full rule read after the change found no matching
  inbound block rule.
- `This covers visitors on your home network only`:
  the added rule's LocalSubnet remote scope and
  private and domain profiles.
- The router line:
  a general network fact about the LocalSubnet scope;
  wfwc read no router.
- `undo within one minute`:
  the snapshot of both the saved rule and the Windows rule and the system clock.

### E2 situation 4: keep a program off the internet

The person types `wfwc block acrobat internet`.

```text
Acrobat has not been refused in the last 7 days.
I found Acrobat.exe in Windows' App Paths list:
  C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe

Save this rule?
  Acrobat.exe may not reach the internet.
wfwc will keep one Windows rule for this exact file.
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Saved this rule for Acrobat.exe: internet blocked.
Windows rule added for:
  C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe
Only this exact file is covered.
If Acrobat is open now, close it and open it again.
wfwc undo within one minute takes the saved rule and Windows rule back.
```

Sources of each fact:

- `Acrobat has not been refused in the last 7 days`:
  the refusal log has no event for that path in that window.
- `found Acrobat.exe in Windows' App Paths list` and the path:
  the matching App Paths registry key
  and its default value,
  checked to exist as a file on disk.
- The plan lines:
  the rule scope and the exact program path its Windows rule will carry.
- `Saved this rule`:
  read-back of the wfwc saved-rules file.
- `Windows rule added`:
  read-back through the Windows Firewall API.
- `Only this exact file is covered`:
  the added rule's program field names one file,
  and wfwc added no other rule for this command.
- `If Acrobat is open now`:
  advice built into wfwc with no claim about running state.
- `undo within one minute`:
  the snapshot of the saved rule and Windows rule and the system clock.

### E2 situation 5: undo

Within a minute of the block in E2 situation 4,
the person types `wfwc undo`.

```text
Your last change was 18 seconds ago:
  Saved a rule for Acrobat.exe: internet blocked
  Added a Windows rule for:
    C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe

Take it back?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Took back the last change.
Removed the saved rule for Acrobat.exe.
Removed its Windows rule for:
  C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe
```

Four minutes after the change,
`wfwc undo` shows:

```text
Your last change was 4 minutes ago.
wfwc takes back a change only during the first minute.
To let Acrobat.exe use the internet again:
  wfwc delete acrobat
```

Sources of each fact:

- `18 seconds ago` and `4 minutes ago`:
  the snapshot's stored time subtracted from the system clock.
- `Saved a rule`,
  `internet blocked`,
  and `Added a Windows rule`:
  the rule fields stored in the snapshot.
- The undo prompt and the minute limit:
  wfwc's own behavior.
- `Took back`,
  `Removed the saved rule`,
  and `Removed its Windows rule`:
  read-back of the saved-rules
  file and the Windows rules after the undo.
- `wfwc delete acrobat`:
  the command built from the snapshot's stored rule and file name.
  The snapshot is the single last change,
  not a history list.

### E2 situation 6: two rules with one name

The person types `wfwc edit "File sharing"`.

```text
Two rules are named "File sharing". They are different:

  1  allows visitors on TCP port 445, home and work networks
     not a saved rule from wfwc
  2  allows visitors on TCP port 139, all networks
     Windows' own rule

Type 1 or 2 to choose one, or press Enter to stop.
```

The person types `2`.
wfwc shows:

```text
You chose rule 2, a Windows' own rule.
What do you want to change?
  1  block instead of allow
  2  delete this rule
  3  stop
```

The person types `1`.
wfwc shows:

```text
Windows' own rule 2, "File sharing", will change:
  from: allows visitors on TCP port 139, all networks
  to:   blocks visitors on TCP port 139, all networks
This rule was made by Windows, not by wfwc.

Change it?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Changed Windows' rule "File sharing" to block visitors on TCP port 139.
A block rule wins over an allow rule in Windows.
wfwc undo within one minute changes it back.
```

Sources of each fact:

- `Two rules are named "File sharing"`:
  a full rule read found two rules with the same display name
  but different `InstanceID`s.
- Each rule's action,
  direction,
  port,
  and profiles:
  that rule's fields from the Windows Firewall API.
- `not a saved rule from wfwc`:
  no saved rule points to that rule's `InstanceID` or path.
- `Windows' own rule`:
  the group field references a Windows resource.
- The choice prompt:
  wfwc's own prompt over the two distinct rules.
- The `from` and `to` lines:
  the chosen rule's fields before the change and the fields after the planned change.
- `This rule was made by Windows`:
  the chosen rule's group field.
- `Changed`:
  read-back of the same `InstanceID` through the firewall management provider.
- `A block rule wins over an allow rule in Windows`:
  Windows firewall rule precedence,
  also used by `wfwc why`.
- `undo within one minute`:
  the snapshot of the rule before the change and the system clock.

### E2 situation 7: a program moves to a new version

Junie's background service saw the new file in the version folder,
checked the path pattern and the signer,
and moved the saved rule's Windows rule to the new path.
The person types `wfwc rules junie`.

```text
Rule kept by wfwc for Junie: internet allowed.

Windows rule names:
  C:\Users\user\junie\versions\4327.10\junie\junie.exe

The rule followed Junie from:
  C:\Users\user\junie\versions\4231.2\junie\junie.exe
Only the version folder changed, and JetBrains signed both files.
wfwc will follow the next version in this folder signed by JetBrains.
```

Sources of each fact:

- `Rule kept by wfwc for Junie` and `internet allowed`:
  the saved-rules file,
  matched by the name `junie` and the saved rule's scope.
- The current path:
  the saved rule's current path and the Windows rule's program field.
- The `from` path:
  the single previous-path field on the saved rule,
  overwritten by the service at each move and not a history list.
- `Only the version folder changed`:
  a comparison of the previous path and the current path by the service.
- `JetBrains signed both files`:
  the signer stored when the saved rule was made,
  and Authenticode verification of the new file now.
- `will follow the next version`:
  the follow condition stored on the saved rule,
  meaning the same parent folder and the same signer.

### E2 situation 8: no match, several matches, a typo

The person types `wfwc allow notepadplusplus internet`.

```text
I looked for a program named "notepadplusplus" in:
  programs Windows refused lately
  programs running now
  Windows' App Paths list
  Start menu shortcuts
No program there has that name, and wfwc keeps no saved rule for it.

To save a rule for it anyway:
  start it once and let Windows refuse it, then run this command again
  or paste its full path:
    wfwc allow "C:\Program Files\App\app.exe" internet
```

The person types `wfwc block cargo internet`.

```text
"cargo" matches two programs:
  1  C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
     Windows refused it 655 times
  2  C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe
     it is running now

Type 1 or 2, or press Enter to stop.
```

The person types `wfwc alow cargo internet`.

```text
I do not know the command "alow".
Did you mean "allow"?
  wfwc allow cargo internet

Press Enter to run that, or press n to stop.
```

Sources of each fact:

- The searched places in the first screen:
  the refusal log,
  the process list,
  the App Paths registry keys,
  and Start menu shortcuts,
  each read with no match for that name.
- `wfwc keeps no saved rule for it`:
  the saved-rules file has no matching rule.
- `start it once` and the path example:
  wfwc's own advice and command syntax.
- `matches two programs` and each path:
  the name lookup matched two files named `cargo.exe`.
- `Windows refused it 655 times`:
  the refusal log count for the nightly path.
- `it is running now`:
  the process list has a running process whose full image path is the stable path.
- The command suggestion `allow`:
  a spelling comparison against wfwc's built-in command names,
  keeping the rest of the typed words.
- The prompt lines:
  wfwc's own text.

### E2 situation 9: a folder of programs

A saved rule covers a folder the same way it covers a file:
same `allow`,
`block`,
`edit`,
and `delete`,
and the same rule list.

#### E2 blocking a folder

The person types `wfwc block "C:\Program Files\Adobe" internet`.

```text
C:\Program Files\Adobe is a folder.
Windows needs one rule for each program file in a folder.
wfwc will read this folder once now,
save one rule for it, and add a Windows rule for each program file.
New programs in the folder are covered later by the background service.

Block every program in this folder from the internet?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Looking through C:\Program Files\Adobe for programs.
This happens once, when the folder is added to a rule.
Found 266 programs. Adding one Windows rule for each one ...
```

Then:

```text
Blocked the programs in C:\Program Files\Adobe.
Saved rule: C:\Program Files\Adobe, 266 programs, blocked from the internet
Windows has 266 rules, one for each program file.
The background service covers new programs in this folder by itself.
```

Sources of each fact:

- The path and that it is a folder:
  the command and the file system.
- `Windows needs one rule for each program file in a folder`:
  the Windows Firewall rule model,
  where a rule names one exact program file.
- `read this folder once` and the count 266:
  the file system walk of that folder finding finished
  Windows executable files,
  stored in the saved rule's folder membership.
- `Saved rule`:
  read-back of the wfwc saved-rules file.
- `Blocked` and `Windows has 266 rules`:
  read-back of the Windows rules through the firewall API.
- `The background service covers new programs`:
  the installed service state and its filesystem notification design.

#### E2 allowing a folder

The person types `wfwc allow "C:\Program Files\Adobe" internet`.

```text
C:\Program Files\Adobe is a folder.
Windows needs one rule for each program file in a folder.
wfwc will read this folder once now,
save one rule for it, and add a Windows rule for each program file.
New programs in the folder are covered later by the background service.

Let every program in this folder reach the internet?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows the same reading lines,
then:

```text
Allowed the programs in C:\Program Files\Adobe.
Saved rule: C:\Program Files\Adobe, 266 programs,
  allowed to reach the internet
Windows has 266 rules, one for each program file.
The background service covers new programs in this folder by itself.
```

Sources of each fact:

- The path,
  folder check,
  per-program Windows rule need,
  one-time walk,
  count,
  and saved rule:
  the same sources as E2 blocking a folder.
- `Allowed` and `Windows has 266 rules`:
  read-back of the allow rules through the firewall API and the saved-rules file.
- The service coverage line:
  the installed service state and its filesystem notification design.

#### E2 a new program appears in a folder

Nobody types a command and no notification appears.
The background service receives a filesystem notification for the new file,
checks that it is a finished Windows executable,
adds the path to the saved folder rule,
and adds one Windows rule for it with the folder rule's action and scope.
The person then types `wfwc rules adobe`.

```text
Rule kept by wfwc for C:\Program Files\Adobe:
  267 programs, blocked from the internet
  Windows has one rule for each program file.
  Newest program: C:\Program Files\Adobe\Acrobat\AcroTray.exe
```

Sources of each fact:

- `Rule kept by wfwc` and `267 programs`:
  the saved rule's folder membership after the service added the new file.
- `blocked from the internet`:
  the saved rule's action and direction fields.
- `Windows has one rule for each program file`:
  a read-back count of the Windows rules matching the saved rule.
- `Newest program`:
  the single newest path stored on the saved rule when the service adds a file.
  The path is one field,
  not a history list.
- No notification and automatic coverage:
  the service's notification rule and filesystem notification design.
- The service's check of the new file:
  the file header check and the file system event.

#### E2 one program inside a folder differs

The folder rule from the blocking screen covers `C:\Program Files\Adobe` and blocks internet.
The person types `wfwc allow "C:\Program Files\Adobe\Acrobat\Acrobat.exe" internet`.

```text
C:\Program Files\Adobe\Acrobat\Acrobat.exe is inside a saved rule for:
  C:\Program Files\Adobe, blocked from the internet

A rule for this file takes precedence over the folder that contains it.
Allow Acrobat.exe to reach the internet with its own saved rule?
[Enter] yes   [n] no
```

After Enter and Windows' permission window,
wfwc shows:

```text
Allowed Acrobat.exe to reach the internet with its own saved rule.
Saved rule for C:\Program Files\Adobe:
  265 programs, blocked from the internet
  not covered by this rule: C:\Program Files\Adobe\Acrobat\Acrobat.exe
    it has its own saved rule: allowed to reach the internet
```

Sources of each fact:

- That the file is inside the folder rule:
  the file path lies under the folder path of a saved rule.
- The folder's action and scope:
  the saved rule's fields.
- Precedence of a file rule over the folder that contains it:
  wfwc's rule coverage order.
- `Allowed` and the saved file rule:
  read-back of the saved-rules file after wfwc removed the file
  from the folder rule's membership and saved a rule for that file.
- `265 programs`:
  the folder rule's membership count after removing that file.
- `not covered by this rule` and `it has its own saved rule`:
  the folder rule's membership and the file rule's fields.
- The Windows rules:
  read-back of the removed folder rule for that file and the added file rule
  through the firewall API.

#### E2 a folder with hundreds of programs

The person types `wfwc rules "Program Files"`.

```text
C:\Program Files\Adobe
  266 programs, blocked from the internet
  kept by wfwc; Windows has one rule for each program file.
C:\Program Files\ShareX\ShareX.exe
  blocked from the internet
```

Sources of each fact:

- The folder row and the file row in one list:
  the saved-rules file and the Windows rules read through the firewall API,
  with one saved folder rule shown as one row and file rules shown on their own rows.
- `266 programs`,
  `kept by wfwc`,
  and `Windows has one rule for each program file`:
  the saved rule's
  folder membership and the matching Windows rule count from the read.
- `blocked from the internet`:
  the saved rule's action and direction fields.
- No folder walk in this command:
  wfwc reads saved rules and Windows rules only.
  Reading all 2483 rules measured 281 ms,
  and the folder walk happens only when the folder rule is added.

## What each design is bad at

### E1 weaknesses

- It has no record of a person's decision outside the Windows rules.
  A rule deleted in another tool takes the decision and its update following with it,
  and wfwc cannot say what the person once decided.
- Update following lives in the rule's metadata.
  Another tool that rewrites the rule can break following without any screen explaining it.
- The front door lists refusals only.
  A block like the Acrobat block is easy to forget because the program never appears in `wfwc`.
- A folder rule is rebuilt from metadata spread across its Windows rules.
  If someone deletes one of those Windows rules in another tool,
  E1 can show a smaller count,
  but cannot know a program is missing without the 12.5 second folder walk it refuses to do in everyday commands.
- Changing a Windows rule still exposes one more concept than adding one:
  the person must understand that a Windows rule and a wfwc rule are changed the same way.

### E2 weaknesses

- It keeps two records that can disagree.
  A stopped service,
  a rule changed in another tool,
  or a Windows update can leave a saved rule and its Windows rule out of step.
  Every screen then has to explain the difference and ask before repairing it.
- The saved-rules file is a second security-sensitive file under `%ProgramData%\wfwc`.
  It needs the same protected permissions as the service configuration.
- Two kinds of change exist:
  a saved rule change also moves Windows rules,
  while an edit to a Windows rule or another program's rule moves no saved rule.
  A person who edits a Windows rule may expect a saved rule to appear.
- Undo must restore the saved rule and the Windows rules within one minute.
  A service update during that minute makes what "the last change" means harder to keep clean.
- The saved rules add a copy that must stay in step with every manual Windows rule change.
  Reading 2483 rules in 281 ms makes the check cheap,
  but the explanation of any mismatch still costs screen space.

### Shared weaknesses

- Telling truly identical same-named Windows rules apart depends on the firewall management provider's `InstanceID`.
  A Windows version where that provider refuses access would leave only visible fields to choose by.
- The refusal log covers only what Windows recorded while audit failure recording was on.
  A refusal from before setup or while recording was off cannot be shown.
- Reading the refusal log and changing rules still need permission,
  so every changing command has Windows' own interruption.
- The folder walk at add time is slow for a large folder,
  measured at 12.5 seconds for 266 programs,
  and the progress screen can only show the count after the walk finds it.
- A notification answer is applied by the administrator service,
  so trust rests on the notification window and pipe protections described for it.

## Which one I would pick

I would pick **E2**.
Folder coverage is now a main feature,
and its hard part is not making rules,
which reading 2483 rules in 281 ms makes cheap,
but knowing which programs a folder rule should cover without walking the folder again.
E2 keeps that membership from the single 12.5 second walk at add time,
so everyday commands never walk the folder and can still spot a missing Windows rule within the 281 ms rule read.
E1 is simpler because Windows rules are its only truth,
but it cannot tell that a program dropped out of a folder rule without another full folder walk.
E2's two records can disagree,
and the design turns that into an explicit screen rather than a silent repair,
which keeps the honesty the owner asked for.

## What I could not decide

- Whether editing a single rule by its `InstanceID` works through the WMI provider without
  PowerShell on the owner's Windows build.
  The screens assume it does for the identical-rule case and for exact read-back.
- Whether the service should take new folder programs from filesystem notifications,
  from the refusal log,
  or from a slow periodic folder check in addition to both.
  The measured cost says everyday commands must not walk folders,
  and choosing the service mix is an implementation measurement.
- Whether `internet` allow rules should cover all network profiles or only the current kind of network.
  The screens say all networks because the refusal was outgoing.
- How often the slow service folder check should run without measuring its cost on a large folder,
  since the 12.5 second walk is the cost that must stay out of everyday commands.
- Whether the notification window should be a Windows toast notification with its own button support,
  or a service-drawn non-activating window,
  depending on what keeps the button answers and the user interface privilege isolation on the owner's Windows build.
