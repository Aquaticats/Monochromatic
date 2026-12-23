# Design alternative C: wfwc

This file holds the designs C1,
C2 and C3 for `wfwc`,
a command line tool over the Windows Firewall.
Each design has a different central idea,
not different wording.
For each:
the idea and what it refuses,
the exact screens for scenarios a to k,
the command surface,
and the architecture where it differs from the shared ground.
The shared ground (one rule concept,
layers,
crates,
rendering,
testing,
disk and migration) is stated once,
because all three keep it.
The requirement and the owner's decided items are in [the brief](brief.md).

The aim throughout is the smallest tool that still meets the requirement:
fewer commands,
fewer concepts.
Every screen is at most 100 columns and is written for a reader who does not know what a terminal is.

## How to read the screens

A line starting with `$ ` is what the person types.
Every other line is what `wfwc` prints back.
`[y/N]` is a question the person answers by typing `y` or `n` and pressing Enter;
capital `N` is the default.
Words in angle brackets such as `<program>` are placeholders the person replaces with a real name.
Color is described in words where it matters,
because a screen capture here cannot show it.

## The requirement and the decided ground

The owner wants `wfwc` to be a workspace package with better UI/UX,
using `clap`,
feature complete enough
that nobody ever opens the built-in Windows Firewall screens,
Event Viewer,
or related commands.
Windows only.
Commands,
not a full-screen or window interface.
Full control of every rule,
with undo.
The original rule and watch should be unified.
Rust code keeps the repository's full comment rule ([dum-dum-non-ts][skill]).
The current build's faults and the gcloud faults to avoid are listed in [the brief](brief.md);
each design answers them in its screens and in the shared fault-fix screens.

Decided items a design may not silently overturn:
Windows only,
commands not full-screen,
full control with undo,
`clap`,
and the comment rule.
Where a design leans against one of these,
it is labeled a question for the owner in Questions for the owner.

## Shared architecture

All three designs keep this engine and this storage.
They differ in the command surface and in one layer above the engine,
noted per design.

### One rule concept

Today there are two models underneath:
a Windows `Rule` ([model.rs][model]) and a folder `Watch`
([config.rs][config]).
The owner asked to unify them.
The single domain object is a **rule**:

- A rule says:
  for a **scope**,
  in a **direction**,
  take an **action**,
  on these **networks**,
  when **enabled**.
- Scope is one of:
  a program (one executable path),
  a folder (a root plus options,
  covering programs added later),
  a port (number and protocol),
  a service,
  or everything.
- A folder rule is not a separate noun.
  It is a rule whose scope is a folder.
  The reconciler expands it into one concrete Windows rule per program it covers,
  and keeps covering new programs as they appear.
  The person sees one row,
  "C:\Games,
  block going out,
  covers 12 programs",
  and can drill in.
- Direction is "coming in" or "going out" in user text;
  `In`/`Out` in code.
- Action is "allow" or "block".
- Networks are "home" (private),
  "work" (domain),
  "public",
  or "all";
  the `Profiles` bitmask in code.

Identity stays the proven scheme ([rule-identity][identity]):
every rule `wfwc` writes carries the group tag
`wfwc` and a 12-hex id in its display name,
plus a JSON blob in the description.
A folder rule's materialized rules carry the folder rule's id as a back-pointer,
so the reconciler knows which
concrete rules belong to which folder rule.
`wfwc` reads every rule on the machine but only modifies rules it created,
unless the person names a foreign rule
explicitly.
The three-way classification (foreign,
orphan,
managed) is kept.

Ownership of nested folders stays deepest-root-first,
one owner per executable ([nesting-precedence][nesting]).
Junctions are always followed and resolved to the canonical path for the rule,
while ownership is judged on the
logical path ([junctions][junctions]).
A version bump repoints a junction;
the next sweep moves the rule,
with no special "version" logic.

### Layers and crates

The layering already in [lib.rs][lib] is kept and tightened:

- `model` :
  plain data,
  no Windows types,
  no I/O.
  One `Rule` with a `Scope` enum replaces the separate `Watch`.
- `engine` :
  `reach` (judge traffic),
  `reconcile` and `sweep` (desired versus actual),
  `own` (folder ownership),
  `scan` (walk folders,
  follow junctions),
  `compose` (intent to rule),
  `identity`,
  `journal` (undo),
  `policy` (posture),
  `blocked` (refusals),
  `listeners`,
  `history`.
- `backend` :
  the `FirewallBackend` trait,
  the seam.
  Nothing above it knows COM exists.
- `backend_com` :
  the real `INetFwPolicy2` implementation.
  All COM `unsafe` lives here and in its property/enum helpers.
  The `windows` crate is also used by the thin OS probes and the service,
  not only here.
- `backend_fake` :
  an in-memory implementation for tests.

Crates,
under `package/windows-firewall/`,
each a standalone Cargo workspace as the repository requires
([cargo-toml-file-enforcer][fe],
[rust-dependency-catalog][catalog]):

- `core-rust` :
  the engine and the backend seam.
- `cli` :
  the `wfwc` binary,
  `clap` parsing,
  one renderer.
- `windows-service` :
  the `wfwc-svc` background reconciler.

