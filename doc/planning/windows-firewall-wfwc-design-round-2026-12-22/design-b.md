# Design alternatives B for wfwc

This file holds three whole designs,
B1,
B2 and B3.
Each follows one central idea through the
same eleven situations,
names its command surface and architecture,
and says what is hardest.
They are alternatives to each other and to design A.

All three keep what the owner already decided:
Windows only,
command line only,
full control of
every rule,
undo,
clap,
and the repository's Rust comment rule.
All three write for someone who
has never seen a terminal:
text inside the screens names the thing,
says what will happen in
plain words,
and spells out any command the person may type next.

In the screens,
a rule means a standing permission or ban in Windows Firewall.
A folder rule
means a choice that covers every program inside a folder,
including programs added later.
Numbers in the screens describe one realistic PC with 2,457 Windows firewall rules,
49 folder rules,
outgoing blocked by default,
and a user named Mira.

---

## B1: one subject, one card, one next step

### The idea

The person names one thing they care about,
or types nothing,
and wfwc resolves that name to a
single subject and prints one card.
The card says what the subject may do now,
why,
and exactly one thing to type next.
A subject can be a program name,
a path,
a port,
a folder,
an address,
a refusal or a rule,
and the person never has to say which kind it is:
wfwc guesses,
shows its guess in one line,
and accepts a correction.

Every card ends in a command the tool itself accepts,
so the next step is copied,
not remembered.
A change prints a confirmation card that states the exact effect in plain words and
offers the take-back command.
Nothing in user text shows a raw address range,
an internal identifier,
a rule-group name or a bare count without names.

### What it refuses to do

- Refuse to answer a question with counts,
  field dumps or internal names only.
- Refuse to mix Windows' own rules into the person's list by default.
- Refuse to treat a rule limited to another account as an answer to this person's question.
- Refuse to act on a guess that matched several different things before showing them.
- Refuse to hide the single next step behind a second help command.
- Refuse to edit a rule silently:
  every change shows its effect and its undo line.

### Screens: a to k

**a) First time ever,
typing just the program name.**

```text
# screen a: first time ever, typing just the program name
> wfwc steam

  Steam
  I read "steam" as a program name and found one:
    C:\Program Files (x86)\Steam\steam.exe

  What Steam may do now
    Reach the internet       yes, Windows already allows it
    Others connect to it     no

  wfwc has not changed anything on this PC.

  What you can do next
    Stop Steam reaching the internet     wfwc steam block
    Let other devices reach Steam        wfwc steam allow
    Something else                       wfwc help
```

**b) A program on my PC cannot connect.**

```text
# screen b: a program on my PC cannot connect
> wfwc discord

  Discord
  I read "discord" as a program name and found one:
    C:\Users\Mira\AppData\Local\Discord\app-1.0.9023\Discord.exe

  What Discord may do now
    Reach the internet       no, something refuses it
    Others connect to it     no

  Why it cannot connect
    A rule wfwc made for you refuses it:
      "Stop Discord reaching the internet", made on 19 December.
    Windows also recorded 14 refused connections from Discord in the last hour,
    all to port 443.

  What you can do next
    Let Discord reach the internet       wfwc discord allow
    See the full refusal list            wfwc refused discord
```

**c) My friend cannot reach the server on my PC.**

```text
# screen c: my friend cannot reach the server on my PC
> wfwc 6739

  6739/tcp
  I read "6739" as a network port, and found what uses it:
    javaw.exe in C:\Games\Minecraft server

  Can your friend at 192.168.1.24 connect to it?
    No. The only rule about port 6739 is limited to the "Sandbox" account,
    so it does not apply to your account and cannot be the answer for you.
    Nothing else lets your home network in.

  What you can do next
    Let your home network reach it       wfwc 6739 allow --from home
    Let only 192.168.1.24 reach it       wfwc 6739 allow --from 192.168.1.24
    Ask why only says "Sandbox"         wfwc 6739 rules
```

**d) Stop this program using the internet.**

```text
# screen d: stop this program using the internet
> wfwc steam block

  Stop Steam reaching the internet?

  Program:  C:\Program Files (x86)\Steam\steam.exe
  Effect:   Steam cannot open connections to the internet.
            Other devices already cannot connect in to Steam.
  Covers:   home, work and public networks
  Undo:     wfwc undo

  Steam has 6 other programs in its folder. To stop them too:
    wfwc block "C:\Program Files (x86)\Steam"

  Press Enter to do it, or Ctrl+C to stop.
  > Enter

  Done. Steam can no longer reach the internet.
  Take it back with:  wfwc undo
```

**e) What did it refuse,
and allow one.**

```text
# screen e: what did it refuse, then allow one
> wfwc refused

  Refused in the last hour
  Windows recorded 106 refusals; these three happened more than once:

  javaw.exe    someone reaching this PC   port 6739 from 3 devices   41 times
  Steam.exe    this PC reaching out       port 443 to 12 servers      9 times
  svchost.exe  this PC reaching out       port 123 to 1 server        3 times

  Ask about one of these by its own name:
    wfwc javaw        the Minecraft server on port 6739
    wfwc steam        Steam
  Show every kind, including one-off refusals:  wfwc refused --all

> wfwc 6739 allow --from home

  Let your home network reach port 6739?

  Port 6739/tcp is used by    javaw.exe (Minecraft server)
  Allowed from                devices on your home network only
  Allowed on                  home and work networks, not public ones
  Does not allow             a cafe's public network, or the wider internet
  Undo                        wfwc undo

  Press Enter to do it, or Ctrl+C to stop.
  > Enter

  Done. Devices on your home network can now reach port 6739.
  Take it back with:  wfwc undo
```

**f) What is allowed right now on a PC with 2400 rules.**

```text
# screen f: what is allowed right now, 2400 rules folded away
> wfwc rules

  What wfwc lets through  (5 entries, standing for 55 Windows rules)

  Going out to the internet
    Steam, Chrome                  allowed
    Discord                        refused
    C:\Games\Some Game             refused, including programs added later
  Others connecting in to this PC
    port 6739 from home networks   allowed to javaw.exe (Minecraft server)

  2,402 other rules came with Windows or belong to other users.
  They still apply, and they are not mixed into this list.
    Search one by name                  wfwc <name>
    List them without wfwc's changes    wfwc rules --background
  To change one thing here, type its own name:  wfwc steam
```

**g) I broke something,
put it back.**

