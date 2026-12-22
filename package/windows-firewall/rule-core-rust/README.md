# windows-firewall rule core

The rule decisions of `wfwc`,
with no Windows dependency,
so they are tested on Linux before the Windows piece uses them.

This crate holds piece one of the design G build:
[the build plan](../../../doc/planning/windows-firewall-wfwc-build-of-design-g.md).

## One kind of rule

A [`Rule`](src/rule.rs) has one action,
`allow` or `block`,
one target,
and one expiry.

A target is one program file,
a folder with everything under it,
or visitors on a port.
A program target keeps the valid signing company it was seen with,
and a folder target keeps the program paths it excludes,
so a later check respects a stored exception.

A rule lasts until a Unix time in seconds,
until the PC restarts,
or forever.
The time is passed in to every check,
and this crate never reads a clock.
A rule may also carry a port or address limit.

## Which rule wins

[`winning_rule`](src/precedence.rs) picks the active rule for one present file.
A program's own rule beats every folder rule,
and an inner folder's rule beats an outer folder's rule.
A folder exception removes that file from the folder's coverage.
A program rule whose stored path differs only in version folders follows the file
when both sides have a valid signer naming the same company.
Version folders are names of digits and dots with at least one dot,
the same with `app-` before them,
and the version field of a WindowsApps package folder.
Without a valid signature on both sides there is no following.

Windows paths are text in [`WindowsPath`](src/windows_path.rs),
compared part by part without regard to letter case,
so `C:\Games` does not cover `C:\Games2\a.exe`,
and non-ASCII letters compare too.

## Exact Windows rules

[`compute_windows_rules`](src/windows_rules.rs) expands active stored rules and the
files present with their signers into the exact Windows Firewall rules that must exist:
one rule per present file for the winning rule,
and one rule for each active port target.
[`plan_changes`](src/windows_rules.rs) then gives the smallest list of additions and removals
against the rules that exist.
Because Windows lets a block beat an allow,
an allow inside a blocked folder appears as an addition with the folder's block for that file among the removals.
[`reconcile`](src/windows_rules.rs) does both steps in one call.

## Stored file

[`read_rules_file`](src/store.rs) and [`write_rules_file`](src/store.rs) use one versioned JSON file.
A newer format version is refused with a plain message,
and writing never overwrites that file.
[`StoredRules`](src/store.rs) and [`StoreError`](src/store.rs) carry the value and the refusal.

## Public functions

- `follows_update(old_path, old_signer, new_path, new_signer)`:
  whether a signed update keeps a program rule.
- `winning_rule(rules, path, signer, now, pc_restarted)`:
  the active stored rule that answers for one file.
- `remove_ended(rules, now, pc_restarted)`:
  removes rules whose time passed or whose restart ended them.
- `compute_windows_rules(rules, present, now, pc_restarted)`:
  the exact Windows rules that must exist.
- `plan_changes(desired, existing)`:
  the smallest list of additions and removals.
- `reconcile(rules, present, existing, now, pc_restarted)`:
  both of the previous two in one call.
- `read_rules_file(path)`:
  reads the versioned JSON rules file.
- `write_rules_file(path, stored)`:
  writes it and refuses to overwrite a newer version.

## Checks

```sh
# package/windows-firewall/rule-core-rust/
cargo nextest run
```