"Make it a workspace package" means these are full monorepo packages:
committed `BUILD` files with Pants targets
mirroring siblings,
dependencies from `rust-catalog.toml`,
`file-enforcer` managed `Cargo.toml`,
a `README.md`,
zero lint errors,
and tests covering every exported path.
The `wfwc` binary is installable through the repository's tool installer like other workspace CLIs.
The build target is `x86_64-pc-windows-gnu`;
the host cannot link Windows programs,
so build and test run on
Windows ([cli BUILD][build]).

### Where Windows-specific code lives

Only in `backend_com*.rs`,
`windows-service`,
and the thin OS probes (`elevation`,
`network`,
`listeners`,
`event_log`,
`audit`,
`services`).
Everything above the `backend` trait is platform-free data and logic.
One change makes that real:
the crate-wide `#![cfg(not(windows))] compile_error!` in [lib.rs][lib] currently
blocks compiling the engine on the host at all.
Gate only the COM backend and the OS probes behind `#[cfg(windows)]`,
not the whole crate,
so `model`,
`reach`,
`reconcile`,
`own`,
`compose` and `journal` unit-test on the host against `backend_fake`.
This is labeled a question for the owner because it changes build behavior.

Elevation:
changing commands re-run through Windows 11 `sudo.exe` ([elevate.rs][elevate]).
Reading the security log for refusals needs administrator.
The design routes refusal reads through `wfwc-svc` over IPC,
since the service runs as LocalSystem,
so the home feed and `refusals` do not elevate when the service is installed;
without it they ask once.
Rule reads (`rules`,
`why`,
`list rules`) never elevate.

### Output rendered once

Today each command formats its own output ([output.rs][output] is helpers,
but commands build their own tables).
Replace that with one renderer:

- Every command produces a typed **view model** (a `Report` enum:
  overview,
  verdict,
  refusal feed,
  rule list,
  rule detail,
  change receipt,
  error,
  help).
- One `render` module turns a `Report` into terminal text or `--json`.
  It owns color,
  width,
  wrapping,
  `NO_COLOR`,
  dim hints,
  and quiet broken-pipe handling.
- Commands never call `println!` or build tables.
  They build a `Report` and hand it to `render`.
- Golden-screen tests assert the exact text of each `Report` at 100 columns,
  with and without color.

This is what makes "each command formats its own output" impossible by construction,
and what lets the screens
in this file be tested as exact strings.

### Testing without a real firewall

- Engine unit tests run against `backend_fake::FakeFirewall`,
  no admin,
  no firewall.
  With the `compile_error!` gate relaxed,
  they run on the host.
- CLI screen tests build a `Report` from a fake backend seeded with a captured rule snapshot and assert the
  rendered text equals the golden screen.
- Guard tests are shown to fail before they are trusted (remove the guard,
  rebuild,
  run,
  restore).
- Integration tests on a real Windows machine use the `wfwc-itest` group and clean up wholesale.
- No synthetic host load,
  no repeated full test runs;
  the test container is capped instead.
- Rust tests run through nextest with its default concurrency.
- The host-runnable engine tests need a new `test` target in `core-rust/BUILD` (nextest against the fake).
  The `cli` and `windows-service` keep Windows-only build targets;
  their integration tests run on Windows.

### What is stored on disk, and migration

Storage stays in `%ProgramData%\wfwc\` ([config_store.rs][store]),
administrator-writable only:

- `rules.json` :
  the unified rule list,
  including folder-scoped rules.
  Replaces `watches.json`.
- `changes.jsonl` :
  the undo journal,
  one change per line ([journal.rs][journal]).
- `policy-backup.json` :
  posture saved before `wfwc` changes defaults or lockdown.
- `logs/` :
  service logs.

Migration,
run once by `wfwc setup` and backed up first:

- Read the old `watches.json` (version 1).
  Convert each `Watch` to a folder-scoped `Rule`,
  preserving root,
  label,
  directions,
  action,
  networks,
  enabled,
  recursive,
  exclude,
  extensions and max depth.
  Write `rules.json` at a new `CONFIG_VERSION`.
- Existing Windows rules `wfwc` created keep their group and id.
  Materialized folder rules keep their back-pointer,
  now naming the folder rule's id.
  The reconciler adopts them;
  nothing is recreated.
- `changes.jsonl` is kept;
  the `Change` record gains the unified rule ids.
- An unknown `CONFIG_VERSION` is refused,
  not guessed,
  as today.
- Allowing a folder that already has a rule becomes an **upsert** (update it),
  not an error.
  This answers the "allow on an already allowed folder is an error" fault.
- Doc fallout when the unified `Rule` lands:
  update `cli/README.md`,
  `core-rust/README.md`,
  and `core-rust/doc/decision/rule-identity.md`,
  which still describes a `Watch`.

### Fault fixes, shown as screens

These screens are shared by all three designs;
the fix lives in the engine and the one renderer.
They answer the named current-build faults with exact output.

Four programs named chrome.exe at different paths are four distinct rules,
not four identical rows:

```text
# fault fix: wfwc rules chrome
$ wfwc rules chrome
4 rules match "chrome", each a different program:

  allow  chrome.exe  going out  all networks
         C:\Program Files\Google\Chrome\Application\chrome.exe
  allow  chrome.exe  coming in  port 9222, home network
         C:\Tools\chrome-debug\chrome.exe
  block  chrome.exe  going out  all networks
         C:\Users\user\Downloads\chrome.exe
  allow  chrome.exe  going out  home network
         C:\Program Files\Google\Chrome Beta\Application\chrome.exe

