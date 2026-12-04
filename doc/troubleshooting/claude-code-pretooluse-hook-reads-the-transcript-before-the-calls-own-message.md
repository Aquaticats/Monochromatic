# Claude Code 2.1.335 writes a call's own assistant message after that call's `PreToolUse` hook has read the transcript

Unapproved and non-final.
Written 2026-12-03T22:45:00-05:00 by the session that read both write orders into the guardrail's block of polls.
The owner has not declared it complete.

## Symptom

Two rounds built the guardrail's block of polls,
which compares what a transcript gained between two tool calls,
and each round's controls planted the transcript in an order no live session writes:

- the call's own `tool_use` row was the first row of the added bytes,
  although a live session's added bytes begin with the call's own message,
  which holds its thinking block and its sentence before that row;
- or the call's own `tool_use` row was written after the hook read,
  while a harness that flushed the message first would write it before.

A block built on either assumption answers the other order wrongly,
and it does so with no word of its own:
a thinking block counted as an entry lets nearly every poll through,
and a call's own row counted as another call lets all of them through.

## What was measured

In a session of Claude Code 2.1.335 on 2026-12-03,
a probe inside the `PreToolUse` hook's own command recorded the transcript's size at the moment the hook's record held,
then sampled the file every 0.05 s from the command's start for six seconds,
and printed row kinds and byte counts only,
never a row's text.

It read:

- the file was equal to or larger than the hook's recorded position when the command began;
- at the first sample,
  0.05 s after the command began,
  44,671 bytes had been added past that position,
  and they held the message's thinking row,
  its sentence,
  and its own `tool_use` row;
- the `attachment` and `user[tool_result]` rows landed at 2.11 s,
  and the `system` row at 2.66 s.

So the assistant's own message reaches the transcript after the hook that guards the call it holds has read the file,
and the file lags what the session has already done.

## What a hook can and cannot prove

The bytes added between one call's hook and the next call's hook begin with the first call's own message,
so everything standing before that call's own `tool_use` row belongs to it.
A row that is not one of the two calls' own can only be read where it stands after the previous call's own row.

The other order exists as well:
a harness that wrote the message before the hook read leaves that row behind the added bytes,
and then every added row is judged by its kind.
The row of the call being judged tells the two apart,
because it stands in the added bytes exactly when the harness wrote this call's message before this call's hook read.

Where the previous call's own row stands behind the added bytes cannot be proved by reading backwards:
that scan has no bound,
and a transcript of this machine reaches 3.98 GB.
A check that must say which of the two states it is in therefore reads the row of the call being judged,
and says in one line when neither row stands in the added bytes.

## What this repository does with it

The guardrail's block of polls reads both orders.
Its page,
`package/claude-code-plugin/guardrail/README.md`,
says which rows stand before the previous call's own row,
what it does when it cannot place that row,
and which limit the live order leaves.
The owner decided that limit on 2026-12-03 through the question tool,
with the answer the page quotes.

Nothing here changes the harness.
A hook that compares transcript growth reads its anchors from the added bytes,
and it takes a block of the live order as a limit of what the file holds,
never as a reason to wait or to read the file a second time.
