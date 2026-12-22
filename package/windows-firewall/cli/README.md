# wfwc

See and control the Windows Firewall from one command,
without the built-in firewall window,
`netsh`,
PowerShell or Event Viewer.
Windows only.

## Install

Build in a Windows terminal from the repository root,
then run setup.

```powershell
# Monochromatic/
cargo build --release --manifest-path package/windows-firewall/cli/Cargo.toml --target-dir build
cargo build --release --manifest-path package/windows-firewall/windows-service/Cargo.toml --target-dir build
build/release/wfwc.exe setup
```

`setup` copies both programs to `C:\Program Files\wfwc`,
adds that folder to `PATH`,
installs and starts the background service,
and starts recording refused connections.
Open a new terminal afterwards.

Commands that change something ask for an administrator by themselves,
through Windows `sudo`.

## Use

```powershell
# any folder
wfwc                              # what is going on, and what needs attention
wfwc allow 6739 --from lan        # let the local network reach a port
wfwc block "C:\Games\Some Game"    # keep a folder's programs offline, including new ones
wfwc why 6739                     # why can't something reach this port?
wfwc blocked                      # what was refused, and by which program
wfwc blocked allow 3fa2c1         # allow what the entry with that code tried to do
wfwc undo                         # take back the last change
```

`wfwc --help` lists every command,
and `wfwc <command> --help` its options.
The commands that list or show something take `--json`.
Some that change things ignore it.

## Rules

A rule targets a port,
a program or a folder.
`rules`,
`show`,
`enable`,
`disable`,
`remove`,
`edit` and `undo` work on all of them.

- A port rule is about others reaching this computer,
  so it covers incoming connections unless `--out` is given.
- A program or folder rule covers both directions unless `--in` or `--out` is given.
- An incoming allow leaves public networks out unless `--profile public` is given.
- A block rule always wins over an allow rule.
  `wfwc why` shows which rule decides.
- A folder rule keeps one Windows rule on every program inside the folder.
  Where folders nest,
  the inner one wins.

## Blocking everything that is not allowed

`wfwc lockdown` blocks outgoing connections that no rule allows.
It first allows the Windows services the network needs,
refuses when nothing else is allowed yet,
and asks for a typed confirmation.
`wfwc unlock` puts the earlier defaults back.

If wfwc itself will not run and the computer has no network,
Windows' own way out is `netsh advfirewall set allprofiles firewallpolicy blockinbound,allowoutbound` in an administrator terminal.
It keeps every rule.

## Moving from the earlier commands

Rules and watched folders made by the earlier `wfwc` keep working.
Watched folders now appear as folder rules in `wfwc rules`.

## Limits

- A rule Windows made,
  removed and then restored with `undo`,
  comes back with its name and group but a new internal identifier.
- Rules limited to named network adapters can be switched off,
  not removed or edited.
- Connection security (IPsec) rules are not handled.
- `why` and `ports` leave out rules limited to certain accounts or store apps.