Act on one by its path or id: wfwc set <id> off
```

why 6739 excludes the sandbox-account rule,
reads addresses as words,
and suggests no protection change:

```text
# fault fix: wfwc why 6739
$ wfwc why 6739
Port 6739 (TCP), used by sshd.exe (C:\Windows\System32\OpenSSH\sshd.exe).
Coming in: allowed on your home network.
Decided by: allow sshd.exe coming in on port 6739, home network.
A rule limited to sandbox accounts also names this port, but it applies only
to those accounts, so it is not counted here. No protection needs turning off.
```

## C1: task verbs

### Idea and refusals

The command surface is the person's sentences,
not the firewall's objects.
A handful of task verbs each own a whole job:
diagnose,
decide,
change,
confirm,
record.
`connect` means "a program cannot reach the internet";
`serve` means "others cannot reach my server";
`cut` means "stop this using the network".
The firewall's nouns (rule,
watch,
profile,
default) never appear as commands;
they appear only as plain words
inside answers.
Diagnosis is fused into the fix,
so the person never runs a diagnosis and then a separate command.

C1 refuses:
a full-screen interface;
exposing internal nouns as commands;
making the person diagnose then fix in
two steps;
alphabetical help;
an error that does not say how to recover;
counting things without naming what to
act on.

### Command surface

```text
# C1 command surface
wfwc                       home: what is happening and what to do next
wfwc connect <program>     let a program reach the internet (diagnoses first)
wfwc serve <program|port>  let others reach a server on this PC (diagnoses first)
wfwc cut <program|folder|port>  stop something using the network
wfwc refusals              what was refused; allow one with: wfwc refusals allow <n>
wfwc rules [text]          what is allowed and blocked now; drill into one
wfwc undo                  take back the last change; --list for history
wfwc set <setting>         firewall, default, network type, lockdown, sync
wfwc set <rule> <state>    a rule's on/off, an edit, or remove
wfwc backup save|restore|reset
wfwc setup | uninstall | service | completions
```

Options are shared and few:
`--home`/`--public`/`--all` for networks,
`--from <addresses>` for who may connect,
`--in`/`--out` for direction,
`--yes` to skip the question,
`--dry-run` to preview,
`--json` for machines.
Listings take `--folders`,
`--mine`,
`--ports`,
`--history` and `--since <window>`.
Full control of every rule is through `set`:
`wfwc set <rule> on`,
`wfwc set <rule> off`,
`wfwc set <rule> remove`,
`wfwc set <rule> port 8080`;
`wfwc rules <name or id>` shows one in full.
`ports` and `history` are views of `rules` (`--ports`,
`--history`);
`logs` is `wfwc service logs`;
`sync` is `wfwc set sync now`.

### Screens

#### a) First run, typing just the program name

```text
# scenario a: wfwc
$ wfwc
Welcome. wfwc controls the Windows Firewall so you never open its built-in screens.

One quick setup first (asks for administrator once):
  wfwc setup
It installs the background helper that keeps folder rules up to date,
and turns on recording of refused connections so wfwc can show them.

After setup, try:
  wfwc connect chrome      let a program reach the internet
  wfwc serve 8080          let others reach a server on this PC
  wfwc refusals            see what the firewall refused

Help: wfwc help
```

#### b) A program on my PC cannot connect

```text
# scenario b: wfwc connect chrome
$ wfwc connect chrome
Chrome cannot reach the internet.
Program: C:\Program Files\Google\Chrome\Application\chrome.exe
Why: connections going out are blocked by default, and no rule allows Chrome.

Let Chrome reach the internet on all networks? [y/N] y
Done. Chrome can now connect out.
Take it back: wfwc undo
```

#### c) My friend cannot reach the server on my PC

```text
# scenario c: wfwc serve 8080
$ wfwc serve 8080
Port 8080 (TCP) is used by my-server.exe (C:\Servers\my-server.exe).
Others cannot reach it now: connections coming in are blocked by default.

Let others on your home network reach my-server.exe on port 8080? [y/N] y
Done. Others on your home network can now reach your server on port 8080.
For one friend only: wfwc serve 8080 --from 192.0.2.50
Take it back: wfwc undo
```

#### d) Stop this program using the internet

```text
# scenario d: wfwc cut discord
$ wfwc cut discord
Found Discord: C:\Users\user\AppData\Local\Discord\app-1.0.9015\Discord.exe
This stops Discord reaching the internet, going out and coming in.

Stop Discord using the network? [y/N] y
Done. Discord is now offline.
Take it back: wfwc undo
```

#### e) What did it refuse, and allow one

```text
# scenario e: wfwc refusals
$ wfwc refusals
Refused in the last hour, grouped by program:

  1  chrome.exe     going out to 142.250.185.78:443 (TCP)   12 times
     C:\Program Files\Google\Chrome\Application\chrome.exe
  2  SomeGame.exe   going out to 52.114.77.197:443 (TCP)     3 times
     C:\Games\Some Game\SomeGame.exe
  3  svchost.exe    coming in on port 5357 (TCP)             1 time
     Windows service (WSDAPI), not a program you installed

