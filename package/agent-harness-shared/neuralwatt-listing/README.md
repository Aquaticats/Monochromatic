# @monochromatic-dev/agent-harness-shared-neuralwatt-listing

Harness-neutral NeuralWatt listing core shared by the DSH and pi NeuralWatt plugins:
listing-to-facts mapping,
thinking-level expansion,
the recording a build writes from the live listing,
and the bounded listing fetch.
It lives under `package/agent-harness-shared/` because two agent harnesses consume it (the DSH plugin `package/dsh-plugin/neuralwatt` and the pi plugin `package/pi-plugin/neuralwatt`),
and it carries no Pi types and no DSH types:
each harness projects the same facts onto its own model profile shape.
The mapping moved here from `package/dsh-plugin/neuralwatt` on 2026-11-07,
keeping its behavior and its test cases.

## Pi dependency trust

PJM:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

This package takes the rule at its strongest reading:
it has zero runtime dependencies,
zero Pi peers,
and zero DSH peers.

## Exports

The package root exports the built core;
workspace consumers use `/ts` for their source (`doc/decision/workspace-ts-source-imports.md`).

- `mapNeuralWattListing`:
 listing entries to `NeuralWattModelFacts`,
 keeping every mapping rule the DSH plugin served (skip rules,
 display-name fallback,
 context and max-output fallback chains,
 input modalities,
 the offered efforts dict and its `off` rule).
- `expandThinkingLevelMap`:
 one offered efforts dict to the fully decided `NeuralWattThinkingLevelMap`,
 declared levels carrying their wire spelling,
 declared `null` staying absent ("send nothing"),
 undeclared levels pinning `null`.
- `fetchNeuralWattListing`:
 the bounded `GET` of the public listing endpoint,
 with `NeuralWattListingError` as its one failure shape.
- `neuralWattListingRecording`:
 the recorded listing the last build read,
 the fallback a start serves when its live read does not answer.
- Constants:
 `NEURALWATT_ROUTE`,
 `NEURALWATT_API`,
 `NEURALWATT_BASE_URL`,
 `NEURALWATT_LISTING_URL`,
 `NEURALWATT_API_KEY_ENV`,
 `NEURALWATT_LISTING_TIMEOUT_MS`,
 `NEURALWATT_THINKING_LEVELS`,
 and `NEURALWATT_EFFORT_LEVEL_BY_SPELLING`.

## The recording is generated at build

No copy of the provider's catalog is checked in:
the provider owns its model ids,
windows and output caps,
and this repository reads them rather than typing them (`AGENTS.md` rule `OLR`).
The owner's answer of 2026-11-30 ("Both,
build and read",
[`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`](../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md)) replaced the answer of 2026-11-07 that a checked-in snapshot serves first.

What that means in practice:

- `generate:listing-recording` reads `https://api.neuralwatt.com/v1/models` through the shared bounded fetch and writes `src/generated/neuralwatt-listing-recording.ts` and its chunk modules.
  Git ignores `src/generated/`,
  so a checkout never holds a catalog of the provider's numbers,
  and a build's recording is as old as that build.
- The task needs the network and nothing else:
  the endpoint serves the catalog publicly,
  measured 2026-11-30T13:44:07Z at HTTP 200 with no credential.
  It sends `NEURALWATT_API_KEY` as a bearer token when the plugin's credential chain's environment home carries one,
  and never prints or logs the value.
- A read that fails,
  times out,
  or maps to no serviceable model ends the build with one line naming the task to run,
  and writes nothing,
  so the previous recording stands rather than a half-written one.
- `build:js:node`,
  `watch:build:js:node`,
  `lint:oxlint`,
  `format:oxlint` and the bundling and lint tasks of both plugins name the generating task in their `depends`;
  `lint:types` builds nothing,
  so a caller that needs the recording before a type check runs `buildAndLint:types`,
  whose `build` reaches `build:js:node` and the generator;
  `check:listing-recording` fails with the same one line when a checkout has no recording,
  never with a resolved-import trace.

A start of the pi plugin reads the live listing first and serves this recording only after that read fails,
times out or maps to no serviceable model;
[`package/pi-plugin/neuralwatt`](../../pi-plugin/neuralwatt/README.md) says which line a start prints then.

## Tasks

[`mise.toml`](mise.toml) defines this package's tasks,
and [`task.ts`](task.ts) mirrors them for the mise-free CI:
`build`,
`build:js:node`,
`watch:build`,
`lint`,
`lint:types`,
`test:unit`,
`buildAndTest`,
`generate:listing-recording`,
and `check:listing-recording`.
Run one from this directory with `mise run <task>`.

Unit tests import package behavior from the built `dist` entry,
so run `build` before `test:unit` after source changes;
`test:unit` names `build` in its `depends`,
and `buildAndTest` runs both.
