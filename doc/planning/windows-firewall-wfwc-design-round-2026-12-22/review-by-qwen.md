# Review of the wfwc design round, by Qwen

Covers the designs A1,
A2,
A3,
B1,
B2,
B3,
C1,
C2,
C3 against `brief.md`,
the owner's audience and decided items,
and the current `package/windows-firewall` source.
Written 2026-12-22T01:18:12-05:00.
Design files are cited as `design-a.md:NNN`,
`design-b.md:NNN`,
`design-c.md:NNN`,
all under `doc/planning/windows-firewall-wfwc-design-round-2026-12-22/`.
Package source is cited by repo-relative path and line.

## How I judged

The owner's audience is the first filter:
"people who don't know how to code,
don't know what a terminal is,
and think gcloud has perfect UI/UX" (`brief.md:16` to `brief.md:19`).
The decided requirements are the second:
"Full control of every rule,
with undo" (`brief.md:32` to `brief.md:33`),
Windows only,
commands not a full-screen interface,
clap,
the Rust comment rule.
The architecture requirement is the third:
"the domain model (one rule concept)" (`brief.md:120`) and one renderer,
against the named faults "Each command formats its own output"
and "Folder rules and Windows rules are two models underneath" (`brief.md:50` to `brief.md:51`).
A design that leans on prompts,
notifications or a text file needs the owner's yes,
and must name it.
I weight novice usability first,
then full control with undo,
then one concept and one renderer,
then honesty about what Windows can deliver,
then grammar consistency.
Every criticism quotes the design line it answers.
Praise appears only where it moves the ranking.

Windows facts were checked against primary Microsoft documentation and the package source,
not from memory;
the exact passages and links are in "Sources checked".

## A1: programs by name, numbered choices

### Novice walkthrough

- Typing only the program name:
  the home screen is warm and usable,
  but it is a menu,
  not a command:
  "Type a number to deal with it,
  or" (`design-a.md:46`).
  A person who does not know what a terminal is must learn that a bare program name
  opens a numbered prompt loop.
  The line "Enter  leave" (`design-a.md:48`) is the only exit.
- A program cannot connect:
  clear and named,
  "Nothing has allowed it yet.
  It tried 1,511 times since 23:00."
  (`design-a.md:57`).
  The fix is a numbered choice,
  "1  Allow Cargo,
  and its updates" (`design-a.md:59`),
  so the person picks a number rather than typing a command.
  This is the prompt lean.
- A friend cannot reach a server:
  the strongest honesty in the round,
  "Your router may also need to forward port 25565.
  wfwc cannot see or change the router."
  (`design-a.md:76`).
  No other design names this limit.
  The diagnosis itself is plain and correct.
- Undo:
  plain,
  "Last change,
  2 minutes ago:
   stopped Adobe Acrobat."
  (`design-a.md:118`),
  with "Enter  undo it      h  see earlier changes      n  cancel" (`design-a.md:119`).
  A novice can follow it,
  but it is again a prompt,
  not a command.
- Lockdown:
  misleading. "From now on only allowed programs get out.
  You have allowed 23."
  (`design-a.md:127`).
  Windows' own allow rules still pass traffic after the default flips to block,
  so "only allowed programs get out" framed as "you have allowed 23" hides the roughly 2,300
  Windows rules that keep allowing their own traffic.
  The screen never says Windows' rules still apply.

### Promises, scenarios, grammar

- Full control of every rule is not deliverable by the shown model.
  `struct Permission { subject, way, from, networks, verdict, origin }` (`design-a.md:188`)
  carries no protocol,
  ports,
  ICMP,
  interfaces,
  edge traversal,
  service,
  package,
  user scoping or connection-security fields.
  The current `RuleDetail`
  (`package/windows-firewall/core-rust/src/model.rs:395` to `model.rs:434`) shows every field Windows keeps,
  and the brief decides "Full control of every rule" (`brief.md:32`).
  The command surface (`design-a.md:162` to `design-a.md:176`) has no per-rule field edit at all:
  `why`,
  `allow`,
  `stop`,
  `list`,
  `stopped`,
  `undo`,
  `lockdown`,
  `unlock`,
  `more`.
  A person cannot reach an arbitrary field of an arbitrary rule.
  This fails a decided requirement.
- Scenario k over-promises. "Junie is allowed.
  It updated to version 4327.10 yesterday and is still allowed."
  (`design-a.md:159`).
  Windows application rules take a full path,
  not a folder or wildcard:
  "The use of wildcard patterns ... isn't supported in application rules" (MS Learn rules page).
  A new versioned folder is a new path,
  so coverage needs a reconciler that rewrites rules.
  A1's architecture (`design-a.md:204` to `design-a.md:224`) describes no sweep or service
  keeping rules in step;
  "service" appears only as a command noun (`design-a.md:175`).
  The current service proves coverage is not instantaneous:
  "the periodic sweep remains the source of correctness when events are lost"
  (`package/windows-firewall/windows-service/src/watcher.rs:8`),
  interval five minutes (`watcher.rs:13`).
  A1 promises seamless coverage with no mechanism and no gap stated.
- The prompt lean is named,
  which is required and honest:
  "the numbered choices are line prompts ... this needs a yes" (`design-a.md:31` to `design-a.md:34`).
