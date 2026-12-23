# The three wfwc designs to show the owner

Three reviewers from different vendors ranked all nine designs:
[Muse Ember](review-by-muse-ember.md),
which wrote none of them,
[DeepSeek](review-by-deepseek.md),
which wrote the B designs,
and [Qwen](review-by-qwen.md),
which wrote the C designs.

## Rankings

- Muse Ember:
  B1,
  C1,
  B3,
  A1,
  B2,
  C2,
  C3,
  A2,
  A3.
- DeepSeek:
  C1,
  C2,
  C3,
  B1,
  B3,
  B2,
  A1,
  A3,
  A2.
- Qwen:
  B1,
  C1,
  B2,
  C3,
  B3,
  C2,
  A1,
  A2,
  A3.

Every reviewer shortlisted B1 and C1.
Muse Ember and Qwen gave the remaining place to B2,
DeepSeek gave it to C3.

## Recordings

Mock-ups of the screens,
made as asciinema recordings,
not output of a working program.
Each shows the same situations in the same order.

- [B1, one card per thing](recording/design-b1-one-card-per-thing.cast)
- [C1, say what you want](recording/design-c1-say-what-you-want.cast)
- [B2, plan first, then apply](recording/design-b2-plan-first.cast)

## Corrections made after the reviews

- Success is claimed only after checking for a competing block rule,
  and the Minecraft situation shows one.
- Lockdown names what stays working and what may stop.
- Blocking says to close and reopen the program,
  without claiming what happens to open connections.
- Two rules with one name are told apart before either is changed.
- One confirmation rule everywhere:
  Enter does it,
  except lockdown,
  which must be typed.
- After a cold read by Muse Ember as a first-time user:
  "checked" now speaks of the firewall only,
  not of a connection test,
  and the friend is one at home,
  because the shown fix covers only the home network.
- B1 always puts the name first,
  and says "internet" or "visitors" instead of leaving a direction open.
- The router limit from A1 is stated in all three.

## Not shown in the recordings

- The one-time setup,
  which would be the same in all three.
- Windows sudo switched off,
  or set to open its own window.
- A server that is not running,
  and Store apps or services that share one program file.

## Needs the owner's yes

- B2,
  if chosen:
  whether every change goes on a plan,
  or only large and dangerous ones.

## Owner's answers

- 2026-12-22,
  short questions inside a command:
  "Allow short questions".
- 2026-12-22,
  which design:
  not chosen yet.
  "I will need a lot of time to review this,
  considering it's bedtime."
  No code until the owner chooses.

## Owner's decisions about names, lockdown, enable and disable

Given 2026-12-22,
after the recordings were shown.
What holds today stands in [what the owner decided about wfwc](../../decision/windows-firewall-wfwc-what-the-owner-decided.md).

- No shipped list that pairs names with folders,
  and no asking people to type such pairs:
  "Are we going to ship name -> dir pairs?
  No,
  we're not doing that.
  And are users going to painstakingly enumerate every name -> dir pair?
  No."
- "We're not gonna ship lockdown/enable/disable."
  Read as the three commands `lockdown`,
  `enable` and `disable` of the current build.
  This replaces the turn on and off part of the earlier "Full control + undo" answer;
  edit,
  delete and undo stay.
  A blocking rule in the way is removed,
  with undo,
  instead of switched off.
  The current build cannot undo removing a rule limited to named network adapters
  (`cli/src/cmd_change.rs`),
  and it points to `disable` there,
  so that case needs a new answer.
- 2026-12-22,
  whether setting up may switch Windows Firewall on when it is off:
  "Setup asks first (Recommended)".
  There is no command for it,
  and `wfwc` never switches it off.
- 2026-12-22:
  "There should be a doctor command."
  Asked whether it only tells or also mends:
  "Follow what our git wrapper's doctor command does."
  That one lists every check with its result and the reason,
  reports and never writes,
  prints the command that mends a thing and runs none,
  takes no options,
  and exits 0 when nothing is wrong,
  1 when it found something,
  2 when it could not check
  (`package/git-policy/cli/SPEC.md`,
  "Doctor").
