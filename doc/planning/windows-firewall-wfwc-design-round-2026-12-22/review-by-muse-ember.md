# Review of nine wfwc designs by Muse Ember

Scope checked:
the brief and `design-a.md`,
`design-b.md` and `design-c.md`,
read whole,
plus `package/windows-firewall` only where a design makes a checkable claim.
No `review-*.md` file in that folder was read.
One file may be by the same model as me.
No file names Muse Ember as its author,
and `design-a.md` names Claude.
I caught myself giving `design-c.md` credit for its detailed citations,
so I applied the same line-by-line standard to it as to the others,
and ranked it on its screens,
not on its shared architecture section.

The test reader throughout is the owner's reader:
a person who has never used a terminal,
and who thinks `gcloud` has perfect UI/UX.
A design leans on a prompt,
a notification or a text file,
and therefore needs the owner's yes,
where I mark it **owner yes needed**.

## A1: programs, numbered choices

### Walkthrough as a person who has never used a terminal

Typing only the program name:
brief scenario a) is typing just `wfwc`,
not typing a program name after it.
The screen opens well:
> "Type a number to deal with it,
> or"
> "  a  a program cannot connect        b  someone cannot reach this computer"
The stuck line is the first prompt itself:
> ">"
Nothing on screen teaches that a number,
> a letter,
> or Enter are the keys to press,
other than by layout.
Typing a program name,
> as in `wfwc cargo`,
is only shown eating a command:
> "# wfwc why cargo"
A beginner must already know the word `why`.

A program cannot connect:
the answer sentence is the best in this file:
> "Cargo (Rust's package tool) is being stopped from reaching the internet."
The stuck line is:
> "  2  Allow only this copy of cargo.exe"
"this copy" implies a second copy,
> a path and an update distinction,
none of which has been explained.
The choice is also a prompt,
> so **owner yes needed**.

A friend cannot reach a server:
the router warning decides it,
and no other design has it:
> "Your router may also need to forward port 25565.
> wfwc cannot see or change the router."
The stuck line is the command:
> "# wfwc why 25565"
The beginner must supply a port number nobody gave them.
Option 2,
> "Let in anyone who can reach me",
is offered with the same weight as the home-network option,
with no sentence saying anybody on the internet can then knock.

Undo:
> "# wfwc undo"
> "Last change,
> 2 minutes ago:
>  stopped Adobe Acrobat."
This is clear.
The edge is:
> "  Enter  undo it      h  see earlier changes      n  cancel"
`h` is a new letter with no full word beside it,
in a screen for someone who has never typed anything.

Lockdown:
> "From now on only allowed programs get out.
> You have allowed 23."
> "  1  Allow all three and lock down"
> "  2  Lock down anyway"
The stuck line is option 1:
nothing says the three named programs were refused today,
so adding them to the allowed list is a second,
> invisible decision.
"Lock down anyway" hides that Windows Update and antivirus may stop.
The prompt is again **owner yes needed**.

### Promises Windows or the design cannot deliver

1. Same-terminal elevation.
   Screen j) says:
   > "The change and its result appear in the same terminal afterwards."
   The current code warns the opposite for one sudo mode:
   `package/windows-firewall/cli/src/elevate.rs:325` prints,
   in substance,
   > that in the "in a new window" mode
   the elevated run's output appears there and not here.
   A1 itself lists this as uncertain,
   > so the screen promises
   what its own Hardest section withdraws.

2. App identity across updates.
   Screen k) says:
   > "Junie is allowed.
   > It updated to version 4327.10 yesterday and is still allowed."
   The mechanism offered is:
   > "publisher and product from the file's version information,
   > plus the folder pattern"
   Version information is a claim inside the file,
   > not proof of publisher.
   A lookalike file can copy it.
   The Hardest section admits this needs a publisher signature,
   which the screen does not mention.
   A beginner is told "still allowed" as a fact.

3. One sentence for why.
   The Hardest section admits:
   > "Saying why something was stopped in one sentence when several Windows rules take part."
   Screen b) prints one cause:
   > "Nothing has allowed it yet."
   On a PC where a block rule,
   > a default and an account-limited rule all apply,
   that sentence can be wrong while sounding final.

4. Router and reachability.
   Screen c) assumes port 25565 is the server's port and Java is listening.
   If the server program is not running,
   or another program owns the port,
   "Let in computers on my home network" opens the wrong thing silently.

### Wrong or missing scenarios; grammar

Brief scenario a) is "typing just the program name".
A1 answers it with bare `wfwc` and a menu,
and moves `wfwc why cargo` into scenario b).
That is a defensible reading,
but it is not the scenario as written.
Scenario f) promises counts folded away while printing them:
> "Windows and installed programs added 2,300 rules of their own.
>   wfwc list windows"
That is the brief's named fault in friendlier dress:
a count with no names to act on in that screen.

The command surface hides most of the tool:
> "and `wfwc more` for backup,
> install,
> service,
> history,
> scripts (`--json` on every answer)."
`more` is where full control goes to be undiscoverable.
Undo for anything but the last change is `h` inside one prompt,
not a command a beginner can be told to type.
`stop` appears in screens but the brief's current power list has no `stop`,
and A1 does not say whether `stop` and `block` are the same verb
under two names.

### Architecture: one concept, one printer, or only said?

Said,
mostly.
`Permission` is:
> "struct Permission { subject:
> Subject,
> way:
> Way,
> from:
> Reach,
> networks:
> Networks,
> verdict:
> Verdict,
> origin:
> Origin }" That has no room for fields the current model must keep to rebuild a rule exactly,
named in `package/windows-firewall/core-rust/src/model.rs` `RuleDetail`:
protocol,
> local and remote ports as ranges,
> ICMP types,
interface types and named adapters,
> edge traversal,
> package id for Store apps,
user and remote-user authorisation,
> and connection-security flags.
"Rules others made are read as permissions with a different origin"
is lossy by construction for a rule limited to a service,
> an account or an IPsec type.
Full control of every rule cannot survive that projection,
and no `Extra` escape is named,
> unlike B1.

One printer is at least located:
> "`cli`:
> clap,
> one renderer for `Screen` (terminal or JSON),
> one prompt loop.
> No other code prints."
But the prompt loop lives in `cli` beside the renderer,
so prompts and printing are two writers of the terminal by design.
Migration is one sentence:
> "`watches.json` entries become folder permissions"
`Watch` carries recursive,
> max-depth,
> exclude globs and extension filters
(`package/windows-firewall/core-rust/src/config.rs`),
none of which a `Folder(PathBuf)` subject can hold.

## A2: the inbox

### Walkthrough