- Grammar is asymmetric:
  the pair is `allow` and `stop` (`design-a.md:166` to `design-a.md:167`),
  not `allow` and `block`,
  and the same job is reachable both as a numbered menu and as a command.
  `wfwc more` (`design-a.md:173`) is a grab-bag for backup,
  install,
  service,
  history and scripts.
- The sudo uncertainty is flagged honestly:
  "Whether a permission window from Windows sudo keeps output in the same terminal;
  prototype first."
  (`design-a.md:250` to `design-a.md:251`).
  This matches a real Windows limit (see C1).

### One concept, one renderer

Real on printing:
"one renderer for Screen (terminal or JSON)" (`design-a.md:222`),
"No other code prints."
(`design-a.md:224`).
One concept is claimed (`Permission`),
but it is narrower than a Windows rule,
so "Windows rules are compiled output of permissions" (`design-a.md:198`) cannot round-trip
every field of a foreign rule.
The concept is one,
but it is lossy,
which is why full control fails.

## A2: the inbox and notifications

### Novice walkthrough

- Typing only the program name:
  simple,
  "3 programs are waiting for your answer."
  (`design-a.md:273`),
  but the answer grammar is nonstandard:
  "Number,
  then y or n."
  (`design-a.md:277`)
  and "1y" / "y!"
  (`design-a.md:279` to `design-a.md:280`).
  A novice must learn that `1y` means yes to item one
  and `y!` means anyone.
  That is a private syntax,
  not a command language.
- A program cannot connect:
  works only after a refusal exists;
  the inbox is reactive.
- A friend cannot reach a server:
  fails before any refusal.
  A2 admits it:
  "Loses:
  diagnosis of inbound problems before anything was refused" (`design-a.md:317`).
  Screen c is just "item 3 asks:
  y = home network,
  \"y!\" = anyone" (`design-a.md:279`);
  if the friend has not connected and nothing was logged,
  there is no item and no answer.
- Undo:
  plain,
  "Take back \"yes to Cargo\" from 2 minutes ago?
   Enter yes" (`design-a.md:290`).
- Lockdown:
  not the dangerous cut-off the brief asks.
  "From now on new programs wait for your answer before reaching the internet."
  (`design-a.md:293`).
  That is a notify-on-new posture,
  not "cut off everything not allowed";
  existing unallowed programs are not addressed.

### Promises, scenarios, grammar

- Full control is refused by design:
  "It refuses to offer rules,
  ports or profiles as concepts"
  (`design-a.md:265`),
  and "Loses:
  ... ports,
  and fine control" (`design-a.md:318` to `design-a.md:319`).
  This fails the decided "Full control of every rule" (`brief.md:32`).
- Scenario f is the exact bare-count fault the brief names.
  "You said yes to 23 programs and no to 1."
  (`design-a.md:287`) names nothing to act on;
  the brief flags "names nothing to act on" (`brief.md:42`).
- The notification lean is named,
  as required:
  "notifications are a graphical element beside \"commands only\"" (`design-a.md:320` to `design-a.md:321`).
  The elevation attack surface is flagged:
  "also a new attack surface to review" (`design-a.md:314`).
- Grammar mixes a private answer syntax (`1y`,
  `y!`) with verb commands
  (`stop`,
  `answers`,
  `undo`,
  `ask-about-everything`,
  `stop-asking`,
  `design-a.md:304` to `design-a.md:309`).

### One concept, one renderer

Not delivered. "The service owns the model" (`design-a.md:310`),
"the command only reads and answers over the pipe" (`design-a.md:312`).
No single renderer is specified,
and the model is a queue of questions plus a list of answers,
not one rule concept.
The brief's "one rule concept" (`brief.md:120`) and one renderer are not met.

## A3: one editable text file

### Novice walkthrough

- Typing only the program name:
  "Your list is applied."
  (`design-a.md:337`) points at a file.
  The real surface is "the list (wfwc edit)" (`design-a.md:339`),
  a text file with sections
  "may use the internet:",
  "must stay offline:",
  "everything else:
  stopped" (`design-a.md:340` to `design-a.md:348`).
  A person who does not know what a terminal is is asked to edit a file,
  the one thing they will not do.
- A program cannot connect:
  "wfwc why cargo ... prints the reason and the line to add" (`design-a.md:354`).
  The fix is to add a line to a file and save.
  Diagnosis works;
  the fix is file editing.
- A friend cannot reach a server:
  same,
  "why 25565 ... prints the reason and the line to add" (`design-a.md:354`).
- Undo:
  "wfwc undo restores the previous list" (`design-a.md:356`).
  Simple,
  but only the person's list.
- Lockdown:
  "set \"everything else:
  stopped\";
  save shows who gets cut off" (`design-a.md:357`).
  Delivered through a file edit,
  with the same audience problem.

### Promises, scenarios, grammar

- Full control fails:
  "rules other programs make are outside the list" (`design-a.md:380`).
  Windows' own rules are not in the file,
  so the person cannot control every rule.
- The text-file lean is NOT named as a question for the owner.
  The only owner questions in `design-a.md` are A1's (`design-a.md:30`) and A2's (`design-a.md:320`);
  A3 (`design-a.md:327` to `design-a.md:380`) has none.
  The run requires a text-file lean to be named for the owner's yes;
  A3 omits it.
