# Second round, designs D1 and D2 (Claude)

Written to [the second brief](brief-second-round.md).

## D1: answer the list

`wfwc` shows what was refused, numbered. The person answers by number or by file name.

```text
# D1 commands
wfwc                      what was refused, newest first
wfwc allow <what>         let a program use the internet
wfwc block <what>         keep a program off the internet
wfwc open <port>          let visitors in on a port, home network only unless asked
wfwc rules [words]        find any rule; pick one to edit or delete
wfwc undo                 take back the last change, for one minute

<what> is a number from the list, a file name such as cargo, a path, or a folder path
```

```text
# D1, 1: just wfwc
> wfwc

  Refused today. Nothing here was allowed to use the internet:

  1  cargo.exe                  655 times, last 2 minutes ago
     C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin
  2  LenovoVantageService.exe   48 times, signed by Lenovo
     C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78
  3  ShareX                     12 times
     C:\Program Files\ShareX\ShareX.exe
  4  a Windows service          91 times, Windows does not say which one
     C:\Windows\System32\svchost.exe

  Let one through:  wfwc allow 1

# D1, 2: Cargo
> wfwc allow 1

  cargo.exe may use the internet, on every network.
  C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
  Press Enter to do it, or n to stop:
  Windows asks for your permission in its own window.
  Done. Changed your mind? wfwc undo works for one minute.

# D1, 3: a friend cannot reach the server
> wfwc open 25565

  java.exe is waiting for visitors on port 25565.
  A rule named "Java" turns them away. A block beats an allow, so it has to go.

  This deletes the rule "Java" and lets your home network in on port 25565.
  Press Enter to do it, or n to stop:
  Windows asks for your permission in its own window.
  Done. The firewall lets your home network in.
  Someone outside your home also needs your router to let them in.
  Changed your mind? wfwc undo works for one minute.

# D1, 4: Acrobat
> wfwc block acrobat

  Acrobat.exe will not be able to use the internet.
  C:\Program Files\Adobe\Acrobat DC\Acrobat\Acrobat.exe
  Other Adobe programs are not affected.
  Press Enter to do it, or n to stop:
  Windows asks for your permission in its own window.
  Done. If Acrobat is open, close it and open it again to be sure.
  Changed your mind? wfwc undo works for one minute.

# D1, 5: undo, in time and too late
> wfwc undo

  20 seconds ago you blocked Acrobat.exe. This takes that back.
  Press Enter to do it, or n to stop:
  Windows asks for your permission in its own window.
  Done.

> wfwc undo

  Nothing to undo: your last change is more than a minute old.
  To change a rule by hand:  wfwc rules acrobat

# D1, 6: one of two rules with the same name
> wfwc rules "file sharing"

  1  File sharing   lets in your home network      port 445   came with Windows
  2  File sharing   lets in any public network     port 445   came with Windows

  Which one? Number, or Enter to leave: 2
  e to edit, d to delete, Enter to leave: d

  This rule came with Windows. Windows may put it back when it updates.
  Public networks can no longer reach port 445. Your home network still can.
  Press Enter to do it, or n to stop:
  Windows asks for your permission in its own window.
  Done. Changed your mind? wfwc undo works for one minute.

# D1, 7: Junie updated
> wfwc rules junie

  1  junie.exe   may use the internet   signed by JetBrains s.r.o.
     C:\Users\user\.local\share\junie\versions\4327.10\junie\junie.exe
     Moved here from 4231.2 by an update, so your answer moved with it.

# D1, 8: nothing found, several found, mistyped
> wfwc allow blender

  No program called blender was refused, is running, or is known to Windows.
  Start it once and try again, or give its full path:
    wfwc allow "C:\folder\blender.exe"

> wfwc allow cargo

  Two programs are called cargo.exe:
  1  refused 655 times today   ...\toolchains\nightly-x86_64-pc-windows-msvc\bin
  2  never refused             ...\toolchains\stable-x86_64-pc-windows-msvc\bin
  Which one? Number, or Enter to leave:

> wfwc alow 1

  There is no command "alow". Did you mean  wfwc allow 1 ?
```

## D2: one question at a time

`wfwc` asks about each refused program in turn, one sentence each, like the alerts of LuLu and Little Snitch,
but only when the person starts it. Nothing pops up.
The other commands are those of D1; only the first screen and answering differ.

```text
# D2, 1 and 2: just wfwc, then Cargo
> wfwc

  4 programs were refused today.

  cargo.exe wants to use the internet. It tried 655 times.
  C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe

  a allow   b block and stop asking   Enter decide later   q quit: a

  LenovoVantageService.exe wants to use the internet. It tried 48 times.
  C:\Program Files (x86)\Lenovo\VantageService\5.1.2610.78\LenovoVantageService.exe
  Signed by Lenovo, so your answer also covers its updates.

  a allow   b block and stop asking   Enter decide later   q quit: b

  ShareX wants to use the internet. It tried 12 times.
  C:\Program Files\ShareX\ShareX.exe

  a allow   b block and stop asking   Enter decide later   q quit: q

  Allow cargo.exe. Block LenovoVantageService.exe.
  Press Enter to do both, or n to forget them:
  Windows asks for your permission in its own window.
  Done. Changed your mind? wfwc undo takes both back, for one minute.
```

Situations 3 to 8 look as in D1.

## Where each fact comes from

- Path, count, time and port: the refusal log, through the service.
- "ShareX" without `.exe`: the product name stored in the file. Files without one show their file name.
- "Signed by": the file's signature.
- `acrobat` to its path: App Paths, after the refusal log and running programs.
- Who waits on port 25565: Windows' list of listening programs.
- "came with Windows": the rule's own group and source. Not yet checked on real rules.
- "Moved here by an update": the service, which made the new rule after checking the version part and the signer.

## What each is bad at

- D1: the long paths make the list heavy, and numbers mean nothing once the list has changed,
  so `allow 1` has to use the list the person last saw.
- D2: with many refused programs it becomes the questioning that TinyWall calls security fatigue,
  and it does not suit scripts.
- Both: blocking `Acrobat.exe` leaves Adobe's helper programs alone, which may surprise people.
- Both: a program that was never started and is unknown to Windows needs its path.

Pick: D1, because a list lets people answer only what they came for.
D2 could be a later `wfwc ask` on the same base.
