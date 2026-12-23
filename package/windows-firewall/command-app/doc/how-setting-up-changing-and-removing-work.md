# How setting up, changing and removing work

What happens behind the commands of `wfwc`,
for whoever changes this package.
What a person sees and types stands in [the README](../README.md),
how the background service works in [its own](../../service-app/README.md).

## Two parts, one with raised rights

Looking needs no rights and opens no window.
For a change `wfwc` starts itself again with raised rights,
Windows asks for permission once,
and the raised part does what was confirmed and nothing else.

- What was confirmed travels as data through a named pipe,
  never as a command line made of text.
  The raised part checks every message again
  and refuses one with an unknown field or with a path to delete.
- The console makes the pipe before it asks Windows,
  with a random name,
  and refuses remote clients and accounts other than the system and administrators.
- Each side checks that the other end is the process it started,
  or the one that started it,
  so no other program of the same person can listen or answer.
- On a new PC the raised part sets up first and waits while the console asks about the change,
  so one permission covers both.
- Folders are asked from Windows and never taken from environment variables,
  which whoever starts the program can set.

## Setting up

There is no command for it.
Every command except `doctor` offers it when the background service is missing,
stopped or of another version.
When the service works and something smaller is missing,
the first line says so,
and `wfwc` alone offers to mend it.

The steps:

- the three programs into `C:\Program Files\wfwc`,
  which only administrators can write to
- the service,
  installed and started
- the recording of refused connections
- the folder on PATH,
  and a message to the desktop so that new terminals know it
- the entry in Installed apps
- Windows Firewall switched on for every kind of network where it is off.
  This one has a question of its own,
  and `--yes` never answers it.
  Where a policy keeps it off,
  the end says for which network.

The end is a fresh look at the PC and not a list of the steps taken.
A mend lists only what it did.

The file `wfwc.layout` in the program folder says which version made it.
It is replaced by renaming,
so there is no moment without it.

## Taking over an older wfwc

The older version has the same service name,
folders and file names,
so the two cannot stand side by side.
The work is done by `wfwc-svc.exe takeover`,
and its record makes every step repeatable
([service-app](../../service-app/README.md)).

- The numbers in the offer come from `wfwc-svc.exe takeover-plan`,
  which anybody may run and which changes nothing.
- The raised part refuses when the numbers are not the same any more,
  or when `wfwc-svc.exe` is not the file that was looked at.
  It holds the file open so that nobody can exchange it,
  and starts it in a job that ends with it.
- How it ended is read from the last line of the service,
  which has a fixed form,
  and never from words in an error.
  Without such a line the screen says that the end is not known.
- What the older version is doing afterwards is looked up:
  whether its service runs,
  and with which program.
- Closing the terminal,
  Ctrl+C or a restart of the PC leaves the record as it is.
  While Windows is shutting down nothing is put back,
  and the next `wfwc` goes on after one question.
  It sees that from `wfwc.layout`,
  which says so meanwhile and which everybody can read.
  The record itself is only for administrators,
  so this question names no numbers,
  and the last screen takes them from the finished record.
- Another build of `wfwc` can go on as well.
  Then the programs of the build that began are in place,
  the end says so,
  and starting the other one again replaces them.
- When a step fails the older version is put back.
  The screen names the step and why it failed,
  for example which file is open in which program.
  Where the older programs are back,
  the word `wfwc` starts the older one,
  so the screen gives the full path of the program to start.
- In a terminal one line counts in place.
  In a script the same steps come as lines of their own.

`wfwc doctor` names an untouched,
half-done or half-undone older version first.
Checks that depend on it are `not checked` and say so.

## The numbers in the lists

`wfwc` and `wfwc rules` save the list as it was shown,
for each person on their own,
and a number means the line in that list.
The list is sorted once,
before it is saved and shown,
and nothing after that may change its order.

A rule somebody else made is changed only when all its properties are still what the person saw.

## Allowing over a blocking rule

Allowing a program finds every enabled outgoing blocking rule of Windows or another program
that decides whether that program gets out as a whole,
not one limited to a port,
address,
service,
network adapter,
Store app or account.
Before asking it names each rule,
and a rule of Windows also says that an update of Windows may bring it back.
The confirmed change carries the seen answer and every seen blocking rule,
and the service checks every rule before it stores the answer and deletes the rules as one change.
A policy rule refuses the change,
and so does one whose properties changed since the person saw it.
Undo restores every deleted rule with all its properties and the earlier answer.
A limited rule stays.
Everything else of the program gets out then,
so the rule is named under "Done."
and the command succeeds.
Allowing a folder deletes no rules;
it reports how many programs are kept blocked and names up to three rules.

## Paths and names

Paths are shown with the letters as on disk.
What Windows answered is remembered for a while,
and a path that is not there is asked for again.

A folder can hold a link to a folder elsewhere,
which is how `mise` and `scoop` lay out their programs.
A decision about the folder covers what the link leads to.
Windows names a stopped program by its real path,
so the service looks for a decision about both places
before it says that nobody decided
(`service-app/src/decisions_about_a_running_program.rs`).
Links to a whole drive or into the folder of Windows are not followed
([why](../../windows-access-rust/doc/decision/links-in-folders-are-followed.md)).

Names from other programs' files are cleaned,
so that nothing in them can move the cursor or turn the direction of the text.

## Removing

`wfwc uninstall` and the entry in Installed apps do the same.
The question names only the kinds of decisions that are there,
and what deleting them does to them in this PC's setting.

- The raised part works from a copy in `C:\ProgramData`,
  because a running program cannot delete itself.
  Windows deletes the copy at the next start,
  and the last screen names it.
- It removes the service,
  the rules that were chosen,
  the source in the event log,
  the entries in Installed apps and on PATH,
  and both folders.
  Recording refused connections goes back to what it was before `wfwc`.
- A person's own saved lists are deleted by the part without raised rights,
  and the raised part is never given a path to delete.
- Decisions with an end always go,
  because nothing would end them later.
- Kept decisions stay in Windows Firewall as rules
  and in one value under `HKEY_LOCAL_MACHINE\SOFTWARE\wfwc`,
  from which the next setting up brings them back.
- A mark and the counts stand in the same place while removing runs.
  When it is cut off,
  every command says so,
  and `wfwc uninstall` finishes it.

## Nothing an ordinary person could have written is believed

The service state,
the kept decisions and the mark of an unfinished removal lie where only administrators can write.
Before the raised part reads the state file,
it checks the rights of the folder with the same function as the service
(`folder_rights.rs` in [windows-access-rust](../../windows-access-rust/README.md)).
Files with names of `wfwc` directly in `C:\ProgramData`,
where every person may create some,
are ignored.

## Tests

What can be decided without Windows is tested on Linux through `FakeEnvironment`,
with the whole text of the screens.
The tests that need Windows use folders of their own under `C:\wfwc-review-tests`
and registry keys of their own,
never the real ones.