- The author admits the audience mismatch:
  "Loses:
  guidance for someone who has never edited a file"
  (`design-a.md:379`).
- Grammar is thin and consistent (`edit`,
  `why`,
  `stopped`,
  `undo`,
  `design-a.md:364` to `design-a.md:368`),
  but the file's section syntax is the real grammar the person must learn.

### One concept, one renderer

Not delivered.
The model is "parse file,
compile to Windows rules,
diff,
apply" (`design-a.md:369` to `design-a.md:373`);
no single renderer is specified,
and foreign rules live outside the model entirely.
"The smallest code of the three" (`design-a.md:374`) is true,
but it buys that by dropping full control.

## B1: one subject, one card, one next step

### Novice walkthrough

- Typing only the program name:
  a card that names the thing and the guess,
  "I read \"steam\" as a program name and found one:"
  (`design-b.md:52`),
  then "What you can do next" with the exact command printed (`design-b.md:61` to `design-b.md:64`).
  The novice copies the next command rather than constructing it.
  This is the strongest novice affordance.
- A program cannot connect:
  named decider and evidence,
  "A rule wfwc made for you refuses it" (`design-b.md:82`),
  "Windows also recorded 14 refused connections ... all to port 443" (`design-b.md:84`),
  and the fix command printed (`design-b.md:88`).
- A friend cannot reach a server:
  the best diagnosis in the round.
  "Can your friend at 192.168.1.24 connect to it?"
  (`design-b.md:102`),
  "The only rule about port 6739 is limited to the \"Sandbox\" account" (`design-b.md:103`),
  with both a home-network and a single-address fix printed (`design-b.md:108` to `design-b.md:109`).
  It excludes the sandbox rule,
  matching `reach.rs:124` to `reach.rs:126`.
- Undo:
  a before-state card,
  "Before that change,
  Steam could reach the internet on every network."
  (`design-b.md:203`),
  plus per-subject undo "wfwc steam undo" (`design-b.md:212`).
- Lockdown:
  honest about direction,
  "Connections coming in are not changed."
  (`design-b.md:224`),
  and gated by "Type  cut off  and press Enter" (`design-b.md:235`).
  One over-reassurance:
  "Windows' own services that the internet needs stay allowed,
  so your connection keeps working."
  (`design-b.md:228` to `design-b.md:229`).
  Core networking keeps working,
  but Windows Update and antivirus can stop;
  C states this plainly (`design-c.md:375`).

### Promises, scenarios, grammar

- Full control is explicit and deliverable:
  "edit verb takes long flags for every field Windows keeps" (`design-b.md:355` to `design-b.md:358`),
  unsafe fields "appear read-only with the reason" (`design-b.md:358`),
  and "An entry carries an Extra map for fields the card does not show,
  so full control is not lost"
  (`design-b.md:371`).
  This is the only design that shows how every field stays reachable.
- Scenario k is honest:
  it warns the versioned folder stops covering after an update
  and offers the parent folder (`design-b.md:290` to `design-b.md:322`).
- Screen j shows the denial path safely ("wfwc asked Windows to run it as administrator,
  and Windows did not allow it",
  `design-b.md:277` to `design-b.md:278`)
  and the admin-terminal fallback (`design-b.md:282` to `design-b.md:285`),
  but does not show the new-window-mode success case where output appears elsewhere (see C1).
- Grammar is the main risk,
  and it is acknowledged:
  subject-first `wfwc <thing> <verb>`
  (`design-b.md:327` to `design-b.md:335`) sits beside verb-first globals like `wfwc lockdown` and `wfwc refused`.
  A subject equal to a verb needs quoting,
  "wfwc \"allow\"" (`design-b.md:359`),
  and the author flags "check clap parsing with -- and quoted words before building" (`design-b.md:444`).
  The card always prints a command the parser accepts,
  which mitigates the novice cost.
- The "one next step" rule has admitted exceptions for inbound scope and folder parent
  (`design-b.md:441` to `design-b.md:443`),
  labeled as an owner question.

### One concept, one renderer

Real. "Everything is an Entry" with a separate `Origin` field,
and Windows' `INetFwRule` is a projection
(`design-b.md:363` to `design-b.md:371`). "render:
the only code that turns a Card into terminal text or JSON"
(`design-b.md:385`).
Foreign rules normalize into the same `Entry`,
so there is one concept and one printer.

## B2: the ledger and the stage

### Novice walkthrough

- Typing only the program name:
  a plain card,
  "Reach the internet ... yes,
  through a rule Windows ships"
  (`design-b.md:484`),
  and "Every change is shown as a proposal before anything happens."
  (`design-b.md:491`).
- A program cannot connect:
  named decision,
  "Decided by decision 41 in your ledger" (`design-b.md:502`),
  and "To change it,
  stage the opposite:
  wfwc allow discord" (`design-b.md:509`).
- A friend cannot reach a server:
  correct sandbox exclusion (`design-b.md:524`),
  and a staged fix "wfwc allow 6739 --in --from home" (`design-b.md:529`).
- Undo:
  the strongest in the round. "wfwc back 42" stages the reverse (`design-b.md:623`),
  "The ledger keeps both steps:
  43 takes back 42."
  (`design-b.md:637`).
  Undo is a decision,
  not a remembered command.
