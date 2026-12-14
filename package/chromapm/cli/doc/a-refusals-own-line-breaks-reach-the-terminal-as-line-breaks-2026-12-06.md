# A refusal's own line breaks reach the terminal

Unapproved and non-final.
The owner declares completion.
This file is the round's report.
It was written before the first edit to code,
and kept current as the round went.
It reports the work for issue 6882,
on this round's branch,
in a worktree of this repository:
`fix/mpm-shadow-cli-a-refusals-own-line-breaks-reach-the-terminal-as-line-breaks`.
Every `mpm-shadow` it ran was that worktree's own build,
in a throwaway `HOME` under the round's scratch folder.

The work rests on `main` at `9f77d8035e`,
which is what `git log --oneline -1` printed after `git merge origin/main`.
That merge was a fast-forward from the worktree's first commit `9e3668b8c9`.

## Step 1: the state on `main`, confirmed with file and line

The brief named three places.
All three are there,
at the lines it named,
and each reads as the brief says.

- `package/mpm-shadow/cli/src/start_failure.rs` line 293 and line 364.
  Both read `return lines.join("\n");`.
  These are the two descriptions of a refusal,
  `describe_start_failure` and `describe_nesting_refusal`.
  The parts they join are the refusal's own:
  the opening sentence,
  the cause,
  the `mpm` commands the lookup read,
  the ways past the count,
  and the exit status.
- `package/mpm-shadow/cli/src/a_path_in_a_printed_line.rs` line 303.
  It reads `pub fn shown_in_a_sentence(path: &Path) -> String`.
  That is the rule for a path inside a sentence.
  It turns a line break into the two characters `\` and `n`,
  a carriage return into `\r`,
  a tab into `\t`,
  a control character into `\u{..}`,
  and a byte that is no text into `\xHH`.
- `package/mpm-shadow/cli/src/notices.rs` line 485.
  It reads `let words: String = format!("{}\n", shown_in_a_sentence(Path::new(line)));`,
  in `say_on`.
  Every notice and every refusal reaches the terminal through this one line,
  and the rule above is applied to the whole text there.
  So a refusal's own line ends became the two characters `\` and `n`.
  The sibling writer for a report line holds the same line at line 608,
  and its name is `report_line_on`.
- `package/mpm-shadow/cli/src/a_path_in_a_printed_line_tests.rs` line 173.
  It reads `assert_eq!(shown_in_a_sentence(Path::new("a\nline")), "a\\nline");`.
  That is the control of the rule on its own,
  and it stands either way.

One correction to the brief's list of places,
which is not a correction to its reading.
A refusal is joined from parts in a further place.
It is `package/mpm-shadow/cli/src/start_failure/path_commands.rs`,
where `commands_on_path` joins the line that introduces the `mpm` commands,
and one line per command the lookup read.
That join stands at three places in the file.
They are lines 59 and 65 and 74.
The nesting refusal and the missing-`mpm` refusal both carry that joined text,
so it is inside the two places the brief named.

A sixth place joins parts into a notice of several lines too.
It is `package/mpm-shadow/cli/src/toolchain/binstall_no_archive.rs`,
at line 152,
and it joins the lines of a `cargo binstall` refusal.
That text reaches the terminal as `mpm-shadow: {error}`,
and `ToolchainError`'s `Display` prints the message alone
(`package/mpm-shadow/cli/src/toolchain/error.rs`,
line 136).
This place is read from the source and was not run.
Reaching it needs a `cargo binstall` that stops for a disabled compile,
and no such program was run on this machine.
What it means for the round is said in the section on what was not verified.

## Step 2: the refusal on the unmended tree

The build is the crate's release build of this tree,
`package/mpm-shadow/cli/target/release/mpm-shadow`,
at `0.2.7-alpha.36`.
It is made by `mise run //package/mpm-shadow/cli:build`.
The fixture is a folder of the round's scratch folder,
named `nesting-refusal-fixture`,
and made by `keep/scripts/make-the-nesting-refusal-fixture.sh`.
It holds three things:

- `shadow-bin/mpm`,
  a symbolic link to that build,
  so that `argv[0]` puts the program in shadow mode;