Typing only the program name:
the beginner types,
say,
`wfwc steam`,
gets no screen at all in this design.
Bare `wfwc` is the inbox:
> "3 programs are waiting for your answer."
The stuck line is the instruction:
> "Number,
> then y or n.
> Enter leaves them waiting (they stay stopped)."
"Number,
> then y or n" means typing `1y` with no space,
shown only in a comment:
> "# b) answer item 1          c) item 3 asks:
> y = home network,
> \"y!\" = anyone"
`y!` is a code a non-terminal reader cannot guess,
and it widens an inbound allow to anyone with no warning sentence.
Notifications are **owner yes needed**,
> and the design says so.

A program cannot connect:
> "Cargo is allowed.
> Its updates are too."
No screen shows the refusal count,
> the port,
> or which copy was allowed.
If the inbox is empty because the refusal was never logged,
or the program failed for a non-firewall reason,
there is no path at all.
A2 itself concedes:
> "Loses:
> diagnosis of inbound problems before anything was refused,
> ports,
> and fine control."

A friend cannot reach a server:
there is no screen.
Scenario c) is folded into a comment about item 3:
> "3  Minecraft server  wants to accept visitors          just now"
If the friend was turned away before the service was installed,
or the server is not listening,
> nothing is in the inbox and nothing explains.
A beginner whose friend still cannot connect has nowhere to go.

Undo:
> "# g) wfwc undo"
> "Take back \"yes to Cargo\" from 2 minutes ago?
>  Enter yes" Clear for the last answer.
There is no screen for taking back an older answer,
and no line naming what changes besides Cargo.

Lockdown:
> "# h) wfwc ask-about-everything"
> "From now on new programs wait for your answer before reaching the internet."
This is the dangerous scenario rendered as its opposite:
a calm sentence,
> no list of what stops working,
no typed confirmation,
> no undo line.
Setting default-outbound-block is the riskiest act the tool has
(`package/windows-firewall/core-rust/src/policy.rs` says flipping it is the riskiest thing wfwc can do).

### Promises Windows or the design cannot deliver

1. Notifications with buttons from the background service.
   The idea says:
   > "a Windows notification says so as it happens.
   > The person answers yes or no"
   and screen j) says:
   > "# j) the notification's Yes button asks Windows for permission itself."
   A LocalSystem service runs in session 0 and cannot raise an interactive toast
   with a working button in the user's session by itself;
   that needs a user-session agent with an app identity for toast activation,
   which the architecture never names.
   The current service and CLI talk over a named pipe
   whose DACL grants only LocalSystem and Administrators
   (`package/windows-firewall/core-rust/src/ipc.rs`,
   > security section).
   A2 admits:
   > "No administrator prompt per command,
   > which is also a new attack surface to review."
   Widening that pipe so an unprivileged click can write firewall rules
   removes the exact protection the current code exists to keep.

2. "once per program".
   Screen k) promises an update raises no question.
   That requires the same app-identity judgement as A1,
   with the same lookalike problem,
   and no mechanism is stated.

3. Refusal to inbox item.
   The service "turns each refusal into one item per program".
   Windows logs refusals per packet (events 5152 and 5156);
   grouping by program is current code (`blocked.rs` groups by program,
   direction,
   port),
   but the log only exists if auditing is switched on,
   which needs an administrator and a privilege the setup must take
   (`package/windows-firewall/core-rust/src/audit.rs`).
   A2's first-run screen never asks for setup or explains an empty inbox.

### Wrong or missing scenarios; grammar

Scenarios d),
e),
f),
h),
i),
j) and k) are comments,
not screens:
> "# d) wfwc stop Acrobat"
> "Acrobat will stay offline."
No undo line,
> no scope,
> no count of programs covered.
The brief demands exact screens for every scenario.
`stop-asking` would turn lockdown-style asking off
with no confirmation screen at all.
Commands `stop`,
> `answers`,
> `undo`,
> `ask-about-everything`,
> `stop-asking` cannot express allow-one-port,
> edit a rule,
> change a network type,
backup,
> or remove one rule,
which the brief lists as current power to keep.
That is not a short surface,
> it is a missing one.

### Architecture

There is no rule concept.
"The service owns the model:
a queue of questions and a list of answers"
is a second model beside Windows rules,
and rules nobody asked about have no representation.
One printer is not claimed,
located or testable from what is written.
This is the only design that cannot,
even in principle,
give full control of every rule,
because most rules are never questions.

## A3: one editable list

### Walkthrough

Typing only the program name:
> "# a) wfwc"
> "Your list is applied.
> 2 programs were stopped today that are not in it:
>  wfwc stopped" A beginner who typed a program name gets a sentence about a list,
and must already know what a list is,
> where it lives,
> and what `wfwc stopped` means.
They must then open a text editor,
> which the screen never names.
This leans on a text file,
> so **owner yes needed**.

A program cannot connect:
scenario b) has no screen:
> "# b) c) wfwc why cargo | why 25565   prints the reason and the line to add"
The stuck line is the missing screen.
"the line to add" assumes the beginner can find the file,
find the right section,
> and save it in the right editor without changing line endings.

A friend cannot reach a server:
the same placeholder covers it.
The file sample shows:
> "may be reached from home:"
> "    SSH"
No port,
> no address,
> no protocol can be written in the shown syntax,
so "my friend at one address" cannot be expressed at all.

Undo:
> "# f) wfwc edit                                  g) wfwc undo restores the previous list"
"restores the previous list" is the whole screen.
If the person's last save was itself the mistake,
undo restores the list before the mistake,
but no screen shows which save that was.

Lockdown:
> "# h) set \"everything else:
> stopped\";
> save shows who gets cut off"
The dangerous act is a line of text the beginner must type correctly,
in quotes,
> inside a file.
A typo in that line changes the computer's posture on save,
or is rejected with the file's own error dialect.

### Promises Windows or the design cannot deliver

1. "saving shows the difference in sentences and applies it."
   Saving is the editor's act,
   not the tool's.
   A tool can watch a file and react,
   but the screen cannot promise apply-on-save behaviour
   for every editor a beginner might use,
   including editors that save by replacing the file.
2. Names,
   not paths,
   so updates stay covered:
   > "# j) Windows asks permission when applying        k) names,
   > not paths,
   > so updates stay covered"
   A name is not a path.
   Two different programs can share a display name,
   and one program can rename itself on update.
   The design's own loss line concedes the guidance gap:
   > "Loses:
   > guidance for someone who has never edited a file"
   That guidance gap is the entire audience.

### Wrong or missing scenarios; grammar

Six of eleven scenarios are one-line placeholders.
The brief requires exact screens for each.
"rules other programs make are outside the list"
> "Loses:
> guidance for someone who has never edited a file;
> rules other programs make are outside the list."
concedes the brief's full-control requirement is not met:
2400 Windows rules,
> IPsec rules,
> service rules and other users' rules
are outside the one list by design.
Scenario i) invents an error dialect:
> "# i) line 4:
> no program called \"Fierfox\".
> Did you mean Firefox?
> The file is not applied."
A beginner must now debug a text file by line number,
which is the gcloud fault of grammar notation in a new costume.

