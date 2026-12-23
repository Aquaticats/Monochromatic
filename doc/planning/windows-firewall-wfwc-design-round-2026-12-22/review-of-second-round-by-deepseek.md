# Review of the second wfwc design round

## Scope

Read whole:
[brief-second-round.md](brief-second-round.md),
[how-other-firewalls-do-it.md](how-other-firewalls-do-it.md),
[shortlist.md](shortlist.md),
[design-d.md](design-d.md),
[design-e.md](design-e.md),
[design-f.md](design-f.md).
Looked at `package/windows-firewall` only to check claims.
Did not read `review-*.md`.
No Windows machine was used:
every Windows statement below is a source or documentation check,
not a probe.
Line numbers are from the files as read on 2026-12-22.

## 1. Implementability

### First screen, permission and the refusal log

- **The first screen needs an administrator in every design.**
  D1 shows `Refused today. Nothing here was allowed to use the internet:` (design-d.md:25);
  D2 shows `4 programs were refused today.` (design-d.md:179);
  E1 shows `Refused in the last 7 days:` (design-e.md:271);
  E2 shows `Windows refused these programs in the last 7 days:` (design-e.md:952);
  F1 shows `Refused lately:` (design-f.md:182);
  F2 shows `Firewall is on. Service running. Refusals recorded.` (design-f.md:573).
  The refusal list reads event ID 5157 from the Security log:
  `blocked.rs:170` calls `crate::event_log::newest("Security", &query, limit)?`.
  `cli/src/cmd_status.rs:379` reads it only `if is_elevated()`,
  and `:466` otherwise prints `refused connections: wfwc blocked (asks for administrator)`.
  The service is not a way around that:
  `core-rust/src/ipc.rs:11` says
  > The pipe's DACL grants access only to `LocalSystem` and `BUILTIN\Administrators`.
  and `windows-service/src/pipe.rs:286` is
  `const PIPE_SDDL: &str = "D:P(A;;GA;;;SY)(A;;GA;;;BA)";`.
  So bare `wfwc` needs a UAC prompt or a new unprivileged read channel;
  none of the designs says which,
  > and none shows the UAC step on the first screen.

- **The elevation sequence is also missing.**
  D1 says `Windows asks for your permission in its own window.` after the plan (design-d.md:44);
  F1 says `Windows will ask permission, then wfwc checks the stored rules.` (design-f.md:201).
  Current `cli/src/main.rs:356` elevates before running the command,
  and `cli/src/args.rs:432` marks `Blocked` as `Some("reading refused connections")`.
  If `wfwc` elevates to read refusals,
  the change inside that process needs no second window;
  if it does not elevate,
  it cannot show the list.
  A plan-then-elevate sequence needs a child process or a service call,
  and no design describes it.

- **The refusal log is not watched continuously by anything today.**
  `core-rust/src/event_log.rs` uses `EvtQuery`;
  there is no `EvtSubscribe`.
  Every pop-up section assumes new refusals are noticed as they happen;
  only F admits the choice is open:
  > Service detection of new refusals,
  > by subscription or by polling the log,
  > needs a measured choice
  (design-f.md:956).
  E and D do not say how the service starts a notification for a new event.

### The pop-up

- **D and E say the service draws the window itself,
  which Session 0 forbids.**
  D says `The service starts the window with administrator rights and applies the answer itself` (design-d.md:230).
  E1 says `The notification is created by the background service as a non-activating window` (design-e.md:206);
  E2 repeats it (design-e.md:886).
  Microsoft's [Session 0 Isolation][s0] page says:
  > If a service belonging to an application throws a UI,
  > the application is waiting on the service,
  > and the UI is not displayed in the user session.
  It directs services to `CreateProcessAsUser` for complex UI.
  D names no helper,
  > no user session and no answer channel;
  E names a private pipe but no helper process or session.
  As written,
  > the window never appears on the desktop.