Allow one: wfwc refusals allow 1
Look further back: wfwc refusals --since 6h
```

#### f) What is allowed right now, on a PC with 2400 rules

```text
# scenario f: wfwc rules
$ wfwc rules
2457 Windows rules on this PC. wfwc manages 49 folder rules covering 312 programs,
and 6 other rules. Windows' own rules are hidden.

Your folder rules (49):
  C:\Games                 block going out    covers 12 programs
  C:\Program Files\Adobe   block going out    covers 8 programs
  C:\Servers               allow coming in    covers 2 programs
  46 more: wfwc rules --folders

Your other rules (6):
  allow  chrome.exe      going out    all networks
  allow  my-server.exe   coming in    port 8080, home network
  4 more: wfwc rules --mine

Search everything: wfwc rules <text>
See one in full: wfwc rules <name or id>
```

#### g) I broke something, put it back

```text
# scenario g: wfwc undo
$ wfwc undo
Last change: let Chrome reach the internet (going out, all networks), 2 minutes ago.
Take it back? [y/N] y
Done. Chrome is blocked going out again, as before.
See earlier changes: wfwc undo --list
```

#### h) Cutting off everything not allowed (dangerous)

```text
# scenario h: wfwc set lockdown
$ wfwc set lockdown
This blocks every connection going out that you have not explicitly allowed.
It can stop Windows Update, antivirus, and programs you have not allowed yet.

wfwc saves your current settings first, so you can undo.
Programs already allowed keep working. Everything else stops until allowed.

Turn on lockdown? Type "lockdown" to confirm: lockdown
Done. Lockdown is on. Allow a program with: wfwc connect <program>
Turn it off and put settings back: wfwc set lockdown off
```

#### i) A typo and a wrong value

```text
# scenario i: typo then wrong value
$ wfwc conenct chrome
I don't know "conenct". Did you mean:
  connect    let a program reach the internet
Run: wfwc connect chrome

$ wfwc serve 99999
99999 is not a port. Ports are 1 to 65535.
Show the ports your programs are using? [y/N] y
  8080 (TCP)  my-server.exe   C:\Servers\my-server.exe
  6739 (TCP)  sshd.exe        C:\Windows\System32\OpenSSH\sshd.exe
Serve one: wfwc serve 8080
```

#### j) Not running as administrator

```text
# scenario j: wfwc connect chrome --yes (not elevated)
$ wfwc connect chrome --yes
This change needs administrator. Windows will ask you to approve it.
Re-running with administrator (Windows sudo).
[Windows approval prompt appears]
Done. Chrome can now connect out.
Take it back: wfwc undo
```

`wfwc rules` never asks for administrator.
`wfwc refusals` reads through the background helper,
so it does not ask either;
without the helper it asks once.

#### k) An app that updates into a new versioned folder

```text
# scenario k: wfwc rules discord
$ wfwc rules discord
Discord is covered by your folder rule on C:\Users\user\AppData\Local\Discord.
Discord updates into a new versioned folder (app-1.0.9015 now).
With the background helper running, the rule moves to the new folder within seconds.
Without it, Discord is uncovered until you run wfwc set sync now.

Last update: app-1.0.9014 to app-1.0.9015, rule moved automatically.
Helper not running? wfwc setup
Check now: wfwc set sync now
```

### Architecture where C1 differs

C1 adds an **intent layer** in the CLI,
above the shared engine.
Each task verb is a small script:
resolve the target,
call `reach` to diagnose,
build a `compose` intent,
present the fused diagnose-and-fix screen,
confirm,
apply through `confirm`,
record in the journal.
The engine is unchanged;
the task logic lives in the CLI.
This is more CLI code than C2,
and it duplicates a little of the engine's judgment in the task layer,
which is the price of fusing diagnosis into the fix.
The renderer and the one-rule model are shared.

## C2: one object, one grammar

### Idea and refusals

There is exactly one object,
a **rule** (with a scope),
and a tiny closed verb set.
Every command is `wfwc <verb> <thing>`.
The thing is auto-resolved:
a port,
a program name or path,
a folder,
or a rule id or name.
The person learns one grammar and applies it everywhere.
`why` and `list` run the same engine;
`why` is `list` narrowed to one thing and judged.
`allow` and `block` are upserts,
so allowing an already-allowed folder updates it instead of erroring.
`set` is the one verb for changing state:
posture,
a rule's on/off,
an edit,
removal,
sync.

C2 refuses:
more than one object noun;
per-command formatting;
mode nouns as commands (no `watch`,
`profile`,
`default` verb);
silently guessing an ambiguous target;
a verb that does not fit the `verb thing` shape.

### Command surface

```text
# C2 command surface
wfwc                     home: what is happening and what to do next
wfwc allow <thing>       let a port, program or folder through (updates if present)
wfwc block <thing>       keep a port, program or folder off the network (updates if present)
wfwc why <thing>         explain whether it can be reached, and what decides it
wfwc list [view] [text]  rules (default), refusals, ports, history, logs
wfwc undo                take back the last change; --list for history
wfwc set <thing> <state> firewall, default, network, lockdown, sync, a rule's on/off/edit/remove
wfwc setup | service | uninstall | completions
```

The core verbs and a home screen.
`allow`/`block` take `--in`/`--out`,
`--from <addresses>`,
`--home`/`--public`/`--all`,
`--name`,
and folder options `--no-subfolders`,
`--exclude`,
`--ext`.
`list` takes `--folders`,
`--mine`,
`--ports` and `--since <window>`.
`set` grammar is uniform:
`wfwc set firewall off`,
`wfwc set default out block`,
`wfwc set network private`,
`wfwc set lockdown on`,
`wfwc set sync now`,
`wfwc set <rule> off`,
`wfwc set <rule> remove`,
`wfwc set <rule> port 8080`.
Backup is `wfwc set backup save|restore|reset`.
Every changing command takes `--yes` and `--dry-run`;
every command takes `--json`.

### Screens

#### a) First run, typing just the program name

```text
# scenario a: wfwc
$ wfwc
wfwc controls the Windows Firewall. One grammar: wfwc <verb> <thing>.