- `real-bin/mpm`,
  a stand-in real `mpm`,
  which is a `/bin/sh` script that prints one line if it is ever started,
  so a refusal that started it would be visible;
- `home/`,
  the fixture's own `HOME`.

The refusal is run by `keep/scripts/run-the-nesting-refusal.sh <label>`.
That script writes one capture per label,
and never over an earlier one.
This is the command it runs:

```sh
env --unset=DBUS_SESSION_BUS_ADDRESS --unset=MONOCHROMATIC_SHADOW_STARTED_BY --unset=XDG_RUNTIME_DIR \
  MPM_SHADOW_NESTING=4 \
  HOME=<fixture>/home PATH=<fixture>/shadow-bin:<fixture>/real-bin:/usr/bin:/bin \
  <fixture>/shadow-bin/mpm --version
```

`XDG_RUNTIME_DIR` is unset as well as the other two,
because the crate computes the folder a start's own name is made in from it.
A fixture that left it would have the program write into the account's own folders.
The capture is `keep/logs/nesting-refusal-before-the-mend.txt`.
The standard error it read is kept beside it,
as `keep/logs/nesting-refusal-before-the-mend-standard-error.txt`.

What a person reads on the tree before the mend,
at exit status 126:

- `wc --lines` of standard error is `1`.
- `wc --bytes` is `1451`.
- `od --format=c` shows a `\` and an `n` after every part.
  The first of them stands at offset 269,
  where the bytes are a dot and a backslash and an `n` and two spaces.

So the four parts the message is built from stand on one line.
The terminal shows the two characters `\` and `n` where those parts were meant to break.

## Step 3: the control, red before the mend

The two controls are in `package/mpm-shadow/cli/src/notices_tests.rs`,
beside the writer's other controls,
and they read what a person reads.

- `a_notice_of_several_lines_reaches_the_stream_as_several_lines` hands the writer three parts,
  and asserts that the bytes it wrote are three lines.
- `a_line_break_inside_one_line_of_a_notice_is_still_shown` hands it two parts,
  of which the first holds a path's line break and a terminal escape.
  It asserts that the break is still shown,
  and that only the end between the parts ends a line.

They go through the writer rather than around it,
which is the whole point of them.
This crate's controls asserted on the text before the writer saw it,
by `assert!(text.contains(..))`,
so no control could tell one line holding the two characters `\` and `n` from a notice of several lines.
Issue 6882 records exactly that.
Both controls call `say_lines_on`,
which is the writer every notice of several lines leaves by,
with a stream of their own.

What a person reads on the tree before the mend is in the kept log
`keep/logs/red-before-the-mend-of-the-two-writer-controls.log`.

- The first control reads
  `"mpm-shadow: a first line, which opens the refusal\\n  cause: a second line, which is the cause\\n  what to do: a third line, which is the remedy\n"`,
  where it wanted the same three parts with a line end between them.
- The second reads the same shape for its own two parts.

That log ends with `Summary [   0.006s] 2 tests run: 0 passed, 2 failed, 1503 skipped`,
and the `mise run` task above it failed with status 100.

The commit that carries the two controls changes one more thing.
The writer gains `say_lines` and `say_lines_on`,
which the three notices of `src/shim.rs` now go through,
and whose body joins its lines and shows the joined text.
That is exactly what the writer did before,
so the commit changes no byte a person reads.
Its red is a red of the shape under test.

## Step 4: the mend, and why there and not in the sentences

The mend is in the writer,
at the line the brief named (`notices.rs` line 485) and its two siblings.

- `src/notices.rs` gains `the_line_and_its_end`,
  the one expression that shows a line by the sentence rule and adds its line end,
  and `say_lines` and `say_lines_on` beside `say` and `say_on`.
  `say_lines_on` writes each line it was given as a line of its own,
  so a notice of several lines reaches a stream as several lines.
- The three messages of a start that is refused come back as their parts,
  one part per line,
  where they used to be joined into one text.
  Those are `describe_start_failure` and `describe_nesting_refusal`,
  in `src/start_failure.rs`,
  and `describe_missing_real_mpm` and `commands_on_path`,
  in `src/start_failure/path_commands.rs`.
  `nesting_note` is a part of its own rather than a sentence with a line break at its front.
- `src/shim.rs` hands those parts to `say_lines`,
  instead of one joined text to `say`.

A notice is a list of lines rather than one text,
because only the code that builds it knows which line ends are the notice's own.
A text whose line breaks mean two different things,
structure in one place and a character of a path in another,
is a fact types can carry and a string cannot.
The repository's rule `SYB` says not to invent a string form for a relation the types can express.
The rule that no character inside a line may end it is still applied to the whole of every line,
which is where it always was.
A path's line break inside a sentence is still shown as `\` and `n`.
The controls of `src/a_path_in_a_printed_line_tests.rs` stand unchanged,
as does `notices_tests::a_line_this_crate_says_carries_no_character_a_reader_cannot_see`.

A notice of several lines is written one line at a time,
each line with its line end in one write,
which is the shape a notice of one line already had.
A stream that takes a line and refuses its end therefore cannot join that line to the next one,
and a stream that takes a prefix of the notice leaves whole lines.
Before this change the whole refusal was one write,
and what a stream refuses part-way loses is stated in the README either way.

The way not taken is splitting the text at every line break,
inside the writer that already takes one `&str`.
It touches one function and no caller,
and it turns the line break of a path inside a sentence into a real line end,
which is the defect the round of 2026-12-01 mended.
It would also need the writer to know which line breaks are the notice's,
and no `&str` can say that.

A second way not taken is for every notice of several lines to call `say` once per line,
from the shim.
It needs no writer change at all.
It puts the decision about which breaks are the notice's in every call site rather than in one writer,
so a later message that joins its parts would quietly lose them again.

## Step 5: the refusal after the mend

The same script ran the same refusal,
in the same fixture,
against the release build of this tree.
The capture is `keep/logs/nesting-refusal-after-the-mend-final-tree.txt`,
with its standard error kept beside it.
Exit status is 126.
`wc --lines` of standard error is `7`,
and `wc --bytes` is `1445`.

Two after-the-mend captures were made.
One came from the tree before the last `return` placement was fixed,
and one after it.
The two are byte-identical,
and `cmp` answered nothing.

The seven lines are quoted from the capture.
`<fixture>` stands for the fixture's own path:

```text
mpm-shadow: refusing to start <fixture>/real-bin/mpm for `mpm --version`: this mpm-shadow was started by another mpm-shadow (nesting level 4, limit 4).
  cause: the `MPM_SHADOW_NESTING` value this process inherited is 4, so 4 mpm-shadow starts already sit above it, and this crate starts none at 4; a chain that deep is what this count stops, whether its starts came through programs in between or from a shadow that took a shadow for the real `mpm`.
  the `mpm` commands this run found on PATH, in the order the lookup read them:
    <fixture>/shadow-bin/mpm: skipped: it is this shadow
    <fixture>/real-bin/mpm: chosen by the lookup
  what to do: when the chain is one you meant to run, start the inner command with that variable unset, as `env --unset=MPM_SHADOW_NESTING <the command>`, or run the real `mpm` by its own path, where no shadow stands in front of it; when the chain is a loop, put the real `mpm` on PATH before every shadow of that name.
  exit status: mpm-shadow exits with 126; nothing of `mpm --version` ran in this process, and the post-run cleanup did not run.