- Lockdown:
  staged,
  then "Type  cut off  and press Enter" (`design-b.md:665`),
  with the same "connection keeps working" over-reassurance (`design-b.md:654` to `design-b.md:655`).

### Promises, scenarios, grammar

- The novice cost is real and admitted:
  every change is two commands,
  stage then `wfwc apply`
  (`design-b.md:550` to `design-b.md:551`),
  and "The extra step is a real cost."
  (`design-b.md:843`).
  For the owner's terminal-naive audience,
  a second command on every ordinary change is friction.
- Full control and undo are the best specified:
  "Undo is not a separate path:
  it is a new proposal carrying the reverse" (`design-b.md:783`),
  stale-checked against current state (`design-b.md:817`),
  and "The ledger must restore by claim,
  not id" (`design-b.md:840`).
- Correctness honesty is strong:
  stale-proposal refusal,
  partial-failure rollback on the twenty-fifth write
  (`design-b.md:853` to `design-b.md:855`).
- Grammar is uniform verb-first (`wfwc <verb> <thing>`,
  `design-b.md:746` to `design-b.md:765`),
  with `apply`,
  `discard`,
  `back`,
  `stage`.
  It renames the current `undo` to `back`,
  a small divergence from the existing surface but consistent within B2.
- Screen j shows denial plus safe retry (`design-b.md:702` to `design-b.md:710`);
  like B1 it omits the new-window-mode success note.

### One concept, one renderer

Real. "A Claim says ..." and foreign rules normalize to `Claim` (`design-b.md:778` to `design-b.md:783`);
"render:
one Document value ... the only code that makes terminal text or JSON"
(`design-b.md:795` to `design-b.md:796`).

## B3: apps and doors

### Novice walkthrough

- Typing only the program name:
  the simplest steady-state model,
  "Go out to the internet ... yes" / "Others connect in to it ... no"
  (`design-b.md:891` to `design-b.md:892`),
  and "Adding Steam to your list changes nothing" (`design-b.md:894`).
- A program cannot connect:
  "You set Discord offline."
  (`design-b.md:916`),
  with "wfwc discord online" printed (`design-b.md:921`).
- A friend cannot reach a server:
  correct sandbox exclusion (`design-b.md:938`),
  but a port question is redirected to an app card:
  "wfwc \"Minecraft server\" home" (`design-b.md:942`).
  A one-off port question becomes an app choice.
- Undo:
  "Putting it back sets Discord to online,
  as it was before."
  (`design-b.md:1035`).
- Lockdown:
  "Type  cut off" (`design-b.md:1063`),
  "Who may connect in does not change."
  (`design-b.md:1058`),
  same "connection keeps working" over-reassurance (`design-b.md:1058`).

### Promises, scenarios, grammar

- The two choices are the clearest vocabulary for a novice,
  but full control is an escape hatch:
  "advanced [--set f=v ...] edit one rule behind the app directly"
  (`design-b.md:1155`),
  and foreign rules are read-only until adopted:
  "Refuse to edit Windows' or another user's rule without adoption."
  (`design-b.md:875`).
  The author admits "anything outside the two choices lives in an escape hatch" (`design-b.md:1292`).
- Scenario k is honest about versioned folders (`design-b.md:1110` to `design-b.md:1141`).
- Grammar mixes subject-first state words (`wfwc <app> online|offline|nobody|home|anywhere`,
  `design-b.md:1149` to `design-b.md:1151`) with verb-first globals (`add`,
  `adopt`,
  `apps`,
  `refused`).
  The state words are adjectives,
  a different pattern from verbs,
  but very learnable.

### One concept, one renderer

Partly claimed,
not fully delivered.
The architecture says "there is still one rule model and one compiler"
(`design-b.md:1188`),
but it introduces a separate read-only type:
"Windows' own rules and other users' rules are ForeignGrant's" (`design-b.md:1186`).
That is two concepts underneath,
the same shape as the fault "two models underneath" (`brief.md:51`).
B1 and B2 normalize foreign rules into the one type with an `Origin`;
B3 keeps a parallel `ForeignGrant`.
One renderer is real:
"render:
one View type ... and the only terminal and JSON renderer"
(`design-b.md:1200` to `design-b.md:1201`).

## C1: task verbs, fused diagnose and fix

### Novice walkthrough

- Typing only the program name:
  a home that guides,
  "wfwc connect chrome ... let a program reach the internet" (`design-c.md:269`),
  after a one-time "wfwc setup" (`design-c.md:264`).
- A program cannot connect:
  the best novice flow for changing things.
  One command diagnoses and offers the fix inline:
  "Chrome cannot reach the internet."
  (`design-c.md:281`),
  "Let Chrome reach the internet on all networks?
  [y/N] y" (`design-c.md:285`),
  "Done."
  (`design-c.md:286`).
  This directly answers the gcloud fault
  "errors tell you to run other commands instead of offering to" (`brief.md:57`).
- A friend cannot reach a server:
  "wfwc serve 8080" diagnoses then offers
  "Let others on your home network reach my-server.exe on port 8080?
  [y/N]" (`design-c.md:298`).
  It does not name the router/NAT limit for an internet friend;
  A1 does (`design-a.md:76`).
