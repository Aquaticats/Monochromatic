# pi-plugin-cost-dismissal

Shadow-records cost dismissals found in pi sessions.

## Pi dependency trust

PJV:
 Minimize Pi dependencies,
 including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## What it does

Folds every finished assistant message
(thinking and visible text alike,
since the detector measures overall dismissals)
for sentences that carry algorithmic cost together with a dismissal,
and records them at `tool_call`,
`tool_result`,
and `turn_end`:
the intended action,
the completed action,
and the turn that ends with no action.

Everything runs on this machine.
The record carries a block hash,
a sentence index,
a pattern id,
and on the tool events the tool name and call id;
never reasoning text.

## Where records land

The shared log of the whole detector family:
`~/.local/state/monochromatic/cost-dismissal/shadow.jsonl`,
overridable with `MONOCHROMATIC_COST_DISMISSAL_LOG`
and written beside the Claude Code `cccd` hook
and the DeepSeek Harness `cost-dismissal` plugin.

## What the writer reads back

Each process keeps one seen set,
and seeds it once from the shared log's tail:
the last 512 KiB.
That window holds the 512 records the Claude Code `cccd` handler of the same log reads back,
`package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-record.ts` holds that handler,
and `src/shadow-log-tail.ts` holds the bound and the measurement that set it.

The window costs one thing:
a hit recorded before it is forgotten,
so an event that carries it again records it a second time.
Nothing rotates or prunes the log,
so the oldest records are the ones a run forgets first.

## Installation

Add this package to global pi settings at `~/.pi/agent/settings.json`:

```json
{
  "packages": [
    "/var/home/user/Monochromatic/package/pi-plugin/cost-dismissal"
  ]
}
```

## Validation

Run package validation from the repository root:

```sh
mise run //package/pi-plugin/cost-dismissal:build
mise run //package/pi-plugin/cost-dismissal:lint
mise run //package/pi-plugin/cost-dismissal:test:unit
mise run //package/pi-plugin/cost-dismissal:verify:extension
```

`verify:extension` loads the built file through `@monochromatic-dev/pi-shared-extension-verification`,
which states the registrations the built factory makes:
none while the extension is off,
and the four events its `recordCostDismissals` export registers when the extension is on
(`src/mise.verify-extension.ts`).
