# Building wfwc to design G

[Design G](windows-firewall-wfwc-design-round-2026-12-22/design-g.md) is what gets built.
The owner accepted it on 2026-12-22.
This page says in what order,
and how each piece is shown to work.

## How it differs from the two builds that failed

- One small piece at a time.
  The next one starts when the last one was run,
  not only compiled.
- What the person sees is written first,
  as the exact screens of design G,
  and tests compare against them.
- Everything that is not Windows itself lives in a crate that is tested on Linux.
- The program on the owner's PC is replaced only when the owner says so.

## Pieces, in order

1.  **The rule.**
    A new crate,
    `package/windows-firewall/rule-core-rust`,
    without any Windows code.
    One kind of rule for a program,
    a folder or a port.
    Which rule wins,
    exceptions in a folder,
    answers that end,
    following an update,
    and which Windows rules must exist for a set of rules.
    Shown by:
    tests on Linux.
2.  **Finding what a word means.**
    Numbers,
    file names,
    paths and folders to exact files,
    from refused programs,
    running programs,
    App Paths and Start menu shortcuts.
    Same crate,
    with the sources passed in.
    Shown by:
    tests with the names measured on the owner's PC.
3.  **The screens.**
    One place that writes all text,
    in the same crate.
    Shown by:
    every screen of the recording as a test.
4.  **Windows.**
    Reading and changing rules,
    signatures,
    the refusal log and listening programs,
    taken from `core-rust` where it works today.
    Shown by:
    tests on a real Windows.
5.  **The commands and the service.**
    The service keeps folders and updates covered,
    removes answers that ended,
    and gives the signed-in person the list without a permission window.
    Shown by:
    the situations of the second brief on a real Windows.
6.  **The pop-up**,
    in Slint.
    Shown by:
    the fake click test of design G,
    on Windows 11 too.
7.  **Taking over.**
    Existing folder rules are read once and kept.
    Then the old code goes.
    The old version has the same service name,
    program folder,
    file names and data folder,
    so the new one takes its place and cannot stand beside it.
    Its folders are in `%ProgramData%\wfwc\watches.json`,
    its Windows rules carry the group `wfwc`,
    a name with an id of twelve hex digits,
    and JSON in the description that names the folder's id.
    To be taken over:
    folders that let their programs go out,
    single programs,
    and folders that are not there right now.
    Rules tied to a Windows service have no answer in the new version;
    they stay as they are and are named.
    New rules are added before old ones go,
    so nothing loses its connection in between.
    Until this is built,
    the new version refuses to install over the old one.
    Shown by:
    a copy of the owner's rules,
    before anything touches the PC.

## State

- Pieces 1,
  2 and 3 are written,
  on branch `feat/windows-firewall-rule-core`:
  128 tests pass on Linux.
  The 94 tests of pieces 1 and 2 also passed on Windows Server 2025;
  the screens were not run there yet.
  Both were sent back once:
  piece 1 for six faults,
  among them blocks that went missing,
  piece 2 because a short answer erased a lasting one and three versions of Junie were three choices.
- Piece 3 differs from the approved recording in two places,
  so that every question shows the full path:
  blocking a folder names the folder,
  and undoing an answer shows the program's path.
  Screens the recording does not show have their words in the crate's `testdata/further-screens.txt`.
- Piece 4 is written on branch `feat/windows-firewall-windows-access`:
  69 of its tests passed on Windows Server 2025.
  It was sent back:
  a change that fails halfway was not taken back,
  rules for programs behind a folder link would do nothing,
  and its speed was measured only with few rules.
  Those are mended.
- Speed on Windows Server 2025 with about 2000 rules:
  reading all takes 61 ms,
  adding one about 3 ms,
  searching `C:\Windows` for programs about 0.5 s.
  Removing one through the firewall's own interface took 100 ms,
  too slow for a folder.
  `netsh advfirewall firewall delete rule name=` removes all rules of one name at once,
  266 in 0.6 s,
  so all rules of one answer get one name with an id in it.
  With that,
  blocking a folder of 266 programs takes 1.2 s,
  changing it to allowed or undoing that 1.7 s.
  Two dangers were found by reading and are gone:
  rules of others changed in the same second were undone,
  and commands for `netsh` went through a file that other users could swap.
- Piece 5 has two halves.
  The service comes first:
  it alone changes anything,
  answers questions from whoever is signed in,
  and takes changes only from administrators with raised rights.
  The commands follow.