```

The fixture's path appears in that capture twice,
in the two `mpm` paths the lookup read,
and nowhere else.
The line ends in the capture are real line ends.
At offset 269 the unmended build holds a dot and a backslash and an `n` and two spaces.
The mended build holds a dot and a line end (byte `0x0a`) and two spaces,
which is what `od --format=c` of the two standard-error files shows.

The parts the issue names stand apart where the refusal arrives:
the opening and its count,
the cause,
the commands the lookup read,
the two ways past the count,
and the exit status.

The other refusal the issue names was measured too,
after the mend only.
It is the one for a `PATH` that holds no real `mpm`.
It is run by `keep/scripts/run-the-missing-real-mpm-refusal.sh`,
from the same fixture with `real-bin` left off `PATH`.
Its capture is `keep/logs/missing-real-mpm-refusal-after-the-mend-final-tree.txt`.
That capture ends `exit status: 127`,
with four lines of standard error and 541 bytes.
The four lines are the opening sentence,
the introducing line of the commands the lookup read,
the one command it read,
and the remedy.

## Step 6: the decision of 2026-12-01, and the path that keeps its break escaped

The decision this round keeps stands in the record of the 2026-12-01 round,
which is `package/mpm-shadow/cli/doc/paths-in-the-lines-this-tool-prints-2026-12-01.md`,
in the section that holds the reproduction before that round's mend.
Its second account says:

> Every record sentence is one line (`1 line ends` for all seven),
> and each path is shown with its line break as `\n` and its escape as `\u{1b}`

That rule is about a record sentence and about a path inside a sentence,
and it stands here unchanged.
A path's own line break is still the two characters `\` and `n`,
because the sentence rule is still applied to the whole of every line.
Three controls hold that,
and all three ran with the whole suite above:

- `notices_tests::a_line_break_inside_one_line_of_a_notice_is_still_shown`;
- `notices_tests::a_line_this_crate_says_carries_no_character_a_reader_cannot_see`;
- `a_path_in_a_printed_line_tests::an_awkward_path_is_shown_with_the_unseeable_escaped`.

The last of those controls is unchanged by this round,
and its line 173 still reads:

  `assert_eq!(shown_in_a_sentence(Path::new("a\nline")), "a\\nline");`.

What the decision did not decide,
and what this round found no other record deciding,
is that a refusal built of parts is one line.
`describe_nesting_refusal`'s own documentation says the message names its parts,
and issue 6882 records that no test and no document says the refusal is one line.

## What was run, and what each run printed

The logs named below are of the round's own scratch folder,
which is deleted a day after its last change.
So no figure in this report rests on one of them:
each count and each summary line and each byte count is written here beside the log's name,
and the name is there for a reader who wants to see the whole of it while it exists.

Every command below ran in its own `systemd-run --user --scope`,
with `--slice=agent-work.slice`,
`MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.
Each log is in the round's scratch folder under `keep/logs/`,
under the name given here.