Setup first (asks for administrator once): wfwc setup
It installs the background helper and turns on recording of refused connections.

The verbs:
  allow <thing>    let a port, program or folder through
  block <thing>    keep it off the network
  why <thing>      explain what decides it
  list             see rules, refusals, ports, history, logs
  undo             take back the last change
  set              change firewall, default, network, lockdown, or a rule

Help: wfwc help
```

#### b) A program on my PC cannot connect

```text
# scenario b: wfwc why chrome, then wfwc allow chrome
$ wfwc why chrome
chrome.exe: C:\Program Files\Google\Chrome\Application\chrome.exe
Going out: blocked. Default for going out is block; no rule allows Chrome.
Coming in: blocked by default; not needed for browsing.

To let it connect out: wfwc allow chrome --out
$ wfwc allow chrome --out
Allow chrome.exe going out on all networks.
Done. Take it back: wfwc undo
```

#### c) My friend cannot reach the server on my PC

```text
# scenario c: wfwc why 8080, then wfwc allow 8080
$ wfwc why 8080
Port 8080 (TCP), used by my-server.exe (C:\Servers\my-server.exe).
Coming in: blocked by default. No rule opens port 8080.

To open it on your home network: wfwc allow 8080 --in --home
$ wfwc allow 8080 --in --home
Allow my-server.exe coming in on port 8080, home network.
Done. For one friend: wfwc allow 8080 --in --from 192.0.2.50
Take it back: wfwc undo
```

#### d) Stop this program using the internet

```text
# scenario d: wfwc block discord
$ wfwc block discord
Block Discord going out and coming in, all networks.
Program: C:\Users\user\AppData\Local\Discord\app-1.0.9015\Discord.exe
Done. Discord is now offline.
Take it back: wfwc undo
```

#### e) What did it refuse, and allow one

```text
# scenario e: wfwc list refusals, then wfwc allow <code>
$ wfwc list refusals
Refused in the last hour, grouped by program:

  a1  chrome.exe     going out to 142.250.185.78:443 (TCP)   12 times
      C:\Program Files\Google\Chrome\Application\chrome.exe
  b2  SomeGame.exe   going out to 52.114.77.197:443 (TCP)     3 times
      C:\Games\Some Game\SomeGame.exe
  c3  svchost.exe    coming in on port 5357 (TCP)             1 time
      Windows service (WSDAPI)

Allow one: wfwc allow a1
Look further back: wfwc list refusals --since 6h
$ wfwc allow a1
Allow chrome.exe going out to 142.250.185.78:443 (TCP), all networks.
Done. Take it back: wfwc undo
```

#### f) What is allowed right now, on a PC with 2400 rules

```text
# scenario f: wfwc list rules
$ wfwc list rules
2457 Windows rules. wfwc manages 49 folder rules covering 312 programs, and 6 others.
Windows' own rules are hidden.

Folder rules (49):
  C:\Games                 block going out    covers 12 programs
  C:\Program Files\Adobe   block going out    covers 8 programs
  C:\Servers               allow coming in    covers 2 programs
  46 more: wfwc list rules --folders

Other rules you made (6):
  allow  chrome.exe      going out    all networks
  allow  my-server.exe   coming in    port 8080, home network
  4 more: wfwc list rules --mine

Search everything: wfwc list rules <text>
One in full: wfwc list rules <name or id>
```

#### g) I broke something, put it back

```text
# scenario g: wfwc undo
$ wfwc undo
Last change: allow chrome.exe going out, all networks, 2 minutes ago.
Take it back? [y/N] y
Done. Chrome is blocked going out again, as before.
Earlier changes: wfwc undo --list
```

#### h) Cutting off everything not allowed (dangerous)

```text
# scenario h: wfwc set lockdown on
$ wfwc set lockdown on
This blocks every connection going out that you have not explicitly allowed.
It can stop Windows Update, antivirus, and programs you have not allowed yet.
wfwc saves your current settings first, so you can undo.

Turn on lockdown? Type "lockdown" to confirm: lockdown
Done. Lockdown is on. Allow a program: wfwc allow <program> --out
Put settings back: wfwc set lockdown off
```

#### i) A typo and a wrong value

```text
# scenario i: typo then wrong value
$ wfwc aloow chrome
I don't know "aloow". Did you mean:
  allow    let a port, program or folder through
Run: wfwc allow chrome

$ wfwc allow 99999
99999 is not a port. Ports are 1 to 65535.
Show the ports your programs are using? [y/N] y
  8080 (TCP)  my-server.exe   C:\Servers\my-server.exe
  6739 (TCP)  sshd.exe        C:\Windows\System32\OpenSSH\sshd.exe