- **E cannot both be a window and sit in the notification area.**
  E1 says:
  > The notification stays in the Windows notification area without a countdown or a keyboard grab.
  (design-e.md:221);
  > E2 repeats it (design-e.md:902).
  A window and a notification-area toast are different mechanisms,
  and E's own open question says so:
  > Whether the notification window should be a Windows toast notification with its own button support,
  > or a service-drawn non-activating window
  (design-e.md:1557).
  The choice decides the security claim beside it:
  > The notification runs at the service's integrity level,
  > and Windows User Interface Privilege Isolation blocks lower-integrity programs from sending it input.
  (design-e.md:236).
  A shell toast is drawn by the user's shell at the user's integrity,
  and the SendInput documentation says:
  > Applications are permitted to inject input only into applications
  > that are at an equal or lesser integrity level.
  The toast also carries the Do Not Disturb silence recorded in `how-other-firewalls-do-it.md`.
  The privacy of the answer channel does not fix either problem.

- **F is right about Session 0,
  but its pipe and focus claims need work.**
  F says:
  > The service cannot draw a window in the user's session.
  > It starts a small helper in that session,
  > at a higher integrity than ordinary programs,
  > over its protected pipe.
  > Until that is proved on Windows,
  > the pop-up does not ship
  (design-f.md:76).
  That is the honest statement the other designs lack.
  But `its protected pipe` is the existing pipe with the administrator-only DACL quoted above,
  and F lists `what happens when the console user is not an administrator` as undecided (design-f.md:985-987).
  A non-admin helper cannot open that pipe;
  either a new channel with its own check is needed (as E describes),
  or the pop-up only works for administrators.
  F also says:
  > Clicking it is a deliberate act and may then focus it,
  > after which its buttons work from the keyboard.
  (design-f.md:91).
  The documented behaviour of `WS_EX_NOACTIVATE` is the opposite:
  > A top-level window created with this style does not become the foreground window when the user clicks it.
  and `To activate the window, use the SetActiveWindow or SetForegroundWindow function.`
  The helper must call an activation function on click,
  > or the keyboard path never works.

- **Who may press Allow is decided by none of them,
  and D does not describe the channel.**
  D says `Only a click answers it.` (design-d.md:221) and
  > This is a security choice for the owner:
  > whoever sits at an administrator's desk can allow a program in one click.
  (design-d.md:232).
  The service runs as LocalSystem and applies the rule itself;
  the person clicking need not be an administrator.
  That changes Windows' normal rule-change boundary,
  > where the CLI asks for UAC.
  E says the service
  > applies a notification answer because it runs with administrator rights from `wfwc setup`.
  > Windows therefore shows no permission window for that answer.
  (design-e.md:234),
  again without saying whether a logged-in standard user may answer.
  F's helper is `at a higher integrity than ordinary programs`,
  which blocks input only if its integrity is strictly above the logged-in user's
  (per the SendInput rule above);
  F's own open question about a non-administrator console user shows this is not settled.
  D says `ordinary programs cannot press the buttons.` (design-d.md:231)
  but never says how the click reaches the service,
  so either it uses the administrator-only pipe (no standard user can answer),
  or a new pipe whose authentication is unspecified.
  E and F do describe a private pipe with a token;
  > D does not.

- **`svchost.exe` is unhandled in E's pop-up.**
  E's list says `many Windows services share this file; the refusal did not name one` (design-e.md:277),
  and E's pop-up rule starts `When Windows refuses a program that no wfwc rule covers,` (design-e.md:174)
  and continues `the background service shows one notification.`
  Nothing excludes `svchost.exe` or explains what Allow or Block would cover.
  D excludes it:
  "`svchost.exe` never gets a pop-up" (design-d.md:227);
  F puts a warning in the pop-up (design-f.md:171).

### Same-name rules and InstanceID

