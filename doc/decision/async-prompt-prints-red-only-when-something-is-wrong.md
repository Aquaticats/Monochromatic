# async-prompt prints red only when something is wrong

Decided by the owner on 2026-12-31:
"drop plain red from everything except where indicating something is wrong in async-prompt and make this a decision too.
Anything that's plain red now should be in a different color."

It follows [the decision on dim text](async-prompt-dims-only-a-value-that-is-not-fresh.md) of the same day.

## The decision

In [`async-prompt`](../../package/async-prompt/cli/README.md),
red says that something is wrong.
Nothing is red for its look,
whatever Starship's default for it is.

## What is red

**Written by Claude**,
who read "something is wrong" as these two:

- `character`,
  the `❯` after a command that failed.
- `git-status` with `=`,
  the mark for files in conflict,
  which Git cannot settle by itself.

## What was red and is not any more

The owner asked for a different color and left which one open.
**Written by Claude**:

- `git-status` without a conflict is bold yellow.
  Changed,
  staged and untracked files are ordinary work.
- `container` is bold blue,
  like `netns`,
  which stands in its place when there is no container.
- `bun` is bold purple.
- `rust` is bold yellow.
- `java` is yellow.
- `user` is bold purple for root,
  so that root still stands out from other users,
  who are bold yellow.
- The `🔒` of a folder that cannot be written is yellow.
  Most terminals draw that sign in colors of its own.

Each new color is one of the terminal's named ones,
so a light and a dark theme both keep it readable.

## How it is kept

How the rule is kept was **written by Claude**:

- A style copied from Starship cannot name red:
  the word sets no color.
  Only `style_of_something_wrong` gives it.
- The test `only_something_wrong_is_red` in `package/async-prompt/cli/tests/rendering_the_prompt.rs`
  draws every segment with nothing wrong,
  then a failed command and a conflict.

Colors that programs print themselves,
such as the removed lines of `git diff`,
are not the prompt's and stay as they are.
