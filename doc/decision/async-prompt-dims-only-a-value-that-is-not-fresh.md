# async-prompt dims only a value that is not fresh

Decided by the owner on 2026-12-31:
"Drop dimming from everything except 'value not fresh' in async-prompt and make this a decision."
and "Can't have collision like that."

## The decision

In [`async-prompt`](../../package/async-prompt/cli/README.md),
dim text (SGR 2) says one thing:
the value is not fresh,
and its fresh one has not arrived.
No segment is dim for its look.

This wins over the choice of Starship's default look.
[Red has a meaning of its own](async-prompt-prints-red-only-when-something-is-wrong.md) in the same way.
The rest of that look stays:
the other colors,
boldness,
symbols and formats.

## What collided

Starship has no late values,
so it is free to dim a segment for its look.
`async-prompt` copied four such styles:

- `host`,
  `green dimmed bold`.
- `container`,
  `red bold dimmed`.
- `netns`,
  `blue bold dimmed`.
- `java`,
  `red dimmed`.

The first three are always fresh and looked old.
`java` arrives late,
and its old and its fresh value looked exactly alike.

The owner found it in a terminal recording,
where the container marker stands in every prompt,
and asked:
"Why is [podman] dimmed?"

## How it is kept

How the rule is kept was **written by Claude**:

- A style has no place for dim.
  Only painting a kept last value adds it,
  so the word `dimmed` in a style copied from Starship does nothing.
- The test `only_a_value_that_is_not_fresh_is_dim` in `package/async-prompt/cli/tests/rendering_the_prompt.rs`
  draws every segment:
  each late one old and fresh,
  and those known at once.