### Architecture

"parse file,
compile to Windows rules,
diff,
apply" is a pipeline,
not a rule concept.
The file's three sections cannot hold ports,
address lists,
profiles subsets,
excludes,
extensions or account limits,
all of which `Watch` and `RuleDetail` currently carry.
One printer is never located.
"The smallest code of the three,
trivially testable,
and the file is the backup"
is true,
and is the problem:
the smallness is bought by deleting the requirements.

## B1: one subject, one card

### Walkthrough

Typing only the program name:
this is the scenario B1 is built for,
and it shows:
> "I read \"steam\" as a program name and found one:"
> "  What you can do next"
> "    Stop Steam reaching the internet     wfwc steam block"
The stuck line is inside the offer:
> "    Reach the internet       yes,
> Windows already allows it"
"Windows already allows it" does not say by which rule,
or whether a block rule sits above it.
The beginner sees a yes they cannot inspect from this card.
A prompt to confirm a change is **owner yes needed**,
> though B1 labels
its confirmations plainly.

A program cannot connect:
> "Windows also recorded 14 refused connections from Discord in the last hour,
> all to port 443."
> "    Let Discord reach the internet       wfwc discord allow"
The stuck line is the verb:
`wfwc discord allow` does not say out only.
On the card above,
> "Let other devices reach Steam" is also an `allow`:
> "    Let other devices reach Steam        wfwc steam allow"
One word covers both directions in two different screens.
A beginner who ran the first might believe they had also opened inbound.

A friend cannot reach the server:
the best friend screen in the round:
> "\"192.168.1.24\" is not an address" appears only in scenario i),
but scenario c) names the actual friend and the actual account limit:
> "The only rule about port 6739 is limited to the \"Sandbox\" account,
> so it does not apply to your account and cannot be the answer for you."
The stuck line is the third offer:
> "    Ask why only says \"Sandbox\"         wfwc 6739 rules"
"Ask why only says" is not a sentence a beginner can parse,
and the command it offers leads to rule internals.

Undo:
> "Made today at 19:04:
>  stop Steam reaching the internet"
> "  To put back an older change,
> or one about another thing:"
> "    wfwc changes"
> "    wfwc steam undo"
Two undo commands appear after the fact.
A beginner cannot tell which one they need,
and `wfwc changes` is introduced only here,
> at the moment of regret.

Lockdown:
> "Windows' own services that the internet needs stay allowed,
> so your connection keeps working."
> "  Type  cut off  and press Enter to do it,
> anything else stops:"
This is the right shape of danger gate.
The misleading line is the promise about Windows' own services:
see the check below.
The screen never names those services,
so the beginner cannot tell a kept-alive service from a kept-alive risk.

### Promises Windows or the design cannot deliver

1. Lockdown keeps networking working.
   Screen h) says:
   > "Windows' own services that the internet needs stay allowed,
   > so your connection keeps working."
   The current lockdown does not rely on Windows' own rules staying allowed;
   it first writes its own bootstrap allow rules for named services,
   checks readiness,
   > and refuses to proceed if essentials are missing
   (`package/windows-firewall/cli/src/cmd_posture.rs`,
   > `lockdown` and `bootstrap_plan`;
   `package/windows-firewall/core-rust/src/policy.rs`,
   > `readiness`).
   B1's screen omits that pre-step entirely,
   so flipping default-outbound to block alone would cut DHCP and DNS
   on a PC whose built-in rules do not already allow them outbound.
   The architecture section does not mention bootstrap services at all.

2. Full control through one card.
   > "A complete rule,
   > including Windows' own,
   > is a subject like any other:
   > the card's `rules` line names each individual rule,
   > and that name opens a rule card whose `edit` verb takes long flags for every field Windows keeps."
   No screen shows that edit card.
   The Hardest section concedes:
   > "Plain-language coverage for fields the card does not show is unsolved."
   So the promise "every field" rests on flags a beginner cannot use,
   for fields like `RuleDetail`'s authorisation lists and security flags.

3. "Windows already allows it" in scenario a).
   Windows Firewall gives block rules precedence over allow rules
   for matching traffic (the current engine judges in that order,
   `package/windows-firewall/core-rust/src/reach.rs`,
   `judge`).
   A card that reports the allow without naming the winning rule
   can say "yes" while a block rule is deciding.
   B1's policy layer is the right place to prevent this,
   but the sample screen does not demonstrate it.

### Wrong or missing scenarios; grammar

All eleven scenarios have screens,
which A2 and A3 do not achieve.
The grammar is inconsistent in three places:
`wfwc steam block` is thing-then-verb,
but `wfwc refused discord` is noun-then-thing,
and `wfwc rules --background` folds Windows rules under `rules`,
while `wfwc <thing> rules` means the rules behind one thing.
`wfwc steam allow` meaning inbound in one screen and outbound in another
is the concrete harm.
The surface also carries two undo spellings,
`wfwc undo [<number>]` and `wfwc <thing> undo`,
with no rule stating which undo a beginner should reach for.
Scenario i) is strong:
> "Did you mean:
> wfwc steam ... wfwc schema a group of Windows rules"
but "a group of Windows rules" is an internal noun offered to a beginner
as a suggestion.

### Architecture

One rule concept is really attempted:
> "Everything is an `Entry`"
> "An entry carries an `Extra` map for fields the card does not show,
> so full control is not lost while the card stays plain."
The `Extra` map is the load-bearing piece.
It is named,
> but no field list,
> typing or round-trip rule is given,
so whether full control survives migration and edit is asserted,
> not shown.
One printer is located and checkable:
> "Every command returns a `Card`... `render::show` prints it as text or as JSON."
That is the strongest one-printer claim in the round,
because the value type,
> the banned shapes and the width test are all named.
The crate claim is wrong against the current tree:
> "A single Cargo workspace at `package/windows-firewall/Cargo.toml`"
There is no such file.
The tree has three standalone crates,
`core-rust`,
> `cli` and `windows-service`,
> each its own Cargo.toml,
and `core-rust/Cargo.toml` says it is a standalone crate.
Consolidating into one workspace is a build decision the owner must approve,
and B1 does not label it as one.

## B2: the ledger and the stage

### Walkthrough

Typing only the program name:
> "To name what you want,
> use one of these:"
> "    stop Steam reaching the internet        wfwc block steam"
The stuck line is the verb-first command the beginner must now type.
B1 and C1 (in its `connect` form) meet the beginner at the name they typed;
B2 sends them back to learn `block` before `steam`.
A second stuck line follows every change:
> "  Apply it:
>     wfwc apply" The beginner's first command never changes anything,
and nothing in the first screen says they will need two commands every time.

