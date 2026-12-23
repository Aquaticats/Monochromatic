# Review of the second wfwc design round by Muse Ember

Read whole:
`brief-second-round.md`,
`how-other-firewalls-do-it.md`,
`shortlist.md`,
`design-d.md`,
`design-e.md`,
`design-f.md`.
No `review-*.md` file was read.
`package/windows-firewall` was read only to check claims.

Checked for this review:

- Microsoft,
  Interactive Services:
  <https://learn.microsoft.com/en-us/windows/win32/services/interactive-services>
- Microsoft,
  `SendInput`:
  <https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput>
- Microsoft,
  `WTSQueryUserToken`:
  <https://learn.microsoft.com/en-us/windows/win32/api/wtsapi32/nf-wtsapi32-wtsqueryusertoken>
- Microsoft,
  `INetFwRules::Remove`:
  <https://learn.microsoft.com/en-us/windows/win32/api/netfw/nf-netfw-inetfwrules-remove>
- `package/windows-firewall/core-rust/src/lib.rs:20`
- `package/windows-firewall/core-rust/src/backend.rs:344`
- `package/windows-firewall/core-rust/src/backend_com.rs:621`
- `package/windows-firewall/core-rust/src/backend_com_properties.rs:330`
- `package/windows-firewall/core-rust/src/identity.rs:11`
- `package/windows-firewall/windows-service/src/watcher.rs:13`
- `package/windows-firewall/windows-service/src/runtime.rs:23`

## 1. Implementability

### The pop-up: who may press Allow, and who may draw it

- A service cannot draw the window itself.
  Microsoft's Interactive Services page says all services run in session 0,
  and the supported pattern is a separate GUI application started in the user
  session with `CreateProcessAsUser`,
  talking back over IPC.
- D says:
  "The service starts the window with administrator rights and applies the answer itself,"
  and:
  "so Windows' permission window does not appear,
  and ordinary programs cannot press the buttons."
  That describes no mechanism Windows offers.
  A helper started with the user's token runs at the user's integrity level,
  normally medium.
  The refused program itself also runs at medium in that session,
  so on Microsoft's own rule it may inject input:
  "Applications are permitted to inject input only into applications that are at an equal or lesser integrity level."
- E says:
  "The notification is created by the background service as a non-activating window,"
  and:
  "The notification runs at the service's integrity level,"
  The service has no window in the user's session to run at any integrity level.
  E also says the answer pipe is checked by process id and a token held by the helper;
  anything running beside the helper at its own integrity level can read that helper's memory
  or simply press the button.
  The protection E needs is a helper the user session cannot reach,
  and E never describes making one.
- E says:
  "The notification stays in the Windows notification area without a countdown or a keyboard grab."
  A custom window is not a notification area (toast) item.
  A toast's buttons are the shell's,
  not the service's,
  and toasts can be silenced by Do Not Disturb,
  which the research file itself records.
- F is the only file that states the gap plainly:
  "at a higher integrity than ordinary programs,"
  followed later by:
  "Until that is proved on Windows,
  the pop-up does not ship:"
  That honesty does not solve it.
  A service can obtain a user's token (`WTSQueryUserToken` needs LocalSystem with `SE_TCB_NAME`),
  but it cannot mint an elevated token for a standard (non administrator) user,
  and for an administrator it would mean bypassing the UAC consent that token exists to enforce.
  F also says:
  "Clicking it is a deliberate act and may then focus it,"
  which takes the keyboard after the first click the design promises never to take.
