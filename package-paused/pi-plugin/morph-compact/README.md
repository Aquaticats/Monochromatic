# pi-morph-compact

## Status: development paused

Development is paused,
and has been since `64046360d2` moved the package into the paused tree on 2026-10-29
(`refactor(*): pause pi-plugin/morph-compact by moving it to package-paused (Refs #1810)`),
because nothing in the active workspace depended on it.
The move takes it out of the workspace,
the mise config roots and every gate;
`package-paused/README.md` says what that changes
and how a change here is verified without un-pausing the package.
Paused is not abandoned,
and this package resumes by the procedure recorded there.

Work lands here while the package is paused,
and none of it un-pauses the package.
The five fixes of 2026-11-09 answer the socket tiers and the manifest
(issues 1482 to 1484 and 1663).
Issue 816's change of 2026-11-30 spans four commits:

- `e018b6e801` adds the table of port texts the assertion judges.
- `def7b52b94` walks the port digits instead of matching a pattern.
- `21efc13c09` records what the replaced pattern read.
- `b0b44cd26b` brings the assertion to the shape Oxlint asks for.

That change is the one the no-regex audit asks this block to record,
rather than un-pausing the package as a side effect
(`doc/audit/regex-necessity/generate.mjs`).
The site is the address assertion in `src/ipc-socket-tcp.unit.test.ts`,
which matched `/^127\.0\.0\.1:\d+$/u` under a scoped `no-restricted-syntax/no-regex` disable,
and now compares the host half with the literal the server binds
and walks the port half's digits.
No pattern is matched at the site and no disable stands there,
and the pattern's text survives only in the note that says what it read.

Morph Compact integration for pi:
replaces default LLM summarization with line-deletion compression at 33K tok/s.

## Setup

Set the `MORPH_API_KEY` environment variable:

```sh
export MORPH_API_KEY="sk-your-key-here"
```

Get a key from [morphllm.com](https://morphllm.com).

If the env var is not set,
 the extension reads the key from `~/.pi/agent/mcp.json`:
any MCP server entry with `env.MORPH_API_KEY` is used.
 This is convenient when
the Morph MCP server is already configured.

## Installation

### Global (recommended)

```sh
pi install ./packages/pi-plugin/morph-compact
```

Or add to `~/.pi/agent/settings.json`:

```json
{
  "packages": ["./packages/pi-plugin/morph-compact"]
}
```

### Quick test

```sh
pi -e ./packages/pi-plugin/morph-compact/src/index.ts
```

## How it works

When pi's context window fills up and compaction triggers,
 this extension intercepts the `session_before_compact` event
 and calls the Morph Compact API
 instead of pi's default LLM summarization.

**Key differences from default compaction:
**

- Morph uses line deletion,
   not summarization:
   it removes irrelevant lines from the serialized conversation while keeping exact excerpts
- Output is wrapped in `<morph-compacted-history>` tags with an explanatory header so the LLM understands the format
- Previous compaction context is preserved via `<keepContext>` tags
- File tracking (`<read-files>`,
   `<modified-files>`) is appended to the Morph output

**Fallback behavior:
**

- Missing `MORPH_API_KEY`:
   warns once per session,
   falls through to pi default
- Split-turn compactions:
   always uses pi default (Morph can't produce coherent turn prefix summaries)
- API errors:
   notifies and falls through to pi default

## Adaptive compression

Compression ratio adjusts based on context pressure.
 Ratios are deliberately
higher than traditional summarization would use for two reasons:

1. **Speed**:
    Morph Compact runs at 33K tok/s,
    so re-triggering compaction is
   nearly instant.
    There is no penalty for keeping more context and compacting
   again sooner.
2. **Drift reduction**:
    every compaction cycle loses some information.
    Preserving
   more context per cycle keeps the model's working memory closer to the full
   conversation,
    reducing accumulated drift across repeated compactions.

<table>
<thead>
<tr>
<th>Context usage</th>
<th>Ratio</th>
<th>Lines kept</th>
</tr>
</thead>
<tbody>
<tr>
<td>>80%</td>
<td>0.3</td>
<td>30%</td>
</tr>
<tr>
<td>>60%</td>
<td>0.4</td>
<td>40%</td>
</tr>
<tr>
<td>else</td>
<td>0.5</td>
<td>50%</td>
</tr>
</tbody>
</table>

## Commands

- `/morph-compact`:
   trigger compaction manually (optionally with custom instructions)

## Source structure

```text
src/
  index.ts         # Extension entry point, event handlers
  compaction.ts    # Morph API client, compression ratio logic
  api-key.ts       # API key resolution (env var + mcp.json fallback)
  formatting.ts    # Query extraction, input/output wrapping
  file-tracking.ts # Reimplemented file tracking (not in pi public API)
  types.ts         # Shared type definitions
```
