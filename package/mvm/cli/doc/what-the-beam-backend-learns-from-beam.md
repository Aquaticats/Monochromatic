# What the Beam backend learns from Beam

Status:
unapproved and non-final.
A Pi run wrote this on 2026-12-16,
and its report cites no owner acceptance.
What is done:
mvm writes no ceiling for Beam's shared tier,
learns that refusal from Beam's own answer,
and prints the day the published rates were read.
What is checked:
`rg` over the installed `beam-client`,
real `beam` invocations recorded here,
and the package's built tests and lints named in the run's report.
What is open:
whether Beam adds a command that prints tier ceilings or VM tier prices.

## What Beam's command prints about a tier's size

Checked on 2026-12-16 against `beam-client` 0.2.245
(`beam, version 0.2.245`):

- `beam vm new --help` lists `--cpu-tier [spot|shared|performance]` and states no ceiling for any tier;
- `beam machine --help`,
  `beam machine list --help` and `beam machine create --help`
  cover GPU inventory,
  reserved hardware and cluster-managed pool machines,
  and state no ceiling for a VM tier;
- `beam --json vm --help`,
  `beam --json machine --help` and `beam --json vm new --help`
  print the same help text,
  not JSON;
- `beam machine list --format json` printed an `inventory` of GPU offers
  (`gpu`,
  `serverless`,
  `on_demand`,
  `spot`) and a `machines` list,
  with no VM tier ceiling and no VM tier price.

So Beam's command states no ceiling for a tier.
Asking the shared tier for a machine larger than it can hold makes no machine and costs nothing,
and Beam's own refusal is the answer:

```text
# package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md -- stderr of the real command, exit status 1
Error: the shared tier supports at most 8 vCPU and 16 GiB RAM
```

The command run was:

```sh
# package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md
beam --no-input --json vm new --cpu 16 --memory 32768 --cpu-tier shared --no-desktop --no-ssh --ttl 600 <a throwaway name under the round's bl- prefix>
```

A follow-up `beam vm list --json` held no machine with that name and none with the round's prefix.
The installed `beam-client` 0.2.245 holds no copy of that string
(`rg` over its `beta9` and `beam` packages),
so the gateway answers it.

## What Beam's command prints about hourly prices

Checked the same day:

- no `beam vm` command and no `beam machine` command prints an hourly price for a VM tier;
- `beam machine list --format json` prices only GPU offers
  (`hourly_cost_micros` under `on_demand` and `spot`);
- `beam-client` 0.2.245 computes a VM hourly price only inside `beam setup`,
  at `beta9/cli/setup.py:285`,
  from `GET <api_url>/payment/get-resource-rates/`;
  it sums one per-vCPU rate and one per-GiB rate with no tier word,
  and prints the figure only as a confirmation line during onboarding.

So the published per-tier rates stay in `package/mvm/cli/src/backend/beam/config.ts`
with the day they were read (`BEAM_RATES_READ_ON`,
2026-12-15),
and every line mvm prints gives that day.

## What mvm does with them

`package/mvm/cli/src/backend/beam/config.ts` holds no ceiling for shared.
A create asks for spot,
then shared,
then performance.
A capacity refusal on spot or shared moves to the next tier;
Beam's shared-size refusal moves from shared to performance;
any other refusal,
such as a missing credential,
a network failure or a wrong image,
names Beam's masked words to the person and asks for no dearer tier.
The recogniser in `package/mvm/cli/src/backend/beam/failure.ts` tests the non-numeric words
`shared tier` and `supports at most`,
so a changed ceiling needs no code change.
