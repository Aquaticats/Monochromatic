# What the owner decided about wfwc

`wfwc` is a firewall program for Windows in `package/windows-firewall`.
This page holds what the owner decided about it,
in the owner's words where they are recorded,
and what follows from each decision.
How it is built stands in [the build plan](../planning/windows-firewall-wfwc-build-of-design-g.md),
what it shows in [design G](../planning/windows-firewall-wfwc-design-round-2026-12-22/design-g.md).

## The goal

A person using `wfwc` never needs the built-in firewall window,
the firewall pages of Windows Security,
`netsh`,
the `NetSecurity` commands of PowerShell,
`auditpol`,
`netstat` or Event Viewer for firewall work.
Stated on 2026-12-21.

## Where it runs and how it is used

- Windows only (2026-12-21).
  There is no build and no test path for other systems.
- Commands (2026-12-21,
  "Commands only"),
  and one pop-up beside them (2026-12-22,
  "And we need to give interactive popup/notification like OpenSnitch.").
- The pop-up:
  "Follow OpenSnitch semantics."
  (2026-12-22).
  It asks about a program that no decision covers.
- "If you need to pick a GUI toolkit,
  it has to be Slint.
  I know we only need to support Windows;
  but it's the most used and popular toolkit around this repo."
  (2026-12-22)
- A command may ask a short question (2026-12-22,
  "Allow short questions").

- The commands of the first builds need not be kept (2026-12-21).

## Rules and decisions

- One kind of rule for a program and a folder.
  "The original rule and watch should be unified."
  (2026-12-21) "And don't forget - we merged the dir/file rules."
  (2026-12-22) The same commands and one list,
  and no folder commands beside them.
- Folders are a main feature,
  because the owner used Firewall App Blocker for them,
  which is "poorly maintained and has performance issues" and "also lacked watching" (2026-12-22).
  Allowing or blocking a folder covers programs that appear in it later,
  and stays fast.
- Any rule on the PC can be changed or deleted,
  and rules of Windows itself only after a question (2026-12-21,
  "Full control + undo").
  Switching rules on and off is no longer part of it.
- "We're not gonna ship lockdown/enable/disable."
  (2026-12-22)
- No list that pairs names of programs with folders is shipped,
  and nobody is asked to type one:
  "Are we going to ship name -> dir pairs?
  No,
  we're not doing that.
  And are users going to painstakingly enumerate every name -> dir pair?
  No." (2026-12-22)
- "We're not going to keep a changelog.
  One step undo within 1min is fine."
  (2026-12-22)

- Rules for encrypted connections between PCs (IPsec) are not covered.
  Nobody asked for them;
  leaving them out is our choice.

## Setting up, checking and removing

- "`setup` shouldn't be a dedicated command.
  It should offer setup on first run."
  (2026-12-22) That the same offer also mends a broken installation is our reading,
  not the owner's words.
- Setting up may switch Windows Firewall on when it is off,
  after a question of its own (2026-12-22,
  "Setup asks first").
  `wfwc` never switches it off.
- "There should be a doctor command."
  "Follow what our git wrapper's doctor command does."
  (2026-12-22) It reports and never mends,
  prints the command that does,
  and exits with 0,
  1 or 2.
- Removing `wfwc` asks once whether the decisions stay in Windows or go too (2026-12-23,
  "Ask once").
  It says that deleting cuts programs off where Windows blocks by default,
  and decisions that end by themselves always go.
- It is removed from Installed apps and with a command (2026-12-23,
  "Also a command").
  We had recommended Installed apps alone.
- Signing follows [the decision about the desktop app](desktop-app-code-signing.md).

## How it is made

- The first two builds were not good enough:
  "This would be really embarrassing to show to anyone,
  even people who don't know how to code,
  don't know what a terminal is,
  and think gcloud has perfect UI/UX."
  (2026-12-22) So several designs from several models came first,
  reviewed by other vendors' models and shown to the owner as recordings.
  Design G was accepted on 2026-12-22,
  "Build it".
- The code keeps the full comment rule (2026-12-22,
  "Keep the full rule").
- The program on the owner's PC is replaced only when the owner says so.
  On 2026-12-23 it was replaced by the finished one over SSH,
  "Do it all from here".
  We had recommended that the owner starts it at the PC.
  On 2026-12-24 it was replaced again by the build from `main`,
  and six decisions about things that are gone were deleted there:
  both questions were answered with "yes".