```text
# screen g: I broke something, put it back
> wfwc undo

  Take back the last change?

  Made today at 19:04:  stop Steam reaching the internet
  Before that change, Steam could reach the internet on every network.
  Putting it back restores exactly that. Nothing else changes.

  Press Enter to put it back, or Ctrl+C to stop.
  > Enter

  Put back. Steam can reach the internet again.
  To put back an older change, or one about another thing:
    wfwc changes
    wfwc steam undo
```

**h) Cutting off everything not allowed,
which is dangerous.**

```text
# screen h: cutting off everything not allowed
> wfwc lockdown

  Cut off everything that is not allowed?

  After this, Windows refuses connections going out from this PC unless a
  rule allows them. Connections coming in are not changed.

  Programs that would still reach the internet, because you allowed them:
    Steam, Chrome
  Windows' own services that the internet needs stay allowed, so your
  connection keeps working.
  Windows' own rules and your folder rules stay exactly as they are.

  This covers every network.
  Undo:  wfwc unlock   (or  wfwc undo)

  Type  cut off  and press Enter to do it, anything else stops:
  > cut off

  Done. Only allowed programs can reach the internet now.
  Undo with:  wfwc unlock
```

**i) A typo and a wrong value.**

```text
# screen i: a typo and a wrong value
> wfwc stema

  I do not know how to read "stema": it is not a port, a program, a folder,
  an address, or a word wfwc knows.

  Did you mean:
    wfwc steam     C:\Program Files (x86)\Steam\steam.exe
    wfwc schema    a group of Windows rules

  To name a folder, type its full path, like "C:\Games\Some Game".
  Nothing was changed.

> wfwc 6739 allow --from 192.168.1.300

  "192.168.1.300" is not an address: its last number goes from 0 to 255.

  If you meant 192.168.1.30:
    wfwc 6739 allow --from 192.168.1.30
  To allow the whole home network instead:
    wfwc 6739 allow --from home

  Nothing was changed.
```

**j) Not running as administrator.**

```text
# screen j: not running as administrator
> wfwc steam block

  This change needs Windows administrator approval.
  wfwc asked Windows to run it as administrator, and Windows did not allow
  it. Nothing was changed; Steam can still reach the internet.

  What to do
    1. Run the same command again and choose "Yes" in the Windows prompt.
    2. If no prompt appeared, open a terminal as administrator:
       press the Windows key, type Terminal, right-click "Terminal",
       choose "Run as administrator", then type:
         wfwc steam block

  Your other changes are untouched.
```

**k) An app that updates into a new versioned folder.**

```text
# screen k: an app that updates into a new versioned folder
> wfwc block "C:\Users\Mira\AppData\Local\Discord\app-1.0.9023"

  Stop Discord reaching the internet?

  I noticed this folder name has a version in it: app-1.0.9023.
  Discord updates by creating a new folder beside it, for example
  app-1.0.9031. A rule for this exact folder would stop covering Discord
  after the next update.

  Cover the whole Discord folder instead:
    wfwc block "C:\Users\Mira\AppData\Local\Discord"

  Or cover only this exact folder:
    wfwc block "C:\Users\Mira\AppData\Local\Discord\app-1.0.9023" --exact

  Nothing was changed.

> wfwc discord

  Discord
  Found: C:\Users\Mira\AppData\Local\Discord\app-1.0.9031\Discord.exe

  What Discord may do now
    Reach the internet       no, you stopped it on 22 December
    Others connect to it     no

  This is a new version folder. Your block covers it, because it applies to
  the whole Discord folder, including folders added by updates.
```

### Command surface

```text
# command surface of design B1
wfwc                               the card for this PC, and what needs attention
wfwc <thing>                       a card for any name: program, port, folder, address,
                                   refusal, or rule
wfwc <thing> allow                 let it through; options narrow the scope
      --from home | any | <addresses>
      --only-in | --only-out
      --on home,work,public
wfwc <thing> block                 stop it; same scope options as allow
wfwc <thing> on | off              switch wfwc's own rules for the thing on or off
wfwc <thing> forget                remove wfwc's own rules for the thing
wfwc <thing> edit                  change any field of the one rule the card names
wfwc <thing> rules                 the individual rules behind the card
wfwc <thing> undo                  put back the last change about the thing
wfwc refused [--since 6h] [--all]  what was refused, grouped by program
wfwc rules [--background]          wfwc's entries, with Windows' own on request
wfwc changes                       changes, newest first, each with a number
wfwc undo [<number>]               put back a change; no number means the last one
wfwc firewall on | off [--on ...]  the firewall switch
wfwc default in | out allow|block  what happens when no rule matches
wfwc lockdown | unlock             cut off what is not allowed, and put it back
wfwc network [home|work|public]    the network type of connected networks
wfwc backup save | restore | reset whole-firewall copies
wfwc setup | uninstall | service   install the tool and its background keeper
wfwc completions <shell>           shell completion files
--json, --yes, --dry-run, --help, --version
```

A complete rule,
including Windows' own,
is a subject like any other:
the card's `rules` line names each individual rule,
and that name opens a rule card whose `edit`
verb takes long flags for every field Windows keeps.
Fields wfwc cannot safely change
(IPsec-authenticated rules,
adapter-locked rules) appear read-only with the reason.
A subject whose text equals a verb is quoted,
for example `wfwc "allow"`.

### Architecture

**One rule concept.**
Everything is an `Entry`:
a standing decision that a target may or may
not exchange traffic with some peers,
in some directions,
on some networks,
with the origin
that made it and a plain display name.
The target is a program,
a folder,
a port with protocol,
a service or the whole PC.
A folder entry is the same `Entry` with a folder target;
the folder is expanded into per-program rules only when a plan is written to Windows.
Windows' own rules,
other users' rules,
wfwc's rules and folder rules all read into the same `Entry` type,
with a separate `Origin` field,
so precedence and diagnosis have one implementation.
Windows' `INetFwRule` is a projection:
`windows` maps to and from `Entry`,
and nothing else knows the
COM fields.
An entry carries an `Extra` map for fields the card does not show,
so full control
is not lost while the card stays plain.

**Layers,
in dependency order.**

1. `model`:
   `Entry`,
   `Target`,
   `Peer`,
   `Networks`,
   `Direction`,
   `Effect`,
   `Origin`,
   labels.
   No Windows types,
   no I/O.
2. `policy`:
   matching,
   precedence,
   diagnosis,
   folder ownership and expansion,
   and plan diffs
   between entries the person wants and entries Windows has.