- Undo:
  "Last change:
  let Chrome reach the internet ... Take it back?
  [y/N] y" (`design-c.md:363` to `design-c.md:364`).
- Lockdown:
  the most honest in the round:
  "It can stop Windows Update,
  antivirus,
  and programs you have not allowed yet."
  (`design-c.md:375`),
  "wfwc saves your current settings first,
  so you can undo."
  (`design-c.md:377`),
  gated by typing "lockdown" (`design-c.md:380`).

### Promises, scenarios, grammar

- Screen j over-promises what Windows delivers.
  All three C designs print,
  in the same terminal,
  "Re-running with administrator (Windows sudo)."
  then "[Windows approval prompt appears]" then "Done."
  (`design-c.md:408` to `design-c.md:410`,
  repeated at `design-c.md:637` and `design-c.md:869`).
  The default sudo mode is "In a New Window",
  which "will open a new elevated console window
  and run the command in that window" (Microsoft devblog).
  The package already knows this:
  `SudoMode::NewWindow` warns "the elevated run's output will appear there and not here"
  (`package/windows-firewall/cli/src/elevate.rs:325` to `elevate.rs:329`).
  C cites `elevate.rs` (`design-c.md:116`) but its screen ignores the mode split the file implements.
  A1 flags this exact uncertainty (`design-a.md:250`);
  C does not.
- Full control is real but not demonstrated.
  C keeps the unified `Rule`
  ("One Rule with a Scope enum replaces the separate Watch",
  `design-c.md:80`) over the current engine,
  whose `RuleDetail` carries every Windows field (`model.rs:395` to `model.rs:434`),
  and "Full control of every rule is through set" (`design-c.md:249`),
  but the only field edit shown is "wfwc set <rule> port 8080" (`design-c.md:250`).
  Every other field is asserted,
  not screened.
  B1 shows the every-field story (`design-b.md:355`).
- The intent layer duplicates judgment:
  "it duplicates a little of the engine's judgment in the task layer"
  (`design-c.md:438`).
  That is a second decision site,
  though not a second printer.
- Scenario k is honest about the gap:
  "Without it,
  Discord is uncovered until you run wfwc set sync now."
  (`design-c.md:425`),
  matching `watcher.rs:8`.
  This is the only design family that screens the gap.
- Scenario f leads with the intimidating total,
  "2457 Windows rules on this PC."
  (`design-c.md:340`),
  the exact number the brief flags,
  before naming the person's actionable rules.
- Grammar is task verbs,
  mostly verb-first;
  `set <setting>` and `set <rule> <state>` overload one verb
  (`design-c.md:240` to `design-c.md:241`),
  and `refusals allow <n>` nests a verb (`design-c.md:237`).

### One concept, one renderer

Real on both.
One `Rule` with a `Scope` enum replaces `Watch` (`design-c.md:80`),
and "One render module turns a Report into terminal text or --json" (`design-c.md:129`),
"Commands never call println!
or build tables."
(`design-c.md:131`).
The intent layer duplicates judgment,
not printing,
so the one-renderer claim holds;
the one-concept claim holds because foreign rules read into the same `Rule` (`design-c.md:66`).

## C2: one object, one grammar

### Novice walkthrough

- Typing only the program name:
  a home that teaches the grammar,
  "One grammar:
  wfwc <verb> <thing>."
  (`design-c.md:488`).
- A program cannot connect:
  two steps and a direction flag.
  "wfwc why chrome" then "To let it connect out:
  wfwc allow chrome --out" (`design-c.md:513`),
  then "wfwc allow chrome --out" (`design-c.md:514`).
  The author admits the cost:
  "A novice must run why then allow,
  and must understand --out versus --in."
  (`design-c.md:924`).
  For the owner's audience this is the wrong trade.
- A friend cannot reach a server:
  "wfwc why 8080" then "wfwc allow 8080 --in --home"
  (`design-c.md:527` to `design-c.md:528`).
  Two steps,
  two flags.
- Undo:
  "Take it back?
  [y/N] y" (`design-c.md:595`),
  plain.
- Lockdown:
  same honest wording as C1 (`design-c.md:606` to `design-c.md:607`),
  typing "lockdown".

### Promises, scenarios, grammar

- Screen j carries the same sudo over-promise as C1 (`design-c.md:637` to `design-c.md:639`).
- Full control is real via the rich `Rule` and `set`,
  but `set` is broad:
  "set dispatches to policy,
  rule state,
  or journal" (`design-c.md:668`),
  and "Its set verb is regular but broad,
  so it carries more meaning per verb."
  (`design-c.md:925`).
- Scenario k is honest (`design-c.md:654`);
  scenario f leads with the raw total (`design-c.md:571`).
- Grammar is the most uniform in the round (`wfwc <verb> <thing>`,
  `design-c.md:460` to `design-c.md:470`),
  which is its real strength,
  but uniformity is bought with the novice two-step and flag tax.
- The author ranks C2 first "because the stated aim is the smallest tool with the fewest commands and concepts"
  (`design-c.md:912`).
  That aim is the author's (`design-c.md:11`),
  not the owner's;
  the owner's stated aim is novice usability (`brief.md:16` to `brief.md:19`).
  The criterion is misaligned.

