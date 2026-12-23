# How other firewalls name programs, follow updates and talk to people

Researched 2026-12-22 for the second design round of `wfwc`.
Source code was read where it is open;
screenshots and manuals otherwise.
The owner asked for this:
"I suggest you take a look at popular firewall apps",
"Not just that - look at their general UI/UX too",
"Look at littlesnitch,
opensnitch,
netfilter,
and so on too.",
"Also check Fort Firewall,
Windows Firewall Notifier,
firewalld,
TinyWall,
Firewall App Blocker,
SnitchBox".

## What decides the name question

- A program is its file path,
  everywhere.
  Fort,
  simplewall,
  GlassWire,
  TinyWall and OpenSnitch all start from the path of the program that tried to connect.
- A readable name comes out of the file itself.
  Portmaster takes the product name stored in the program and otherwise tidies up the file name
  ([`find_windows.go`][pm-name]).
- Lists of known programs exist:
  TinyWall ships one,
  and `ufw` reads one that packages install.
  The owner has ruled this out for `wfwc`.

## What decides the update question

- **Asking again after each update is the wrong answer.**
  GlassWire does it,
  and its forum has [years of complaints][gw-forum]:
  Drive stops syncing,
  WebView2 is blocked silently,
  and the list fills with old versions.
- **simplewall added the right answer on 2026-12-20**,
  in beta 3.9.3:
  "Allow updates of %s signed by %s" ([`profile.c`][sw-pattern]).
  It keeps the whole path,
  lets only the version part of a folder name change,
  and requires the same signer.
- LuLu and Little Snitch go by signature,
  so moved and updated programs keep their rule.
  Little Snitch falls back to the path or a hash for unsigned programs ([code identity][ls-id]).

Checked against the owner's PC,
read-only:
117 programs that were refused or running,
plus every installed Junie and Cargo.
18 of them sit in a folder named after a version,
and all 18 have a valid signature,
Junie included.
Cargo is unsigned,
but its path has no version in it,
so an update stays at the same path.
Windows Firewall rules cannot check a signature,
so the background service has to check it and then add the rule for the new path.
Until it does,
the new version is refused.

## What the screens do well

- **LuLu and Little Snitch:
  one sentence and two answers.**
  "Safari is connecting to configuration.apple.com",
  then Block or Allow.
  Everything else is folded away under details.
- **OpenSnitch:
  the same sentence**,
  "curl is connecting to www.opensnitch.io on TCP port 443",
  with the path right below the name.
- **TinyWall:
  no pop-ups at all.**
  People notice when something does not work,
  then allow just that.
  Its author calls the alternative "[security fatigue][tw-features]":
  people stop reading and click allow.
- **Little Snitch's silent mode** collects undecided programs in a list to answer later.
  A list of refused programs is the same idea in a terminal.
- **`ufw`:
  short commands that read like speech**,
  such as `ufw allow 25565`.
- **`iptables-apply`** puts the old rules back unless the person confirms in time.

## What the screens do badly

- GlassWire and OpenSnitch show tables of every connection.
  A TechRadar review calls GlassWire [overwhelming][gw-review] for an average user.
- simplewall's rule window asks for protocol,
  family and direction before anything useful.
  Its auto-rule list says "Click a rule to delete it".
- simplewall's pop-ups [take the focus away from a terminal][sw-focus],
  and when its window crashes it [keeps blocking without a word][sw-silent].
- OpenSnitch's prompt offers a choice of what,
  from where and for how long,
  each with several answers,
  and it counts down while the person reads.
- OpenSnitch names rules by itself,
  up to 128 characters long,
  and the names decide the order.
- `ufw delete 1` moves every later rule up a number,
  so running it twice deletes two different rules.
- `ufw allow 25565` means incoming without saying so.
- `firewall-cmd` needs the same command twice,
  with and without `--permanent`.
- `nft` needs family,
  table,
  chain and handle before one port can be opened.

## The pop-up

The owner requires "interactive popup/notification like OpenSnitch".