3. `resolve`:
   text to ranked subjects.
   One source module per clue (installed programs,
   running processes,
   listening ports,
   rule names,
   refusal entries),
   all feeding one ranking that
   records why each candidate matched.
   It calls no system API;
   it takes an `Inventory`.
4. `card`:
   the `Card` value and its blocks (`Title`,
   `HowIReadIt`,
   `State`,
   `Because`,
   `Next`,
   `Danger`,
   `Evidence`,
   `Undo`).
   Every command returns a `Card`.
5. `render`:
   the only code that turns a `Card` into terminal text or JSON.
   It owns width 100,
   plain words,
   and colour paired with words or symbols.
6. `store`:
   `store.json`,
   `changes.jsonl`,
   `policy-backup.json`,
   logs,
   versions and migration.
7. `windows`:
   the COM backend implementing `FirewallBackend`,
   the probes implementing
   `Inventory` (installed programs,
   listeners,
   event log,
   networks),
   elevation,
   and the service
   host.
   This is the only crate that depends on `windows`.
8. `cli` and `svc`:
   clap parsing and wiring.
   Only `cli` parses arguments;
   both call the same
   card builders.
   Neither formats output itself.

**Crates and modules.**
A single Cargo workspace at `package/windows-firewall/Cargo.toml`:
`wfwc-core` (lib:
`model`,
`policy`,
`resolve`,
`card`,
`render`,
`store`),
`wfwc-windows` (lib:
`com`,
`probe`,
`elevate`,
`event_log`,
`service_host`),
`wfwc` (bin,
clap) and `wfwc-svc` (bin,
the folder keeper).
The Windows-specific rules stay inside `wfwc-windows` and
the `windows` dependency is not in `wfwc-core`,
so every policy,
resolver and screen test runs
on any machine.

**Output rendered once.**
The old separate report structs and per-command tables disappear.
A command builds a `Card` (or a list of cards),
and `render::show` prints it as text or as JSON.
Because text and JSON come from the same value,
they cannot drift.
Snapshots assert every
screen line is at most 100 columns,
and a test rejects banned shapes inside user text:
hex rule identifiers,
address ranges in CIDR form unless the person asked for addresses,
and counts without names.

**Tests without touching a real firewall.**
`backend_fake` keeps entries in memory and is
seeded with a fixture of 2,457 Windows-like rules,
49 folder entries and refusal events;
`inventory_fake` supplies programs,
listeners and refusals.
Resolver tests check ranking and the
"wrong kind" cases;
policy tests check precedence and the sandbox-account rule;
screen tests cover all eleven situations;
a round-trip test applies a plan on the fake and undoes it,
checking the entry list is identical.
The Windows crate has only thin integration tests,
and those run on a disposable Windows VM under a test group,
never against a person's firewall.

**On disk and migration.**
`%ProgramData%\wfwc\store.json` (schema version 2) replaces
`watches.json` (version 1),
which is kept as a read-only copy for one release.
Each old `Watch`
becomes a folder `Entry` with the same id,
effect,
directions,
profiles,
recursion,
depth,
exclude and extension fields,
so nothing about the person's choices changes.
Existing wfwc rules are recognized by group `wfwc` and the description metadata (`Meta`,
version 1);
no rule is rewritten on upgrade.
The first card or sweep simply reads them into entries.
The change journal `changes.jsonl` keeps its format and old entries still undo;
a new change records the
entries it added and removed plus a plain display sentence.
An older wfwc that meets schema 2
stops with a clear message instead of guessing.
`policy-backup.json` and the log folder stay as
they are.

### Hardest or uncertain, and what to measure or prototype first

- Name resolution ranking is the risk. "Steam",
  "Chrome" and "Discord" each match several
  programs;
  "allow" and rule words can match rule names.
  Prototype the resolver against the
  owner's real PC inventory:
  feed two hundred real names (program names,
  paths,
  ports,
  rule names,
  refusal rows) and measure top-one accuracy,
  how often the guessed kind is wrong,
  and how often the card would have to ask instead of acting.
  Target one wrong guess in twenty or
  fewer,
  always shown in the `HowIReadIt` line.
- Diagnosis and enforcement must share one matcher.
  Seed the policy tests from the real 2,457
  rules and the case in the brief (port 6739 refused only by a sandbox-account rule),
  and check before release that `why` and the plan agree on every fixture.
- Plain-language coverage for fields the card does not show is unsolved.
  Decide whether `edit`
  prints a guided field list or flags,
  and whether read-only fields are enough for the owner's
  "full control" or need an open-field command.
- The "one next step" rule has exceptions.
  Incoming allow needs a scope choice,
  and a folder
  path needs a parent choice;
  the question for the owner is whether one recommended command plus
  one alternative is preferred over a short menu in those cases.
- A subject that is also a verb (`allow`,
  `block`,
  `undo`) needs quoting;
  check clap parsing
  with `--` and quoted words before building.
- The clap grammar with an arbitrary subject is worth one prototype before a full rewrite:
  run the eleven screens as real commands against the fake backend,
  measure how many need extra
  flags,
  and read the text aloud with someone who does not know what a terminal is.

---

## B2: the ledger and the stage

### The idea

The firewall is treated as a history of decisions,
not a bag of rules.
The person names an
outcome,
wfwc shows the exact before-and-after change in a staged proposal,
and nothing happens
until the person types one word that applies it.
Every applied change becomes a numbered line in
a permanent ledger with the words that asked for it;
putting something back means staging the
reverse of an earlier line,
so undo covers every rule and never depends on remembering a
command.
Questions such as "why can't my friend connect?"
are answered from the current state
and the ledger,
and never change anything.

### What it refuses to do

- Refuse to change the firewall as a side effect of a question.
- Refuse to write any change without showing its before and after first.
- Refuse to store two rules as the unit of undo:
  undo is about the decision,
  not a rule id.
- Refuse to apply a proposal whose starting state has changed since it was staged.
- Refuse to hide a dangerous effect behind a yes-or-no prompt with no words.
- Refuse to let Windows' own rules crowd the person's ledger of decisions.

### Screens: a to k

**a) First time ever,
typing just the program name.**

```text
# screen a: first time ever, typing just the program name
> wfwc steam

  Steam  C:\Program Files (x86)\Steam\steam.exe

  What it may do now
    Reach the internet       yes, through a rule Windows ships
    Others connect to it     no

  Nothing is staged or changed.
  To name what you want, use one of these:
    stop Steam reaching the internet        wfwc block steam
    let others reach Steam                  wfwc allow steam --in
  Every change is shown as a proposal before anything happens.
```