### One concept, one renderer

Real and the cleanest:
"one noun,
a closed verb set,
one resolver,
one renderer" (`design-c.md:672`),
foreign rules read into the same `Rule` (`design-c.md:66`).
No intent layer,
no feed layer.

## C3: the refusal feed is home

### Novice walkthrough

- Typing only the program name:
  the feed is home,
  "wfwc shows what the Windows Firewall refused,
  and lets you allow it in one step."
  (`design-c.md:720`).
- A program cannot connect:
  excellent reactive flow,
  "Why:
  going out is blocked by default;
  no rule allows Chrome."
  (`design-c.md:740`),
  then "wfwc allow 1" carries the evidence (`design-c.md:745`).
- A friend cannot reach a server:
  works when a refusal exists
  ("coming in on port 8080 ... from 192.0.2.50",
  `design-c.md:757`),
  but before any refusal the feed is empty and the proactive path is the secondary "wfwc why <thing>"
  (`design-c.md:697`).
  The friend address 192.0.2.50 is a documentation range,
  not a realistic home address.
- Undo:
  "Last change:
  allow chrome.exe going out (from refusal 1) ... Take it back?
  [y/N]" (`design-c.md:826` to `design-c.md:827`).
- Lockdown:
  honest (`design-c.md:838`),
  plus a recovery loop:
  "New refusals appear on the home feed;
  allow them with wfwc allow <n>."
  (`design-c.md:842`).

### Promises, scenarios, grammar

- Screen j carries the same sudo over-promise (`design-c.md:869` to `design-c.md:871`).
- Staleness is handled honestly:
  "allow <n> re-resolves the entry's evidence at apply time"
  (`design-c.md:706`),
  and an out-of-window number is refused with a recovery path (`design-c.md:908`).
- Full control is real via the rich `Rule` and `set` (`design-c.md:710`),
  same assertion as C1/C2,
  not screened per field.
- Scenario k is honest (`design-c.md:886`);
  scenario f leads with the raw total (`design-c.md:804`).
- Grammar has a deliberate duality,
  "allow <n|thing>" (`design-c.md:695`):
  a feed number or a named thing.
  It is explained,
  but it is two meanings for one verb.
  `cut` is used here while C2 uses `block` for the same job,
  a naming split across the C family.

### One concept, one renderer

Real,
with an extra layer.
One `Rule` and one `Report` renderer (`design-c.md:129`),
plus "a feed projection layer and an evidence type" (`design-c.md:895`).
The projection is derived from the one rule list and the security log,
not a second rule concept,
so one concept and one printer hold;
the cost is the extra projection and the staleness control.

## Ranking

Ranking:
B1 > C1 > B2 > C3 > B3 > C2 > A1 > A2 > A3.

- B1 over C1:
  B1 explicitly guarantees full control of every field
  ("Extra map",
  `design-b.md:371`;
  read-only with reason,
  `design-b.md:358`) and shows it,
  keeps a single judgment site,
  and never over-promises sudo.
  C1 only asserts full control (`design-c.md:249`),
  duplicates judgment (`design-c.md:438`),
  and shares the sudo screen over-promise (`design-c.md:408`).
  C1's fused one-step flow is its advantage,
  but it does not outweigh the decided full-control requirement.
- C1 over B2:
  C1 fuses diagnosis and fix into one command (`design-c.md:285`),
  directly fixing the gcloud "run other commands instead of offering to" fault (`brief.md:57`);
  B2 taxes every change with a second `apply` command,
  a cost its author admits (`design-b.md:843`).
  B2 wins undo rigor,
  but for the owner's novice-first priority the one-step flow outranks the two-step ledger.
- B2 over C3:
  B2's undo covers every rule at decision level,
  stale-checked,
  including foreign rules
  (`design-b.md:783`,
  `design-b.md:840`),
  and any change shows before and after;
  C3's strength is the reactive feed,
  while proactive diagnosis is secondary (`design-c.md:697`)
  and it adds a projection plus evidence layer (`design-c.md:895`).
  For "full control of every rule with undo" B2 is stronger;
  C3 wins only the reactive common case.
- C3 over B3:
  C3 keeps one rule concept,
  normalizing foreign rules into `Rule` with an origin
  (`design-c.md:66`),
  and full control via `set`;
  B3 introduces a separate read-only `ForeignGrant` (`design-b.md:1186`),
  two concepts underneath,
  and escape-hatches full control into `advanced` plus `adopt` (`design-b.md:1155`,
  `design-b.md:875`).
  B3's two-choice model is simpler to learn,
  but C3 wins the decided one-concept and full-control requirements.
- B3 over C2:
  B3's two-choice desk ("go out" / "others connect in",
  `design-b.md:891`) is a model a terminal-naive person can predict without direction flags;
  C2 makes the novice run `why` then `allow` and understand `--out` versus `--in`,
  its author's own admission (`design-c.md:924`).
  B3 still reaches every field via `advanced`;
  C2's cleaner grammar does not compensate for the novice tax.
- C2 over A1:
  C2 keeps the full rich `Rule` model and one clean concept and renderer,
  so it can give full control of every rule;
  A1's `Permission` cannot represent every Windows field (`design-a.md:188`) and has no field-edit verb,
  failing the decided full-control requirement (`brief.md:32`).
  C2's novice tax is real,
  but it meets the decided requirements;
  A1 does not.
