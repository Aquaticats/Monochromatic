# A refusal's own line breaks reach the terminal as line breaks

Unapproved and non-final.
The owner declares completion.
This file is the round's report and was written before the first edit to code,
then kept current as the round went.
It reports the work for issue 6882,
on branch `fix/mpm-shadow-cli-a-refusals-own-line-breaks-reach-the-terminal-as-line-breaks`,
in a worktree of this repository,
with every `mpm-shadow` it ran being that worktree's own build in a throwaway `HOME`.

The work rests on `main` at `9f77d8035e`
(`git log --oneline -1` after `git merge origin/main`, which was a fast-forward from the
worktree's first commit `9e3668b8c9`).

## Step 1: the state on `main`, confirmed with file and line

The brief named three places.
All three are there, at the lines it named, and read as it says.

- `package/mpm-shadow/cli/src/start_failure.rs` line 293 and line 364,
  `return lines.join("\n");`:
  the two descriptions of a refusal
  (`describe_start_failure` and `describe_nesting_refusal`).
  The parts they join are the refusal's own: the opening sentence,
  the cause,
  the `mpm` commands the lookup read,
  the ways past the count,
  the exit status.
- `package/mpm-shadow/cli/src/a_path_in_a_printed_line.rs` line 303,
  `pub fn shown_in_a_sentence(path: &Path) -> String`:
  the rule for a path inside a sentence,
  which turns a line break into the two characters `\` and `n`,
  a carriage return into `\r`,
  a tab into `\t`,
  a control character into `\u{..}`,
  and a byte that is no text into `\xHH`.
- `package/mpm-shadow/cli/src/notices.rs` line 485,
  `let words: String = format!("{}\n", shown_in_a_sentence(Path::new(line)));`,
  in `say_on`:
  every notice and every refusal reaches the terminal through this one line,
  and the rule above is applied to the whole text there,
  so a refusal's own line ends become the two characters `\` and `n`.
  The sibling writer for a report line,
  `report_line_on`, holds the same line at line 608.
- `package/mpm-shadow/cli/src/a_path_in_a_printed_line_tests.rs` line 173,
  `assert_eq!(shown_in_a_sentence(Path::new("a\nline")), "a\\nline");`:
  the control of that rule on its own,
  which stands either way.

One correction to the brief's list of places,
which is not a correction to its reading:
a refusal is joined from parts in a fifth place,
`package/mpm-shadow/cli/src/start_failure/path_commands.rs`,
where `commands_on_path` joins the line that introduces the `mpm` commands the lookup read
and one line per command (three `lines.join("\n")`, at lines 59, 65 and 74).
The nesting refusal and the missing-`mpm` refusal both carry that joined text,
so it is inside the two places named above.

A sixth place joins parts into a notice of several lines too:
`package/mpm-shadow/cli/src/toolchain/binstall_no_archive.rs` line 152 joins the lines of a
`cargo binstall` refusal,
which reaches the terminal as `mpm-shadow: {error}`
(`ToolchainError::Display` prints the message alone,
`package/mpm-shadow/cli/src/toolchain/error.rs` line 136).
That one is read from the source and was not run:
reaching it needs a `cargo binstall` that stops for a disabled compile,
and no such program was run on this machine.

## Step 2: the refusal on the unmended tree

The build is the crate's release build of this tree,
`package/mpm-shadow/cli/target/release/mpm-shadow`, `0.2.7-alpha.36`
(`mise run //package/mpm-shadow/cli:build`).
The fixture is
`/home/user/temp/agent/mpm-shadow-cli-a-refusals-own-line-breaks-reach-the-terminal-as-line-breaks-scratch/nesting-refusal-fixture`,
made by `keep/scripts/make-the-nesting-refusal-fixture.sh`:

- `shadow-bin/mpm`, a symbolic link to that build, so that `argv[0]` puts the program in shadow mode;
- `real-bin/mpm`, a stand-in real `mpm`:
  a `/bin/sh` script that prints one line if it is ever started,
  so a refusal that started it would be visible;
- `home/`, the fixture's own `HOME`.

The refusal is run by `keep/scripts/run-the-nesting-refusal.sh <label>`,
which writes one capture per label and never over an earlier one:

```sh
env --unset=DBUS_SESSION_BUS_ADDRESS --unset=MONOCHROMATIC_SHADOW_STARTED_BY --unset=XDG_RUNTIME_DIR \
  MPM_SHADOW_NESTING=4 \
  HOME=<fixture>/home PATH=<fixture>/shadow-bin:<fixture>/real-bin:/usr/bin:/bin \
  <fixture>/shadow-bin/mpm --version
```

`XDG_RUNTIME_DIR` is unset as well as the other two,
because the crate computes the folder a start's own name is made in from it,
and a fixture that left it would have the program write into the account's own folders.
The capture is `keep/logs/nesting-refusal-before-the-mend.txt`,
with its standard error kept beside it as
`keep/logs/nesting-refusal-before-the-mend-standard-error.txt`.

What a person reads, at exit status 126, on the tree before the mend:

- `wc --lines` of standard error: `1`.
- `wc --bytes`: `1451`.
- `od --format=c` shows the byte after every part is `\` then `n`:
  `...  4   )   .   \   n           c   a   u   s   e   :  ...`.

So the four parts the message is built from stand on one line,
and the terminal shows the two characters `\` and `n` where the parts were meant to break.

## Step 3: the control, red before the mend

The two controls are in `package/mpm-shadow/cli/src/notices_tests.rs`,
beside the writer's other controls,
and they read what a person reads:

- `a_notice_of_several_lines_reaches_the_stream_as_several_lines`
  hands the writer three parts and asserts the bytes it wrote are three lines.
- `a_line_break_inside_one_line_of_a_notice_is_still_shown`
  hands it two parts of which the first holds a path's line break and a terminal escape,
  and asserts that break is still shown and only the end between the parts ends a line.

They go through the writer rather than around it,
which is the point:
this crate's controls asserted on the text before the writer saw it
(`assert!(text.contains(..))`),
so no control could tell one line holding the two characters `\` and `n`
from a notice of several lines,
and issue 6882 records that.
Both controls call `say_lines_on`,
the writer every notice of several lines leaves by,
with a stream of its own.

What a person reads on the tree before the mend,
in the failure text of the kept log
`keep/logs/red-before-the-mend-of-the-two-writer-controls.log`:

- the first control reads
  `"mpm-shadow: a first line, which opens the refusal\\n  cause: a second line, which is the cause\\n  what to do: a third line, which is the remedy\n"`
  where it wanted the same three parts with a line end between them;
- the second reads the same shape for its own two parts.

That log ends `Summary [   0.006s] 2 tests run: 0 passed, 2 failed, 1503 skipped`.

What the commit that carries them changes besides the two controls:
the writer gains `say_lines` and `say_lines_on`,
which the three notices of `src/shim.rs` now go through,
and whose body joins its lines and shows the joined text,
which is exactly what the writer did before,
so that commit changes no byte a person reads and its red is a red of the shape under test.

## What was not verified, and why

- Nothing yet.
  This section is filled as the round goes.

## Left running

Filled before the round ends.