**b) A program on my PC cannot connect.**

```text
# screen b: a program on my PC cannot connect
> wfwc why discord

  Discord cannot reach the internet.

  Decided by decision 41 in your ledger, made 19 December:
    "stop Discord reaching the internet"
    effect: refuse connections going out, on every network

  Windows also refused 14 connections from Discord in the last hour, port 443.
  No other rule changes this answer.

  To change it, stage the opposite:
    wfwc allow discord

  Nothing is staged or changed yet.
```

**c) My friend cannot reach the server on my PC.**

```text
# screen c: my friend cannot reach the server on my PC
> wfwc why 6739

  6739/tcp is used by javaw.exe in C:\Games\Minecraft server.

  Your friend at 192.168.1.24 cannot connect to it.
  The only rule about port 6739 is limited to the "Sandbox" account,
  so it does not apply to your account. Nothing else lets the home
  network in.

  To let your home network connect, stage this:
    wfwc allow 6739 --in --from home
  It will show exactly what changes before anything is applied.
```

**d) Stop this program using the internet.**

```text
# screen d: stop this program using the internet
> wfwc block steam

  Proposed change (not applied yet)

  Steam  C:\Program Files (x86)\Steam\steam.exe
  Reach the internet:
    now    allowed by a rule Windows ships
    after  refused on all networks, by a new rule in the wfwc group

  Nothing else changes. Two open connections end immediately.
  Covers: home, work and public networks.
  Steam has 6 other programs in its folder; this proposal covers only Steam.

  Apply it:     wfwc apply
  Drop it:      wfwc discard

> wfwc apply

  Applied as decision 42.
  Take it back with:  wfwc back 42
```

**e) What did it refuse,
and allow one.**

```text
# screen e: what did it refuse, then allow one
> wfwc refused

  Refused in the last hour
  Windows recorded 106 refusals; 3 kinds repeated:

  javaw.exe    incoming   port 6739   from 3 devices    41 times
  Steam.exe    outgoing   port 443    to 12 servers      9 times
  svchost.exe  outgoing   port 123    to 1 server        3 times

  Looking does not stage or change anything. To stage an answer:
    wfwc allow 6739 --in --from home
    wfwc why javaw

> wfwc allow 6739 --in --from home

  Proposed change (not applied yet)

  javaw.exe (Minecraft server), port 6739/tcp
  Others connecting in:
    now    nobody allowed
    after  devices on your home network allowed, on home and work
           networks, not public ones

  Nothing else changes.

  Apply it:     wfwc apply
  Drop it:      wfwc discard

> wfwc apply

  Applied as decision 41.  Take it back with:  wfwc back 41
```

**f) What is allowed right now on a PC with 2400 rules.**

```text
# screen f: what is allowed now, Windows rules kept in the background
> wfwc rules

  What is allowed right now: your decisions  (6 entries)

  41  Discord may not reach the internet                 every network
  40  Home network may reach port 6739                    home and work
  39  Steam may reach the internet                        every network
  38  Chrome may reach the internet                       every network
  37  Games folder may not reach the internet             every network
      C:\Games\Some Game, including programs added later
  36  sshd may be reached, only from this PC              every network

  Windows' own 2,402 rules and other users' rules are the background every
  PC has. They still apply, and they are not listed here.
    Search one by name                wfwc why <name>
    List them read-only               wfwc rules --all
  To see how this list came to be:     wfwc ledger
```

**g) I broke something,
put it back.**

```text
# screen g: I broke something, put it back
> wfwc back 42

  Proposed change (not applied yet): take back decision 42

  42  22 December at 19:04   stop Steam reaching the internet
  Before decision 42, Steam could reach the internet on every network.
  Putting it back changes only that.

  Apply it:     wfwc apply
  Drop it:      wfwc discard

> wfwc apply

  Applied. The PC is back to how it was before decision 42.
  The ledger keeps both steps: 43 takes back 42.
  To look for another change instead:  wfwc ledger
```

**h) Cutting off everything not allowed,
which is dangerous.**

```text
# screen h: cutting off everything not allowed
> wfwc lockdown

  Proposed change (not applied yet): cut off what is not allowed

  After this, Windows refuses connections going out from this PC unless a
  rule allows them. Connections coming in are not changed.

  Stay allowed, because your entries allow them:
    Steam, Chrome, sshd (coming in only)
  Windows' own services that the internet needs stay allowed, so your
  connection keeps working.

  This covers every network and is hard to undo by memory.
  Undo after applying:  wfwc back <number>   or   wfwc unlock

  Apply it:       wfwc apply
  Drop it:        wfwc discard

> wfwc apply

  Type  cut off  and press Enter to cut off everything not allowed:
  > cut off

  Done, as decision 44.  Take it back with:  wfwc back 44
```

**i) A typo and a wrong value.**

```text
# screen i: a typo and a wrong value
> wfwc blokc steam

  I do not know the word "blokc".
  Did you mean:  wfwc block steam
  Nothing was staged or changed.

> wfwc allow 6739 --from 192.168.1.300

  "192.168.1.300" is not an address: its last number goes from 0 to 255.
  If you meant 192.168.1.30:
    wfwc allow 6739 --from 192.168.1.30
  To let the whole home network in:
    wfwc allow 6739 --from home

  Nothing was staged or changed.
```

**j) Not running as administrator.**

```text
# screen j: not running as administrator
> wfwc block steam
  Proposed change staged. Nothing has been changed yet.
  Apply it:  wfwc apply

> wfwc apply

  Windows did not give administrator approval, so nothing was changed.
  Your proposal is still staged and safe to try again.

  What to do
    1. Run  wfwc apply  again and choose "Yes" in the Windows prompt.
    2. If no prompt appeared, open a terminal as administrator:
       press the Windows key, type Terminal, right-click "Terminal",
       choose "Run as administrator", then type:  wfwc apply
  To drop the proposal instead:  wfwc discard
```

**k) An app that updates into a new versioned folder.**