A program cannot connect:
> "To change it,
> stage the opposite:"
> "    wfwc allow discord"
"stage" is the design's own word,
> used on screen rows earlier:
> "Nothing is staged or changed."
A beginner who has never seen a terminal is asked to understand staging
before anything can happen.

A friend cannot reach the server:
> "To let your home network connect,
> stage this:"
> "    wfwc allow 6739 --in --from home"
`--in` and `--from` are flags with no words beside them on this screen.
The beginner must type two flags and a word whose meaning
(home network,
> this PC's subnet,
> or a profile literally named home)
is never defined on screen.

Undo:
> "Applied.
> The PC is back to how it was before decision 42."
> "The ledger keeps both steps:
> 43 takes back 42."
The stuck line is the arithmetic:
the beginner must believe that undo creates a new numbered decision
rather than erasing one.
`wfwc back <number>` requires remembering or finding a number,
which is the current tool's hex-code fault with decimal numbers.

Lockdown:
> "This covers every network and is hard to undo by memory."
> "  Apply it:
>       wfwc apply" followed,
> after apply,
> by:
> "  Type  cut off  and press Enter to cut off everything not allowed:"
The dangerous phrase is asked only at apply,
which B2 flags as its own uncertainty.
The screen also says:
> "Undo after applying:
>  wfwc back <number>   or   wfwc unlock"
Two undo routes,
> one of them needing a number the beginner was not told to keep.

### Promises Windows or the design cannot deliver

1. The staged file across elevation.
   > "`apply` elevated reads that file by path and re-checks its base fingerprint against the live firewall before writing a single rule."
   A fingerprint proves the firewall did not change.
   It does not prove who wrote the proposal.
   A low-privilege program that can write `%LocalAppData%\wfwc\staged.json`
   gets its proposal applied the next time an administrator runs `wfwc apply`.
   The privilege boundary is the file,
   > and B2 secures only its freshness.

2. "Two open connections end immediately."
   Screen d) says:
   > "Nothing else changes.
   > Two open connections end immediately."
   Adding a block rule does not kill established connections on Windows Firewall;
   they persist until they close or the service restarts.
   The number "two" is also unsourced on screen.
   B3 gets this right where B2 does not:
   > "Steam is offline and cannot open new connections to the internet."

3. Lockdown essentials,
   again generic:
   > "Windows' own services that the internet needs stay allowed,
   > so your connection keeps working."
   Same gap as B1:
   the current code writes bootstrap service rules first and checks readiness.
   B2's proposal screen lists none of them.

### Wrong or missing scenarios; grammar

All eleven scenarios are shown,
and the before/after proposal is
the clearest change preview in the round:
> "now    allowed by a rule Windows ships"
> "after  refused on all networks,
> by a new rule in the wfwc group"
The cost is a second command for every single change,
including a one-word inbound allow,
and the design concedes the test it has not run:
> "if every simple change feels slower,
> the fallback is a setting or a `--apply` form"
That fallback is an owner decision smuggled as a later option.
Grammar splits three ways:
questions are `wfwc why <thing>`,
changes are `wfwc block <thing>`,
and undo is `wfwc back [<number>]`,
while listings are `wfwc rules` and `wfwc ledger`.
A beginner meets four shapes for one job.
`wfwc edit <thing> --set f=v ...` exposes raw field names
to the same beginner the screens address in sentences.

### Architecture

One rule concept is stated as `Claim`,
with time objects (`Change`,
`Proposal`,
`LedgerEntry`) beside it.
That is honest,
and it is why undo-by-reversal can be one mechanism.
One printer is located:
> "Every proposal,
> answer,
> list and warning is a `Document`;
> one renderer prints it."
The weakness is that the proposal is a second persisted object
with its own file,
> fingerprint and staleness semantics,
so "one concept" holds for rules and not for the thing the user actually operates.
Migration is the most careful in the round on undo history,
importing `changes.jsonl` in order,
but the staged file adds a per-user store the current code does not have,
and its security is asserted by fingerprint alone.

## B3: apps and doors

### Walkthrough

Typing only the program name:
> "Steam is not in your list yet."
> "  Adding Steam to your list changes nothing;
> it gives Steam a name and a choice:"
> "    wfwc add steam"
The stuck line is the extra step:
the beginner typed a program name,
> got a screen about a list,
and must run a second command before any choice exists.
The vocabulary after that is the plainest in the round:
> "    wfwc steam offline      stop it going out"
> "    wfwc steam home         let your home network connect in"
A confirmation prompt follows,
> so **owner yes needed**.

A program cannot connect:
> "Go out to the internet       no   (you chose offline)"
> "  Change it:
>                  wfwc discord online"
Clean,
> and the update sentence is concrete:
> "Discord stays offline after updates,
> because your choice covers the whole Discord folder."
The stuck line is the assumption inside a):
Discord must already be in the list with a folder choice,
which is the state the beginner may not be in.

A friend cannot reach a server:
> "To let only your friend's address connect:"
> "    wfwc \"Minecraft server\" home --from 192.168.1.24"
The stuck lines are the quotes and the word `home`.
Quoting with escapes is a terminal skill being tested on a non-terminal reader,
and `home` here must mean "the home choice,
> narrowed to one address",
which contradicts the plain meaning established two lines earlier.
Scenario c) also redirects a port question to an app:
> "6739/tcp belongs to javaw.exe in C:\Games\Minecraft server."
> "In your list as \"Minecraft server\"."
If the server was never added,
> or runs under `svchost.exe`,
there is no app to redirect to.

Undo:
> "Change 12,
> today at 19:04:
>  Discord set to offline"
> "  To put back an older change:
>  wfwc changes" The change number is shown but never used in the undo command shown.
A beginner must then learn `wfwc changes` at the moment of regret,
as in B1.

Lockdown:
> "After this,
> an app can only reach the internet if you set it online."
> "  Type  cut off  and press Enter to do it,
> anything else stops:"
The gate is right.
The misleading line is:
> "Windows' own services that the internet needs stay allowed,
> so your connection keeps working."
Same bootstrap gap as B1 and B2.
B3 improves the list beside it:
> "Apps you set online,
> which stay allowed:
> Steam,
> Chrome,
> Minecraft server" but services are still unnamed.

### Promises Windows or the design cannot deliver

1. One app,
   one line,
   for every rule.
   Screen f) lists apps and doors:
   > "NAME                  GO OUT        OTHERS CONNECT IN"
   A user's real rules include address lists,
   > profile subsets,
   remote ports,
   > ICMP rules,
   > service-scoped `svchost.exe` rules,
   Store-app rules keyed by package id,
   and account-limited rules.
   All are present in the current `RuleDetail` and in the brief's 2,457 rules.
   None fits "online/offline" plus "nobody/home/anywhere".
   The architecture concedes the overflow:
   > "`advanced` edits are stored as extra grants on the same app"
   and the migration keeps leftovers visible:
   > "scope details that two choices cannot express... are kept as `advanced` grants on that app so nothing is lost"
   So full control is preserved by an escape hatch whose screen is never shown.
   `wfwc <app> advanced [--set f=v ...]` is a flag dialect,
   not a door.