- The service is written and worked in the tests on Windows Server 2025:
  a folder of 266 programs was blocked,
  a new program in it was covered,
  answers ended on time and after a restart,
  updates by the same signer kept their answer,
  and it repaired itself after being killed.
  With 49 folders it used 0.2 percent of one processor core and 16 MB while idle.
  It was sent back after reading its code:
  it trusted folders every user can write to,
  clients that never read could lock others out,
  a slow folder search was reported as a failure,
  and today's refusals were counted again at each start.
  Those are mended.
  A second reading sent it back again:
  installing over an existing installation deleted all answers,
  a part of a folder that could not be read lost its rules,
  a counter could lock a person out,
  and with 49 folders holding 2009 programs it used 1.7 percent of a core while idle.
  Those are mended too:
  installing again keeps all answers,
  and idle it uses 0.25 percent of a core.
  A third reading is mended as well:
  answers end on time after sleep,
  nobody can lock others out,
  a block works both ways (266 programs in about a second),
  and it refuses to install over the older version.
  The service is finished but for what the next two pieces add.
- Joining the pop-up to the service is being built on branch `feat/windows-firewall-pop-up-in-service`,
  taking over the older version on `feat/windows-firewall-take-over-older`.
- `wfwc open` lets visitors in,
  and only then:
  shown on 2026-12-23 with a connection from outside the test machine.
  It got in with the firewall off,
  not before `wfwc open`,
  in after it,
  not on a public network,
  and not after `wfwc undo` or after deleting the rule.
  A program that Windows runs in the background is named too,
  with the service it belongs to,
  because the service of `wfwc` may ask Windows for it and an ordinary person may not.
  That nothing is waiting is said only when nothing is.
- The commands are written on branch `feat/windows-firewall-commands` and ran on Windows Server 2025 in a raised console.
  They are being mended after looking at their pictures:
  they said "Done" while Windows Firewall was switched off,
  the list hid the file name behind the maker's product name,
  and some sentences were untrue where Windows lets programs out by default.
  Setting up may switch the firewall on,
  after asking.
  There is no `wfwc setup` any more:
  `wfwc` offers to set itself up on the first run,
  and again when something is broken.
  A second look at pictures:
  names,
  sentences and `doctor` are good,
  but setting up on the first run failed each time
  and said "nothing was changed" although programs and service were in place.
  That is mended:
  five first runs in a row worked from nothing,
  in about a second each.
  The permission window of Windows was looked at on the image `windows-desktop` of `mvm` (on `main` since `e0d9a09cd12`):
  one window for the first run together with the first change,
  and one for each later change.
  Saying no or closing it changes nothing and says so.
  It calls `wfwc.exe` an app from an unknown publisher,
  because it is not signed.
  The console and its raised part talk through one private pipe now:
  the hand-over by files before it broke the first run,
  and another program of the same person could step in between.
  Shown again on a machine that never had `wfwc`,
  and by an ordinary person with an administrator's password.
  The commands are finished at `d932f3e715c` until the parts are joined.