```text
# screen k: an app that updates into a new versioned folder
> wfwc block "C:\Users\Mira\AppData\Local\Discord\app-1.0.9023"

  I noticed this folder name has a version in it: app-1.0.9023.
  Discord updates by creating a new folder beside it, for example
  app-1.0.9031. A change for this exact folder would stop working after
  the next update.

  Stage the whole Discord folder instead:
    wfwc block "C:\Users\Mira\AppData\Local\Discord"

  Or stage only this version folder:
    wfwc block "C:\Users\Mira\AppData\Local\Discord\app-1.0.9023" --exact

  Nothing was staged or changed.

> wfwc why discord

  Discord is running from:
    C:\Users\Mira\AppData\Local\Discord\app-1.0.9031\Discord.exe

  It may not reach the internet: decision 41 covers the whole Discord
  folder, so it covers every update folder added later.

  To change it:  wfwc allow discord   (shows a proposal first)
```

### Command surface

```text
# command surface of design B2
wfwc                               where the ledger stands, and what needs attention
wfwc why <thing>                   can traffic pass, and what decides it (no change)
wfwc refused [--since 6h]          what Windows refused recently (no change)
wfwc rules [--all]                 your entries; Windows' own read-only with --all
wfwc ledger [--limit <n>]          applied decisions, numbered, newest last
wfwc allow <thing> [scope]         stage letting something through
wfwc block <thing> [scope]         stage stopping something
wfwc edit <thing> --set f=v ...    stage a field change to the rule it names
wfwc switch <thing> on | off       stage switching the single rule on or off
wfwc remove <thing>                stage removing the rule it names
wfwc stage                         show the staged proposal again
wfwc apply [--yes]                 write the staged proposal, once
wfwc discard                       drop the staged proposal
wfwc back [<number>]               stage taking back a decision; default the last
wfwc firewall on | off [--on ...]  stage the firewall switch
wfwc default in | out allow|block  stage the default when no rule matches
wfwc lockdown | unlock             stage cutting off what is not allowed, or back
wfwc network [home|work|public]    show or stage connected network types
wfwc backup save | restore | reset whole-firewall copies
wfwc setup | uninstall | service   install the tool and its background keeper
wfwc completions <shell>           shell completion files
scope flags: --in, --out, --from home|any|<addresses>, --on home,work,public
--json, --yes, --dry-run, --help, --version
```

Only `apply` writes to Windows.
Every other command either answers a question or replaces the
one staged proposal.
A person can read anything without administrator approval;
applying asks for it.
`--dry-run` prints the proposal text without staging it.

### Architecture

**One rule concept.**
A `Claim` says:
this target may or may not exchange traffic with these
peers,
in these directions,
on these networks,
with an owner and a friendly sentence.
Windows' own rules,
wfwc's rules and folder rules all normalize to `Claim`;
a folder claim is expanded to
per-program claims only inside the backend writer.
The other permanent objects are about time:
`Change { before: Option<Claim>, after: Option<Claim> }`,
`Proposal { base, changes, words,
danger }` and `LedgerEntry { number, at, words, changes }`.
Undo is not a separate path:
it is a
new proposal carrying the reverse of an old entry's changes,
checked against current state
before applying.

**Layers,
in dependency order.**

1. `claim`:
   the one rule model,
   labels,
   and the `windows` projection contract.
2. `policy`:
   matching,
   precedence,
   diagnosis,
   folder expansion.
3. `propose`:
   request words to a `Proposal`;
   current backend state to a `Proposal`;
   old `LedgerEntry` to its reverse `Proposal`;
   detects when an entry no longer matches current
   state and explains what moved.
4. `ledger`:
   append-only numbering,
   stage file handling,
   base fingerprints,
   conflict checks.
5. `render`:
   one `Document` value with blocks for diff lines,
   warnings and next commands;
   the only code that makes terminal text or JSON.
6. `store`:
   folder entries,
   backups,
   logs,
   migration.
7. `windows`:
   COM backend,
   probes,
   event log,
   elevation,
   service host;
   the only `windows`
   dependency.
8. `cli` and `svc`:
   clap wiring and the service loop.
   Neither writes without calling `apply`.

**Crates and modules.**
One Cargo workspace at `package/windows-firewall/Cargo.toml`:
`wfwc-core` (lib:
`claim`,
`policy`,
`propose`,
`ledger`,
`render`,
`store`),
`wfwc-windows` (lib:
`com`,
`probe`,
`elevate`,
`event_log`,
`service_host`),
`wfwc` (bin) and `wfwc-svc`
(bin).
The Windows-specific code and the only `windows` dependency live in `wfwc-windows`.

**Output rendered once.**
Every proposal,
answer,
list and warning is a `Document`;
one renderer prints it.
Diff lines carry both a word and a colour (`add` and `remove`,
never colour alone),
and long expansions fold into one line,
for example one folder change that adds forty-nine
Windows rules.
Text and JSON come from the same document.
Snapshot tests assert 100 columns and
that a proposal always shows a before line,
an after line and both next commands (`apply`,
`discard`).

**Tests without touching a real firewall.**
`backend_fake` implements list,
add,
remove,
modify and snapshot.
Property tests generate random sequences of proposals and backs and check that
the fake backend returns byte-for-byte to the earlier snapshot and that ledger numbers never
decrease.
A stale-proposal test edits the fake between stage and apply and asserts the apply is
refused with a plain explanation and no partial write.
Interleaving tests run the service sweep
between stage and apply.
Golden screen tests cover all eleven situations.
A disposable Windows
VM is used only for the thin COM integration tests,
under the test group.

**On disk and migration.**
`%ProgramData%\wfwc\ledger.jsonl` is append-only,
one decision per
line,
and replaces `changes.jsonl`;
existing `changes.jsonl` entries are imported in order as
older decisions,
so the present undo history still works and old `folders` snapshots remain
undoable through their recorded before-and-after.
`%ProgramData%\wfwc\store.json` version 2
holds folder claims,
migrated from `watches.json` version 1 with the same ids and fields;
Windows rules are recognized by group `wfwc` and `Meta` version 1 and are not rewritten.
The one staged proposal lives in the person's `%LocalAppData%\wfwc\staged.json`,
because staging needs no administrator rights;
`apply` elevated reads that file by path and re-checks its base
fingerprint against the live firewall before writing a single rule.
A proposal written by one
user is never visible to another.
`policy-backup.json` and logs stay in place.

### Hardest or uncertain, and what to measure or prototype first

- Stale proposals are the main correctness risk:
  the folder service,
  Windows updates and
  another person can change rules between staging and applying.
  Prototype the fingerprint and
  conflict check,
  then measure how often a real stage goes stale under the running service,
  and make each conflict show the moved rule in plain words.