- A1 over A2:
  A1 diagnoses proactively,
  so scenario c works before any refusal (`design-a.md:76`),
  and names one renderer (`design-a.md:222`);
  A2 explicitly loses inbound diagnosis before refusal (`design-a.md:317`),
  shows counts-only on f (`design-a.md:287`),
  and specifies no single renderer.
  A1 handles a core scenario A2 fails.
- A2 over A3:
  A2's reactive inbox is easier for a terminal-naive person than editing a file,
  and A2 labels its notification lean as an owner question (`design-a.md:320`);
  A3 asks the exact target audience to edit a text file (`design-a.md:329`),
  leaves Windows' own rules outside the list (`design-a.md:380`),
  and does not label its text-file lean for approval.
  Both fail full control;
  A3 is worse on audience fit and on naming its lean.

## Shortlist to show the owner

The shortlist spans distinct central ideas:
a resolved card (B1),
a fused task verb (C1),
and a staged decision ledger (B2).
Each keeps its own central idea;
borrowed parts are named.
The sudo fix is a correctness fix every shortlisted design needs,
taken from the existing `elevate.rs`.

### B1, the card

Central idea:
resolve any name to one card with one copied next step.
Exact changes first:

1.  Fix screen j to honor `SudoMode`:
    show the new-window warning and the disabled refusal
    from `elevate.rs:325` to `elevate.rs:329`,
    never an unconditional same-terminal "Done.".
2.  Settle the subject-first grammar:
    prototype clap with `wfwc "allow"` and `--`
    (`design-b.md:444`),
    and decide subject-first versus verb-first;
    the card must always print a command the parser accepts.
3.  Qualify lockdown:
    replace "connection keeps working" (`design-b.md:228`) with C's honest
    "can stop Windows Update,
    antivirus" (`design-c.md:375`),
    and say Windows' own allow rules still pass.
4.  Add the without-service coverage gap to screen k,
    borrowing C's wording (`design-c.md:425`).
5.  Optional borrow from C1:
    fuse the diagnose-and-confirm into the `allow`/`block` card
    so the novice confirms inline instead of copying a second command (`design-c.md:285`).

### C1, the fused task verb

Central idea:
the person's sentence is the command;
diagnosis and fix are one step.
Exact changes first:

1.  Fix the shared screen j sudo over-promise (`design-c.md:408`),
    honoring `SudoMode` as B1 must.
2.  Demonstrate full control of every field,
    not just `set <rule> port 8080` (`design-c.md:250`):
    screen `set` reaching the `RuleDetail` fields and read-only-with-reason for unsafe ones,
    borrowing B1's explicit every-field story (`design-b.md:355` to `design-b.md:358`).
3.  Remove the intent-layer judgment duplication (`design-c.md:438`):
    task verbs call `reach::judge` rather than re-deciding,
    keeping one judgment site.
4.  Add the router/NAT limit to `serve` for an internet friend,
    borrowing A1's line (`design-a.md:76`).

### B2, the staged ledger

Central idea:
every change is a staged before/after proposal;
undo is a numbered decision.
Exact changes first:

1.  Reduce the two-step tax for ordinary changes:
    a one-step confirm for simple single-rule changes,
    keeping stage/apply for multi-rule and dangerous ones.
    This is B2's own owner question
    (`design-b.md:843` to `design-b.md:846`) and needs the owner's yes.
2.  Fix screen j's success path to note the new-window mode,
    honoring `SudoMode` (`elevate.rs:325`);
    the denial path is already safe (`design-b.md:702`).
3.  Qualify lockdown "connection keeps working" (`design-b.md:654`) as B1 must.
4.  Add the without-service coverage gap to screen k,
    borrowing C's wording (`design-c.md:425`).

C3's evidence-carried feed (`design-c.md:745`) is worth borrowing into the home screen of whichever
design the owner picks,
and B3's two-choice vocabulary (`design-b.md:891`) is worth borrowing as plain words;
neither is blended into a single mega-design here.

## What every design misses

- The built-in firewall also reaches the user as a popup,
  not only a window.
  None of the designs says it will disable Windows' inbound "Windows Security Alert" notification
  or handle the block rules Windows auto-creates from it.
  A grep for "Security Alert",
  "notification prompt",
  "inbound notification",
  "DisableNotif" across `design-a.md`,
  `design-b.md`,
  `design-c.md` returns nothing.
  Microsoft documents that a non-admin who is prompted gets block rules created regardless of the answer,
  and that "Disable inbound notifications on all profiles ... disables the automatic creation of firewall rules"
  (MS Learn rules page).
  The owner wants to "never open the horrid builtin win firewall" (`brief.md:7`);
  the popup is built-in firewall UX that will still interrupt a novice,
  and no design suppresses it.
- The bootstrap from "doesn't know what a terminal is" to the first `wfwc`.
  Every scenario a presupposes the person is already at a prompt and typed the program name.
  No design says how a terminal-naive person launches the tool the first time.
  A Start-menu shortcut that opens a terminal running `wfwc` is still commands,
  within the decision,
  but none proposes it.
  B's elevation fallback teaches opening an admin terminal
  (`design-b.md:282` to `design-b.md:285`),
  not the initial launch.
