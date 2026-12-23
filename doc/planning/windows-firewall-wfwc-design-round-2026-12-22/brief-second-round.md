# Brief for the second design round of wfwc

The first round's three finalists showed things no program could know.
Read [how other firewalls do it](how-other-firewalls-do-it.md)
and the section "Owner's decisions about names,
lockdown,
enable and disable" in [the shortlist](shortlist.md) first.
[The first brief](brief.md) still holds where this one says nothing else.

## Fixed by the owner

- No shipped list pairing names with programs or folders,
  and nobody types such pairs.
- No `lockdown`,
  `enable` or `disable`.
- No list of past changes.
  `undo` takes back the last change,
  for one minute after it.
- "And we need to give interactive popup/notification like OpenSnitch."
  A pop-up or notification asks about a refused program and takes the answer.
- One kind of rule,
  for a file or a folder:
  the same commands and one list.
  No separate folder commands or list.
- Allowing or blocking a whole folder is a main feature.
  Programs that appear in it later are covered by themselves,
  and it stays fast.
- Everything else is commands:
  no other window and no full-screen interface.
  Short questions inside a command are allowed.
- Windows only.
  Any rule can be edited or deleted,
  and changing one of Windows' own rules asks first.

## True on Windows

- A firewall rule names one exact program file.
  It cannot hold a wildcard,
  a folder or a signature.
- The refusal log gives the full path,
  the direction,
  the port and the other side's address.
  Reading it needs the service.
- The background service can add rules on its own,
  so it can follow updates,
  but a new version is refused until it has.
- When a pop-up appears,
  the connection has already been refused.
  Without a driver `wfwc` cannot hold it open as OpenSnitch does,
  so the program has to try again.
- A block beats an allow.
- Every change needs Windows' permission window.
- Two rules can have the same name.
- `svchost.exe` runs many services,
  and its path does not say which one was refused.

## The situations, with real data from the owner's PC

1.  Just `wfwc`.
    Refused lately:
    `C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe` 655 times (no product name,
    not signed),
    `C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe` 48 times (signed by Lenovo),
    `C:\Program Files\ShareX\ShareX.exe` 12 times (product name ShareX),
    `C:\Windows\System32\svchost.exe` 91 times.
2.  Cargo cannot reach the internet.
3.  A friend at home cannot reach the server on port 25565.
    `java.exe` is waiting on it,
    and a rule named "Java" that Windows made blocks it.
4.  Keep Acrobat off the internet.
    It was never refused,
    but Windows' own App Paths list leads to
    `C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe`.
5.  Undo within a minute,
    and undo too late.
6.  Change one of two rules both named "File sharing".
7.  Junie moved from `...\junie\versions\4231.2\junie\junie.exe` to `...\4327.10\...`,
    both signed by JetBrains.
8.  A name that matches nothing,
    a name that matches several files (`cargo.exe` exists under nightly and stable),
    and a mistyped command.

9.  Block everything under `C:\Program Files\Adobe` (266 programs),
    then a new program appears in it,
    then one program inside it has to be allowed after all.

Measured on the owner's PC,
2026-12-22:
2483 rules,
1970 of them made by `wfwc` for 49 folders.
Reading all of them takes 281 ms.
Listing the programs under `C:\Program Files\Adobe` took 12.5 seconds the first time.
So the walk through the folder is the slow part,
not the rules.

## What to deliver

Two designs that differ in their central idea,
each with its commands and the exact screen for every situation,
at most 90 columns wide.
For every fact a screen shows,
a line saying where the program gets it.
Then what each design is bad at,
and which one you would pick.