- Undo after the outside world changed:
  Windows recreates a removed rule with a new id,
  and a person may have edited a rule by hand.
  The ledger must restore by claim,
  not id,
  or say what
  it cannot restore.
  Run `back` against every imported entry from the owner's real change
  journal on a fake copy and count the conflicts.
- The extra step is a real cost.
  Test the eleven screens with someone who has never used a
  terminal and measure how many ask what to do after seeing a proposal;
  if every simple change
  feels slower,
  the fallback is a setting or a `--apply` form that still prints the proposal,
  and that is a question for the owner.
- Dangerous checks belong at apply,
  not at stage,
  because a proposal can be staged earlier and
  applied later;
  confirm that the phrase is asked by `apply` itself and that dropping it is
  always one command.
- Ledger growth and compaction:
  measure a year of folder sweeps on a copy of the owner's
  machine;
  if the file grows without need,
  keep every decision but fold repeated identical
  sweeps into one line without losing the before state.
- Partial failure in `apply`:
  a folder change adding forty-nine rules halfway through a COM
  error must roll back or leave a clear resume proposal.
  Test by making the fake fail on the
  twenty-fifth write.

---

## B3: apps and doors

### The idea

People think about apps and who may connect to them,
not about rules.
wfwc keeps a short list
of named apps the person recognizes,
and each app has two plain choices:
whether it may go out
to the internet,
and whether others may connect in to it (nobody,
the home network,
or anywhere).
wfwc turns those choices into the Windows rules they need and keeps them in step,
including when an app updates into a new versioned folder or a new program appears inside a
watched folder.
Windows' own rules and other users' rules are a read-only background that never
mixes into the person's list unless the person adopts one.

### What it refuses to do

- Refuse to make a raw rule the first-class unit the person has to choose.
- Refuse to let two apps' choices fight silently:
  a conflict asks which app wins.
- Refuse to edit Windows' or another user's rule without adoption.
- Refuse to treat "allow" on an already allowed app as an error:
  it is simply already so.
- Refuse to show a folder's thousands of rules as a list of rules;
  one app,
  one line.

### Screens: a to k

**a) First time ever,
typing just the program name.**

```text
# screen a: first time ever, typing just the program name
> wfwc steam

  Steam  C:\Program Files (x86)\Steam\steam.exe
  Steam is not in your list yet.

  What it may do now
    Go out to the internet       yes, Windows already allows it
    Others connect in to it      no

  Adding Steam to your list changes nothing; it gives Steam a name and a
  choice:
    wfwc add steam

  Then one choice controls it, and stays true when Steam changes:
    wfwc steam offline      stop it going out
    wfwc steam home         let your home network connect in
```

**b) A program on my PC cannot connect.**

```text
# screen b: a program on my PC cannot connect
> wfwc discord

  Discord  C:\Users\Mira\AppData\Local\Discord\app-1.0.9031\Discord.exe
  In your list as "Discord", added on 19 December.

  Go out to the internet       no   (you chose offline)
  Others connect in to it      nobody

  Why it cannot connect
    You set Discord offline. Windows refused 14 connections from Discord in
    the last hour, all to port 443.
    Discord stays offline after updates, because your choice covers the
    whole Discord folder.

  Change it:                  wfwc discord online
  Pause it without removing:  wfwc discord pause
```

**c) My friend cannot reach the server on my PC.**

```text
# screen c: my friend cannot reach the server on my PC
> wfwc 6739

  6739/tcp belongs to javaw.exe in C:\Games\Minecraft server.
  In your list as "Minecraft server".

  Go out to the internet       yes
  Others connect in to it      nobody

  Your friend at 192.168.1.24 cannot connect.
  The only Windows rule for this port is limited to the "Sandbox" account,
  so it does not apply to your account. Your app chooses nobody.

  To let your home network connect:
    wfwc "Minecraft server" home
  To let only your friend's address connect:
    wfwc "Minecraft server" home --from 192.168.1.24
```

**d) Stop this program using the internet.**

```text
# screen d: stop this program using the internet
> wfwc steam offline

  Steam  C:\Program Files (x86)\Steam\steam.exe
  Go out to the internet       yes  ->  no
  Others connect in to it      no   (unchanged)

  Covers every network, and changes Steam only.
  If an update moves Steam, wfwc shows it as needing attention.

  Press Enter to do it, or Ctrl+C to stop.
  > Enter

  Steam is offline and cannot open new connections to the internet.
  Undo:  wfwc steam online   or   wfwc undo
```

**e) What did it refuse,
and allow one.**

```text
# screen e: what did it refuse, then allow one
> wfwc refused

  Refused in the last hour

  javaw.exe    incoming   port 6739   from 3 devices   41 times
    Let your home network in:     wfwc "Minecraft server" home
    Think about it first:         wfwc javaw

  Steam.exe    outgoing   port 443    to 12 servers     9 times
    Set Steam online:             wfwc steam online

  svchost.exe  outgoing   port 123    to 1 server       3 times
    A Windows service; nothing to do.

  Only an app you want to use needs a choice.

> wfwc "Minecraft server" home

  Minecraft server  C:\Games\Minecraft server
  Others connect in to it      nobody  ->  home network
  Ports it uses                6739/tcp  (javaw.exe)

  This lets devices on your home network connect to port 6739, on home and
  work networks. A cafe's public network cannot connect.

  Press Enter to do it, or Ctrl+C to stop.
  > Enter

  Your home network can now connect to Minecraft server on port 6739.
  Undo:  wfwc "Minecraft server" nobody   or   wfwc undo
```

**f) What is allowed right now on a PC with 2400 rules.**

```text
# screen f: what is allowed now, 2400 Windows rules kept apart
> wfwc apps

  Your apps and doors

  NAME                  GO OUT        OTHERS CONNECT IN
  Steam                 yes           nobody
  Chrome                yes           nobody
  Discord               no            nobody
  Minecraft server      yes           home network, port 6739
  Games folder          no            nobody
    C:\Games\Some Game covers programs added later

  Windows' own 2,402 rules and other users' rules are separate background.
  They still apply, and they are not mixed into your list.
    Read them read-only      wfwc background
    Search them              wfwc background google
  To ask about one thing:    wfwc <name, port or folder>
```

**g) I broke something,
put it back.**

```text
# screen g: I broke something, put it back
> wfwc undo

  Put back the last change?

  Change 12, today at 19:04:  Discord set to offline
  Putting it back sets Discord to online, as it was before.
  Nothing else in your list changes.

  Press Enter to do it, or Ctrl+C to stop.
  > Enter

  Discord is online again.
  To put back an older change:  wfwc changes
```