Allow one: wfwc allow 8080
```

#### j) Not running as administrator

```text
# scenario j: wfwc allow chrome --out --yes (not elevated)
$ wfwc allow chrome --out --yes
This change needs administrator. Windows will ask you to approve it.
Re-running with administrator (Windows sudo).
[Windows approval prompt appears]
Done. Chrome can now connect out.
Take it back: wfwc undo
```

`wfwc why`,
`wfwc list rules` and `wfwc undo --list` never ask for administrator.
`wfwc list refusals` reads through the background helper,
so it does not ask either;
without it,
it asks once.

#### k) An app that updates into a new versioned folder

```text
# scenario k: wfwc list rules discord
$ wfwc list rules discord
Folder rule: C:\Users\user\AppData\Local\Discord, allow going out.
Covers Discord.exe in app-1.0.9015 now.
With the background helper running, the rule moves to a new versioned folder within seconds.
Without it, Discord is uncovered until you run wfwc set sync now.

Last update: app-1.0.9014 to app-1.0.9015, rule moved automatically.
Helper not running? wfwc setup
Check now: wfwc set sync now
```

### Architecture where C2 differs

C2 is the thinnest CLI over the shared engine.
Its only addition is one **thing resolver** shared by every verb:
it turns typed text into a port,
program,
folder,
or rule id/name,
and refuses an ambiguous match with a short ranked choice rather than guessing.
There is no intent layer and no feed layer.
`why` calls `reach::judge`;
`list` calls the same engine and renders;
`allow`/`block` call `compose` then
`confirm`;
`set` dispatches to `policy`,
rule state,
or `journal`.
The unification lives in the model (`Scope`) and the resolver,
not in extra layers.
The refusal list replaces the current per-entry 6-hex code (`blocked::code`) with a short stable code per
program group;
`allow <code>` re-resolves that group's evidence at apply time.
This is the fewest modules and the fewest concepts:
one noun,
a closed verb set,
one resolver,
one renderer.

## C3: the refusal feed is home

### Idea and refusals

The firewall is presented as a feed of what it actually refused,
grouped by program.
Bare `wfwc` is that feed,
not a rule list.
The primary action is acting on a feed entry:
`wfwc allow <n>` carries the exact evidence (program,
path,
port,
direction,
addresses) into the new rule,
so the rule is right by construction and the person never has to know
the firewall's nouns.
The rule list is a derived list,
reached with `wfwc rules`.
Each feed entry already shows why it was refused;
`wfwc why <thing>` remains for proactive questions
before any refusal exists.

C3 refuses:
rule administration as the home screen;
creating a rule without evidence when evidence exists;
one row per server address;
hex identifiers as the thing the person must read;
a separate diagnosis step.

### Command surface

```text
# C3 command surface
wfwc                     home: the refusal feed, grouped by program
wfwc allow <n|thing>     allow feed entry n (carries its evidence), or name a thing
wfwc cut <thing>         keep a program, folder or port off the network
wfwc why <thing>         explain what decides a thing, before any refusal
wfwc rules [text]        the derived rule list; drill into one
wfwc list ports|history|logs   listening programs, past changes, helper logs
wfwc undo                take back the last change; --list for history
wfwc set <setting>       firewall, default, network, lockdown, sync, backup
wfwc set <rule> <state>  a rule's on/off, an edit, or remove
wfwc setup | service | uninstall | completions
```

`allow <n>` re-resolves the entry's evidence at apply time,
so a stale number cannot create a wrong rule.
`allow <thing>` is the proactive path when there is no feed entry yet.
`cut` takes `--in`/`--out`,
`--from`,
networks and folder options.
`rules` takes `--folders`,
`--mine`,
`--ports`;
the feed takes `--since <window>`.
Full control of every rule is through `set <rule> on|off|remove|<field> <value>`,
as in C2.
`set` and the shared flags are as in C2.

### Screens

#### a) First run, typing just the program name

```text
# scenario a: wfwc
$ wfwc
wfwc shows what the Windows Firewall refused, and lets you allow it in one step.

Setup first (asks for administrator once): wfwc setup
It turns on recording of refused connections and installs the background helper.

After setup, this screen fills with what was refused, grouped by program.
Allow any of it with: wfwc allow <number>
See your rules any time: wfwc rules
Help: wfwc help
```

#### b) A program on my PC cannot connect

```text
# scenario b: wfwc (feed), then wfwc allow 1
$ wfwc
Refused in the last hour, grouped by program:

  1  chrome.exe     going out to 142.250.185.78:443 (TCP)   12 times
     C:\Program Files\Google\Chrome\Application\chrome.exe
     Why: going out is blocked by default; no rule allows Chrome.
  2  SomeGame.exe   going out to 52.114.77.197:443 (TCP)     3 times
     C:\Games\Some Game\SomeGame.exe

Allow one: wfwc allow 1
$ wfwc allow 1
Allow chrome.exe going out (TCP), all networks, from refusal 1.
Done. Take it back: wfwc undo
```

#### c) My friend cannot reach the server on my PC

```text
# scenario c: wfwc (feed), then wfwc allow 1
$ wfwc
Refused in the last hour, grouped by program:

  1  my-server.exe  coming in on port 8080 (TCP) from 192.0.2.50   4 times
     C:\Servers\my-server.exe
     Why: coming in is blocked by default; no rule opens port 8080.