- **E's screens are built on a WMI key the package deliberately rejected.**
  E's source list says:
  > with each rule's unique `InstanceID` read from the firewall's management provider,
  > WMI class `MSFT_NetFirewallRule`.
  (design-e.md:35).
  It also says:
  > `Changed`:
  > read-back of the same `InstanceID` through the firewall management provider.
  (design-e.md:535,
  > 1218).
  `core-rust/doc/decision/rule-identity.md:31` says the real per-rule key exists,
  and `core-rust/src/identity.rs:14` says it `is not reachable through COM`.
  The decision rejected the CIM/PowerShell route for the service because of `a ~1s spawn`
  and a reported `64 seconds cold`.
  The measured 281 ms for reading rules is the COM path,
  > not WMI.
  E's own open question concedes it:
  > Whether editing a single rule by its `InstanceID` works through the WMI provider
  > without PowerShell on the owner's Windows build.
  > The screens assume it does for the identical-rule case and for exact read-back.
  (design-e.md:1545).
  That is not implementable as assumed,
  and it loses the measured speed that the folder feature depends on.
  The package already deletes one of several same-name rules through COM:
  `core-rust/src/backend.rs:363` contracts `Delete one specific rule, leaving others with the same name in place.`,
  and `core-rust/src/backend_com.rs:621` renames the matched object to a `wfwc-deleting-` name and removes that name.
  D and F use fields,
  > not InstanceID,
  > so they avoid this;
  F's
  > Deleting one exact rule among same-name rules must be proved before situation 6 ships in either design.
  (design-f.md:950) is a fair real-Windows test,
  > but the mechanism exists.
  E's
  > Telling truly identical same-named Windows rules apart depends on the firewall management provider's `InstanceID`.
  (design-e.md:1516)
  does not block deletion:
  > if two rules have no differing field,
  removing either leaves the same state.

### Folders, watching and stored state

- **E1 and D do not say where folder membership lives,
  and E1 contradicts the existing storage.**
  E1 says:
  > wfwc keeps no list of choices.
  > Its only state is the single undo snapshot,
  > the follow condition stored inside each rule it creates,
  > and the service installation.
  (design-e.md:120)
  and
  > A rule that covers a folder is represented by the Windows rules it creates,
  > each carrying the folder path in its metadata
  (design-e.md:124).
  Today folder roots are `Watch` records in `core-rust/src/config.rs:67`
  (id,
  > root,
  > action,
  > profiles,
  > directions,
  > enabled,
  > recursive),
  and rules carry `Meta { v, origin, p, t }` in `core-rust/src/identity.rs:118`;
  `Meta::decode` returns `None` for any `meta.v != META_VERSION` (identity.rs:221),
  and `META_VERSION` is `1`.
  The 1,970 folder rules on the owner's PC were made under that schema.
  E1's folder path needs a new field and a migration of those rules;
  E1's claim that it keeps no watch list also removes the only existing place roots and actions are stored.
  D is no better:
  > No everyday command walks a folder.
  > `wfwc rules` reads what the service already knows.
  (design-d.md:162) does not say what that is,
  > and D's command list has no `setup` at all (design-d.md:11).
  E2's saved-rules file answers membership,
  > but its migration from existing watches is not described.
  F is the only one that says
  > Migration keeps all stored rules and folder watches.
  > Folder rules already stored become entries in the one list,
  > grouped by their marker
  (design-f.md:497),
  but it too needs a schema bump for the new folder and exclusion fields and does not mention `META_VERSION`.

- **F's two-second coverage promise is only the event-fast path.**
  F says
  > debounces the burst of change events,
  > and adds the exact rule within about two seconds.
  > A five minute sweep remains as the backstop.
  (design-f.md:46).
  `windows-service/src/watcher.rs:17` says no released `notify` surfaces `ReadDirectoryChangesW` buffer overflow,
  and `Treating events as authoritative would mean silently missing executables.`
  `windows-service/src/runtime.rs:213` sets the sweep to 300 seconds.
  So an installer burst can leave a new program in a blocked folder uncovered for minutes.
  F's confirmation screen promises `Programs added later are blocked without asking.` (design-f.md:383)
  without that limit.
  E is also silent;
  > E says only `New programs in the folder are covered later by the background service.`
  D is the only one that states the race:
  `In a blocked folder it could connect before that, if programs are allowed by default.` (design-d.md:164).

- **D has no setup,
  service or recording state anywhere.**
  D's commands are only the list (design-d.md:11) through `wfwc undo`;
  no `wfwc setup`,
  and no screen says the service is missing or refusals are not being recorded.
  `how-other-firewalls-do-it.md:116` lists:
  > Never fail silently:
  > say when the service is not running or refusals are not recorded.
  E and F have `wfwc setup` and a first-line warning;
  D's pop-up and folder watching simply assume the service exists.

### Updates, signer and version