2. "Refuse to edit Windows' or another user's rule without adoption."
   Then a Windows rule that blocks an online app cannot be fixed in place.
   Screen c) names exactly that shape:
   > "The only Windows rule for this port is limited to the \"Sandbox\" account,
   > so it does not apply to your account."
   Adoption is offered in the surface:
   > "wfwc adopt <rule> as <app>          put one background rule under an app"
   with no screen showing what adopting a rule the beginner cannot see does to it.

3. Version-folder coverage as identity.
   Screen k) promises:
   > "This is a new version folder.
   > It is covered because \"Discord\" follows the whole Discord folder,
   > including folders added by updates."
   That is true only because the app was added at the parent folder.
   A beginner who adds the version folder,
   > or whose app updates by
   replacing the binary in place under a new name,
   > gets no such promise,
   and the screen does not distinguish the two cases.

### Wrong or missing scenarios; grammar

All eleven scenarios have screens.
The misses are the brief's hard core:
the four-chromes fault is answered by app identity,
but an app chosen by name resolves to one path,
so four Chrome installs become an adoption problem the screens never stage.
Grammar is mostly uniform (`wfwc <app> <choice>`),
then breaks for the overflow:
`wfwc background google` searches background rules by free text,
`wfwc adopt <rule> as <app>` has a second keyword,
and `wfwc steam home --from 192.168.1.24` stacks a choice and a narrowing flag
whose interaction is never stated.
`pause` and `resume` switch rules off and on,
a third vocabulary beside online/offline,
for a beginner who was promised two choices.

### Architecture

`Grant` is one rule concept,
and `ForeignGrant` is explicitly a second,
read-only type,
so the "one concept" claim holds only inside wfwc's own list.
That boundary is defensible and is stated honestly,
but it means diagnosis must join two types,
and the join is where the brief's sandbox-account fault lived.
One printer is located:
> "Every command returns one `View`,
> and one renderer prints it as text or JSON."
The app layer is the risk the design names:
identity across updates,
> Store apps in protected places,
> and `svchost.exe` holding many services under one path.
Migration derives choices from old folder rules and parks the rest in `advanced`,
so the simple desk can be accurate while silently incomplete
unless the desk shows the advanced leftovers,
> which no screen does.

## C1: task verbs

### Walkthrough

Typing only the program name:
scenario a) shows bare `wfwc`,
not a program name:
> "Welcome.
> wfwc controls the Windows Firewall so you never open its built-in screens."
> "One quick setup first (asks for administrator once):"
The stuck line is the setup lecture before any help.
A beginner who typed `wfwc steam` has no command at all:
the surface has no `wfwc <thing>` form.
They must learn `connect`,
> `serve` and `cut` before their first success.
Prompts (`[y/N]`) are **owner yes needed**.

A program cannot connect:
the fused diagnose-and-fix is the design's real strength:
> "Why:
> connections going out are blocked by default,
> and no rule allows Chrome."
> "Let Chrome reach the internet on all networks?
> [y/N] y" The stuck line is "on all networks":
home,
> work and public are offered as one scope
with no sentence about what public means in a cafe.
The same one-command flow misleads in the inverse case:
if Chrome is refused by an explicit block rule,
> not by the default,
`connect` must say so,
> and no screen shows that branch.

A friend cannot reach the server:
> "Let others on your home network reach my-server.exe on port 8080?
> [y/N] y"
> "For one friend only:
> wfwc serve 8080 --from 192.0.2.50"
This is the shortest correct path in the round.
The stuck line is "your home network":
nothing defines it as this PC's private network,
and the address shown,
> `192.0.2.50`,
> is a documentation-range address
a beginner may copy literally from a real screen model.
The fault-fix screen shows the same pattern:
> "Port 6739 (TCP),
> used by sshd.exe (C:\Windows\System32\OpenSSH\sshd.exe)."
A real Minecraft-on-6739 beginner is shown SSH as the decider,
because the shared fault fix is about SSH.

Undo:
> "Last change:
> let Chrome reach the internet (going out,
> all networks),
> 2 minutes ago."
> "Take it back?
> [y/N] y" Clear for the last change.
There is no screen for an older change,
and `wfwc undo --list` offers history as a flag on the undo command,
which the beginner meets only in the last line.

Lockdown:
> "It can stop Windows Update,
> antivirus,
> and programs you have not allowed yet."
> "Turn on lockdown?
> Type \"lockdown\" to confirm:
> lockdown" Naming what stops is better than B1's generic reassurance.
The stuck line is the first:
nothing says which Windows services the tool allows first
to keep the network itself alive,
and the current lockdown's bootstrap step is absent from the screen
(`package/windows-firewall/cli/src/cmd_posture.rs`,
> `lockdown`).

### Promises Windows or the design cannot deliver

1. Same-terminal elevation,
   again.
   Screen j) shows:
   > "[Windows approval prompt appears]"
   > "Done.
   > Chrome can now connect out."
   in the same terminal.
   Windows sudo has a "new window" mode
   in which,
   > per `elevate.rs`,
   > the elevated run's output appears there and not here,
   and a disabled mode in which elevation cannot be tried at all.
   C1's shared architecture mentions sudo once and screens it as uniform.

2. Refusals without raw addresses.
   The fault list condemns per-address rows.
   Screen e) still leads with them:
   > "  1  chrome.exe     going out to 142.250.185.78:443 (TCP)   12 times"
   Grouping by program helps,
   but the first thing read is a raw address and port,
   exactly the shape the brief calls embarrassing.
   B1's refusal screen groups into "port 443 to 12 servers" instead.

3. Count-first listing.
   Screen f) opens:
   > "2457 Windows rules on this PC.
   > wfwc manages 49 folder rules covering 312 programs,
   > and 6 other rules."
   That is the brief's first fault,
   > counts naming nothing to act on,
   placed first,
   > with the actionable list below:
   > "  46 more:
   > wfwc rules --folders"
   A beginner must parse two counts to reach the list.

4. Scenario k) assumes its precondition.
   > "Discord is covered by your folder rule on C:\Users\user\AppData\Local\Discord."
   The command shown is `wfwc rules discord`,
   which reports a folder rule that may not exist.
   "the rule moves to the new folder within seconds"
   depends on the service's sweep cadence and a junction or folder scan,
   neither timed in the design.
   The current reconciler approach is scan-and-sweep,
   so "within seconds" is a promise about a timer nobody states.

### Wrong or missing scenarios; grammar

