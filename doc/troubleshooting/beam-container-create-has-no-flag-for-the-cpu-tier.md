# `beam container create` has no flag for the CPU tier

## Symptom

A container made with `beam container create` runs on the `performance` tier,
at 0.05 USD per vCPU-hour and 0.01 USD per GiB-hour,
where the `spot` tier costs 0.0063 and 0.00135
([Beam's prices](https://www.beam.cloud/pricing.md),
read on 2026-12-25).
`beam container create --help` of `beam-client` 0.2.245 lists `--image-id`,
`--name`,
`--cpu`,
`--memory`,
`--ttl`,
`--pool` and `--format`,
and nothing for the tier.

## Root cause

The command makes a `Sandbox` without a tier (`create_container` in `beta9/cli/container.py`),
and Beam then takes the account's default.
The account's tier policy,
read through the client's `GetCpuTierCatalog` on 2026-12-25,
named `"default_cpu_tier": "performance"`.
`Sandbox` itself takes `cpu_tier`
([Beam's documentation](https://docs.beam.cloud/v2/sandbox/configuration)),
as `beam vm new --cpu-tier` does for a machine.
0.2.245 was the newest `beam-client` on PyPI that day.

## Verification

Real sandboxes on 2026-12-25,
each stopped afterwards:

- `cpu_tier="shared"`,
  4 vCPUs and 8 GiB:
  its first command had ended 1.2 seconds after the ask.
- `cpu_tier="spot"`,
  1 vCPU and 1 GiB:
  2.5 seconds.
- `cpu_tier="spot"` through the workaround:
  3.4 seconds for the whole `beam` command.

The tier on an invoice was not read.

## Workarounds

- `mvm` hands `beam image build` a Python handler that makes the `Sandbox` with its tier when it is imported,
  and writes the container's ID to a file
  (`package/mvm/cli/src/backend/beam-container/sandbox-on-a-tier.ts`).
  Beam's key stays with the `beam` command.
  Tradeoff:
  it uses an image build for something it is not for,
  and depends on the handler being imported.
  Remove it when `beam container create` takes a tier.
- Make `spot` or `shared` the account's default at Beam.
  Tradeoff:
  everything else that names no tier moves too.
  Not tried.

A sandbox that waits for spare capacity is reported as made and says nothing.
So the handler runs one command in it,
and ends a sandbox that has not run it in time.

## What does not work

`--pool` with the name of a pool of another tier was not tried:
the names are Beam's own and change.

## Upstream filing decision

Not filed.
A flag beside the one of `beam vm new` would be a small request to Beam;
filing it is the owner's decision.