- **E's stated follow condition cannot follow Junie.**
  E1 says the follow condition means `the same parent folder and the same signer.` (design-e.md:571);
  E2 says the same (design-e.md:1252).
  E's own screen says `Only the version folder 4231.2 changed to 4327.10.` (design-e.md:553),
  from `...\junie\versions\4231.2\junie\junie.exe` to `...\junie\versions\4327.10\junie\junie.exe`.
  The parent folder changed from the `4231.2\junie` directory to the `4327.10\junie` directory,
  so that condition rejects the move.
  The rule must be a template with the version segment masked,
  as `how-other-firewalls-do-it.md` describes simplewall doing.

- **F masks a version segment without saying how it finds one,
  and compares subjects.**
  F says:
  > An update template records the path with one version segment masked,
  > plus the signer subject.
  (design-f.md:492).
  Given `versions\4231.2\junie\junie.exe`,
  > nothing in the design decides whether `4231.2` is the segment,
  and `how-other-firewalls-do-it.md` measured only that 18 paths have a version-named folder,
  not a rule for identifying it.
  F also says a signer check gives `validity and signer subject.` (design-f.md:423),
  and compares `the signer subject`.
  A subject string is not unique to a certificate;
  the same rule should compare the signing certificate or its public key.
  E says `the Authenticode signer name on that file.` (design-e.md:299)
  and D says `checking the version part and the signer` (design-d.md:242);
  neither says how the signer identity or version segment is found.
  Until one does,
  > "the same signer" cannot be implemented safely,
  and the silent let-through on a wrong comparison is a security defect.

- **F2 says the person was asked about following updates,
  but no screen asks.**
  F2 reports `At allow time the person was asked about following updates, and answered no.` (design-f.md:640),
  and F2's own weakness section says:
  > Its follow-up question at allow time is one pressed key
  > with consequences at the next update.
  (design-f.md:905).
  The allow screen in situation 2 shows only `Allow this exact file?` (design-f.md:628)
  with no follow-up question.
  The brief asks for the exact screen for every situation.

### Undo

- **Named-adapter rules have no answer in D and E,
  and F's refusal breaks a fixed decision.**
  The shortlist says:
  > The current build cannot undo removing a rule limited to named network adapters (`cli/src/cmd_change.rs`),
  > and it points to `disable` there,
  > so that case needs a new answer.
  (shortlist.md:69).
  `cli/src/cmd_change.rs:397` is that `hint: use wfwc disable instead`,
  > and `disable` is now removed.
  D promises `Changed your mind? wfwc undo works for one minute.` on every rule change
  (design-d.md:45,
  > 58,
  > 69,
  > 97,
  > 133,
  > 152);
  E promises:
  > `wfwc undo` takes back the last change made by a wfwc command when it is under one minute old.
  (design-e.md:156).
  Neither mentions the non-restorable rule.
  F addresses it by refusing:
  > Removing a rule limited to named network adapters
  > still cannot be undone exactly today.
  > Both designs refuse that removal and say why
  (design-f.md:121),
  and `both designs refuse and name the adapters from the rule.` (design-f.md:949).
  That contradicts the owner's fixed `Any rule can be edited or deleted` (brief-second-round.md:20),
  and no screen shows the refusal.
  The answer should delete the rule with an explicit warning that this one cannot be undone,
  or ask the person to accept that loss.

- **The single undo slot has no owner when the service and the CLI both change rules.**
  E1 says the slot is
  `the single snapshot file in %ProgramData%\wfwc written by a changing command.` (design-e.md:68),
  and its command list says `wfwc undo takes back the last change made by a wfwc command` (design-e.md:156),
  but its notification says `or takes it back with wfwc undo within one minute of the click.` (design-e.md:215).
  A notification answer is applied by the service,
  not a wfwc command,
  so one of those sentences is false.
  D says `wfwc undo takes back an answer for one minute, like any other change.` (design-d.md:229)
  with no stored slot design at all.
  F says `The change list is replaced by the one minute slot.` (design-f.md:496)
  and `wfwc undo takes back the last change, within one minute.` (design-f.md:154),
  but not who writes that slot when the service adds a folder program,
  moves Junie,
  or answers a pop-up.
  None says whether those automatic changes count as "the last change",
  or what happens if one lands between a CLI change and its undo.
  None answers what undo of a folder add does when the service has added another program in the meantime.