- The transient folder-coverage gap and its two opposite risk directions.
  Windows has no native folder or wildcard rule (MS Learn rules page),
  so a folder rule covers a new program only after the service materializes a rule
  (`watcher.rs:8`,
  sweep five minutes at `watcher.rs:13`).
  In that window,
  on the owner's outbound-block PC,
  a new program in an allow folder is blocked
  (a usability gap) while a new program in a block folder is allowed (a security gap).
  C names the gap's existence (`design-c.md:425`),
  credit where due,
  but no design quantifies the window,
  distinguishes the two opposite directions,
  or proposes making coverage safe by default before the program runs.

## Authorship and bias check

`design-a.md` is labeled "Designs from Claude" (`design-a.md:1`);
`design-b.md` and `design-c.md` carry no author marker,
so I cannot identify which,
if either,
is mine.
I judged all the designs against the same owner criteria.
As a check,
I compared my ranking with each author's self-ranking:
B ranks B1 > B2 > B3 (`design-b.md:1265`),
and I concur with that internal order;
C ranks C2 > C1 > C3 (`design-c.md:912`),
and I diverge,
placing C1 above C2
because the owner weights novice usability over the author's minimalism aim.
I notice my top pick is B1,
whose file is unlabeled and could be mine,
so I re-examined B1 against C1 specifically and grounded B1's lead in the decided full-control requirement
(the `Extra` map and read-only-with-reason,
`design-b.md:371`,
`design-b.md:358`) and in C's sudo over-promise (`design-c.md:408`),
not in style affinity.
I praise A1's honesty about sudo and the router (`design-a.md:250`,
`design-a.md:76`) while ranking it sixth,
and I rank C's own first choice C2 only sixth,
which is the opposite of favoring a file because it might be mine.

## What I could not check

- I could not run any design:
  they are proposals,
  not code,
  and the host cannot link Windows programs
  (`package/windows-firewall/cli/BUILD:28`,
  target `x86_64-pc-windows-gnu`).
  Claims about runtime behavior are judged against the current source and Microsoft documentation,
  not a live run.
- I could not confirm authorship of `design-b.md` or `design-c.md`;
  no marker exists,
  so the bias check is by criteria and self-ranking divergence,
  not by knowing which file is mine.
- I did not read the other `review-*.md` files in the folder,
  per the run instruction,
  so this review is independent of them and may overlap or disagree without my knowing.
- I verified the cited Microsoft links land on the quoted passages with `agent-browser read`,
  and the package claims with `read` and `rg`;
  I did not render the designs' screens in a terminal,
  so column-width and color claims are taken from the design text,
  not measured.
- The lockdown "connection keeps working" claim is conditionally true (core networking allow rules),
  not strictly impossible;
  I flag it as over-reassuring rather than false,
  and I did not measure which Windows services stop on the owner's exact rule set.

## Sources checked

- Microsoft devblog,
  "Introducing Sudo for Windows":
  <https://devblogs.microsoft.com/commandline/introducing-sudo-for-windows/>
  "In a New Window ... will open a new elevated console window and run the command in that window.
  This is the default configuration option when sudo is enabled."
  "Inline ... stdin,
  stdout,
  and stderr all connected to the current window."
  "Input Closed ... spawned with its stdin closed ... will not work for processes that require further user input."
- Microsoft Learn,
  "Audit Filtering Platform Packet Drop":
  <https://learn.microsoft.com/en-us/previous-versions/windows/it-pro/windows-10/security/threat-protection/auditing/audit-filtering-platform-packet-drop>
  Workstation default General Success and General Failure are both "No";
  events 5152(F) blocked packet and 5157(F) blocked connection;
  recording must be enabled.
- Microsoft Learn,
  "Windows Firewall rules":
  <https://learn.microsoft.com/en-us/windows/security/operating-system-security/network-security/windows-firewall/rules>
  "Explicitly defined allow rules take precedence over the default block setting."
  "Explicit block rules take precedence over any conflicting allow rules."
  "The use of wildcard patterns ... isn't supported in application rules."
  "You can only create rules using the full path."
  "Disable inbound notifications on all profiles.
  This disables the automatic creation of firewall rules."
  A non-admin who is prompted gets block rules created regardless of the answer.
- Package source:
  `package/windows-firewall/cli/src/elevate.rs:70` to `elevate.rs:92` (SudoMode),
  `elevate.rs:325` to `elevate.rs:329` (new-window warning);
  `package/windows-firewall/core-rust/src/model.rs:395` to `model.rs:434` (RuleDetail fields);
  `package/windows-firewall/core-rust/src/reach.rs:124` to `reach.rs:126` (account-scoped exclusion);
  `package/windows-firewall/core-rust/src/lib.rs:40` to `lib.rs:43` (compile_error gate);
  `package/windows-firewall/core-rust/src/identity.rs:110` (12-hex id);
  `package/windows-firewall/core-rust/src/blocked.rs:214` (6-hex code);
  `package/windows-firewall/windows-service/src/watcher.rs:8` to `watcher.rs:14` (sweep is correctness,
  five minutes);
  `package/windows-firewall/cli/BUILD:28` (Windows-only target).
