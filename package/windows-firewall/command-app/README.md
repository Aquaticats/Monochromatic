# windows-firewall command app

The commands a person types,
`wfwc`,
of piece 5
([the build plan](../../../doc/planning/windows-firewall-wfwc-build-of-design-g.md)),
with their decisions kept apart from everything that touches Windows.

## The commands

- `wfwc` shows what was stopped today,
  most refused first,
  and is most often the first command.
  It groups programs nothing allows yet apart from programs a rule blocks,
  names the blocking rule with `wfwc rules <rule>`,
  and says when a policy of whoever manages the PC set that rule.
- `wfwc allow <what>` lets a program,
  a folder or a numbered line of the last shown list use the internet.
- `wfwc block <what>` keeps a program,
  a folder or a numbered line of the last shown list off the internet.
- `wfwc open <port>` lets friends at home reach a server on this PC,
  names the waiting program with its full path even when the system account or another person runs it,
  names which Windows service a listening `svchost.exe` runs when Windows tells it,
  says a program is waiting when Windows does not tell its name,
  and names the rule that still blocks it.
- `wfwc rules [words]` shows your own answers first,
  then the newest blocked answers nobody gave in one compact group with one sentence that says they end when the PC restarts.
  A row names how many older ones exist,
  and `wfwc rules <words>` finds both kinds,
  and finds rules of Windows and other programs by their name or by the program they are about,
  with rules whose name fits first;
  without answers nobody gave,
  the screen is unchanged.
  A visitors rule names its waiting program through the service,
  including a Windows service for `svchost.exe` when Windows tells it,
  and says when Windows does not name the waiting program.
  Deleting one of your own program or folder decisions names a rule of Windows or another program
  that still keeps a program off the internet or lets it out.
  A rule or folder this wfwc left as it was shows one short line with the reason,
  and the end of `wfwc rules` says how many folders and how many rules there are apart and names `wfwc rules left alone`.
  `wfwc rules left alone` groups the kept rules by reason with counts,
  numbers the shown rules so one can be changed or deleted there,
  and shows folder commands with the folder path.
- `wfwc undo` takes back your last change,
  from a command or from the pop-up window,
  from any terminal,
  for one minute.
  Its confirmation says what truly follows:
  the earlier decision with its action and how long it lasts again,
  what Windows does when nobody has decided after removing an allow or a block,
  what a rule of Windows or another program still decides afterwards,
  what a changed or deleted decision or rule of Windows lets its program or visitors do again and for how long,
  or the rule of Windows that still blocks a restored allow,
  what its programs do when a folder is undone,
  what another rule still lets visitors in on an undone port,
  while an older record says a sentence true in every case.
- `wfwc doctor` checks that everything works and says what to do if not;
  it changes nothing and needs no raised rights.
- `wfwc uninstall` removes wfwc and asks once whether your decisions stay in Windows Firewall or go too.

Started by a double click or from the Run box,
`wfwc` has a window of its own and waits for Enter before it closes,
so that its last sentence can be read.
With `--yes` it does not wait,
because a script has nobody to press a key.

`<what>` is a number from the list last shown,
a file name,
a full path or a folder.
Programs and folders go through the same commands and the same list.

## Setting up on first run

There is no `setup` command.
When the background service is missing,
stopped,
or another version than this `wfwc`,
any command offers to set it up first:
one sentence why,
the steps,
and one question.
After `y` and success it goes on with what was typed.
Enter leaves everything unchanged and says `wfwc` will offer this again,
with exit code 1.
`wfwc doctor` never offers setup.

Setup puts `wfwc.exe`,
`wfwc-svc.exe` and `wfwc-popup.exe` into `C:\Program Files\wfwc`,
which ordinary users cannot write to,
installs and starts the service,
remembers what Windows stops,
puts `wfwc` on the path,
and offers to switch Windows Firewall on when it is off for any network.
Switching the firewall on is one step the person may decline while the rest still happens,
and it names every off profile and switches every off profile on,
except a profile that a policy of whoever manages the PC keeps off,
which stays off and is named.
When the service works and something else is missing,
every command says so in its first line,
and only bare `wfwc` offers to mend it after its list.
A mend offers only the missing items,
reports only the items it did,
and keeps the long first-setup end screen for a first setup.

An older `wfwc` on the PC shares the service name,
folder,
file names and data folder,
so it cannot stand beside this one.
Any command except `doctor` that meets an older `wfwc`,
shows one screen with one question,
as described under taking over an older `wfwc`.

## Taking over an older wfwc

