# cost-dismissal (DeepSeek Harness)

> **Paused** since 2026-12-26.
> It is out of the workspace and gets no work until the owner brings it back.
> [What paused means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#paused).

DeepSeek Harness plugin that shadow-records cost dismissals found in session reasoning and visible text blocks,
at `tools/pre-execute`,
`tools/result`,
and `agent/turn-stopping`.
The Claude Code twin is the `cccd` hook of `package/claude-code-plugin/cost-dismissal`;
both write one shared log.

The plugin is in no DSH profile,
and it stays out until the owner says otherwise,
as do the hook and the Pi extension
([the owner's answers](../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md)).

## Pi dependency trust

PJL:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Why these events

Each event sees a part of the turn the others miss:

- `tools/pre-execute` names the action a dismissal led to before it runs.
- `tools/result` proves the action ran,
  since a denial never produces one.
- `agent/turn-stopping` is the only point that sees turn-ending thinking with no tool call after it.

## How it reads thinking

A `ctx.sessionProjections` unit folds every committed `assistant/message` event,
one pass per event over its `reasoning` and visible `text` blocks.
Detection flags the sentences that carry algorithmic cost and a dismissal together;
the record carries a block hash,
a sentence index,
a pattern id,
and on the tool events the tool name and call id.
Never the block text,
so the log is safe to keep.

The hook only records.
It never denies a tool call,
never holds a turn,
and never contacts a provider.

## Where records land

One JSONL line per event at `~/.local/state/monochromatic/cost-dismissal/shadow.jsonl`,
overridable with `MONOCHROMATIC_COST_DISMISSAL_LOG` for tests.

Each process seeds its seen set once from the log's last 512 KiB (`SEEN_LOG_BYTES` in `index.js`)
and takes `<log>.lock`,
the same cross-process lock the Claude Code handler and Pi extension use,
around every append;
a lock it cannot take inside 10 seconds refuses the append rather than running unlocked,
so an append cannot land between a trim's look at the path and its rename.
The lock directory holds an `owner.json` record naming the process that took it,
and a lock is taken over only when that process is proven gone,
never on age;
a removal compares the entry's inode,
modification time and owner record with the one judged gone before discarding it,
so a live holder's lock is never deleted by a peer.
The lock code lives in `shadow-log-lock.cjs` and `shadow-log-lock-owner.cjs`.

## Pattern

`size-dismissal`,
calibrated against the two known dismissal blocks of session `73f0639e` and an 11-transcript negative sample
(2 of 2 positives caught,
128 of 48,252 negative blocks flagged);
see `doc/handover/superlinear-cost-dismissal-gate.md` under `Local calibration, 2026-10-29`.
