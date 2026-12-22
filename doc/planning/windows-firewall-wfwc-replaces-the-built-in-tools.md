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

- Windows only (owner,
  2026-12-21).
  No build or test path for other systems.
- Commands only,
  no full-screen or window interface (owner's answer "Commands only",
  2026-12-21).
- Full control of every rule,
  with undo (owner's answer "Full control + undo",
  2026-12-21).
  The question's text:
  turn on/off,
  edit and delete any rule;
  a copy is saved first so `wfwc undo` can put it back;
  wfwc asks before touching Windows own rules.
  It replaces the earlier rule that wfwc only changes rules it created,
  for rules a person names in a command.
  Watches and the service still change only wfwc's own rules.

## One kind of rule

A rule targets a port,
a program or a folder
(owner,
2026-12-21:
"The original rule and watch should be unified.").
A folder rule keeps one Windows rule on every program inside the folder.
Listing,
showing,
switching,
editing,
removing and undoing work the same on all of them.

The old command shapes need not be kept (owner,
2026-12-21).

## Commands

The command list is in [the command's README](../../package/windows-firewall/cli/README.md) and `wfwc --help`.

## Not covered

Connection security (IPsec) rules.

## Verification

The original code passed all 198 of its tests on the owner's Windows 11 machine before any change.
The changed code was built on Linux for `x86_64-pc-windows-gnu` and tested only in throwaway Windows virtual machines,
as the `SYSTEM` account and with confirmations skipped.

Not yet checked:

- A build with the MSVC toolchain,
  and any run on the owner's machine.
- Running from an ordinary terminal:
  the `sudo` elevation,
  the confirmation prompts,
  colour and table wrapping.
- Refused incoming connections;
  only outgoing ones occurred in the virtual machine.
- The repository linter's closure check,
  which cannot compile a Windows-only crate on Linux and reports `core/processing-failure`.