- **Windows Firewall Notifier is the closest relative**:
  Windows' own firewall,
  the refusal log,
  and a pop-up.
  Allow,
  Block or Skip,
  with an attempt counter.
  Its trouble is what `wfwc` has to avoid:
  - It started one process per refused attempt;
    one user counted [three thousand][wfn-many].
  - Windows' permission window appeared [for every answer][wfn-uac].
  - Its pop-ups [took the focus away][wfn-focus] from full-screen programs,
    and kept returning for `svchost.exe` whatever was answered.
- **SnitchBox** (new,
  uses a driver) has the clearest pop-up:
  program,
  "wants to connect to",
  publisher with its signature checked,
  Deny,
  Allow,
  and "9 more alerts waiting".
  Its choice between six scopes is more than most people need.
- **Fort** opens its whole program editor as the alert,
  with tabs,
  groups and a schedule.
  Its quick buttons,
  such as allow for five minutes,
  do the real work.
- **OpenSnitch** makes its pop-up the active window,
  so it takes the keyboard.
  When its countdown ends it answers for the person.
- **TinyWall** has none by choice,
  and users [keep asking for one][tw-popup].
- **Firewall App Blocker** has none either.
  Programs are dragged into a list.
  Its command line accepts wildcards in a path;
  a user reports its table is hard to read with many programs.
  The owner used it for its folder blocking and left it because it is slow,
  poorly maintained,
  and does not notice programs added to a folder later.
- **firewalld**'s window starts with zones,
  then a list of services by name:
  the shipped name list again,
  and nothing about programs.

A Windows notification or our own window:

- Do not disturb [silences notifications][ms-dnd],
  so a refused program would go unnoticed.
- Microsoft says a program may only send clicks to windows with [equal or lower rights][ms-sendinput].
  In our test it could press Allow anyway;
  checking where a click came from stopped it
  ([measurements](design-g.md)).
- Windows has a window style that is [never made active by a click][ms-noactivate],
  so the pop-up need not take the keyboard.

So:
our own small window,
started by the service.
Tried on Windows Server 2025;
[design G](design-g.md) has the results.

## What follows for wfwc

1.  Start from what was refused,
    not from rules.
2.  One plain sentence per program,
    with the full path under it.
3.  Allow or block;
    anything finer is asked for,
    never shown first.
4.  Updates keep the answer,
    when only the version changed and the signer is the same.
5.  Numbers belong to the list last shown and are never reused for something else.
6.  Say "internet" or "visitors" when a command changes one of them.
7.  Never fail silently:
    say when the service is not running or refusals are not recorded.
8.  Ask in a pop-up when a program is refused,
    as the owner requires,
    but never take the keyboard from what the person is typing in.

[pm-name]: https://github.com/safing/portmaster/blob/f6d4471bbb13d886e4dcdcd01e38e94f25b4518f/service/profile/binmeta/find_windows.go
[sw-pattern]: https://github.com/henrypp/simplewall/blob/6847c5ce15d7f53d5c17414edcb145a345f32325/src/profile.c
[gw-forum]: https://forum.glasswire.com/t/keep-an-app-unblocked-in-the-firewall/13985
[ls-id]: https://help.obdev.at/littlesnitch6/adv-code-identity
[tw-features]: https://tinywall.pados.hu/features.php
[gw-review]: https://www.techradar.com/pro/security/glasswire-review
[wfn-many]: https://github.com/wokhan/WFN/issues/24
[wfn-uac]: https://github.com/wokhan/WFN/issues/60
[wfn-focus]: https://github.com/wokhan/WFN/issues/51
[tw-popup]: https://github.com/pylorak/TinyWall/issues/22
[ms-dnd]: https://support.microsoft.com/en-us/windows/experience/notifications-and-do-not-disturb-in-windows
[ms-sendinput]: https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput
[ms-noactivate]: https://learn.microsoft.com/en-us/windows/win32/winmsg/extended-window-styles
[sw-focus]: https://github.com/henrypp/simplewall/issues/2042
[sw-silent]: https://github.com/henrypp/simplewall/issues/2074
