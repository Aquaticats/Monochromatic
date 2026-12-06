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

## Step 4: the mend, and why there and not in the sentences

The mend is in the writer,
at the line the brief named (`notices.rs` line 485) and its two siblings:

- `src/notices.rs` gains `the_line_and_its_end`,
the one expression that shows a line by the sentence rule and adds its line end,
and `say_lines` and `say_lines_on` beside `say` and `say_on`.
`say_lines_on` writes each line it was given as a line of its own,
so a notice of several lines reaches a stream as several lines.
- The three messages of a start that is refused come back as their parts,
one part per line,
where they used to be joined into one text:
`describe_start_failure` and `describe_nesting_refusal` in `src/start_failure.rs`,
and `describe_missing_real_mpm` and `commands_on_path` in `src/start_failure/path_commands.rs`.
`nesting_note` is a part of its own rather than a sentence with a line break at its front.
- `src/shim.rs` hands those parts to `say_lines` instead of one joined text to `say`.

A notice is a list of lines rather than one text,
because only the code that builds it knows which line ends are the notice's own.
A text whose line breaks mean two different things,
structure in one place and a character of a path in another,
is a fact the type system can carry and a string cannot,
and the repository's rule `SYB` says not to invent a string form for a relation the types can express.
The rule that no character inside a line may end it is still applied to the whole of every line,
which is where it always was:
a path's line break inside a sentence is still shown as `\` and `n`,
and the controls of `src/a_path_in_a_printed_line_tests.rs` and
`notices_tests::a_line_this_crate_says_carries_no_character_a_reader_cannot_see` stand unchanged.

A notice of several lines is written one line at a time,
each line with its line end in one write,
which is the shape a notice of one line already had:
a stream that takes a line and refuses its end cannot join that line to the next one,
and a stream that takes a prefix of the notice leaves whole lines and one short one.
Before this change the whole refusal was one write;
what a stream refuses part-way loses is stated in the README either way.

The way not taken, and what it costs:
splitting the text at every line break inside the writer that already takes one `&str`.
It touches one function and no caller,
and it turns the line break of a path inside a sentence into a real line end,
which is the defect the round of 2026-12-01 mended,
and it would need the writer to know which line breaks are the notice's,
which no `&str` can say.
A second way not taken:
every notice of several lines calls `say` once per line from the shim.
It needs no writer change at all,
and it puts the decision about which breaks are the notice's in every call site rather than in one writer,
so a later message that joins its parts would quietly lose them again.

## Step 5: the refusal after the mend

Run by the same script, in the same fixture, against the release build of this tree:
`keep/logs/nesting-refusal-after-the-mend-final-tree.txt`,
with its standard error kept beside it.
Exit status 126, `wc --lines` of standard error `7`, `wc --bytes` `1445`.
The two after-the-mend captures,
one from the tree before the last `return` placement was fixed and one after it,
are byte-identical (`cmp` answered nothing).

The seven lines, quoted from the capture:

```text
mpm-shadow: refusing to start <fixture>/real-bin/mpm for `mpm --version`: this mpm-shadow was started by another mpm-shadow (nesting level 4, limit 4).
  cause: the `MPM_SHADOW_NESTING` value this process inherited is 4, so 4 mpm-shadow starts already sit above it, and this crate starts none at 4; a chain that deep is what this count stops, whether its starts came through programs in between or from a shadow that took a shadow for the real `mpm`.
  the `mpm` commands this run found on PATH, in the order the lookup read them:
    <fixture>/shadow-bin/mpm: skipped: it is this shadow
    <fixture>/real-bin/mpm: chosen by the lookup
  what to do: when the chain is one you meant to run, start the inner command with that variable unset, as `env --unset=MPM_SHADOW_NESTING <the command>`, or run the real `mpm` by its own path, where no shadow stands in front of it; when the chain is a loop, put the real `mpm` on PATH before every shadow of that name.
  exit status: mpm-shadow exits with 126; nothing of `mpm --version` ran in this process, and the post-run cleanup did not run.
```

`<fixture>` stands for
`/home/user/temp/agent/mpm-shadow-cli-a-refusals-own-line-breaks-reach-the-terminal-as-line-breaks-scratch/nesting-refusal-fixture`
in the capture, which is the scratch folder of the round that made it;
the two program paths are the only places it appears.
The line ends in the capture are real line ends:
at offset 269 the unmended build holds `.` then `\` then `n` then two spaces,
and the mended build holds `.` then a line end (byte `0x0a`) then two spaces
(`od --format=c` of the two standard-error files).

Where the refusal arrives,
the four parts the issue names stand apart:
the opening and its count,
the cause,
the commands the lookup read,
the two ways past the count,
and the exit status.

## Step 6: the decision of 2026-12-01, and the path that keeps its break escaped

The decision this round keeps is in
`package/mpm-shadow/cli/doc/paths-in-the-lines-this-tool-prints-2026-12-01.md`,
section "Step 1: the reproduction, before the mend",
in its account of the second run:

> Every record sentence is one line (`1 line ends` for all seven),
> and each path is shown with its line break as `\n` and its escape as `\u{1b}`

That rule is about a record sentence and about a path inside a sentence,
and it stands here unchanged:
a path's own line break is still the two characters `\` and `n`,
because the sentence rule is still applied to the whole of every line
(`notices_tests::a_line_break_inside_one_line_of_a_notice_is_still_shown`,
`notices_tests::a_line_this_crate_says_carries_no_character_a_reader_cannot_see`,
and `a_path_in_a_printed_line_tests::an_awkward_path_is_shown_with_the_unseeable_escaped`,
whose line 173 still reads
`assert_eq!(shown_in_a_sentence(Path::new("a\nline")), "a\\nline");`).
What the decision did not decide,
and what this round found no other record deciding,
is that a refusal built of parts is one line:
`describe_nesting_refusal`'s own documentation says the message names its parts,
and issue 6882 records that no test or document says the refusal is one line.

## What was not verified, and why

- Nothing yet.
  This section is filled as the round goes.

## Left running

Filled before the round ends.