Scenario a) does not answer "typing just the program name":
there is no such command in C1.
The typo screen is good:
> "I don't know \"conenct\".
> Did you mean:
> connect    let a program reach the internet"
but it only covers mistyped verbs,
> not a mistyped program name
(`wfwc connect chromee`),
> which is the likelier beginner typo.
Grammar is task-shaped,
> then `set` becomes a bag:
`wfwc set lockdown`,
> `wfwc set sync now`,
> `wfwc set <rule> <state>`,
`wfwc set <setting>` for firewall,
> default and network type.
One verb,
> four shapes.
`wfwc refusals allow <n>` numbers entries the beginner must remember
from a list that re-sorts as new refusals arrive;
C3 faces the same problem and at least screens the stale-number error.

### Architecture

The shared engine is the most concretely checked part of file C:
one `Rule` with a `Scope` enum replaces `Rule` plus `Watch`,
and the migration preserves Watch fields by name.
That matches the current tree,
where `Watch` lives in `config.rs` beside `Rule` in `model.rs`.
But C1's own layer admits a second judge:
> "it duplicates a little of the engine's judgment in the task layer,
> which is the price of fusing diagnosis into the fix."
Duplicated judgement is how `why` and the fix disagree,
which is the brief's sandbox-account fault.
One printer is located in the shared renderer (`Report` to text or JSON),
and that part is believable across C1 to C3.
The crate claim needs the same correction as B1 and B2 in reverse:
C keeps three crates,
> which matches the tree,
but says each is "a standalone Cargo workspace as the repository requires",
while the kernel of truth is that each crate declares itself standalone
to stop an ancestor workspace absorbing it.
Whether relaxing the crate-wide gate is safe is correctly labelled a question.

## C2: one object, one grammar

### Walkthrough

Typing only the program name:
> "wfwc controls the Windows Firewall.
> One grammar:
> wfwc <verb> <thing>."
The stuck line is that sentence itself.
It teaches the grammar before it helps,
which is the gcloud fault of requiring internal nouns first.
`wfwc steam` is not a command in C2,
so the literal scenario a) fails.

A program cannot connect:
> "Going out:
> blocked.
> Default for going out is block;
> no rule allows Chrome."
> "To let it connect out:
> wfwc allow chrome --out"
The diagnosis is correct and complete in two lines.
The stuck line is `--out`:
a flag,
> unexplained,
> that the beginner must type to fix what they just read.
Diagnosis and fix are two commands,
> as C2 itself concedes:
> "Its `set` verb is regular but broad,
> so it carries more meaning per verb."

A friend cannot reach the server:
> "To open it on your home network:
> wfwc allow 8080 --in --home"
Two flags (`--in`,
> `--home`) and a port the beginner must supply.
The follow-up line then widens the lesson:
> "Done.
> For one friend:
> wfwc allow 8080 --in --from 192.0.2.50"
Nothing says the second command replaces or narrows the first,
so a beginner may run both and end with the wider rule.

Undo:
> "Last change:
> allow chrome.exe going out,
> all networks,
> 2 minutes ago."
> "Take it back?
> [y/N] y" A prompt,
> so **owner yes needed**,
and inconsistent with C2's other change screens,
which show no confirmation at all:
> "$ wfwc allow chrome --out"
> "Allow chrome.exe going out on all networks."
> "Done.
> Take it back:
> wfwc undo" One verb asks,
> the next does not.
A beginner cannot learn when a command will ask.

Lockdown:
> "$ wfwc set lockdown on"
> "Turn on lockdown?
> Type \"lockdown\" to confirm:
> lockdown" The typed phrase is the right gate.
The stuck line is the command shape:
`set lockdown on` must be learned beside `set firewall off`,
`set default out block`,
> `set network private` and `set sync now`,
five meanings in one verb,
> none listed on the lockdown screen itself.
No bootstrap services are named,
> as in C1.

### Promises Windows or the design cannot deliver

1. Codes a beginner can act on.
   Screen e) replaces the current hex code with shorter codes:
   > "  a1  chrome.exe     going out to 142.250.185.78:443 (TCP)   12 times"
   > "Allow one:
   > wfwc allow a1"
   The brief's fault was refusal rows "identified by hex codes".
   `a1` is still a code the beginner must copy,
   now with the extra risk of resembling a cell reference or a drive.
   The screen's result line also over-promises scope:
   > "Allow chrome.exe going out to 142.250.185.78:443 (TCP),
   > all networks."
   Allowing chrome.exe to one refused address on all networks
   is a broader rule than the refusal that prompted it,
   and the beginner is not told the rule will outlive that one server.

2. "why is list narrowed to one thing and judged."
   Screen b) never shows `list` producing the why answer.
   The unification is asserted in the idea paragraph,
   then each screen is written separately,
   which is how the current per-command formatting grew.

3. `set <rule> port 8080`:
   > "`wfwc set <rule> port 8080`"
   A rule has a local port and a remote port.
   The grammar does not say which one this sets,
   so the full-control verb can write the wrong field confidently.

### Wrong or missing scenarios; grammar

Scenario f) repeats C1's count-first fault:
> "2457 Windows rules.
> wfwc manages 49 folder rules covering 312 programs,
> and 6 others."
Scenario a) is a verb list,
> the brief's alphabetical-help fault
in a shorter,
> friendlier form.
The closed verb set is real (`allow`,
> `block`,
> `why`,
> `list`,
> `undo`,
> `set`),
and that is C2's strength.
But `list` carries five views (`rules`,
> `refusals`,
> `ports`,
> `history`,
> `logs`) behind one noun,
> so the closed set is closed only at the first word.
Backup hides inside `set backup save|restore|reset`,
and completions,
> setup,
> service and uninstall are a tail of exceptions.

### Architecture

C2 is honestly the thinnest CLI here,
and its resolver "refuses an ambiguous match with a short ranked choice rather than guessing"
is the right rule for the four-Chromes fault.
One rule concept is inherited from the shared engine and is credible:
`Scope` (program,
folder,
port,
service,
everything) over the current `Rule`,
with folder rules expanded by the reconciler.
One printer is inherited too.
The gaps are at the edges the shared text does not cover:
the refusal code is a second identifier scheme beside rule ids,
re-resolved at apply time from a windowed list,
and `set` disperses into policy,
rule state and journal dispatch,
so "one grammar" is a CLI shape over several engines.
That is acceptable engineering,
but it is not the single-concept story the screens sell.

## C3: the refusal feed is home

### Walkthrough

Typing only the program name:
> "wfwc shows what the Windows Firewall refused,
> and lets you allow it in one step."
> "Setup first (asks for administrator once):
> wfwc setup" The stuck line is that there is nothing to type the program name into.
`wfwc steam` is not in the surface.
The first screen is a feed that,
> on a fresh setup,
> is empty,
and the design says so:
> "After setup,
> this screen fills with what was refused,
> grouped by program."
A beginner whose first problem is proactive
("my friend cannot reach my server",
> nothing refused yet)
meets an empty feed and a secondary `why` verb.