The offer reads the numbers of `wfwc-svc.exe takeover-plan`.
Before its one question the person reads how many folders and programs with a decision are kept,
how many rules stay in Windows as they are,
how long it takes for the rules at hand,
that their programs stay connected meanwhile,
and that the older version comes back by itself when something fails.
The same screen lists what setup does besides the taking over.
A person without raised rights also reads that an administrator is needed.
A watch list others can change,
a made-up record and another program under the `wfwc` service name
are explained in plain words with what to do and no question;
the same holds for what the plan could not read.
A take-over begun and not finished is named as half done and asks to go on,
and `wfwc doctor` reports it and names `wfwc`.
A record putting the older version back says so in its own plan field:
`wfwc` says the older version is still being put back and asks once whether to finish it.
After yes one permission window opens,
the put-back line counts on and the looked-up state is named:
when the older version runs again that is a success screen and no failure.
The same command then makes the ordinary offer,
with `--yes` taking it without a question and without a terminal saying what `--yes` does.
An ordinary person sees that an administrator is needed,
`wfwc doctor` names the put-back state first and each dependent check `not checked` with that cause,
and failures say `Type wfwc again to finish putting it back` instead of naming a service rollback command.
A put-back is a success only when the older version is as it was before the take-over,
running if it ran and stopped if it was stopped;
other looked-up states end on the put-back failure screen with what is so and what to do.
No changes nothing,
says the older `wfwc` goes on working and asks again on the next command.
Without a terminal the screen says what `wfwc --yes` would do and nothing is changed.
After yes the confirmed setup plan holds `SetupStep::TakeOverOlder` with the numbers the person saw,
the checked bytes of `wfwc-svc.exe` and the setup steps that follow it.
The whole boosted run uses one Windows permission window.
The raised part refuses when `takeover-plan` no longer matches the numbers the person saw,
when the service program's SHA-256 bytes differ from the checked fingerprint,
or when it cannot hold the service program read-only or start the child in a kill-on-close job.
A healthy install carries `wfwc.layout` with `design-g` and starts no second program for setup;
only the take-over marker text `design-g-taking-over` makes setup read the plan closer,
and a cut between a done record and the final marker is finished by the next run.
Replacing the marker renames a temporary file over it without deleting the old marker first.
The raised part runs `wfwc-svc.exe takeover --yes --progress json` from the locked program path,
with no input and its output parsed line by line.
It goes by the service's structured ending line,
never by words in error text,
and a run that prints no ending line ends on the unknown-ending screen.
With a terminal one line counts in place in the person's words,
such as `Step 4 of 8: Moving your rules: 1200 of 1906`
or `Step 8 of 8: Waiting for the new background service to start: 5 of 120 seconds`,
and a quiet step shows a still-working line after two seconds;
for a PC with no older version the quiet line says `Still setting up wfwc ...`.
Without a terminal and with `--yes` the same progress prints as plain lines without a question,
with rule milestones at the start,
the end and every 500 rules.
The offer and the end name kept and left-alone folders and rules apart,
and `wfwc doctor` reports one older-wfwc cause first with what to do,
leaving dependent checks `not checked` with that reason for an untouched,
half-done or putting-back older version.
The done screen names what is kept,
what is left alone with folders and rules apart and what the person can type now,
then what was typed goes on.
A failure names the forward step that failed,
even after rollback printed its own counting lines,
and below it a `Why:` line names the file or service and what to do in plain words,
such as an open file,
its holder programs when the restart manager gives them,
or what Windows said for an unforeseen error;
it also says whether the older version is running again,
looked up from the running service,
its program bytes and the kept `.older-wfwc` file rather than assumed.
While Windows is shutting down a step failure stops at the saved step and puts nothing back,
and the next `wfwc` continues with one question and one permission window.
When the older programs are back or may be back,
retry lines name the full path of the program the person started,
quoted when it has spaces and typable as-is,
including the `wfwc doctor` mend command;
where `wfwc` still starts the right program the sentence stays.
When going back failed too the screen says to type that program again to finish putting it back,
and when no ending line arrived the unknown-ending screen says how little is known and to type it again.
Closing the terminal,
pressing Ctrl+C or losing the raised part leaves the service journal resumable:
the next offer recognises the half-done take-over and asks to go on.

Decisions kept when wfwc was removed are given back to the service during setup,
and setup says how many came back.
Kept decisions and the unfinished-removal mark live only in the Windows registry key
`HKEY_LOCAL_MACHINE\SOFTWARE\wfwc`,
which ordinary users cannot change;
files with wfwc names written directly in `C:\ProgramData` by an ordinary user are ignored.
Windows itself names `ProgramData`,
Program Files and LocalAppData through its known-folder calls,
never through environment variables;
the take-over lookup and its lock check ask Windows for Program Files the same way.

## What the person can rely on

- Enter alone never changes anything;
  a change needs `y`.
- The full path is always shown before a change.
- Every path shown,
  in the stopped list,
  rules list,
  questions,
  pop-up and stored rules,
  uses the letter case Windows writes on disk without following links;
  a file that is gone keeps the path already known,
  one program's path is read from disk only once,
  and path comparisons ignore letter case.
- A number means the line the person last saw,
  even when the list changed since;
  the last list is kept per person.
- The rules list numbers only the lines it shows;
  unanswered answers kept off the screen are found by words from their path.
- Changing an answer nobody gave,
  its action or its duration,
  makes it the person's own answer again.
- Looking needs no permission window.
- A change opens Windows' own permission window once,
  for the confirmed change only.
- On a new PC the first command opens that window once:
  the raised part sets up first and then waits while the console asks the change's own question,
  and performs only what was confirmed there.
