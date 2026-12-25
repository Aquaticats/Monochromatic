# windows-firewall windows access

Everything of [`wfwc`](../command-app/README.md) that talks to Windows:
its firewall rules,
its log of refused connections,
signatures and running programs.

Every function returns plain values or an [`AccessError`](src/error.rs) that keeps Windows' own message,
and none of them print.
The pure parts are tested on Linux;
the functions that call Windows are tested on a throwaway Windows virtual machine.

## Firewall rules

`firewall_rules` reads every local firewall rule with all properties.
`firewall_rules_with_policy` also reads policy rules from the registry and flags them.
`add_firewall_rule` adds one rule.
`delete_firewall_rule` removes exactly one rule whose properties match,
even when another rule has the same display name,
by renaming it to a unique temporary name before removal.
`apply_firewall_changes` adds before it removes,
so an old block still exists while a replacement allow is added.
`apply_firewall_changes_with_progress` does the same work and calls the given function
with `"adding"` and `"added"` around each added rule,
then `"removing"` and `"removed"` around each removed rule,
with the finished and total counts.
Removal groups existing rules by display name compared without letter case:
when every rule of a name is wfwc's own and all of them go,
one netsh call removes them all;
when only some go,
the cheaper of exact netsh lines and exact COM deletion is used;
when a rule of someone else has the name,
that name is never used and the selected rules are deleted exactly.
Old rules that each have a name of their own form a name group of one and are removed exactly the same way.
netsh starts from its full path in the system folder with the system folder as working directory,
an empty environment and no window;
one command goes as direct arguments and several commands go through its standard input,
with no temporary file.
Its exit code is checked and the rules are read again afterwards:
only the rules this call added,
removed or had to keep are checked,
so rules of other programs changed meanwhile are left alone and are no error.
Any failure takes back only what this call added and puts back only what this call removed,
including any known rule a netsh name line took along under that very name;
if taking back also fails,
the error names the rules left added or removed.
`firewall_rule_from_windows_rule`,
`windows_rule_from_firewall_rule` and `firewall_rule_matches_windows_rule`
translate between the exact `WindowsRule` value and the plain `FirewallRule`.
A property `WindowsRule` cannot express is refused with its field name.
Addresses are canonicalized on both sides,
so IPv4 hosts,
IPv6 hosts,
CIDR forms and `LocalSubnet` read back as the `WindowsRule` that was written.

## Program files, names and signatures

`program_files_in_folder` lists program files under a folder as [`FoundFile`](src/folder_walk.rs) entries,
each carrying the path as found and the real path links resolve to,
skipping unreadable children and not following link loops.
Folder rules are judged by the found path and Windows rules use the real path.
The search asks Windows for the real path only of the root folder and of links.
It goes through links,
because `mise` and `scoop` put every program behind one,
but not through one that leads out of the folder into the folder of Windows or to a whole drive
([`links_a_folder_search_follows.rs`](src/links_a_folder_search_follows.rs)).
Such a link would put the decision about one folder on Windows' own programs.
`product_name` reads the product name from a file's version resource.
`signature_company` reads the company of a valid embedded or catalog signature without network access,
using the certificate's common name when it has no organization.
It opens files with read,
write and delete sharing so a running program or updater is not in the way.

## Refused connections

`recent_refused_connections` reads Security log event 5157 entries newer than a time span.
`RefusedConnectionWatch` subscribes to future entries and returns new refusals without rereading the log.
`refused_connections_recorded` and `set_refused_connections_recorded` read and
switch the Filtering Platform Connection failure audit.
`RefusedConnection` keeps `FilterOrigin` and the local address when the event writes them.
`stops_traffic` compares one rule's program,
protocol,
ports,
addresses,
networks and unchecked limits with a refusal,
and `block_cause_for_refusal_with_names` names the rule from the event origin or a cached-rule search,
marking policy rules.
The local COM collection on the probed Windows did not list policy rules;
`read_firewall_registry` reads local rule names and policy rule values from the registry,
and only policy rules COM did not list are added to the match cache.
`firewall_rules_with_policy` lists every local rule from COM with a policy flag
and appends each policy rule COM did not list,
so commands can name policy rules and refuse to change them.
`same_policy_rule` matches a local rule with its policy copy on the shared fields.

## Folder rights

`inspect_dacl` reads one path's owner and access entries through Windows and returns `FolderRights`.
`inspect_folder_state` also tells a missing path,
a file and a link or junction apart before reading its rights.
`classify_folder_rights` makes the same decision on Linux from the same raw entries.
`TRUSTED_ACCOUNT_SIDS` names the system account,
administrators and TrustedInstaller;
`PROGRAM_READER_SIDS` names the read-only accounts a program folder may show to.
`WRITE_RIGHTS_MASK`,
`REPLACE_RIGHTS_MASK` and `ANCESTOR_REPLACE_RIGHTS_MASK` are the one list of rights that count as writing,
replacing or re-permissioning.
`folder_is_admin_only_writable` decides whether a protected folder admits only the trusted accounts,
`path_is_admin_only_folder` asks that of one path,
`access_is_trusted_only` asks it without the protected bit for the state file,
`program_folder_is_safe` and `ancestor_folder_is_safe` judge the service's program folder and its parents,
and `top_folder_foreign_writer` reports a writer or unknown entry on the program folder.
The service and the commands both call this shared decision and carry no list of accounts or rights of their own.

## Programs, ports and folders

`running_programs` lists running program image paths.
`listening_ports` lists listening TCP ports and bound UDP ports.
Each listener keeps its row when Windows refuses to name its process,
carrying `ListeningProgram::Named` with the full path,
`ListeningProgram::Unnamed` for a process Windows will not name,
or `ListeningProgram::System` for the kernel process.
It also lists the Windows services running in that process when Windows reports them,
sorted and distinct,
so a listening `svchost.exe` can name its Windows service.
`listening_ports_from_rows` does that mapping without Windows calls and is tested on Linux.
`app_path_programs` lists App Paths registry entries.
`start_menu_programs` resolves Start menu shortcuts to their targets.

## Path letter case

`disk_case_path` returns a drive-letter path with the letter case Windows stores on disk,
correcting one component at a time without following links,
keeping the known path unchanged when a component is gone,
and caching the answer for each path so one program is read from disk only once.
It is plain on Linux so the resolver and cache are tested there.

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
    cargo test --locked --offline --target x86_64-pc-windows-gnu --no-run'
```

Copy the printed executable to a Windows VM and run it there.
The Windows tests need the firewall profiles enabled and are meant for a throwaway machine:
they add and remove firewall rules,
toggle the connection audit,
create a shortcut,
an App Paths key,
test certificates and scratch files,
and start a copied test executable through a junction.
Tests that change system state restore or delete only what they made.
They take turns:
`SYSTEM_TEST_LOCK` sees to that when one process runs them all,
and `.config/nextest.toml` when cargo-nextest starts a process for each.
Run at the same time,
they undo each other's rules and fail.
Ignored tests measure the folder search and the rule operations.