A program cannot connect:
> "  1  chrome.exe     going out to 142.250.185.78:443 (TCP)   12 times"
> "Allow one:
> wfwc allow 1"
Short and direct.
The stuck line is the number:
it is an index into a windowed,
> re-sorting list.
C3 knows this and screens the failure:
> "There is no refusal entry 99 in the last hour."
But the common failure is not 99,
it is that entry 1 is a different program when the beginner types it,
because a new refusal arrived between reading and typing.
Re-resolving evidence "at apply time" does not fix a changed index;
it ensures the wrong program is allowed accurately.

A friend cannot reach the server:
> "  1  my-server.exe  coming in on port 8080 (TCP) from 192.0.2.50   4 times"
> "Allow my-server.exe coming in on port 8080 (TCP) from 192.0.2.50,
> home network."
These two lines contradict each other.
The first narrows to one friend's address.
The second adds "home network",
so the resulting rule is either one address or a subnet,
and the beginner cannot tell which they just authorised.
This is the most misleading single line in file C,
because both halves sound precise.

Undo:
> "Last change:
> allow chrome.exe going out (from refusal 1),
> 2 minutes ago."
Clear.
The stuck line is "from refusal 1":
the provenance is a feed position that no longer exists,
so the history sentence points at nothing the beginner can re-open.

Lockdown:
> "Done.
> Lockdown is on.
> New refusals appear on the home feed;
> allow them with wfwc allow <n>."
The stuck line is the recovery path:
after lockdown,
> the beginner's way back to a program is
to wait for it to be refused,
> then find it in a feed,
then type its unstable number.
No bootstrap services are named,
> as in C1 and C2.

### Promises Windows or the design cannot deliver

1. The feed without elevation.
   > "The home feed reads the security log through the background helper,
   > so it does not ask when the helper is installed"
   The current pipe DACL grants only LocalSystem and Administrators,
   and the current code states reads do not go through the pipe
   (`package/windows-firewall/core-rust/src/ipc.rs`).
   Routing refusal reads through the service means widening that DACL
   or adding a read-only pipe with its own authorisation,
   neither of which C3 designs.
   A2 at least names this attack surface.
   C3 also assumes the security log is being written:
   recording refusals needs auditing switched on under an administrator
   (`package/windows-firewall/core-rust/src/audit.rs`),
   and the setup screen says only that it "turns on recording".

2. Feed-first diagnosis.
   The feed can only show what Windows refused and logged.
   A friend who cannot connect because the server is down,
   the router forwards nothing,
   or the port is owned by another program
   produces no refusal,
   or a refusal owned by the wrong program.
   C3's own text keeps the proactive path secondary:
   > "`wfwc why <thing>` remains for proactive questions before any refusal exists."
   Scenario c) is therefore answered by assuming its conclusion.

3. Scenario k) is C2's screen reused:
   > "Covers Discord.exe in app-1.0.9015 now."
   > "With the background helper running,
   > the rule moves to a new versioned folder within seconds."
   Same unstated sweep timer,
   > same assumed folder rule.

### Wrong or missing scenarios; grammar

Scenarios b) and e) are the same screen twice,
which wastes the eleven-scenario budget that could have shown
an empty feed,
a stale number,
or a refusal with no program path,
all of which happen on the owner's PC (service refusals under `svchost.exe`).
Grammar is mostly the shared C surface,
with `allow <n|thing>` overloading one verb for two jobs:
act on a feed entry,
or name a thing.
That overload is convenient and is also why the scope contradiction above can hide:
the reader cannot tell which job produced the rule.
`list ports|history|logs` as zero-argument views beside `rules [text]`
is a fourth shape in a surface sold as small.

### Architecture

C3 adds a feed projection and an `Evidence` type over the shared `Rule`.
That is a second user-facing model,
grouped,
coded and numbered by a window,
sitting in front of the one rule concept.
The design is candid:
> "This is more than C2 (a projection and an evidence type) but less task logic than C1."
One printer is inherited and credible.
What is not designed is the identifier discipline:
feed numbers are positional,
> feed codes are group hashes
(the current code's `blocked::code` is an FNV hash of program,
> direction,
> port,
> protocol),
and rule ids are 12-hex strings in display names.
Three naming systems for one command surface,
and the beginner meets all three.

## Ranking of all nine

1. B1
2. C1
3. B3
4. A1
5. B2
6. C2
7. C3
8. A2
9. A3

Adjacent reasons:

B1 over C1:
B1 accepts the literal scenario a) input,
a bare program name,
and shows its reading of it ("I read ... as a program name"),
then ends every card with one copyable next command.
C1 requires learning `connect`,
`serve` and `cut` first,
and its first screen is a setup lecture.

C1 over B3:
C1 diagnoses and fixes in one verb with no prerequisites,
and takes a port directly (`serve 8080`).
B3 requires adding an app before any choice exists,
redirects port questions to app cards,
and parks real rule fields in an `advanced` view no screen shows.

B3 over A1:
B3 shows all eleven scenarios as screens,
names its full command surface,
and folds 2,400 rules into one app line that is actionable.
A1 hides backup,
install,
service and history behind `wfwc more`,
and its `Permission` type cannot hold the current rule fields.

A1 over B2:
A1 answers and offers the fix on one screen with a recommended choice.
B2 makes every change cost a second command (`apply`),
strands the beginner at a proposal they must act on,
and trusts a staged file across the elevation boundary.

B2 over C2:
B2 shows an exact before-and-after for every change
and gives undo a numbered ledger covering multi-rule changes.
C2's novice must run `why` then `allow` with `--in`/`--out` flags,
and act on refusal codes like `a1`,
while its confirmations appear on some commands and not others.

C2 over C3:
C2 has a proactive path for a friend who was never refused and logged.
C3's home is empty until a refusal is logged,
assumes scenario c)'s log entry exists,
and prints a self-contradicting scope line when allowing it.

C3 over A2:
C3 keeps `why`,
`rules` and `set` full control and shows exact screens.
A2 concedes it loses pre-refusal diagnosis,
ports and fine control,
and its notification button needs a user-session agent and a widened pipe
that no design here provides.

A2 over A3:
A2 at least answers in place (`y`/`n`) and shows an undo screen.
A3 demands editing a text file in an unnamed editor,
presents six of eleven scenarios as placeholders,
and places other programs' rules outside the list by design.

## Shortlist to show the owner

Three designs,
three different central ideas.
Combining parts is stated per design,
and nothing below blends all nine.

### 1. B1, the card for any name (from design-b.md)

Show first.
Exact changes required before the owner sees a build:

1. Fix the `allow` ambiguity:
   state on every card whether a proposed allow is going out,
   coming in,
   or both,
   in words,
   and never reuse `wfwc <thing> allow` for two directions.
2. Name the lockdown bootstrap services on the lockdown screen,
   by copying the current behaviour:
   write their allow rules first,
   check readiness,
   refuse if missing.
3. Show one full `edit` card for a Windows rule,
   with every field `RuleDetail` keeps,
   or admit in the design which fields stay command-only.
4. Prototype the clap grammar for a subject that is also a verb
   (`allow`,
   `block`,
   `undo`,
   `rules`,
   `refused`) before committing,
   and publish the quoting rule on the card itself.
5. Collapse the two undo spellings into one beginner command,
   with the per-thing undo as a line inside `wfwc changes`.
6. Correct the crate claim:
   either keep the three standalone crates the tree has,
   or label the single-workspace consolidation as an owner question.

Owner yes needed:
the "Press Enter to do it,
or Ctrl+C to stop" confirmation.

### 2. C1, task verbs that diagnose and fix (from design-c.md, shared engine)

Show second.
Exact changes required:

1. Add the literal scenario a) path:
   `wfwc <program>` must open the connect diagnosis,
   or the home screen must say,
   in its first line,
   to type `wfwc connect <program>`.
2. Rewrite the elevation screen for all three sudo modes,
   including "output will appear in a new window" and "sudo is turned off",
   following `package/windows-firewall/cli/src/elevate.rs`.
3. Rewrite refusals and rules screens count-last:
   grouped programs with counts of destinations,
   not raw `142.250.185.78:443` first,
   and no "2457 Windows rules" opener.
4. Show the explicit-block branch of `connect`
   (a named block rule decider beats the default),
   so diagnosis cannot default to "no rule allows it".
5. Give `set` a fixed table,
   one line per setting,
   and remove `set sync now` and `set backup ...` from the beginner surface
   into named commands or the service screen.
6. Name the lockdown bootstrap services,
   as for B1.

Owner yes needed:
`[y/N]` confirmations,
and the typed "lockdown" phrase
(which the current code already uses,
so this is a smaller ask than it looks).

### 3. B2, the staged ledger (from design-b.md)

Show third,
as the safety-first alternative.
Exact changes required:

1. Remove the cross-elevation trust in a user-writable staged file:
   stage in memory behind the elevation re-run,
   or re-derive the proposal from the words on the apply command,
   and state the threat model in the design.
2. Fix the established-connections promise:
   never say a new block ends open connections.
3. Ask the owner the question B2 already half-asks:
   stage-and-apply for every change,
   or proposal-first only for
   multi-rule and dangerous changes with a one-command confirm otherwise.
4. Replace `wfwc back <number>` as the beginner undo with `wfwc undo`,
   keeping numbers only inside the ledger screen.
5. Name the lockdown bootstrap services on the proposal,
   as for B1.
6. Define the scope flags (`--in`,
   `--from home`) in words on the first
   proposal screen that uses them.

Borrowed part,
stated:
the before/after proposal lines are B2's own;
nothing is taken from B1 or C1 except the undo-word fix in point 4,
which is B1's beginner spelling.

## What all nine miss

1. Nobody screens entering a program name that matches several programs.
   The brief's own fault is four identical `chrome.exe` rows.
   Only the shared C fault-fix and B1's refusal to act on a multi-match
   address it,
   and neither is in the main a-to-k flow where
   `wfwc connect chrome` and `wfwc chrome` simply assume one path.

2. Nobody screens the failure where the thing is not there:
   program not installed,
   server not listening,
   port owned by another program,
   firewall switched off,
   default outbound allow instead of block.
   Every friend scenario assumes a listening server and a logged refusal.
   Only A1 warns about the router,
   and only in passing.

3. Nobody designs Store apps,
   service-owned `svchost.exe` rules,
   IPsec-authenticated rules or adapter-locked rules as beginner screens,
   although the current model carries fields for all of them
   (`package_id`,
   `service`,
   `interfaces`,
   `secure_flags` in `RuleDetail`),
   and B2's own surface text names IPsec and adapter-locked rules as read-only.
   Full control is claimed everywhere and screened nowhere for these.

4. Elevation is screened as one happy path by A1 and file C.
   Windows sudo has disabled,
   inline and new-window modes,
   and they are not interchangeable on screen.
   Only the B designs screen a refusal of elevation with recovery steps.

5. Recording refusals is treated as a setup checkbox.
   It needs an administrator,
   a privilege and an audit policy change,
   and it fails silently into empty feeds and empty inboxes.
   No screen shows "recording is off,
   here is the one step",
   except by implication in B2's and C3's setup mentions.

6. Confirmations are inconsistent within designs,
   not just between them.
   C2 asks on undo and not on allow.
   B1 and B3 ask with Enter and Ctrl+C.
   C1 asks `[y/N]`.
   A1 asks with numbers and letters.
   No design states one confirmation rule,
   and none screens the scripted path (`--yes`,
   closed stdin) that the
   current lockdown code already handles by refusing to prompt without a terminal.

7. Undo after the world moved is ignored except by B2.
   Windows recreates rules,
   installers add theirs,
   the service sweeps folders.
   A last-change undo that assumes the rule it removes is still the rule it wrote
   will eventually undo the wrong thing or fail unexplained.
   Eight designs do not mention this case.

8. Nobody measured a screen with the actual audience.
   B1,
   B2 and B3 each propose a resolver or vocabulary measurement,
   which is to their credit,
   but no design shows a comprehension check,
   a width check on its own prose (the shared C text repeatedly exceeds
   the 100-column rule it sets for screens,
   outside the screens themselves),
   or a read-aloud pass,
   which is the cheapest test of "a person who has never used a terminal".

9. Nobody prices the comment rule.
   The owner decided the full Rust comment rule stays.
   File C's shared engine is the only architecture close to the current files,
   so it inherits the current comment density by construction.
   B1 to B3 redraw the module map wholesale,
   which means rewriting that density everywhere,
   and none of them counts it as work or risk.
   For a tool whose stated fault is embarrassment,
   the cost of keeping every new file at the current standard belongs in the estimate.

## What I could not check

Git was refused throughout,
per the run rules,
and the other session's worktree was not touched,
so no commit,
diff or history claim in this review rests on git output.
Windows itself is not available here:
Windows sudo modes,
toast behaviour from a service,
connection persistence after a new block rule,
and security-log contents were checked against the current source
(`elevate.rs`,
`ipc.rs`,
`audit.rs`,
`event_log.rs`,
`reach.rs`,
`policy.rs`) and against the designs' own admissions,
not against a live Windows PC.
The 2,457-rule fixture none of the designs ships was not replayed.
Authorship of the three files could not be established from the files alone,
beyond `design-a.md` naming Claude.