Allow one: wfwc allow 1
$ wfwc allow 1
Allow my-server.exe coming in on port 8080 (TCP) from 192.0.2.50, home network.
Done. Your friend can now reach your server.
Take it back: wfwc undo
```

#### d) Stop this program using the internet

```text
# scenario d: wfwc cut discord
$ wfwc cut discord
Found Discord: C:\Users\user\AppData\Local\Discord\app-1.0.9015\Discord.exe
This stops Discord reaching the internet, going out and coming in.

Stop Discord using the network? [y/N] y
Done. Discord is now offline.
Take it back: wfwc undo
```

#### e) What did it refuse, and allow one

```text
# scenario e: wfwc (the feed is home)
$ wfwc
Refused in the last hour, grouped by program:

  1  chrome.exe     going out to 142.250.185.78:443 (TCP)   12 times
     C:\Program Files\Google\Chrome\Application\chrome.exe
  2  SomeGame.exe   going out to 52.114.77.197:443 (TCP)     3 times
     C:\Games\Some Game\SomeGame.exe
  3  svchost.exe    coming in on port 5357 (TCP)             1 time
     Windows service (WSDAPI), not a program you installed

Allow one: wfwc allow 1
Look further back: wfwc --since 6h
```

#### f) What is allowed right now, on a PC with 2400 rules

```text
# scenario f: wfwc rules
$ wfwc rules
2457 Windows rules. wfwc manages 49 folder rules covering 312 programs, and 6 others.
This list is what your feed choices and folder rules produced. Windows' own rules are hidden.

Folder rules (49):
  C:\Games                 block going out    covers 12 programs
  C:\Program Files\Adobe   block going out    covers 8 programs
  C:\Servers               allow coming in    covers 2 programs
  46 more: wfwc rules --folders

Rules from feed choices (6):
  allow  chrome.exe      going out    all networks
  allow  my-server.exe   coming in    port 8080, home network
  4 more: wfwc rules --mine

Search everything: wfwc rules <text>
```

#### g) I broke something, put it back

```text
# scenario g: wfwc undo
$ wfwc undo
Last change: allow chrome.exe going out (from refusal 1), 2 minutes ago.
Take it back? [y/N] y
Done. Chrome is blocked going out again, as before.
Earlier changes: wfwc undo --list
```

#### h) Cutting off everything not allowed (dangerous)

```text
# scenario h: wfwc set lockdown
$ wfwc set lockdown
This blocks every connection going out that you have not explicitly allowed.
It can stop Windows Update, antivirus, and programs you have not allowed yet.
wfwc saves your current settings first, so you can undo.

Turn on lockdown? Type "lockdown" to confirm: lockdown
Done. Lockdown is on. New refusals appear on the home feed; allow them with wfwc allow <n>.
Put settings back: wfwc set lockdown off
```

#### i) A typo and a wrong value

```text
# scenario i: typo then wrong value
$ wfwc alow 1
I don't know "alow". Did you mean:
  allow    allow a refusal entry or a thing
Run: wfwc allow 1

$ wfwc allow 99
There is no refusal entry 99 in the last hour.
Show the current refusals? [y/N] y
  1  chrome.exe     going out to 142.250.185.78:443 (TCP)   12 times
  2  SomeGame.exe   going out to 52.114.77.197:443 (TCP)     3 times
Allow one: wfwc allow 1, or name a thing: wfwc allow chrome
```

#### j) Not running as administrator

```text
# scenario j: wfwc allow 1 (not elevated)
$ wfwc allow 1
This change needs administrator. Windows will ask you to approve it.
Re-running with administrator (Windows sudo).
[Windows approval prompt appears]
Done. chrome.exe can now connect out.
Take it back: wfwc undo
```

The home feed reads the security log through the background helper,
so it does not ask when the helper
is installed;
without it,
`wfwc` asks once and says so plainly.
`wfwc rules` never asks.

#### k) An app that updates into a new versioned folder

```text
# scenario k: wfwc rules discord
$ wfwc rules discord
Folder rule: C:\Users\user\AppData\Local\Discord, allow going out.
Covers Discord.exe in app-1.0.9015 now.
With the background helper running, the rule moves to a new versioned folder within seconds.
Without it, Discord is uncovered until you run wfwc set sync now.