- All three files draw the pop-up as a window that sits still and never takes the keyboard,
  yet two of the three then promise keyboard use inside it (D's buttons,
  F's focus after click).
  `WS_EX_NOACTIVATE` stops click activation;
  it does not give a never active window keyboard focus.
  One of the two promises has to go.

### Deleting one of two rules with the same name

- `INetFwRule` has no unique identifier through COM,
  and `INetFwRules::Remove` addresses by name alone.
  The package already solves this:
  `delete_rule` matches a rule on every property,
  renames that one object to a unique temporary name,
  then removes by that name
  (`backend_com.rs:621`).
  E ignores this and builds on:
  "with each rule's unique `InstanceID` read from the firewall's management provider,"
  `identity.rs:11` in the same package says that identifier
  "exists solely on the CIM surface and is not reachable through COM",
  and E admits at the end it does not know whether the WMI route works.
  Two truly identical rules do not need telling apart:
  deleting either leaves one rule with identical fields.
- E's read back claim "`Changed`:
  read-back of the same `InstanceID` through the firewall management provider."
  rests on the same unproved route.
  The package's all properties match plus rename trick already gives E1 and E2 this screen.

### Folders and watching

- F says the service "debounces the burst of change events,"
  and then:
  "and adds the exact rule within about two seconds."
  The existing watcher debounces for two seconds and then runs a full sweep,
  which rewalks the folder;
  `watcher.rs:17` records that the 16 KB `ReadDirectoryChangesW` buffer
  "silently drops events when a directory changes faster than they can be drained",
  and `runtime.rs:23` says the periodic sweep,
  not the events,
  is the correctness mechanism.
  Two seconds is the debounce,
  not coverage;
  on the brief's folder the walk alone took 12.5 seconds.
- E says:
  "the service checks that it is a finished Windows executable and adds one Windows rule for it."
  A directory change event is not a finished file event;
  installers fire create events while copying.
  E also discards the existing design's one safety property:
  the shipped watcher throws the event detail away and recomputes from a sweep,
  precisely because reacting per file reintroduces the dropped event problem.
- D says:
  "After that Windows tells the service about new files,"
  and:
  "A new program is covered shortly after it lands."
  D then admits the hole itself:
  "In a blocked folder it could connect before that,
  if programs are allowed by default."
  That is the normal outbound default,
  so the admitted case is the main case.
  E has the mirror hole:
  "A refusal already explained by a rule that covers a folder raises no notification."
  In the gap before the service adds the missing rule,
  the program is refused
  and the person is told nothing,
  because the folder rule "already decided" it.
- The folder exception is where the designs separate.
  D says:
  "Windows lets a block beat an allow,
  so `wfwc` first removes the folder's block for that one program,"
  and never says the exclusion is stored anywhere the next sweep respects.
  The shipped sweep recomputes desired rules from the folder every time,
  so an unstored exception is reblocked within one sweep interval.
  E1 has the same hole in another shape:
  "A rule for this file takes precedence over the folder that contains it."
  E1 stores folder membership only as metadata on the folder's own rules;
  once that file's block rule is deleted,
  nothing left records that it must stay deleted.
  Only F states the needed mechanism:
  "that file is recorded as excluded from the folder rule,"
  and E2 achieves it by removing the file from saved membership.

### Updates with the same signer

- The signer check itself is buildable:
  Authenticode verification of the new file,
  comparing signer subject with the signer recorded at allow time.
  What none of D or E specifies is the path half of the promise.
  D says only:
  "the service,
  which made the new rule after checking the version part and the signer."
  E says:
  "and edited the existing rule in place."
  Neither defines which path segment may change,
  or what happens with two numeric segments,
  a version in the file name,
  or a product that renames its folder.
  F at least constrains it:
  "An update template records the path with one version segment masked,"
  F1 then follows silently on that template plus signer.
  A re signed build by the same subject after a key compromise,
  or a same subject signer
  on a different program that happens to share the masked path shape,
  passes silently.
  F1 acknowledges this ("a person may never notice a silent let-through");
  D and E present the follow as pure benefit.

### Undo within one minute

- The named adapter hole is real and only F closes it.
  The package reads a rule's named interfaces (`backend_com_properties.rs:225`)
  and never writes them back:
  `write_rule` sets interface types and stops.
  So a delete plus recreate undo cannot restore such a rule exactly;
  `cli/src/cmd_change.rs:397` says so in the shipped code.
  F refuses that removal.
  D and E claim undo for Windows rule deletes and edits
  without mentioning the case,
  so their undo screens overclaim.
- No design defines what a service made change does to the one minute slot.
  A folder sweep adding a rule,
  an update follow,
  or a pop-up answer all happen
  inside the same minute as a person's own change.
  If the service writes the slot,
  the person's undo takes back the service's change instead.
  If it does not,
  undo of a folder block that the sweep has since extended
  restores a state the next sweep immediately overwrites.
  E2 alone notices the edge:
  "A service update during that minute makes what
  "the last change" means harder to keep clean."
  and then leaves it undecided.
- Undo abandonment is also undefined in all six:
  if the person starts `wfwc undo`
  at second 55 and reads the confirmation for ten seconds,
  no screen says whether
  the minute is measured at the prompt,
  at Enter,
  or at completion of a 266 rule restore.
  D's folder undo in particular deletes one rule at a time through the rename trick,
  each delete re enumerating all rules to find its object.

### Smaller false claims

- "home network" is not a thing a rule can name.
  E defines its own term honestly,
  then keeps using the plain one:
  "`home networks` names the rule's LocalSubnet remote address and private and domain profiles."
  LocalSubnet plus Private/Domain profiles also matches a café or office LAN
  whenever Windows classifies that network Private,
  and excludes the person's own home
  whenever Windows classifies it Public.
  D ("lets in your home network",
  situation 6) and F make the same claim in worse words.
- D's fact source line admits:
  ""came with Windows":
  the rule's own group and source.
  Not yet checked on real rules."
  Situation 6 then acts on that unchecked distinction to delete one of two "File sharing" rules,
  and D's result screen claims "Done."
  with no read back at all.
- E's situation 3 claims "No rule blocks visitors on port 25565 now."
  from a rule read scoped to that program and port;
  a block rule with no program named,
  which is exactly the shape of several built in rules,
  is invisible to that check.
- D2's batch flow asks about programs,
  then applies everything at the end
  ("Press Enter to do both,
  or n to forget them:").
  Between question and apply the file can be replaced by an update;
  the confirmation repeats names,
  not paths,
  so nothing on screen binds the answer to the file checked.

## 2. The owner's decisions

- No name list:
  kept by all six.
  Nobody ships or types name to folder pairs anywhere.
  The risk is subtler:
  E2's saved rules plus `previous path` and F1's "newest program added" fields
  are small retained histories wearing rule clothing.
  The owner said no list of past changes;
  a single previous path is not a list,
  but E should say plainly that it is keeping one.
- No `lockdown`,
  `enable`,
  `disable`:
  kept by all six.
  No design reintroduces them.
- No change list,
  undo for one minute:
  kept on the surface by all six,
  broken in the one case the shortlist itself flagged (named adapters) by D and E,
  as shown in section 1.
- Interactive pop-up:
  D1 and both E designs promise a service window Windows cannot draw as described.
  D2 contradicts itself:
  its central idea says "Nothing pops up."
  and the shared section later gives D2 the same pop-up as D1.
  As written,
  D2's main flow refuses the owner's explicit demand.
  F gates the pop-up on a proof and says it does not ship until then,
  which is honest but means F does not deliver the demand for a standard user either.
- One kind of rule,
  one list:
  kept in the commands of all six.
  D1 breaks it in presentation:
  situation 9 shows "Your rules:"
  as one list
  and then a separate line for "Rules that came with Windows or other programs".
  E1 and E2 mix both kinds in one list as required.
  F1's `wfwc rules` is one list;
  its situation 6 numbers rules per list,
  which is fine.
- Folder watching as a main feature,
  fast:
  kept as a promise by all six,
  delivered with a stored exclusion only by F1/F2 and E2.
  F2 additionally breaks the update decision the shortlist records:
  follow-up is opt in at allow time,
  and "Old allow rules have no follow-up marker,"
  "so they read as follow-up no,"
  which reinstates asking again after each update,
  the GlassWire fault the research file documents.

## 3. As a person who has never used a terminal

Where I stop,
guess,
or read too much,
design by design:

- D1 is the easiest to start in and the hardest to trust.
  Situation 6 asks:
  "e to edit,
  d to delete,
  Enter to leave:
  d" with no sentence saying what edit offers,
  and Enter means "leave it" here
  while in situation 2 Enter means "do it".
  The same key does opposite things three screens apart and nothing warns me.
- E makes me learn a private vocabulary before my first success:
  every command needs a direction word (`internet` or `visitors`) that nothing in the situation teaches.
  Situation 1 then teaches it wrongly:
  "wfwc allow ShareX visitors"
  is offered as the example under a list of programs refused while going out.
- F1's bare `wfwc` "shows refusals and waits for an answer",
  and its prompt "Type a number,
  then a to allow or b to block."
  never says how to leave.
  The only exit I know is closing the window.
- F2 makes me act as the clipboard:
  "To allow one,
  copy its full path after:
  wfwc allow" and "Copy one full path into:
  wfwc allow "<path>""
  Pasting into a terminal window is itself undiscoverable knowledge,
  and quoting errors inside a long path are undetectable to me.
- D2 interrogates me:
  "a allow   b block and stop asking   Enter decide later   q quit:
  a" repeated per program,
  then asks me to confirm a batch whose first answer I gave
  several questions ago and can no longer see.

### The three worst screens, rewritten

Worst one,
D1 situation 6.
It asks for a letter whose meaning I must guess,
with Enter meaning the opposite of elsewhere.
Rewrite:

```text
Two rules are both called "File sharing".
They do different things, so pick the line you mean:

  1  lets visitors in on port 445, home networks only
  2  lets visitors in on any network, port 445

Type 1 or 2, then press Enter. To leave, press Enter with nothing typed.
```

Worst two,
E1 situation 8.
A typo correction that runs on Enter alone:

```text
I do not know the command "alow".
Did you mean "allow"?

  wfwc allow cargo internet

Nothing has been changed.
Type n to stop here, or run the command above yourself.
```

Worst three,
F2 situation 1 and 2 together,
which make the person carry a 90 character path
between two commands.
Rewrite using the refusal it already found:

```text
$ wfwc
Cargo was refused 655 times today.
It has not been allowed yet.

Type 1 to allow Cargo to use the internet.
Type 2 to keep blocking Cargo.
Press Enter to decide later.
```

Each rewrite also fixes the standing rule the six keep breaking:
Enter means one thing everywhere,
or nothing.

## 4. Ranking of all six

Ranking:
F1 > E2 > E1 > D1 > F2 > D2.

- F1 > E2,
  because F1 stores the folder exclusion,
  refuses the named adapter removal it cannot undo,
  and gates the pop-up on a Windows proof instead of asserting an impossible window;
  E2's folder membership is better than E1's,
  but its pop-up is drawn by the service itself
  and its promised mismatch screen ("it says when the two disagree") is never shown anywhere.
- E2 > E1,
  because a saved membership list can detect a folder rule deleted in another tool
  without the 12.5 second walk,
  where E1 states plainly it "cannot know a program is missing";
  E2 pays for that with a second record that can disagree,
  and E1 is otherwise the cleaner file.
- E1 > D1,
  because E1 gives a source line for every fact and reads rules back after changing them,
  while D1 admits its "came with Windows" source is "Not yet checked on real rules",
  claims "Done."
  with no read back,
  and leaves its folder exception unstored.
- D1 > F2,
  because D1 answers where the refusal already is,
  in place,
  by number,
  while F2 makes the person find,
  copy,
  quote and paste a long path for the same result,
  and F2's opt in update following reinstates the asking again fault.
  D1's screens are also shorter to read than anything in F2.
- F2 > D2,
  because F2 shows an exact screen for every situation and binds each answer to a file
  repeated in full before Enter,
  while D2 shows no screen at all for situations 3 to 9
  ("Situations 3 to 9 look as in D1."),
  batches answers away from the question that prompted them,
  and contradicts itself on whether anything pops up.

## 5. The one design to show the owner

Show **F1**,
with these exact pieces taken from the others:

- From F2:
  the reread pane before a pop-up press applies anything,
  the read only `find` command,
  and "Nothing was changed" on every screen that changes nothing.
- From E:
  a source line beside every screen fact (F consolidates sources,
  which weakens the owner's ability to check),
  and reading rules back to name a competing block before claiming success.
- From E2:
  the saved folder membership list,
  so a missing folder rule is detectable
  without rewalking;
  this replaces F1's grouping by marker as the source of the count.
- From D:
  no pop-up at all for `svchost.exe`,
  instead of F1's warning line offering Allow and Block
  on a file that stands for many services.
- From E1:
  fix the bare `wfwc` first screen wording so Enter never means both "do it" and "leave it".

The one real alternative,
differing in idea:
**E2**.
Its central idea (a saved rule record kept in step with Windows rules) is a genuinely different
answer to the folder membership and disagreement problems,
and if the owner prefers owning a second record to trusting rule metadata,
E2 is the coherent form of that choice.
D1 is not a real alternative to F1;
it is F1's inbox with weaker guarantees.

## 6. What all six miss

- The standard user.
  Every changing command ends at a UAC window,
  and no design shows
  the screens for UAC declined,
  UAC policy set to never elevate,
  or a CLI run without admin rights
  discovering that halfway through.
  The pop-up helper problem is the same hole in another place:
  six designs,
  zero screens for the non administrator.
- Rules Windows will not let this PC change at all.
  Group Policy delivered rules sit in the same list,
  refuse local edits or silently lose to the policy store,
  and the backend already exposes a modify state query for exactly this.
  All six promise "ask first" for Windows rules and none shows the policy rule case.
- Service scoped rules for `svchost.exe`.
  The package already builds rules naming a service inside `svchost.exe` rather than the file
  (`policy.rs` in core-rust),
  because a path rule allows every service in that host.
  All six treat the refused `svchost.exe` line as a path problem,
  options being warn,
  suppress,
  or allow it whole.
- The undo slot versus service made changes,
  described in section 1.
  Every design needs one sentence here before the owner can judge undo;
  none of the six has it.
- Silence when recording is off or the log has wrapped.
  E mentions a first line naming the fix;
  D and F do not show that screen at all,
  yet a refused program that never appears is the first thing a new user reports.
- Loopback and link local traffic,
  which the firewall largely does not refuse,
  so a rule added for a localhost refusal changes nothing;
  no screen in any design distinguishes that case.
- More than one signed in user,
  a locked session,
  and fast user switching:
  which session gets the pop-up,
  and whose answer counts,
  is answered only in passing by F.

## What I could not check

- I am on Linux,
  so I could not run any of the Windows mechanisms on the owner's PC:
  whether a higher integrity helper can be launched into the active session,
  whether the CIM `InstanceID` route works on this Windows build,
  and how long a 266 rule folder restore through the rename trick actually takes.
- I read no `review-*.md` file,
  by instruction,
  so agreement or disagreement with the other reviewers is unknown to me.