- The build.
  `mise run //package/mpm-shadow/cli:build` ran three times,
  and each exited 0.
  The logs are `the-baseline-release-build-of-the-unmended-tree.log`,
  `the-release-build-of-the-mended-tree.log`,
  and `the-release-build-of-the-mended-tree-second-attempt.log`.
- The check.
  `mise run //package/mpm-shadow/cli:lint` exited 0 on the red commit and on the mended tree,
  in `cargo-check-of-the-red-commit.log` and `cargo-check-of-the-green-commit.log`.
- The check and clippy.
  `mise run //package/mpm-shadow/cli:lint:types` is `cargo check` and then clippy with warnings denied.
  Its first run failed with four findings of clippy's `implicit_return`,
  one on each part list of the three builders,
  and its log is `check-and-clippy-with-warnings-denied-after-the-mend.log`.
  After the `return` was written at those four places the task exited 0,
  in `check-and-clippy-with-warnings-denied-after-the-mend-second-attempt.log`.
- The suite.
  `mise run //package/mpm-shadow/cli:test` runs `cargo nextest run --release`.
  It exited 0,
  in `the-whole-suite-after-the-mend.log`.
  That log ends `Summary [  46.974s] 1499 tests run: 1499 passed, 6 skipped`.
  The suite names it printed include:

  - `monochromatic-mpm-shadow notices::tests::…` with its sixteen controls;
  - `monochromatic-mpm-shadow start_failure_tests::…` with its twenty;
  - `monochromatic-mpm-shadow shim_tests::…` with its six;
  - `monochromatic-mpm-shadow::never_start_another_shadow …`;
  - `monochromatic-mpm-shadow::printed_remedy …` with its three.