Last update: app-1.0.9014 to app-1.0.9015, rule moved automatically.
Helper not running? wfwc setup
Check now: wfwc set sync now
```

### Architecture where C3 differs

C3 adds a **feed projection** layer and an **evidence** type.
The feed is materialized from the security log (`blocked`),
grouped by program with a stable short code per
group.
Each entry carries an `Evidence` record (program,
canonical path,
port,
protocol,
direction,
addresses,
count).
`allow <n>` looks up the entry,
re-resolves its evidence at apply time,
and passes it to `compose`,
so the rule
matches what was actually refused.
`rules` is a projection over the unified rule list,
labeled by origin (feed choice,
folder rule,
manual).
The feed entry's "Why" line is `reach::judge` rendered inline;
`wfwc why <thing>` uses the same engine for
proactive questions.
The feed replaces the current per-entry 6-hex code (`blocked::code`) with a short stable code per program
group,
and reads the security log through `wfwc-svc` over IPC so the home screen does not elevate.
This is more than C2 (a projection and an evidence type) but less task logic than C1.
The risk it must control is staleness:
a feed number is only valid for the window shown,
so `allow <n>`
re-resolves rather than trusting a cached index,
and an out-of-window number is refused with the recovery path.

## Which I would pick, and what each loses

Ranking:
C2 > C1 > C3,
because the stated aim is the smallest tool with the fewest commands and concepts.

C2 over C1:
C2 has one noun and a closed verb set with one uniform grammar,
so there is less to learn and less surface
to maintain;
C1's task verbs are friendlier to a novice but add verbs and put task logic in the CLI that
duplicates the engine's judgment.
C1 over C3:
C1 makes proactive goals (`serve`,
`cut`) first-class tasks with fused diagnosis,
while C3's home is the feed and its proactive paths (`why`,
`cut`) are secondary;
C3 also carries a feed
staleness risk and an extra projection layer that C1 does not.

What each loses:

- C2 loses the novice task-language and the fused diagnose-and-fix.
  A novice must run `why` then `allow`,
  and must understand `--out` versus `--in`.
  Its `set` verb is regular but broad,
  so it carries more meaning per verb.
- C1 loses minimalism.
  More verbs,
  and an intent layer that duplicates engine judgment,
  so more code to keep correct.
- C3 loses simplicity.
  The feed is excellent for "what did it refuse" and "cannot connect" on a busy PC,
  and `why` and `cut` cover
  the proactive cases,
  but it adds a projection and an evidence type,
  and it must control feed staleness.

If the owner weighs novice task-language above minimalism,
C1 is the better pick;
that is a values choice,
so it is put to the owner in Questions for the owner rather than decided here.

## Hardest and uncertain, and what to measure first

The hardest part is correctness of judgment and rendering on the owner's real PC:
2457 rules,
49 folder rules,
outgoing blocked by default,
sandbox account-scoped rules,
service rules,
and junctions.
The reported faults (`why 6739` counting a sandbox rule,
`rules chrome` showing identical rows,
`blocked` printing per-address hex) are all judgment-and-rendering failures,
not parsing failures.

Measure or prototype first,
in this order:

- Capture a read-only `list_rules()` snapshot from the real PC into a fixture.
  Replay `reach::judge` over it for the reported cases and assert the new output names the right decider,
  excludes account-scoped rules,
  and shows readable addresses.
  This is the positive control:
  it must reproduce the fault on the old logic and fix it on the new.
- Prototype the refusal feed grouping and code stability on real refusal volume.
  Assert codes are stable across runs and `allow <n>` re-resolves evidence at apply time.
- Prototype a junction version bump (a mise-style repoint) and measure time to re-protect with the service
  running,
  and the gap without it.
  This pins scenario k and the "unprotected until next sweep" consequence.
- Golden-screen tests for every scenario at 100 columns,
  with and without color,
  and through a closed pipe.
- Idempotent folder upsert against nested ownership:
  assert upsert does not break deepest-root ownership.
- Elevation:
  assert read-only commands never elevate,
  and changing commands re-run through Windows sudo.

Uncertain and needing a real run,
not inference:
whether the relaxed `compile_error!` gate lets the engine
unit-test on the host cleanly;
whether `set`'s broad grammar stays learnable;
whether routing refusal reads
through the service keeps the home feed fast and correct without elevation.

## Questions for the owner

These are choices no measurement settles,
labeled per the brief's rule that a design may argue against a
decision only as a question.

- C2 versus C1:
  the aim here is the smallest tool,
  which picks C2;
  but the owner's emphasis on novice UX may
  prefer C1's task verbs and fused diagnose-and-fix.
  Which weighs more:
  fewest concepts (C2) or novice task-language (C1)?
- Relax the crate-wide `compile_error!` so the engine unit-tests on the host,
  gating only COM and OS probes
  behind `#[cfg(windows)]`?
  This changes build behavior;
  the recommendation is yes.
- Keep the three-crate split (`core-rust`,
  `cli`,
  `windows-service`) as the repository's standalone-workspace
  convention requires,
  rather than consolidating into one Cargo workspace?
  The recommendation is keep,
  to stay within [cargo-toml-file-enforcer][fe].
- Lockdown confirmation by typing the word "lockdown",
  with an automatic posture backup and `set lockdown off`
  to restore:
  is that the right danger gate,
  or should it require a stronger phrase?

[skill]: ../../../.agents/skills/dum-dum-non-ts/SKILL.md
[model]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/core-rust/src/model.rs
[config]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/core-rust/src/config.rs
[identity]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/core-rust/doc/decision/rule-identity.md
[nesting]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/core-rust/doc/decision/nesting-precedence.md
[junctions]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/core-rust/doc/decision/junctions.md
[lib]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/core-rust/src/lib.rs
[fe]: ../cargo-toml-file-enforcer.md
[catalog]: ../../decision/rust-dependency-catalog.md
[build]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/cli/BUILD
[output]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/cli/src/output.rs
[store]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/core-rust/src/config_store.rs
[journal]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/core-rust/src/journal.rs
[elevate]: https://github.com/Aquaticats/Monochromatic/blob/47fce41849168c5b365b34968112760669f45d90/package/windows-firewall/cli/src/elevate.rs
