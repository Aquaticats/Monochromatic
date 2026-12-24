# Linux 6.18 and 7.3 name one wait `do_select` or `poll_schedule_timeout.constprop.0` in `/proc/<pid>/wchan`, depending on the build

Written 2026-12-23.

## Symptom

A program that reads `/proc/<pid>/wchan` and compares it with `do_select` works on one machine and not on another.
There is no message:
the file holds another name,
or `0`.

async-prompt `0.1.0-alpha.9` to `0.1.0-alpha.11` read it to learn that bash waits for a key.
Under any other name each late part of the prompt showed half a second later than it could.

## Root cause

`/proc/<pid>/wchan` gives the name of the kernel function a process sleeps in
([`fs/proc/base.c`, lines 421 to 439](https://github.com/torvalds/linux/blob/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/fs/proc/base.c#L421-L439)),
and `0` for a process that runs or that the reader may not look at:

```c
// Linux 6.18, fs/proc/base.c
	wchan = get_wchan(task);
	if (wchan && !lookup_symbol_name(wchan, symname)) {
		seq_puts(m, symname);
		return 0;
	}

print0:
	seq_putc(m, '0');
```

`select` sleeps two functions deep:
`do_select` calls `poll_schedule_timeout`
([`fs/select.c`, line 601](https://github.com/torvalds/linux/blob/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/fs/select.c#L601)),
which calls the scheduler
([line 232](https://github.com/torvalds/linux/blob/7d0a66e4bb9081d75c82ec4957c50034cb0ea449/fs/select.c#L232)).
Both are `static`,
so the compiler may fold the second into the first.
Then only `do_select` is left to name.
When it keeps the second as a function of its own,
that one is named,
and a copy the compiler made for one constant argument carries an ending such as `.constprop.0`.

## Verification

- Linux 7.3.9 (`7.3.9-2-cachyos`),
  bash 5.3.20,
  read on the owner's machine on 2026-12-23:
  `do_select`.
- Linux 6.18 in the outside reviewer's cloud sandbox,
  as their review of 2026-12-23 reports it:
  `poll_schedule_timeout.constprop.0`.

Paste this at a bash prompt and wait two seconds:

```sh
# at an interactive bash prompt
(sleep 1; cat /proc/$$/wchan) &
```

`a_key_wait_is_known_by_every_name_a_kernel_gives_it` in
[`painting_the_reserved_rows.rs`](../../package/async-prompt/cli/tests/painting_the_reserved_rows.rs) holds the names that must be accepted
(both functions,
with and without an ending)
and those that must not
(`0`,
`do_wait`,
`wait_woken` and others).

## Verified workarounds

- **Cut the name at its first dot and accept both functions.**
  async-prompt does this in `is_a_wait_for_a_key`
  ([source](../../package/async-prompt/cli/src/running_a_prompt_worker/telling_the_shell_process_from_its_ancestors.rs)).
  Tradeoff:
  `poll` also sleeps in `poll_schedule_timeout`,
  so the name alone no longer tells the two calls apart;
  async-prompt also asks whether the terminal is in the mode readline sets.
- **Have a fallback for every other answer.**
  async-prompt then waits half a second once for each prompt.
  Tradeoff:
  the first late part is that much later on such a system.

## What does not work

- Comparing the whole text with one name.
- Taking a name seen on one machine for the kernel's name:
  this one worked on the machine it was written on,
  and its test passed there.

## Upstream filing decision

Nothing to file or add.
The names of `static` functions are no interface the kernel promises,
so the first constraint (is it really upstream's fault?)
fails and decides,
and the others were not walked further.
No filing was drafted.