- The two new controls.
  They ran together before the mend,
  and their red log is the one Step 3 names.
  They ran again after it with every control of the writer and of the two builders,
  in `green-after-the-mend-of-the-writer-and-builder-controls.log`.
  That log ends `Summary [   6.003s] 45 tests run: 45 passed, 1460 skipped`.
- The merge of `origin/main` and the runs after it.
  `git merge origin/main` was `6e90f414c0` and reported no conflict.
  `lint:types` then exited 0,
  in `check-and-clippy-after-the-second-merge-of-origin-main.log`,
  and the suite exited 0 with `Summary [  46.299s] 1499 tests run: 1499 passed, 6 skipped`,
  in `the-whole-suite-after-the-second-merge-of-origin-main.log`.
- The final tree.
  After the linter's findings on this branch's own lines were mended,
  `lint:types` exited 0,
  in `check-and-clippy-of-the-final-tree.log`,
  and the suite exited 0 with `Summary [  51.620s] 1499 tests run: 1499 passed, 6 skipped`,
  in `the-whole-suite-of-the-final-tree.log`.
- The fourth merge of `origin/main`,
  which is `7701bb953b` and reported no conflict.
  `main` moved once more while this round was working,
  by seven commits and none of them under `package/mpm-shadow`.
  `lint:types` exited 0 after it,
  in `check-and-clippy-after-the-fourth-merge-of-origin-main.log`,
  the suite exited 0 with `Summary [  46.364s] 1499 tests run: 1499 passed, 6 skipped`,
  in `the-whole-suite-after-the-fourth-merge-of-origin-main.log`,
  and `monochromatic-lint` named no line this branch added,
  in `lint-after-the-fourth-merge-on-changed-files.log`.
- The third merge of `origin/main`,
  which is `cb2c86caf9` and reported no conflict.
  `main` moved again after the second merge,
  by fourteen commits and none of them under `package/mpm-shadow`.
  `lint:types` exited 0 after it,
  in `check-and-clippy-after-the-third-merge-of-origin-main.log`,
  and the suite exited 0 with `Summary [  43.324s] 1499 tests run: 1499 passed, 6 skipped`,
  in `the-whole-suite-after-the-third-merge-of-origin-main.log`.
  `monochromatic-lint` ran on all ten changed files after it,
  in `lint-after-the-third-merge-on-changed-files.log`,
  and it named no line this branch added.

Each test file this branch changed was then run alone,
in its own invocation.
Each is green alone.
A round before this one reported two of its own tests as failing from contention,
so each file is named here with its own result.

- `src/notices_tests.rs` is selected by `test(notices::tests::)`.
  Its log is `alone-notices_tests.log`,
  and it ends `Summary [   4.226s] 16 tests run: 16 passed, 1489 skipped`.
- `src/start_failure_tests.rs` is selected by `test(start_failure_tests::)`.
  Its log is `alone-start_failure_tests.log`,
  and it ends `Summary [   0.077s] 20 tests run: 20 passed, 1485 skipped`.
- `src/shim_tests.rs` is selected by `test(shim_tests::)`.
  Its log is `alone-shim_tests.log`,
  and it ends `Summary [   0.020s] 6 tests run: 6 passed, 1499 skipped`.
- `tests/never_start_another_shadow/shadows_that_must_not_start_each_other.rs`
  is selected by `test(shadows_that_must_not_start_each_other::)`.
  Its log is `alone-shadows_that_must_not_start_each_other.log`,
  and it ends `Summary [   0.252s] 9 tests run: 9 passed, 1496 skipped`.
- `src/a_path_in_a_printed_line_tests.rs` was not changed by this branch,
  and its line 173 has to stay green.
  It is selected by `test(a_path_in_a_printed_line_tests::)`.
  Its log is `alone-a_path_in_a_printed_line_tests.log`,
  and it ends `Summary [   0.029s] 6 tests run: 6 passed, 1499 skipped`.

## The files this branch touched, and why

- `src/notices.rs`.
  It gains `the_line_and_its_end`,
  `say_lines` and `say_lines_on`,
  and the two writers that already stood there use the one expression.
  A notice of several lines is this file's business because it is the one place a line becomes bytes.
- `src/notices_tests.rs`.
  It gains the two controls of Step 3.
