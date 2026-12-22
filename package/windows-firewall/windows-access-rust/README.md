# windows-firewall windows access

Piece four of the wfwc design G build:
[the build plan](../../../doc/planning/windows-firewall-wfwc-build-of-design-g.md).

This crate holds the plain Windows access functions the firewall service calls.
Every function returns plain values or an [`AccessError`](src/error.rs) that keeps Windows' own message,
and none of them print.
The pure parts are tested on Linux;
the functions that call Windows are tested on a throwaway Windows virtual machine.

## Firewall rules

`firewall_rules` reads every local firewall rule with all properties.
`add_firewall_rule` adds one rule.
`delete_firewall_rule` removes exactly one rule whose properties match,
even when another rule has the same display name,
by renaming it to a unique temporary name before removal.
`apply_firewall_changes` removes and adds many rules in one pass.
`firewall_rule_from_windows_rule`,
`windows_rule_from_firewall_rule` and `firewall_rule_matches_windows_rule` translate between the exact `WindowsRule`
value and the plain `FirewallRule`.
A property `WindowsRule` cannot express is refused with its field name.

## Program files, names and signatures

`program_files_in_folder` lists program files under a folder,
skipping unreadable children and not following link loops.
`product_name` reads the product name from a file's version resource.
`signature_company` reads the company of a valid embedded or catalog signature without network access.

## Refused connections

`recent_refused_connections` reads Security log event 5157 entries newer than a time span.
`RefusedConnectionWatch` subscribes to future entries and returns new refusals without rereading the log.
`refused_connections_recorded` and `set_refused_connections_recorded` read and
switch the Filtering Platform Connection failure audit.

## Programs, ports and folders

`running_programs` lists running program image paths.
`listening_ports` lists listening TCP ports and bound UDP ports with their program paths.
`app_path_programs` lists App Paths registry entries.
`start_menu_programs` resolves Start menu shortcuts to their targets.

## Boot and clock

`boot_id` reads the Windows BootId registry value.
`now_unix_seconds` returns the current Unix time in seconds.

## Building and testing

The repository host cannot link Windows programs.
Build and test the Windows side in the CachyOS container:

```sh
podman run --rm --name wfwc-build4-build --cpus=4 --memory=8g --pids-limit=1024 \
  -v "$PWD:/work" -v "$HOME/.rustup:/root/.rustup:ro" \
  -v "$HOME/.cargo/registry:/root/.cargo/registry:ro" \
  -w /work/package/windows-firewall/windows-access-rust \
  docker.io/cachyos/cachyos-v3:latest \
  sh -c 'pacman -Sy --noconfirm --needed mingw-w64-gcc gcc && \
    PATH=/root/.rustup/toolchains/nightly-2026-12-21-x86_64-unknown-linux-gnu/bin:$PATH \
    cargo test --offline --target x86_64-pc-windows-gnu --no-run'
```

Copy the printed executable to a Windows VM and run it there.
The Windows tests need the firewall profiles enabled and are meant for a throwaway machine:
they add and remove firewall rules,
toggle the connection audit,
and create a shortcut,
an App Paths key and scratch files.
Tests that change system state restore or delete only what they made.