- **F's too-late undo screen tells a blocked user to add an allow.**
  F1 situation 5,
  after blocking Acrobat,
  ends `Change it back yourself, for example:` with
  `wfwc allow acrobat.exe` (design-f.md:285-286).
  F2 does the same:
  `Make a fresh change, for example:` with
  `wfwc allow acrobat.exe` (design-f.md:715-716).
  F's own shared ground says
  > A block beats an allow,
  > so allowing one file inside a blocked folder does nothing
  > until the exact block rule for that file is removed
  (design-f.md:53),
  and F1's situation 3 says `A block beats an allow. Adding an allow rule would not help.` (design-f.md:234).
  For the single-file Acrobat block the allow also loses to the block.
  D and E give the correct `wfwc rules acrobat` or `wfwc delete acrobat`
  (design-d.md:82,
  > design-e.md:467).

- **D2 both says nothing pops up and shares D1's pop-up.**
  D2's opening says `but only when the person starts it. Nothing pops up.` (design-d.md:172),
  and the next section is `## The pop-up, the same in D1 and D2` (design-d.md:205).
  If D2 has no pop-up,
  it breaks the owner's fixed
  `A pop-up or notification asks about a refused program and takes the answer.` (brief-second-round.md:13);
  if it has the shared pop-up,
  the sentence is wrong.

## 2. The owner's decisions

- **Names,
  lockdown,
  enable and disable,
  history:**
  none of the designs ships a name-to-folder list,
  none offers `lockdown`,
  `enable` or `disable`,
  and none keeps a change history.
  The only history-shaped state is E1/E2's single previous-path field,
  which each design says is `not a history list` (design-e.md:565).
  D2's pop-up sentence above is the one decision contradiction outside rule editing and folder answers.
- **Any rule can be edited or deleted:**
  F refuses deletion of named-adapter rules (quoted in section 1),
  and no design shows what "edit" can change.
  D1's command says `pick one to edit or delete` (design-d.md:15),
  and its situation 6 offers `e to edit, d to delete` (design-d.md:91),
  then only the delete screen is shown.
  E1's edit menu offers only `1  block instead of allow` and `2  delete this rule` (design-e.md:499-501),
  so ports,
  profiles,
  programs and direction cannot be edited.
  F1 lists:
  > `wfwc remove <number>` and `wfwc edit <number>` act on the listed rule.
  (design-f.md:153) but no edit screen exists.
  F2 lists `wfwc edit rule "<name>" <words that pick one rule>` (design-f.md:537) with no screen either.
  The owner's fixed list requires any rule to be editable and the brief asks for the exact screen for every situation.
- **Changing one of Windows' own rules asks first:**
  E1/E2 label the rule `Windows' own rule` and ask before the change;
  F1 labels it `Made by Windows` and asks.
  D's `wfwc open 25565` screen says only `A rule named "Java" turns them away.` (design-d.md:51)
  and `This deletes the rule "Java"` (design-d.md:53),
  and never says that rule came with Windows,
  although the brief says Windows made it.
  It does ask before deleting,
  but the person does not see the origin that D's File sharing screen does show.
- **Folder main feature:**
  all designs put folder rules in the one list and keep new programs covered without a pop-up.
  F's `Programs added later are blocked without asking.` (design-f.md:383)
  is not always true before the five-minute sweep,
  and E does not state the gap;
  D states it.
  None shows the state where a folder rule exists but the service is not installed or not running,
  except E/F's promise of a first line and D's absence.

## 3. A person who has never used a terminal

- **D1** stops only at `Let one through: wfwc allow 1` after the list has changed;
  D1 itself notes `numbers mean nothing once the list has changed` (design-d.md:246).
  Its `Which one? Number, or Enter to leave:` in the rules list is clear enough.
- **D2** makes the person read `a allow   b block and stop asking   Enter decide later   q quit` after every program
  (design-d.md:184);
  `stop asking` does not say whether it stops for this program or every program,
  and the later `Press Enter to do both, or n to forget them` (design-d.md:198)
  makes Enter mean commit after Enter meant "decide later".
