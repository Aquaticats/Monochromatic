# Design round for wfwc, a command line tool over the Windows Firewall

## The owner's words (the requirement)

- "Make wfwc a workspace pkg for this workspace and make it have better UI/UX and clean up and make it use clap and so no."
- "make it more feature complete,
  in the sense of people not having to open the horrid builtin win firewall or related commands or event viewer or related commands ever."
- "Well,
  this tool obivously should only work on windows."
- "There are a lot of UI/UX issues,
  so don't treat what's already there as golden."
- "Also my impression:
  The original rule and watch should be unified."
- On the result so far:
  "The code quality and architecture too.
  This would be really embarrassing to show to anyone,
  even people who don't know how to code,
  don't know what a terminal is,
  and think gcloud has perfect UI/UX.
  Please do better!
  I know you can!
  In every way."
- "My last response also gave you pointers,
  including but not limited to for example playing around with gcloud to discover what's wrong with it,
  and so on."
- "Design rounds that design multiple alternatives at once and asking cross-vendor reviews and opinions first before consulting your boss."

## Decided earlier by the owner

Windows only.
Commands (no full-screen or window interface).
Full control of every rule,
with undo.
clap.
Rust code keeps the repository's full comment rule (.claude/skills/dum-dum-non-ts).
A design may argue against a decision,
but must label that as a question for the owner.

## Faults seen in the current build on the owner's real PC (2457+ Windows rules, 49 folder rules, outgoing blocked by default)

- `wfwc` prints rule counts and "106 kinds of connection were refused";
  names nothing to act on.
- `wfwc rules chrome` prints four identical rows "chrome.exe allow in" with no path.
- `wfwc why 6739` said "blocked" for the port SSH was in use on (a rule limited to sandbox accounts was counted),
  printed long raw address ranges and suggested switching off that sandbox's protection.
- `wfwc blocked` printed one row per server address,
  identified by hex codes.
- `wfwc allow` on an already allowed folder is an error.
- `wfwc ports` prints dozens of "closed" rows for Windows' own services.
- Each command formats its own output.
  Folder rules and Windows rules are two models underneath.

## gcloud faults found by running it (avoid them)

Bare command is an error followed by a huge internal tree;
errors use grammar notation and do not say how to find a valid value;
errors tell you to run other commands instead of offering to;
typo suggestions are long unranked lists;
help is hundreds of lines with flags in alphabetical order;
you must already know the product's internal nouns.

## What the tool can do today (keep the power, redesign freely)

status,
allow/block (port,
program,
folder;
folder covers programs added later),
why,
blocked (+allow),
rules,
show,
enable,
disable,
remove,
edit,
undo,
sync,
ports,
history,
logs,
network public/private,
firewall on/off,
default in/out,
lockdown/unlock,
backup save/restore/reset,
setup/uninstall,
service,
completions,
--json.
Source:
package/windows-firewall (core-rust,
cli,
windows-service).
Commands that change things need administrator and re-run through Windows sudo.

## Deliverable: one Markdown file

1. The idea in a few sentences,
   and what it refuses to do.
2. Exact terminal screens (at most 100 columns) for every one of these scenarios,
   with realistic names:
   a) first time ever,
   typing just the program name;
   b) "a program on my PC cannot connect";
   c) "my friend cannot reach the server on my PC";
   d) "stop this program using the internet";
   e) "what did it refuse,
   and allow one";
   f) "what is allowed right now" on a PC with 2400 rules;
   g) "I broke something,
   put it back";
   h) cutting off everything not allowed (dangerous);
   i) a typo and a wrong value;
   j) not running as administrator;
   k) an app that updates into a new versioned folder.
3. The command surface,
   complete and short.
4. Architecture:
   the domain model (one rule concept),
   layers,
   crates and modules,
   where Windows-specific code lives,
   how output is rendered once,
   how it is tested without touching a real firewall,
   what is stored on disk and how existing watches.json and rules migrate.
5. What is hardest or uncertain,
   and what you would measure or prototype first.
Write for a reader who does not know what a terminal is wherever text reaches the user.