- The raised part receives what was confirmed as framed data over a private local named pipe,
  never a command line built from text,
  and checks every message again;
  an unknown field or a removal path is refused.
- The console makes that pipe before it asks Windows,
  as first instance,
  with a random name on the raised command line,
  refusing remote clients and accounts other than system and administrators.
- The console checks the connected client is the process ShellExecuteEx returned,
  and the raised part checks the pipe's server is the process that started it,
  so another program of the same person cannot feed or read the exchange.
- A "no" in that window means nothing was changed.
- In an already raised prompt no window opens.
- Rules of Windows and other programs can be found,
  changed and deleted;
  it asks first and names whose rule it is.
- Names and paths from other programs' files are escaped so no control character or direction mark reaches the terminal.
- A mistyped command or word gets the nearest real one.
- When Windows Firewall is off for any network,
  every command names every off profile first,
  and says whether this PC is on one of them or may join one later,
  because nothing decided here has any effect there;
  a profile kept off by policy is named as kept off.
- Doctor reads whether ordinary accounts can change the install folder through the same shared folder rights decision as the service.
- Doctor reports every check in the same order with its name and result,
  puts what trouble means and the command that mends it under that line,
  and ends with one sentence on how the PC stands.

## Removing wfwc

`wfwc uninstall` and the entry in Installed apps show how many decisions exist and ask once,
with `k` to keep them and `d` to delete them too;
Enter leaves wfwc installed.
The question,
confirmation and end name only the decision kinds present and only effects that are true for them:
allowed programs cut off only where Windows blocks outbound by default,
opened ports closed,
and blocked programs let out only where Windows allows outbound by default;
answers that end by themselves always go,
because nothing would end them later.
When a moved copy of the running program waits until the next start,
the end screen names that copy's path;
when no copy waits,
it says nothing about one.
Without a terminal it needs `--yes` and `--decisions keep` or `--decisions delete`.

Removal runs in one raised copy behind Windows' permission window.
It reads the service state file only from a folder that only administrators can write to,
using the same owner,
rights,
trusted-account and writing decision that the service uses from `windows-access-rust`,
and its Windows tests use disposable folders under `C:\wfwc-review-tests` rather than the real data or program folder.
It stops and removes the service,
deletes the rules it chose,
restores refusal recording,
removes the event source,
the Installed apps entry,
the machine PATH entry,
the data folder and the program folder.
Your own saved lists under LocalAppData are removed by the part without raised rights,
and the raised part never receives a folder path to delete.

The unfinished-removal mark and its saved counts are kept in `HKEY_LOCAL_MACHINE\SOFTWARE\wfwc`,
the same administrator-only key where kept decisions live,
so an ordinary user can neither stop wfwc nor choose what removal shows.
If removal is cut off,
every command says so and `wfwc uninstall` finishes it with the same counts.

With decisions deleted,
the registry key and every file of wfwc go.
With decisions kept,
only the lasting decisions stay in Windows Firewall,
and the one registry value that gives them back on a later setup stays under `HKEY_LOCAL_MACHINE\SOFTWARE\wfwc`;
the last screen names that place.
Removal also deletes old wfwc state files that earlier builds left directly in `ProgramData`,
without following links or letting them block removal.

## When output is not a terminal

- No colours and no questions.
- A change needs `--yes`,
  and without it the command says so and exits 1.
- `--yes` never switches Windows Firewall on by itself;
  it says how.
- Exit codes:
  0 for done or nothing to change,
  1 for nothing changed,
  a failure,
  or doctor finding trouble,
  2 for a mistyped command line or doctor unable to check.

## Limits

- It runs on Windows only,
  as a signed-in person;
  the background service is installed by the offered setup.
- The stopped list reads only today's refusals that Windows recorded while refusal recording was on.
- Undo works for one minute after a change,
  whether a command or the pop-up window made it,
  and both kinds of change record what undo brings back.
- A rule owned by a company policy cannot be changed here;
  the command says so.
- Taking over an older wfwc runs in the same permission window as the rest of setup,
  with one counting progress line on a terminal and plain lines in a script.
- Doctor does not write or fix anything;
  it only prints the commands that mend what it finds.
- The raised permission window comes from Windows and is shown on its own screen.
  It asks `Do you want to allow this app from an unknown publisher to make changes to your device?`
  on a yellow band at the top of the window.
  Under it are `wfwc.exe`,
  `Publisher: Unknown`,
  `File origin: Hard drive on this computer`,
  the `Yes` and `No` buttons and `Show more details`.
  The yellow band and `Unknown` are Windows saying this build is not code-signed
  and it cannot prove who made the program;
  it does not mean Windows found a virus.
  It asks once before the first setup and the first change together,
  and once for each later change.

## Building and testing

The decisions are tested on Linux without Windows or a running service:

```sh
# package/windows-firewall/command-app/
cargo nextest run
```

The Windows-only driver is built and checked for `x86_64-pc-windows-gnu`,
for example in the CachyOS container described in the windows-access crate's README.