- The commands,
  the window and the service's own taking over are in one tree
  on branch `feat/windows-firewall-joined-wfwc` since 2026-12-23.
  Seen on the test machine with `C:\` as Windows sets it:
  the first run,
  a question answered in the window,
  `wfwc undo` taking that answer back and the program being asked about again,
  undo typed after 57 seconds with the permission window in between,
  and `wfwc doctor` noticing a missing `wfwc-popup.exe`.
  `wfwc doctor` is added:
  it checks everything `wfwc` depends on,
  changes nothing,
  and names the command that mends a trouble.
  It shares its checks with setting up.
- The window of piece 6 is written on branch `feat/windows-firewall-pop-up`:
  it opens in under 0.1 s,
  uses 19 MB,
  never took the keyboard,
  took real clicks and refused fake ones.
  It was sent back once and mended:
  its choices name the port or address,
  a click counts only after a second on screen
  and when the pointer really moved to the button,
  and it works when the system account starts it in the person's session.
  Shown in 100 of 100 starts,
  99 of them within a second.
  It can be answered by touch and pen;
  a real finger was not shown.
  It asks only about programs going out;
  visitors stay in the list of `wfwc`.
  The service itself starts it,
  so questions for it do not go through the channel other programs can read.
- The service starts the window of piece 6 by itself,
  on branch `feat/windows-firewall-pop-up-in-service`.
  Seen on the test machine:
  the question,
  two programs one after the other,
  asking again after 30 seconds,
  and Windows' permission window where it is needed.
  The branch was read and looked at,
  and is finished at `9062f34c738` until the parts are joined.
  The permission window opens about 0.2 s after the click,
  and a 500 MB program seen for the first time no longer holds the service up:
  it answers others within 0.12 s,
  while the question for that program itself comes after about 12 s.
  When a person opens the notifications of Windows,
  they cover the window;
  it is there again when they close them.
- Undo takes back only what the person changed,
  and counts the minute until the person typed `wfwc undo`.
  Both are in the service on that branch;
  the command has to send that moment.
- Seen again on Windows on 2026-12-23,
  because the window's code changed after it was first seen:
  a locked screen shows nothing of the window and ends the question;
  the program stays stopped and is asked about when it tries again.
  Signing out leaves no window behind.
  An ordinary person gets no window,
  because they may not decide,
  and finds the program in the list of `wfwc`.
  `wfwc undo` works from another terminal,
  and for an ordinary person with an administrator's password.
  Over a full-screen program the window takes no key and can be answered;
  two programs are asked about one after the other;
  a stopped service takes the window away without claiming an answer;
  and what is typed elsewhere never lands in it.
  When the window opens right under the pointer,
  its button looks dim until the pointer has moved,
  and then the click counts.
  Look and click come from one decision since `268de89c4b1`;
  before that a button looked ready and ignored the click.
- What a question says beforehand is what is so afterwards:
  the sentences of `wfwc undo`,
  of deleting and of deciding about a folder look at what else is decided,
  at the other rules of Windows and at what Windows does with a program nobody decided on.
  Found on 2026-12-23,
  when "It will be allowed again" stood there although Windows blocks by default.
  The accepted screens did not have to change for it.
- After a yes `wfwc` takes the older version's place by itself,
  with a line that counts on,
  in the joined branch since 2026-12-23.
  The offer before it says what is kept,
  what is left alone and how long it takes,
  and asks one question.
  Switching on the firewall keeps a question of its own.
  Windows asks for permission once.
  The part with administrator rights starts only the service program the person saw,
  which it knows by its SHA-256.
  The service program says in a line of its own how it ended,
  and `wfwc` calls an ending without that line unknown.
  While the place is being taken,
  the marker in the program folder holds another text than afterwards,
  so a healthy `wfwc` starts no second program to look.
- Tried on Windows Server 2025 on 2026-12-23,
  with the programs of `4a2beab5055`:
  - Taking over 49 folders and 2009 rules:
    a program that was allowed stayed connected,
    and one that was blocked got out in none of 1818 tries.
  - After a restart soon after the start,
    a closed terminal and Ctrl+C,
    `wfwc` recognised the half-done state and finished it after one yes.
  - Refusing the permission,
    or not answering it,
    changes nothing.
  - `wfwc undo` did what it had said before for programs,
    folders,
    decisions and rules of Windows,
    in both settings of Windows.
  - A program copied into a blocked folder was blocked within a second.
  - `wfwc` and `wfwc rules` took 70 to 100 ms.
  - Microsoft Defender had nothing to say about any of the three programs.
- Taking over was tried a second time on 2026-12-23,
  with the programs of `2ca5c98ef06` on Windows Server 2025.
  What a person meets there works:
  an ordinary person with an administrator's password,
  a script without a terminal,
  one more folder between the offer and the yes,
  an exchanged program,
  and a start by double click.
  The numbers in the offer,
  at the end and in `wfwc rules` agree,
  and a new program in a folder that was taken over gets its decision within a second.
  Faults found there and mended in the joined branch:
  - The counting line stood at "0 of 1856" for over a minute.
    Old rules are now removed in portions,
    and the count moves about every second.
  - Doctor promised a repair for five folders that no longer exist.
    A folder without programs needs no rule.
  - A new terminal did not know the word `wfwc` when the older version had put its folder on PATH.
    Setting up now tells the desktop in every case.
  - Undoing a deleted decision said "Done."
    a second or two before its Windows rule was there,
    because the service had forgotten the program.
    It now knows it for as long as undo is possible.
    Windows itself is not slow:
    a new rule held for the first try in 72 of 72 changes,
    with 2000 rules and a slow query running too.
- The new parts had lost a protection of the older ones:
  a link in a decided folder that leads into the folder of Windows,
  or to a whole drive,
  is not followed.
  Otherwise blocking the folder would block Windows' own programs.
- Being mended since 2026-12-23,
  each on a branch of its own:
  - a taking over that a restart cuts off near its end,
    or that fails:
    it must stop where it is while Windows shuts down,
    name the step that failed with its reason,
    name the program to start with its path,
    and leave the folders as they were;
  - sentences about folders,
    deleting and undo;
  - a pop-up that asked about a program which a rule of Windows blocks.
- Left to try with the programs of the last build:
  going back that fails too,
  an older service that was stopped before,
  whether kept decisions come back after setting up again,
  removal from Installed apps with everything deleted,
  an ordinary person who removes `wfwc`,
  and a real visitor through an opened port.
  QEMU can let one in:
  `hostfwd_add` in the monitor of the guest.
- `wfwc rules` says why the taking over left an old rule alone,
  and `wfwc rules left alone` lists them all,
  grouped by reason.
  Both are in the joined branch since 2026-12-23.
  The reasons come from the service,
  which believes only a report that administrators own.
  `wfwc rules` shows the person's own decisions first since `547ef56f9f5`,
  and what nobody answered as a short group with the newest on top.
- A block stops visitors too,
  not only going out,
  because the person is told that the program cannot use the internet.
- For piece 5:
  a failed change says "nothing was changed",
  so a change that fails halfway has to be taken back first.
- "Until the PC restarts" is recognised by the number Windows gives each start.
  Measured on Windows Server 2025 on 2026-12-22:
  `BootId` under `HKLM\SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters`
  was 4,
  then 5,
  then 6 over two restarts,
  and stayed the same when the clock was moved by an hour.
  The start time worked out from the clock moved with it.
  Not tried:
  Windows 11,
  and a shutdown with fast startup,
  which Windows does not treat as a full restart.
- A refused program is known to a listener about a second later:
  twelve tries took between 1005 and 1364 ms from the attempt to the event,
  on the same machine.
  That is soon enough for the pop-up,
  and it needs no repeated reading of the log.
- Taking over is written on branch `feat/windows-firewall-take-over-older`,
  was sent back twice,
  and is finished at `718c222148c` until the parts are joined.
  Shown on the test machine:
  49 folders and 2013 old rules taken over in about 95 s,
  a kill in each phase was taken up again,
  and going back works in 18 s.
  Found while reading it:
  - The new service refuses to start on an ordinary PC,
    because it takes two rights that Windows itself sets on `C:\` for a danger.
    One only allows reading,
    the other only counts for what is made inside.
    The owner's PC has both.
    All three runs of 2026-12-22 had changed `C:\` on their test machines to get past it,
    so whatever they showed there has to be shown again with the mended service.
  - The record of an unfinished take-over was believed without checking who wrote it.
  - A restart of the PC in the middle would have started the older service again.
  All three are mended and were shown on 2026-12-23 at `ab5c24661f3`:
  setting up and taking over with `C:\` as Windows sets it and as the owner's PC has it,
  the made-up record refused or put aside,
    and a real restart in each of the five steps where the older service is stopped.
  The numbers come in under a second now,
    taking over takes 80 to 95 s,
    and going back 10 to 25 s.
  A blocked program never got through meanwhile:
    1933 tries during three take-overs and three ways back.
  An allowed one reached a listener on the host in all of 1924 tries.
  To an address on the internet it timed out in 4 of 1806 tries,
    and in 8 of 1917 without any take-over,
  so the taking over is not what fails there.
  Looking at what a take-over would do changes nothing any more,
    and an ordinary person may do it.
- Signing `wfwc.exe` is settled by [the decision for the desktop app](../decision/desktop-app-code-signing.md):
  as the registered organization,
  never with the maintainer's name,
  with the certificate bought later,
  and with the signing setup that `package/music-player/desktop-app` has.
  One certificate serves both programs.
  Until then `wfwc` goes out unsigned,
  as the desktop app does,
  and its README says why Windows calls the publisher unknown.
  Free signing by SignPath Foundation is not open to us yet,
  because it asks for proof of wide use;
  the decision says more.
- Removing `wfwc` is being built since 2026-12-23 on branch `feat/windows-firewall-uninstall`:
  an entry in Installed apps and the command `wfwc uninstall`,
  with one question about the decisions.
  Both work on the test machine,
  also for an ordinary person.
  It is merged into the joined branch at `7f30d8d8699`.
- Nothing that runs with an administrator's rights may believe what an ordinary person could have written.
  The kept decisions,
  the mark of a removal that was cut off and the note about recording
  therefore stand in `HKLM\SOFTWARE\wfwc`,
  which only administrators can write to and which goes with the last value in it.
  They lay directly in `C:\ProgramData` first,
  where every user may create files;
  tests on Windows showed on 2026-12-23 that decisions planted there were believed,
  and that they are not any more.
  The part with raised rights takes no path to delete from the part without,
  and asks Windows for its folders instead of variables that a person can set.
- The README of `wfwc` gets a true video of its window and commands,
  made by the session that records every README:
  [Terminal recordings in every CLI README](terminal-recordings-in-every-cli-readme.md).
  Once `wfwc` is settled and on `main`,
  that session needs two answers from here:
  how to put the built program into a fresh `windows-desktop` guest that has no network,
  and which three or four moments a new user should see.
  Its guests are named `readme-win-rec-*` and are not ours to stop.

## Testing on Windows

The throwaway Windows machine may be started whenever a piece needs it,
for `wfwc` only.
The owner said so on 2026-12-22:
"Yes,
for wfwc (Recommended)".
`mvm --backend libvirt create --image windows <name>` starts one in about ten seconds.
Its firewall is off at first and has to be switched on:
`Set-NetFirewallProfile -All -Enabled True`.
It has no ordinary user either;
the pop-up test made one and signed it in.
Programs for it are built in a CachyOS container with `mingw-w64-gcc` for `x86_64-pc-windows-gnu`.