**h) Cutting off everything not allowed,
which is dangerous.**

```text
# screen h: cutting off everything not allowed
> wfwc lockdown

  Cut off everything that is not allowed?

  After this, an app can only reach the internet if you set it online.
  Apps you set online, which stay allowed:
    Steam, Chrome, Minecraft server
  Apps you set offline stay offline. Folder choices still apply.
  Windows' own services that the internet needs stay allowed, so your
  connection keeps working. Who may connect in does not change.

  This is dangerous: an app you forgot to set online will stop working.
  Undo:  wfwc unlock   (or  wfwc undo)

  Type  cut off  and press Enter to do it, anything else stops:
  > cut off

  Done. Only apps you set online can reach the internet now.
```

**i) A typo and a wrong value.**

```text
# screen i: a typo and a wrong value
> wfwc stema

  I do not know "stema" as an app, a program, a port or a folder.
  Did you mean:
    wfwc steam     C:\Program Files (x86)\Steam\steam.exe
    wfwc schema    a Windows rule group
  Nothing changed.

> wfwc steam home --from 192.168.1.300

  "192.168.1.300" is not an address: its last number goes from 0 to 255.
  If you meant 192.168.1.30:
    wfwc steam home --from 192.168.1.30
  To allow the whole home network instead:
    wfwc steam home

  Nothing changed.
```

**j) Not running as administrator.**

```text
# screen j: not running as administrator
> wfwc steam offline

  This change needs Windows administrator approval.
  wfwc asked Windows to run it as administrator, and Windows did not allow
  it. Nothing was changed; Steam is still online.

  What to do
    1. Run the same command again and choose "Yes" in the Windows prompt.
    2. If no prompt appeared, open a terminal as administrator:
       press the Windows key, type Terminal, right-click "Terminal",
       choose "Run as administrator", then type:
         wfwc steam offline
```

**k) An app that updates into a new versioned folder.**

```text
# screen k: an app that updates into a new versioned folder
> wfwc add "C:\Users\Mira\AppData\Local\Discord\app-1.0.9023"

  Discord  C:\Users\Mira\AppData\Local\Discord\app-1.0.9023\Discord.exe

  This folder is one version of Discord: app-1.0.9023.
  Discord updates by creating a new folder beside it, for example
  app-1.0.9031. A list entry for just this folder would stop applying after
  the next update.

  Add the whole Discord folder instead, so updates stay covered:
    wfwc add "C:\Users\Mira\AppData\Local\Discord"

  Or add only this version folder:
    wfwc add "C:\Users\Mira\AppData\Local\Discord\app-1.0.9023" --exact

  Nothing changed.

> wfwc discord

  Discord  C:\Users\Mira\AppData\Local\Discord\app-1.0.9031\Discord.exe
  In your list as "Discord", added on 19 December from the Discord folder.

  Go out to the internet       no   (you chose offline)
  Others connect in to it      nobody

  This is a new version folder. It is covered because "Discord" follows the
  whole Discord folder, including folders added by updates.
```

### Command surface

```text
# command surface of design B3
wfwc                                 the desk: your apps, their reach, anything to fix
wfwc <app>                           one app's reach and choices
wfwc <app> online | offline          let it / stop it going out to the internet
wfwc <app> nobody | home | anywhere  who may connect in to it
      --port <n>                     name the port when the app uses several
      --from <addresses>             allow only these addresses
wfwc <app> pause | resume            switch its rules off or on, keeping the app
wfwc <app> remove                    forget the app and remove its rules
wfwc <app> advanced [--set f=v ...]  edit one rule behind the app directly
wfwc apps                            your list, one line per app
wfwc add <path or name> [choice]     add an app or folder, changing nothing yet
wfwc refused [--since 6h]            what was refused, with a choice per row
wfwc background [<text>]             Windows' and other users' rules, read-only
wfwc adopt <rule> as <app>           put one background rule under an app
wfwc changes | wfwc undo [<n>]       history and putting one change back
wfwc firewall on | off [--on ...]    the firewall switch
wfwc default in | out allow|block    the default when no rule matches
wfwc lockdown | unlock               cut off what is not allowed, or put it back
wfwc network [home|work|public]      connected network types
wfwc backup save | restore | reset   whole-firewall copies
wfwc setup | uninstall | service     install the tool and its background keeper
wfwc completions <shell>             shell completion files
--json, --yes, --dry-run, --help, --version
```

A port,
program or folder name works wherever `<app>` works:
wfwc finds which app owns it
and opens that app's card.
`advanced` still writes through the app's compiled rules,
so individual rule fields stay reachable without becoming the main surface.
A Windows rule
that needs changing is adopted first,
or edited in the background view with a warning
that Windows owns it.

### Architecture

**One rule concept.**
A `Grant` says:
this app's target may or may not exchange traffic with
these peers,
in these directions,
on these networks,
on these ports,
with the app it belongs
to and a plain sentence.
The app's two choices compile to a small set of grants:
offline makes a blocking grant for outgoing traffic,
online makes an allowing grant for outgoing traffic,
and the incoming choice makes allowing grants for the ports the app uses.
A folder app compiles to a
folder grant that the backend expands per program;
a version-folder app compiles to a folder
grant with a version pattern.
Windows' own rules and other users' rules are `ForeignGrant`s,
read-only,
shown on the app card only when they affect its answer.
`advanced` edits are stored
as extra grants on the same app,
so there is still one rule model and one compiler.

**Layers,
in dependency order.**

1. `grant`:
   the one rule model and the `windows` projection contract.
2. `app`:
   app identity (program path,
   folder,
   version folder),
   the two choices,
   remembered ports,
   the list,
   and the version-folder pattern logic.
   Pure path and name code,
   no I/O.
3. `compile`:
   app choices to the desired grant set,
   including removing grants a previous
   choice made and keeping `advanced` grants.
4. `policy`:
   matching,
   precedence,
   diagnosis,
   conflict detection between app choices and
   foreign grants.
5. `store`:
   `apps.json`,
   the change snapshots,
   backups,
   logs,
   migration.
6. `render`:
   one `View` type (`DeskView`,
   `AppView`,
   `RefusedView`,
   `ChangeView`) and the only
   terminal and JSON renderer.
7. `windows`:
   COM backend,
   probes (programs,
   listeners,
   event log,
   networks),
   elevation and the
   service host;
   the only `windows` dependency.
