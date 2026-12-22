# Rule identity: why wfwc invents its own

Since 2026-12-21 a person may also change rules wfwc did not create,
by naming them
([what wfwc replaces](../../../../../doc/planning/windows-firewall-wfwc-replaces-the-built-in-tools.md)).
Watches and the service still change only wfwc's own.

## The problem

`INetFwRule` — the COM interface behind `HNetCfg.FwPolicy2`,
and the only programmatic firewall API that does not involve a subprocess — exposes **no unique identifier**.
Its full property set is:

```text
Action, ApplicationName, Description, Direction, EdgeTraversal, Enabled,
Grouping, IcmpTypesAndCodes, Interfaces, InterfaceTypes, LocalAddresses,
LocalPorts, Name, Profiles, Protocol, RemoteAddresses, RemotePorts, ServiceName
```

`Name` is what PowerShell calls **`DisplayName`**,
and Microsoft documents it as locale-dependent and mutable:
*"This parameter value is locale-dependent.
If the object is not modified,
this parameter value may change… When writing scripts in multi-lingual environments,
the **Name** parameter should be used instead."*

Windows permits N rules sharing one DisplayName.
`INetFwRules::Item(name)` and `INetFwRules::Remove(name)` address rules by that non-unique name,
and the docs say nothing at all about what `Remove` does when several match.

A real per-rule key does exist — `MSFT_NetFirewallRule.InstanceID`,
which PowerShell surfaces as `-Name` (alias `ID`),
documented as *"only one rule with a given name may exist in a policy store at a time"*.
It is a GUID.
It is not reachable through COM.

Confirmed on this machine:
a rule wfwc created via COM shows up in PowerShell as

```text
Name        : {D68776CF-0D57-40DD-B907-4D4154A82A76}
DisplayName : wfwc 920d63f5c118 notepad OUT-BLOCK
```

The GUID is the real key.
COM never showed it to us.

## Options considered

**Use the CIM/PowerShell surface instead.**
Gets real IDs,
at the cost of a subprocess per operation,
output parsing,
locale exposure,
and a ~1s spawn — plus one reported case of `Get-NetFirewallRule` taking 64 seconds cold.
Rejected for a service that sweeps every five minutes.

**Match rules structurally** (program + direction + action).
Cannot distinguish wfwc's rule for a program from a hand-made one,
which is exactly the distinction
that decides whether deleting it is correct.

**Synthesise identity,
and restrict scope to compensate.**
Chosen.

## The scheme

Two layers:

* **`Grouping = "wfwc"`** — the cheap filter.
  One string compare rejects every unmanaged rule before anything parses JSON;
  on this machine that is 503 rules rejected in one pass.
  It also gives free grouping in `wf.msc` and makes `Get-NetFirewallRule -Group wfwc` work.

* **A 12-hex-character id in the display name**,
  plus JSON metadata in the description:

  ```text
  Name:        wfwc a3f19c04e7b2 Discord OUT-BLOCK
  Description: {"v":1,"k":"watch","w":"8c88b6972fd7","p":"C:\\...\\Discord.exe","t":1785747892}
  ```

  The tag is first so `wf.msc`,
  which sorts by name,
  groups wfwc's rules together.
  The id is second so it is visible without scrolling and can be pasted straight into `wfwc rule remove`.

48 bits of randomness:
at the 5000-rule cap the birthday-collision probability is about 4e-7,
and the string stays short enough to read aloud.

## What makes this sound

**wfwc only ever modifies rules it created.**
That is not caution for its own sake — it is the precondition that makes a synthesised identity safe.
wfwc reads every rule on the machine (`wfwc rules --all`) and writes only those carrying both its group tag and a parseable id.

`identity::classify` therefore returns three outcomes,
not two:

- `Foreign`:
  - Meaning:
    wrong group
  - Treatment:
    never touched
- `Orphan`:
  - Meaning:
    our group,
    unparseable name or description
  - Treatment:
    reported;
    removed only by explicit `wfwc remove`
- `Managed`:
  - Meaning:
    fully ours
  - Treatment:
    reconciled normally

The middle case is the one that matters.
A rule renamed by hand in `wf.msc` loses its id.
Collapsing that into `Foreign` would leak rules forever;
collapsing it into `Managed` would mean guessing.
Reporting it and requiring an explicit `remove` is the only honest option.

## Consequences

* `wfwc rule update` is implemented as remove-then-add,
  because COM offers no in-place update addressable by a stable key.
  `compose::build_with_id` carries the id across,
  so it remains a modification rather than a delete-and-recreate.
* `FirewallBackend::remove_by_name` is specified as *"make no rule with this name exist"* and loops until lookup fails,
  because `Remove`'s duplicate behaviour is undocumented.
  `backend_fake` reproduces this rather than being tidier than reality.
* `Plan::remove` deduplicates by name:
  two reconcile passes can legitimately reach the same rule,
  and since `remove_by_name` removes all matches,
  the second step would be a guaranteed no-op that inflated the reported count.