- 2026-12-22:
  "My impression:
  `setup` shouldn't be a dedicated command.
  It should offer setup on first run."
  So there is no `wfwc setup`.
  The offer comes on the first run,
  and again whenever the background service is missing,
  broken or of another version.
  That the same offer also serves as the repair is our reading,
  not the owner's words.
- 2026-12-23,
  what happens to the decisions when `wfwc` is removed:
  "Ask once (Recommended)".
  Removing shows how many decisions there are and asks whether they stay in Windows or go too.
  Where Windows blocks going out by default,
  it says that deleting them cuts those programs off.
  Answers that end by themselves always go,
  because nothing would end them later.
- 2026-12-23,
  where it is removed:
  "Also a command".
  So `wfwc` stands in Installed apps in the settings of Windows,
  and there is `wfwc uninstall` for people in a terminal or connected over ssh.
  We had recommended Installed apps only.

- "We're not going to keep a changelog.
  One step undo within 1min is fine."
  So there is no list of past changes and no `undo --list`;
  `wfwc undo` takes back the last change for one minute after it was made.

- "And we need to give interactive popup/notification like OpenSnitch."
  This replaces the earlier answer "Commands only" for this one pop-up;
  everything else stays commands.

- "I was using Firewall App Blocker before because it also has folder blocking/allowing capabilities,
  but it's poorly maintained and has performance issues."
  "Firewall App Blocker also lacked watching."
  So folders are a main feature:
  allow or block a whole folder,
  cover programs that appear in it later without being asked,
  and stay fast.

- "And don't forget - we merged the dir/file rules."
  One kind of rule covers a file or a folder:
  the same commands,
  one list,
  no folder commands beside it.

- "If you need to pick a GUI toolkit,
  it has to be Slint.
  I know we only need to support Windows;
  but it's the most used and popular toolkit around this repo."

## The chosen design

[Design G](design-g.md),
accepted by the owner on 2026-12-22:
"Build it (Recommended)".
On the pop-up:
"Follow OpenSnitch semantics."
The first round's designs and their recordings are kept as records only.

### What the recordings show that cannot be built under these decisions

- "Cargo,
  the Rust package tool" (B1):
  nothing on the PC says this.
- "Minecraft server" and `wfwc serve minecraft` (all three designs,
  in their own words):
  Windows sees `java.exe` waiting on a port.
- "Cargo and its updates" (B1,
  C1):
  no source says which folder or files that means.
- "Adobe Acrobat,
  7 programs in one folder" (B1,
  C1):
  the folder comes from an install record,
  a source too unreliable to use without showing it.
- The lockdown situation (all three),
  and "switched off" for the rule "Java" (B2,
  B1).

### What the owner's PC knows by itself

Read-only probe over SSH,
2026-12-22.

- The refusal log (event 5157) gives the full path of each refused program.
  Cargo is there as `.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe`.
- That `cargo.exe` has no description,
  product,
  company or signature.
  Its file name is the only name it has.
- Install records:
  262 entries,
  94 with a folder.
  Several Adobe programs give `C:\Program Files\Adobe`,
  the folder of all of them.
  Rustup and GitHub CLI give none.
- App Paths and Start menu shortcuts lead to exact files for many desktop programs,
  Acrobat in App Paths among them.
  Neither lists Cargo.
- Updates do move programs:
  Lenovo Vantage was refused from two version folders.
- `svchost.exe` was refused too,
  and its path does not say which service it was.

### Proposed rule for names (not yet accepted)

- A name is a file name,
  matched against the PC's own records:
  refused programs first,
  then running ones,
  then App Paths and Start menu shortcuts.
- The full path found is always shown before a change.
  Several matches give a numbered choice.
- One match means one file.
  A folder is used only when the person gives that folder.
- Updates keep the answer when only the version part of the path changed and the signer is the same.
  Asking again after each update was proposed first and is withdrawn:
  it is GlassWire's best-known fault ([how other firewalls do it](how-other-firewalls-do-it.md)).
- Nothing found:
  say so,
  and say to start the program once so its refusal shows up,
  or to paste its path.

## Tell the README recordings session when the commands settle

The session named "CLI asciinema recordings in READMEs" records `package/windows-firewall/cli` last
and does not touch it before.
Once the chosen design is built and its commands have settled,
tell that session,
or note it in [its handover](../../handover/readme-terminal-recordings.md).