8. `cli` and `svc`:
   clap wiring;
   the service runs the same `app` and `compile` modules to keep
   folders and version folders in step.

**Crates and modules.**
One Cargo workspace at `package/windows-firewall/Cargo.toml`:
`wfwc-core` (lib:
`grant`,
`app`,
`compile`,
`policy`,
`store`,
`render`),
`wfwc-windows` (lib:
`com`,
`probe`,
`elevate`,
`event_log`,
`service_host`),
`wfwc` (bin) and `wfwc-svc`
(bin).
Windows-specific code and the only `windows` dependency live in `wfwc-windows`.

**Output rendered once.**
Every command returns one `View`,
and one renderer prints it as
text or JSON.
The renderer owns the plain words for choices (`go out`,
`others connect in`),
pairs colour with words in every state,
folds a folder's rules into one app line,
and keeps every screen within 100 columns.
Snapshot tests check all eleven situations and reject internal
names or bare counts in user text.

**Tests without touching a real firewall.**
`backend_fake` is seeded with 2,457 Windows rules,
including rules limited to sandbox accounts,
store apps and adapter-locked rules,
and with the
49 existing folder entries.
Compile tests cover every combination of the two choices,
explicit ports and advanced grants;
sweep tests assert that two runs in a row change nothing the second
time;
conflict tests put a foreign blocking rule in the way and assert the card names it and
the plan does not silently overwrite it.
World tests change a fake folder by adding a new
version directory and assert the folder grant still covers it.
Screen snapshots cover all
eleven situations.
Windows integration tests run only on a disposable VM under a test group.

**On disk and migration.**
`%ProgramData%\wfwc\apps.json` (version 2) replaces `watches.json`
(version 1).
Each `Watch` becomes an app named from its label or folder,
with identity folder
and choices derived from its action and directions;
scope details that two choices cannot
express (specific address list,
profiles,
excludes,
extra extensions) are kept as `advanced`
grants on that app so nothing is lost.
Each old manual wfwc rule becomes an app named after its
subject with the closest choice and its exact old scope in `advanced`.
Existing wfwc rules are
recognized by group `wfwc` and `Meta` version 1 and are not rewritten;
the service's first
sweep finds the desired grants already present and changes nothing.
The old `changes.jsonl`
history is imported as numbered changes;
an old change is undone by restoring its recorded
rules and recompiling its app.
`watches.json` is kept read-only for one release,
and an older
wfwc that meets schema 2 stops with a clear message.
`policy-backup.json` and logs stay.

### Hardest or uncertain, and what to measure or prototype first

- App identity is the risk.
  Updates move folders,
  browsers ship side-by-side version folders,
  Store apps live in protected places,
  and one service process (`svchost.exe`) holds many
  services.
  Prototype version-folder detection on the owner's real install folder tree and
  measure wrong detections;
  check how many of the 49 watches become one clean app and how many
  need `advanced` grants.
- The two choices do not express every rule.
  Measure how many of the existing 49 folder rules
  and wfwc-made manual rules map to choices with nothing left over;
  report the count and the
  exact leftover fields before deciding whether `advanced` is an acceptable escape hatch.
- Conflict with Windows' own rules:
  a foreign block rule can still refuse an app set online,
  and Windows' service rules should not be adopted casually.
  Test the card's explanation on the
  2,457-rule fixture and count how often a person's choice is overridden by a foreign rule.
- Ports change and an app can listen on several ports.
  Decide how `home` remembers a port when
  the app is not running,
  and show the remembered port on the card;
  test with an app that
  changes port between runs.
- Whether `online` should always write an allow rule or rely on Windows' default is a design
  choice:
  an explicit allow makes lockdown predictable but adds rules to a default-allow PC.
  Prototype both against the real rule set and ask the owner which behaviour they want.
- The vocabulary itself needs a check with someone who has never used a firewall:
  show the desk card and the two choices,
  and ask them to predict what each does before it is explained.

---

## Which design I would pick, and why

**Ranking:
B1 > B2 > B3.**

- **B1 over B2:**
  the reported faults are questions that need a named answer and one usable
  next command,
  and B1 answers each in one command with an undo line.
  B2 puts a second command
  (`apply`) in front of every change and adds stale-proposal machinery;
  its safety is worth
  most for the rare dangerous change,
  and B1 can borrow a preview-and-confirm card for those
  without taxing every ordinary change.
- **B2 over B3:**
  B2 keeps every existing rule expressible exactly,
  including Windows' own
  rules and odd scopes,
  and makes undo cover all of them.
  B3 makes apps the only first-class
  unit,
  so an address list,
  a profile subset,
  a service-only rule or switching off one Windows
  rule becomes an exception in an "advanced" view.
  B3 is clearer for the common cases,
  but B1's card already resolves folders and programs,
  so B3's advantage is narrower than B2's gain in
  full control and reversibility.

**What each design loses.**

- **B1 loses:**
  there is no standing app object,
  so following an app across updates is advice
  at change time,
  not a stored intention;
  name resolution is a guess and will sometimes open
  the wrong thing or ask;
  a person who wants one simple online/offline dashboard still reads a
  card;
  and every command needs plain-language screen copy,
  which is a lot of writing to keep
  good.
  Undo works per change and per subject,
  but a single change spanning many subjects is
  still one journal entry the person must inspect.
- **B2 loses:**
  every change has two steps,
  and scripts must stage then apply;
  staged proposals live on disk across elevation and can go stale while the service runs;
  the ledger grows and
  needs care when the outside world has changed the rule an old decision touched;
  and it lacks
  B1's single card for any name,
  so questions still depend on a separate resolver design.
- **B3 loses:**
  raw rules stop being the main thing a person sees,
  and anything outside the two
  choices lives in an escape hatch;
  app identity is hard to get right across updates,
  moves and shared Windows processes;
  a person must add an app before choosing,
  and a one-off port
  question is redirected to an app card;
  and migrating 49 folder rules plus manual rules into
  choices will leave some apps with advanced leftovers that the simple dashboard cannot show.

Questions for the owner,
because no measurement settles them:

- For B1,
  is one recommended next command plus one alternative enough,
  or should a card show a
  short numbered menu whenever more than one scope is plausible?
- For B2,
  is a stage-and-apply step for every change acceptable,
  or should ordinary changes
  apply directly while only multi-rule and dangerous changes show a proposal?
- For B3,
  are the words "go out to the internet" and "others connect in" (nobody,
  home,
  anywhere) the vocabulary the owner wants,
  with an advanced view for every other rule field?
