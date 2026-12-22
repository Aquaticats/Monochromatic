# wfwc replaces the built-in Windows Firewall tools

## Goal

A person using `wfwc` never needs `wf.msc`,
the Windows Security firewall pages,
`netsh`,
the `NetSecurity` PowerShell cmdlets,
`auditpol`,
`netstat` or Event Viewer for firewall work.
Stated by the owner on 2026-12-21.

## Decided

- Windows only (owner, 2026-12-21). No build or test path for other systems.
- Commands only, no full-screen or window interface (owner's answer "Commands only", 2026-12-21).
- Full control of every rule, with undo (owner's answer "Full control + undo", 2026-12-21).
  The question's text:
  turn on/off,
  edit and delete any rule;
  a copy is saved first so `wfwc undo` can put it back;
  wfwc asks before touching Windows own rules.
  It replaces the earlier rule that wfwc only changes rules it created,
  for rules a person names in a command.
  Watches and the service still change only wfwc's own rules.

## One kind of rule

A rule targets a port, a program or a folder
(owner, 2026-12-21: "The original rule and watch should be unified.").
A folder rule keeps one Windows rule on every program inside the folder.
Listing, showing, switching, editing, removing and undoing work the same on all of them.

The old command shapes need not be kept (owner, 2026-12-21).

## Commands

- `status`: profiles, defaults, network type, service and recent blocks on one screen.
- `blocked`: connections Windows refused, with the program, and `blocked allow`.
- `check` and `listening`: which program holds a port and whether the rules let others reach it.
- `rule show`, `enable`, `disable`; `add` and `update` with protocol, ports and addresses.
- `undo`.
- `network`: read and set Public or Private.
- `policy on`, `policy off`.
- `history` and `logs`: rule changes and service logs, without Event Viewer.
- `backup save`, `backup restore`, `backup reset`.
- `completions`.
- `--json` honoured by every command.

## Not covered

Connection security (IPsec) rules.

## Verification

Unit tests and read-only commands run on the owner's Windows 11 machine from a temporary folder.
Commands that change the firewall run only in a throwaway Windows virtual machine.
The original code passed all 198 of its tests on that machine before any change.
