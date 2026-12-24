# fish 4.9.3 drops `commandline --function repaint` while it repaints, so a prompt can stay one result behind

Written 2026-12-23.

## Symptom

A program that fills in parts of a fish prompt sends fish a signal for each part,
and the signal's handler runs `commandline --function repaint`.
Now and then the last part never shows.
There is no message.
The prompt keeps the old text of that part until the next prompt.

It happened to async-prompt `0.1.0-alpha.11` in [its speed test](../../package/async-prompt/cli/tests/how_fast_a_prompt_is.rs):
at the fifteenth prompt,
with four parts arriving within a few milliseconds,
three showed the new value and one still showed the previous prompt's after thirty seconds.

## Root cause

fish sets a flag while it handles a repaint
([`src/reader/reader.rs`, lines 3150 to 3182](https://github.com/fish-shell/fish-shell/blob/6cf31373e9468f1a261319aceb8730e5d1c47e58/src/reader/reader.rs#L3150-L3182)):

```rust
// fish-shell 4.9.3, src/reader/reader.rs
rl::RepaintMode | rl::ForceRepaint | rl::Repaint => {
    self.queued_repaint = false;
    self.parser.libdata_mut().is_repaint = true;
```

It runs `fish_prompt` with the flag set and clears it afterwards.
A signal's handler also runs in that time,
and the `commandline` builtin then skips the request without an error
([`src/builtins/commandline.rs`, lines 475 to 481](https://github.com/fish-shell/fish-shell/blob/6cf31373e9468f1a261319aceb8730e5d1c47e58/src/builtins/commandline.rs#L475-L481)):

```rust
// fish-shell 4.9.3, src/builtins/commandline.rs
// Don't enqueue a repaint if we're currently in the middle of one,
// because that's an infinite loop.
if matches!(cmd, RL::RepaintMode | RL::ForceRepaint | RL::Repaint)
    && parser.is_repainting()
{
    continue;
}
```

So a part that arrives after the prompt command has read its input,
and before fish has finished drawing,
is left out,
and nothing asks again.

An earlier reading was wrong:
the outside review of `0.1.0-alpha.11` took dimmed values in fish for the only trace of two results arriving together,
which removing the results too early explained.
Keeping the results did not bring back a repaint that fish had dropped.

## Verification

fish 4.9.3,
commit `6cf31373e9468f1a261319aceb8730e5d1c47e58`,
on Linux 7.3.9.
The harness is the test `a_result_that_arrives_during_a_repaint_still_shows` in
[`screen_tests_in_fish.rs`](../../package/async-prompt/cli/tests/screen_tests_in_fish.rs):
it holds `fish_prompt` open,
lets a second result arrive,
and lets `fish_prompt` go on.

```sh
# from package/async-prompt/cli
cargo nextest run --release --test screen_tests_in_fish a_result_that_arrives_during_a_repaint_still_shows
```

Works:

- one result,
  after fish has drawn the prompt;
- two results,
  the second after the repaint for the first is over.

Fails without the workaround:

- a second result while `fish_prompt` still runs for the first;
- four results within a few milliseconds,
  now and then.

## Verified workarounds

- **Report what was drawn,
  and ask again until all of it was.**
  async-prompt's hook counts the result files before it renders and writes one byte for each new one after it has drawn.
  The worker sends its signal again until the bytes cover every result,
  after 60 ms and then after pauses that double.
  Tradeoff:
  a result that was dropped shows about 60 ms late,
  and the prompt needs a way to talk back to the sender.

## What does not work

- Asking for the repaint inside `fish_prompt`:
  that is the request fish skips.
- Looking for new results at the end of `fish_prompt` and rendering again:
  a result can still arrive between that look and the end of the repaint.
- Keeping the results available for longer:
  fish does not look again by itself.

## Upstream filing decision

Nothing to file or add.

1. **Is it really upstream's fault?**
   No.
   The source says why the request is skipped:
   a prompt that asks for a repaint would repaint forever
   ([issue 7324](https://github.com/fish-shell/fish-shell/issues/7324),
   named in `reader.rs`).
2. **Can upstream fix it?**
   It could remember one request and run it afterwards,
   which brings back the loop the check prevents.
3. **Are they supporting this use case?**
   The behavior is deliberate and written in the source.
4. **Would the repo welcome our contribution?**
   Not checked,
   because the first point already decides.
5. **Will they likely fix it?**
   Not checked,
   for the same reason.
6. **Have we prototyped a minimal fix?**
   No.
   The fix belongs in our hook,
   which has it.

No filing was drafted,
so no one's account is put at risk by one.