- **E1** has no prompt after the list;
  it says `To act on one, type what you want, for example:` (design-e.md:285) followed by
  `wfwc allow cargo internet` (design-e.md:286).
  A person must compose a command from an example and choose the words `internet` or `visitors`;
  the example `wfwc allow ShareX visitors` (design-e.md:287)
  invites the question why a program would have visitors.
  The `why` screen has `Incoming connections are blocked unless a rule allows them` (design-e.md:353)
  and `block, incoming, TCP port 25565, all networks` (design-e.md:356),
  which is a lot to read before answering.
- **E2** adds `saved rule: none` under every refused program (design-e.md:957) and
  `Rule kept by wfwc for Junie: internet allowed.` (design-e.md:1230).
  This is the program's internal two-record design shown to the person;
  it reads too much and raises a question a first-time user cannot answer.
- **F1** has a compact inbox,
  `Type a number, then a to allow or b to block.` (design-f.md:194),
  but `Type a number for the one you mean.` in the rule list (design-f.md:300)
  does not say what happens after the number,
  while the command list offers `wfwc remove <number>` and `wfwc edit <number>` (design-f.md:153);
  `Numbers are for this list only.` (design-f.md:293) also says the number does not survive as a command argument.
  A person stops and guesses here.
- **F2** makes the person `Copy one full path into: wfwc allow "<path>"` (design-f.md:619),
  then later type `wfwc remove rule "File sharing" share.exe port 445 outgoing` (design-f.md:733),
  with `One word off matches nothing` as F2's own weakness (design-f.md:911).
  It also hides the allow-time follow-up question (section 1).

### The worst screens, rewritten

1.  **F2 situation 2,
    finding a file and copying its path.**
   Original deciding line:
    `Copy one full path into: wfwc allow "<path>"` (design-f.md:619).
   Rewritten:

   ```text
   # design-f.md situation 2, rewritten
   > wfwc allow cargo

   Two programs are called cargo.exe. Which one?

   1  Refused 655 times lately
      C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
   2  Running now
      C:\Users\user\.rustup\toolchains\stable-x86_64-pc-windows-msvc\bin\cargo.exe

   Type 1 or 2, or press Enter to stop: 1

   Allow this file to reach the internet?
   C:\Users\user\.rustup\toolchains\nightly-x86_64-pc-windows-msvc\bin\cargo.exe
   Press Enter to do it, or n to stop:
   ```

2.  **F2 situation 6,
    removing one of the File sharing rules.**
   Original lines:
    `Pick one in full, for example:` and
   `wfwc remove rule "File sharing" share.exe port 445 outgoing` (design-f.md:732-733).
   Rewritten:

   ```text
   # design-f.md situation 6, rewritten
   > wfwc remove "File sharing"

   Two rules are named "File sharing". Which one?

   1  Stops other computers reaching this PC on port 445
      No program named. Came with Windows.
   2  Stops this PC sending out on port 445
      Program: share.exe. Came with Windows.

   Type 1 or 2, or press Enter to stop: 2

   Remove this rule?
   It stops this PC sending out on port 445 through share.exe.
   Came with Windows, so Windows asks for permission too.
   Press Enter to do it, or n to stop:
   ```

3.  **F1 situation 6,
    choosing a rule by a number that belongs to this list only.**
   Original lines:
    `Numbers are for this list only.` and `Type a number for the one you mean.` (design-f.md:293).
   Rewritten:

   ```text
   # design-f.md situation 6, rewritten
   > wfwc rules "File sharing"

   Two rules are named "File sharing".

   1  Stops other computers reaching this PC on port 445
      No program named. Came with Windows.
   2  Stops this PC sending out on port 445
      Program: share.exe. Came with Windows.

   Type 1 or 2 to choose one, or Enter to stop: 2

   You chose rule 2, the one for share.exe. Came with Windows.
   What do you want to do?
     r  remove it
     c  change it
     Enter  leave it
   ```

## 4. Ranking

1.  **F1**
2.  **E2**
3.  **D1**
4.  **E1**
5.  **F2**
6.  **D2**

Reasons for each adjacent pair:

- **F1 above E2:**
  F1 keeps Windows' rules as the rule truth and adds one-minute undo state,
  reuses the package's folder watches and rule model,
  and has the shortest screens;
  E2 keeps a second saved-rules file whose disagreements every screen must explain,
  and relies on WMI `InstanceID` for exact edits.
- **E2 above D1:**
  E2 states where folder membership lives,
  how the service and recording failures appear,
  and how the service keeps new files covered without a folder walk;
  D1 leaves folder storage,
  the undo slot,
  updates and service failure states unspecified,
  and its pop-up is the service drawing a window.
- **D1 above E1:**
  D1 answers by number and shows one confirmation card per change;
  E1 makes the person compose a command with a direction word and reads firewall fields in the `why` screen,
  while its metadata-only folder model cannot notice a rule deleted by another tool without a walk.
- **E1 above F2:**
  F2 makes a frustrated person copy a path or type a rule selector word by word,
  and hides the allow-time follow-up question it later reports;
  E1's screens are longer but every change is a single confirmation,
  and its folder and same-name rules are worked through.
- **F2 above D2:**
  F2 at least implements its shared pop-up and has a complete read-only `find` path;
  D2 contradicts the owner's pop-up decision with `Nothing pops up.` while sharing a pop-up section,
  and its per-program letter quiz plus the Enter change of meaning gives a first-time user more to hold in mind.

## 5. The design to show the owner, and the alternative

Show **F1**.

Take from the others:

- From D1:
  the numbered refusal list and `wfwc allow 1` / `wfwc block 1` as the entry action,
  the plain `wfwc open <port>` verb,
  and the closing line
  `Changed your mind? wfwc undo works for one minute.` after each change.
- From D2:
  `Enter decide later` that changes nothing,
  and the one-program-at-a-time sentence for the inbox.
- From E1 and E2:
  `wfwc setup` and the first-line service and recording warning;
  `wfwc why <name|port>` as the name for the port check;
  E2's rule that a stored rule and a Windows rule that disagree are shown,
  not silently repaired;
  and E's `wfwc rules` with no text asking for a word instead of printing thousands of rows.
- From F2:
  `wfwc find` as a read-only resolver,
  `Nothing was changed.` on every read-only screen,
  and the explicit,
  visible follow-up question if update following is ever made optional.
  Do not take F2's `wfwc remove rule` selector.
- Also take the named-adapter rule answer as a warning with deletion allowed,
  not F's refusal,
  and fix the undo-slot owner and the update template before building.

The one real alternative is **E2**,
because it differs in idea:
wfwc keeps its own saved rule records as the truth and keeps Windows rules in step,
while F1 treats Windows rules as the truth and groups them by their folder marker.
Choose E2 only if the owner wants a record of each decision outside Windows' own rules,
because that is the property F1 gives up.

## 6. What all designs miss

- **No screen for the one-time setup,
  the missing service,
  or refusals not recorded.**
  E and F promise a first line or say setup stays as today;
  D has no setup or service state.
  None shows what the person sees on first run or when `wfwc setup` has not been run,
  although `how-other-firewalls-do-it.md` requires saying when the service is not running or refusals are not recorded.
- **No way to make the folder check run now.**
  The existing package has `wfwc sync`;
  every new command list drops it.
  With the watcher able to lose a burst and the sweep five minutes away,
  a person who installs or copies a program into a covered folder has no command to cover it immediately.
- **No screen for editing a rule's fields.**
  Every design has `edit` or edit choices,
  but only E shows an edit and it only changes allow to block;
  no design changes a port,
  profile,
  program,
  direction or address.
- **No packaged or Store-app answer.**
  All designs identify a program by its executable path,
  and the only shared-file case discussed is `svchost.exe`.
  The shortlist already notes Store apps and services sharing one program file were not shown;
  a path that belongs to a host process can make Allow cover more than the app the person saw.
- **No migration of the existing folder rules and no session choice for the pop-up.**
  The owner has 49 watched folders and 1,970 rules made under the old `Meta` version;
  only F mentions migration in one line,
  and none gives the schema or what happens to existing rules.
  No design says which logged-in session gets a pop-up when more than one user is logged in,
  or whether a locked session's answer counts;
  F covers only no user and locked.

[s0]: https://learn.microsoft.com/en-us/previous-versions/bb756986(v=msdn.10)