- `src/start_failure.rs`.
  `describe_start_failure` and `describe_nesting_refusal` come back as their parts,
  and `nesting_note` is a part of its own.
- `src/start_failure/path_commands.rs`.
  `commands_on_path` and `describe_missing_real_mpm` come back as their parts.
- `src/shim.rs`.
  The three notices of a refused start go through `say_lines`.
- `src/start_failure_tests.rs` and `src/shim_tests.rs`.
  Each call of a builder joins its parts,
  because those controls assert on the text a builder makes and not on what the writer does with it.
- `tests/never_start_another_shadow/shadows_that_must_not_start_each_other.rs`.
  The same join stands at its one call of a builder.
- `README.md`.
  One bullet in "When a stream refuses a write" says what a notice of several lines does.
- `doc/a-refusals-own-line-breaks-reach-the-terminal-as-line-breaks-2026-12-06.md`.
  This report.

## The linter on the files this branch changed

`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint` ran from the worktree's root,
with no arguments but the paths of the changed files.
Its last run on all ten files is `lint-after-the-second-merge-on-changed-files.log`,
and the three runs that followed it are of the files whose own lines it named.

The findings it reports stand on lines other rounds wrote.
The check for that compares each finding's line with the lines the branch adds,
which are the `+` lines of `git diff --unified=0 origin/main -- <that file>`.

- On `src/notices.rs` its last run reports seven `markdown/semantic-line-breaks-at-no-boundary` warnings,
  and every one of them is on a line this branch did not add.
- On the two Rust files of the start failure it reports the same kind of warning on other rounds' lines.
- On `README.md` it reports fifty-four warnings,
  and none of them is on a line this branch added.
- On this report it reports nothing.

Two of its findings were on lines this branch wrote,
and this branch mended them:
a sentence of `say_lines_on`'s documentation that broke at no boundary,
and a line of that documentation that held a comma it should have broken at.

Its rule `rust/avoidable-closure` did not run on this machine,
and the section below says what it answered.

## What failed, and where its log is

- The two new controls before the mend.
  Their log is `keep/logs/red-before-the-mend-of-the-two-writer-controls.log`,
  and it ends `2 tests run: 0 passed, 2 failed`.
- The first `lint:types`.
  Its log is `keep/logs/check-and-clippy-with-warnings-denied-after-the-mend.log`,
  and it holds four findings of clippy's `implicit_return`.
- A first attempt at the filtered test run called `cargo nextest` from the worktree's root,
  where there is no `Cargo.toml`.
  It failed with `could not find Cargo.toml`,
  and its output went to the red log's file name before the real run wrote that name.
  That is why the first output is not kept,
  and why this line records it instead.
  The path that works is the package's own task,
  which is `mise run //package/mpm-shadow/cli:test:filter -- <arguments>`.
- The linter exits 2 on this crate for the findings named above.
  Every one of them stands on a line another round wrote,
  and the section on the linter says how that was measured.

## What was not verified, and why

- The `cargo binstall` refusal of `src/toolchain/binstall_no_archive.rs` is the same shape.
  This round leaves it one line with `\` and `n` where its parts were meant to break.
  Its text is built as one string inside `ToolchainError`,
  whose `Display` hands out a string and nothing else.
  So mending it means carrying lines through that error type.
  That is a change to a type thirty sites build,
  and it is a different message from the one issue 6882 names.
  Reaching the refusal at all needs a `cargo binstall` that stops for a disabled compile,
  which no command of this round ran.
  The narrower reading was taken,
  and this is the broader one it leaves.
- `report` writes a report's text as given,
  so a report of several lines has always carried real line ends.
  No report of this crate is built of parts the way a refusal is,
  and this round did not change that writer.
- The new code's layout was written by hand in the crate's style.
  `mise run //package/mpm-shadow/cli:format:rust -- --check` was not run,
  because this round ran no formatter and no editor.
- The linter's `rust/avoidable-closure` rule did not run on this machine.
  It answered `core/processing-failure`,
  with a `cargo dylint` failure over `dylint_linting`,
  for every file it was given.
  Nothing here rests on that rule.
- No machine was rented and no container ran.
  This crate's check and clippy and tests ran on this workstation,
  which the project's decision allows for this crate.
- Nothing was released and no workflow was dispatched.
- No `mise run toolchain:install` and no `pnpm install` ran.
  The branch adds no workspace package and changes no `package.json` dependency,
  so no `pnpm-lock.yaml` entry is owed.
- The two ways out a refusal names are commands a person could paste,
  and this round did not run them by hand.
  They are held by `tests/shim/a_start_that_fails_and_the_nesting_bound.rs`,
  which ran with the whole suite above.
- No measurement was made on the unmended tree for the missing-`mpm` refusal.
  That surface was measured after the mend only,
  and its before-shape is what issue 6882 records.

## What the brief left open, and the way not taken

- The brief suggests the smallest change is at `notices.rs` line 485,
  where a notice's own line ends would pass through while a path still goes through the sentence rule.
  That is where this round put it,
  and the placement could not be smaller:
  the writer takes one `&str`,
  and a `&str` cannot say which of its line breaks are the notice's own.
  So the message comes back as a list of lines,
  and the cost is the four builders and the nine test call sites named above.
- A second way was to print each part with one call of `say` from the shim.
  Its cost is stated in Step 4.
- The brief does not decide what a *report* of several lines does.
  This round changed no report writer,
  because a report's text is written as given and no report is built of parts.
- The brief does not decide the `cargo binstall` refusal.
  Its cost is stated in the section below,
  and it is left as it is.
- The brief does not decide whether the README says what a notice of several lines does.
  This round added one bullet there,
  because that section is where a reader of the crate meets the writer.

## Left running

No process and no `systemd-run` unit of this round is left,
and the round started no container and no guest.
The last check ran at 2026-12-06T08:47:20-05:00.

- The units a scope would leave.
  `systemctl --user --no-ask-password list-units 'run-*' --all` named no unit of this round,
  and counting the lines of its output that name this worktree printed `0`.
- A walk over every process's working folder,
  which reads `/proc/<pid>/cwd` and learns a folder and no more,
  named three processes whose folder is this worktree.
  Two of them are the run's own driver service and the `node` process that drives it,
  which is the unit this report is written from.
  The third is one `ssh` to `m1` those two had started,
  which this round neither started nor touched.
  No `cargo` and no `nextest` and no `rustc` and no `mise` of this round stands,
  and neither does any `monochromatic-lint`.

`git status --short` printed nothing,
so the worktree holds no uncommitted change of this round.

## The commits that close the issue

These commits carry `Closes #6882` in their message:

- `9369da0364`,
  the README's rule and the linter's two mends;
- `44e9573870`,
  the third merge of `origin/main` and its runs;
- `b076873696`,
  the fourth merge of `origin/main` and its runs;
- `0200899572`,
  the record of what the round left running;
- and the round's last commit,
  which holds this line.

The reason a closing line belongs there is in this report:
the refusal's parts stand on separate lines from the built program,
at exit status 126,
which Step 5 quotes from the capture.
The line is repeated because each of those commits was the last one when it was written,
and a merge of `main` that followed one of them needed a record beside it.
No commit of this round names any other issue.

## The commits

- `81d81bfc11` is this report,
  written before the first edit to code.
- `5458805da8` is the two controls and the wire they read,
  red on the tree they were written against.
- `9251115bf6` is the mend.
  It is the writer that takes a notice's lines,
  the three messages that come back as their parts,
  and the `return` clippy asks for.
- `6e90f414c0` is the second merge of `origin/main`.
  It reported no conflict.
- `9369da0364` is the README's rule,
  the linter's two mends,
  and the report that named every hash before this one.
  Its message carries `Closes #6882`,
  because this report shows the refusal's parts on separate lines from the built program.
- `cb2c86caf9` is the third merge of `origin/main`,
  which reported no conflict.
- `7701bb953b` is the fourth merge of `origin/main`,
  which reported no conflict.
- The round's last commit carries this report's final numbers:
  the fourth merge's runs and findings,
  the commit list above,
  and this line.
