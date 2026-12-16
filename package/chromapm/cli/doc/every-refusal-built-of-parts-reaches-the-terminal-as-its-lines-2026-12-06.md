# Every refusal built of parts reaches the terminal as its lines

Unapproved and non-final.
The owner declares completion.
This file is the round's record.
It reports the work on the branch whose name is in the commit that carries it.
That worktree was made from `main`.
The round answers the L1 and L2 and L4 and L5 findings of `doc/second-pass-read-of-0.2.7-alpha.37-of-2026-12-06.md`.
Every `mpm-shadow` it ran was that worktree's own release build.

The round before this one mended the three refusals the shim builds
(`doc/a-refusals-own-line-breaks-reach-the-terminal-as-line-breaks-2026-12-06.md`;
issue 6882).
It named one builder it left alone.
That builder is the `cargo binstall` refusal of `src/toolchain/binstall_no_archive.rs`.
Its text was built as one string inside `ToolchainError`.
`ToolchainError`'s `Display` handed out a string and nothing else.
This round finds every builder of that kind.
It mends them all.
It holds the terminal's lines with controls at the built program.

## The builders a search found

The search was `rg -n '\\n' package/mpm-shadow/cli/src --glob '!*_tests.rs'`.
Its lines were read one by one and sorted into three answers.
The first is a string handed to a printer.
The second is a string handed to an error.
The third is a string written into a file.
Only the first two can put a line break where a person reads a line.

### Handed to an error, and mended here

- `src/toolchain/agree.rs` holds `refusal`.
  Line 449 read `let mut message: String = String::from("the toolchain plan and lock disagree:\n");`.
  Line 453 read `message.push('\n');`.
  This is L1.
- `src/toolchain/sync/the_frozen_policy.rs` holds `frozen_refusal`.
  Line 89 read `"{}\nmpm-shadow install did not resolve them itself because {why}; run `{}` (or `{}`), commit the lock, then install again"`.
  It builds on the refusal above.
- `src/toolchain/sync/preparing_the_lock.rs` built its refusal the same way.
  Line 126 read `"mpm-shadow install could not resolve the plan entries the lock lacks, so it wrote nothing and installed nothing:\n"`.
  Line 133 pushed one line per failed lookup.
  The remedy followed them.
- `src/toolchain/binstall_no_archive.rs` built its refusal the same way.
  Line 152 read `return Some(ToolchainError::failure(lines.join("\n")));`.
  This is the builder the previous round left.

### Handed to a printer, and left as they are

- `src/toolchain/sync_report_text.rs` builds a command's report.
  So do `src/toolchain/observe.rs` and `src/toolchain/status_cmd.rs` and
  `src/toolchain/update/the_update_report.rs` and `src/toolchain/install_bin.rs`.
  `notices::report` writes that text to standard output exactly as given.
  A report's own line ends have always reached the terminal as line ends.
  No report of several lines was ever printed as one.
- `src/toolchain/exposure/the_postinstall_steps.rs` line 337 builds the reason a postinstall step failed.
  That reason is a field of the same report
  (`toolchain install: <id> failed: <reason>`).
  It carries the started program's own standard output and standard error.
  Its breaks are the captured program's and not this crate's.
- `src/shadow_notice.rs` builds the line after mpm's `--version` (line 206).
  It also builds the section after mpm's `--help` (lines 226 to 234).
  Both go to standard output through the same `report` writer.
  The section is a report of several lines and is written as one text with real line ends.

### Written into a file, and no printer's business

These write a file or a record:

- `src/toolchain/tool_env.rs`
- `src/toolchain/lock.rs`
- `src/toolchain/plan_insert.rs`
- `src/toolchain/the_programs_a_finished_install_recorded.rs`
- `src/toolchain/worktrees/the_locks_this_tool_has_read.rs`
- `src/toolchain/the_units_that_start_the_pass.rs`
- `src/toolchain/archive_staging/the_completion_marker.rs`

A file's line ends are the file's.
No person reads them on a terminal.

## What the terminal showed before this round

Each capture is of the release build of this tree.
It was started with `env --ignore-environment` and a throwaway `HOME`.
Its fixture folder is beside the round's scratch folder.

- The plan and lock disagreement:
  `mpm-shadow list --global` on a plan that names a row the lock lacks.
  That row is `npm:left-pad`.
  The plan and the lock were a copy of this repository's own.
  Standard error was one line of 277 bytes.
  The status was 1.
  The two characters `\` and `n` stood where the parts were meant to break.
- The nesting refusal at the limit (4):
  `mpm installed` with `MPM_SHADOW_NESTING=4`.
  Standard error was seven lines of 1471 bytes.
  The status was 126.
  The shim's mend of issue 6882 stood.
  No test held it (L5).
- A start failure at nesting depth one:
  a real `mpm` whose first line names a missing interpreter.
  The run had `MPM_SHADOW_NESTING=1`.
  Standard error was nine lines.
  The status was 126.
  The `nesting:` line stood after the `cause:` line rather than beside the `stage:` line it describes (L2).

## What this round changes

- `src/toolchain/error.rs`:
  `ToolchainError` carries its parts.
  There is one part per line.
  The shim's refusals have been carried that way since issue 6882.
- The four builders above come back as their parts.
- Five places a `ToolchainError` reaches standard error hand those parts to `notices::say_lines`.
  That writer is the one the shim's refusals leave by.
  The places are `src/toolchain/commands/what_every_verb_prints.rs`
  and four in `src/toolchain/prune_cargo/the_prune_command.rs`.
  Each line goes through the sentence rule on its own.
  A line break inside a path is still shown as `\n` and never ends a line.
- `src/start_failure.rs`:
  the nesting note is pushed before the cause.
  It stands beside the stage it describes (L2).
- `README.md`:
  the sentences that described the nesting refusal as one line say what the program prints (L4).
  The bullet on a notice of several lines names the toolchain refusal and `say_the_refusal`.
- Controls at the built program hold the lines.
  They were red before the mend and green after.

## The shape the type carries

`ToolchainError` holds `lines: Vec<String>`.
`config` and `drift` and `failure` still take one text and make a refusal of one part.
Every call site but the four builders keeps that form.
`config_lines` and `drift_lines` and `failure_lines` take the parts.
`text()` joins them.
`Display` prints that text.
A refusal a caller must hold inside one sentence of its own therefore still reads as one text.

Two builders restate a refusal.
One is `adding_the_copy_this_build_cannot_publish` in
`src/toolchain/install_archive/a_failed_download_names_the_copy_it_cannot_publish.rs`.
The other is `after_removing` in `src/toolchain/prune_cargo/what_a_failed_run_says_it_removed.rs`.
Both join their clause to the refusal's last part.
That is where the text form would have put it.
Both keep every part before it.
A restated refusal is therefore still its parts.
The sites that read a refusal into a longer sentence of their own call `text()`.
No site builds the struct literally.
The parts are the only thing the type holds.

## The controls

Program-level,
each on the built binary:

- `tests/toolchain.rs` holds `the_plan_and_lock_disagreement_refusal_prints_its_parts_as_lines`.
  The refusal's standard error is compared with the exact parts.
  There is one part per line.
  Both scopes are held.
  One is the repository scope.
  The other is the machine-global scope L1 met.
  No part holds the two characters `\` and `n`.
  The remedy it expects is built by `the_command`.
  That is the same builder the refusal calls.
- `tests/shim/a_start_that_fails_and_the_nesting_bound.rs` holds a strengthened test.
  Its name is `a_shadow_nested_to_the_limit_refuses_to_start_another_program`.
  It counts and splits the refusal's lines now.
  It expects one line per part and one per `mpm` the lookup read.
- The same file holds a new test.
  Its name is `a_start_failure_at_nesting_depth_one_puts_the_nesting_note_beside_the_stage`.
  The line after `stage:` is the `nesting:` note.
  The `cause:` line comes after it.
  The note names the depth the run inherited.

Builder-level,
in `src/toolchain/error_tests.rs`:

- `a_refusal_built_of_parts_keeps_one_part_per_line`.
- `a_one_line_constructor_makes_a_refusal_of_one_part`.
- `the_program_name_stands_in_front_of_the_first_part_alone`.
- `a_line_break_inside_one_part_stays_in_that_part`.

## What was run, and what each printed

Every command ran in its own `systemd-run --user --scope`.
Each scope named `--slice=agent-work.slice` and `MemoryMax` and `CPUQuota` and `TasksMax` and `IOWeight=1` and `RuntimeMaxSec`.
The logs named here are in the round's scratch folder.
That folder expires.
Every figure is therefore written here beside the log's name.

- The release build of the unmended tree was `mise run //package/mpm-shadow/cli:build`.
  It exited 0.
  Its last line read `Finished release profile [optimized] target(s) in 1m 35s`.
- The red of the controls ran before the mend.
  It was `mise run //package/mpm-shadow/cli:test:filter -- --no-fail-fast` with the three control names.
  Three tests ran.
  One passed.
  Two failed.
  The passing one is the nesting line count.
  This tree already printed that refusal as seven lines.
  The red that proves the control can fail is the plant below.
  The first red is `a_start_failure_at_nesting_depth_one_puts_the_nesting_note_beside_the_stage`.
  It read `left: 4` and `right: 5` for the cause's distance from the stage.
  The second red is `the_plan_and_lock_disagreement_refusal_prints_its_parts_as_lines`.
  It read one line holding
  `the toolchain plan and lock disagree:\n  npm:left-pad is in the plan but not in the lock\nrun ...`
  against the three parts it wanted.
- The check and clippy of the mended tree was `mise run //package/mpm-shadow/cli:lint:types`.
  It exited 0.
  Its last line read `Finished release profile [optimized] target(s) in 11.92s`.
  Its first two passes failed on the field rename in the crate's own tests.
  Three logs stand for those passes.
  Their names are `check-of-the-mend-first-pass.log` and `check-and-clippy-of-the-mend-second-pass.log` and `check-and-clippy-of-the-mend-third-pass.log`.
- The green of the controls is the same filter with `toolchain::error::tests` and `notices::tests::` added.
  23 tests ran.
  23 passed.
- The plant that proves the nesting line control can fail changed `describe_nesting_refusal` to `return vec![parts.join("\n")];` for one run.
  The control failed by name.
  It read `left: 1` and `right: 7` and the joined text in its message.
  The log is `red-of-the-nesting-shape-control-under-a-plant-that-joins-the-parts.log`.
  The file was put back.
  `git status` printed nothing afterwards.
- The merge of `origin/main` took 29 commits and reported no conflict.
  None of them touches a file of `package/mpm-shadow`.
  The path-limited diff counted 0 files.
- The check and clippy after that merge exited 0.
  Its log is `check-and-clippy-after-the-merge-of-main.log`.
- The crate suite ran four times in all and never again.
  Every run was `mise run //package/mpm-shadow/cli:test`.
  The first three came after merges of `main` that changed no code of this round,
  and each printed the same count.
  The fourth came after the third merge,
  which brought another round's work into the crate and one test with it.
  Every run exited 0.
  The first came after the first merge of `main` and the last change to code.
  It exited 0 with `Summary [ 75.612s] 1506 tests run: 1506 passed, 6 skipped`.
  Its log is `the-whole-suite-after-the-merge-of-main.log`.
  The second came after the commit that mended the doc lines the linter named.
  It exited 0 with `Summary [ 78.614s] 1506 tests run: 1506 passed, 6 skipped`.
  Its log is `the-whole-suite-of-the-last-commit.log`.
  The third came after the second merge of `main`,
  which changed no file of this crate.
  It exited 0 with `Summary [ 78.480s] 1506 tests run: 1506 passed, 6 skipped`.
  Its log is `the-whole-suite-after-the-second-merge.log`.
  The fourth came after the third merge of `main`,
  which brought a sweep of abandoned start folders and its control and its README sentence.
  It exited 0 with `Summary [ 71.068s] 1507 tests run: 1507 passed, 6 skipped`.
  Its log is `the-whole-suite-after-the-third-merge.log`.
  The printed names of every run include the four controls of `toolchain::error::tests`.
  They also include the three program controls above.
  A fourth merge of `main` followed that run and changed no file of this crate.
  The check and clippy and the format check ran again on its tree and exited 0,
  and the controls ran by name and passed 23 of 23.
  The commits after those runs change this record's prose alone.
- The format check was `mise run //package/mpm-shadow/cli:format:rust -- --check`.
  It exited 0.
  Its log is `format-check-after-the-mend.log`.
  The check before it named six files this round wrote.
  The crate's own `cargo fmt` repaired them.
  It changed no file another round wrote.
- The repository linter ran on the 74 files this round changed.
  The command was `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint <paths>`.
  The findings that stood on lines this round wrote were mended.
  The last run is `lint-on-the-changed-files-after-the-mends.log`.
- The three captures after the mend came from the same fixtures.
  The disagreement refusal is three lines of 275 bytes at status 1.
  The nesting refusal is seven lines of 1471 bytes at status 126.
  The depth-one start failure puts `stage:` on line 4 and `nesting:` on line 5 and `cause:` on line 6.

## Size, as `git diff --numstat origin/main` counts it

- The crate's shipped source is 410 lines added and 102 removed.
  That count leaves out the tests and this record and the README.
- The README is 27 lines added and 9 removed.
- This record's own count is what `git diff --numstat origin/main -- <this file>` prints at the commit a reader holds.
  Every edit of the record moves that count,
  so no figure for it stands here.

Most of the added lines are documentation.
The crate's comment rule asks for a block on every concept a line introduces.
The type's new constructors and the two restating builders are such lines.

## What failed, and where its log is

- The first `lint:types` after the rename made 41 errors.
  Every one of them read the field the type no longer has.
  The log is `check-of-the-mend-first-pass.log`.
- The second and third passes failed in `printed_remedy` and then in the crate's own unit tests.
  Their logs are `check-and-clippy-of-the-mend-second-pass.log` and `check-and-clippy-of-the-mend-third-pass.log`.
- The red of the three controls is in `red-before-the-mend-of-the-three-program-controls-no-fail-fast.log`.
  An earlier run of the same three stopped after the first failure.
  It is kept beside it as `red-before-the-mend-of-the-three-program-controls.log`.
  It was written once and not overwritten.
- The plant's red is in `red-of-the-nesting-shape-control-under-a-plant-that-joins-the-parts.log`.
- The format check before the repair named six files.
  Its log is `format-check-before-the-mend-commit.log`.
- The linter's first runs named findings on lines this round wrote.
  The log is `lint-on-the-changed-files.log`.
  The record and its doc comments were rewritten at clause boundaries to clear them.

## What was not verified, and why

- The `cargo binstall` refusal is mended and no run reached it.
  What reaches it is a `cargo binstall` that stops for a disabled compile.
  That needs a crate of this repository and a network this workstation refuses a built program.
  Its text is held by the type and by the writer's own controls.
  Its five ways forward are one part each.
- No `prune` and no `prune --toolchain` refusal was run at the built program.
  They leave by `say_the_refusal` as the toolchain verbs' refusals do.
  The tests of `src/toolchain/prune_cargo_tests` read the same builder.
- No machine was rented and no container ran.
  This crate's check and clippy and tests ran on this workstation.
  The project's decision allows that for this crate.
- Nothing was released and no workflow was dispatched.
- No `mise run toolchain:install` and no `pnpm install` ran.
  The branch adds no workspace package and changes no `package.json`.
  No `pnpm-lock.yaml` entry is owed.
- The linter's `rust/avoidable-closure` rule did not run.
  It answered `core/processing-failure` with a `cargo dylint` build failure over `dylint_linting`.
  That is the same answer the round before this one got.
- The linter's `markdown/semantic-line-breaks` rule reads doc comments as Markdown.
  Every finding it made on a line this round wrote was mended.
  The findings it still makes stand on lines other rounds wrote.

## Left running

No process and no `systemd-run` unit of this round is left.
The round started no container and no guest.
`systemctl --user --no-ask-password list-units 'run-*' --all` named no unit of this round.

## The commits

- `34000a2b2c`:
  this record,
  written before the first edit to code.
- `e6a11ff110`:
  the three controls at the built program,
  red on the tree they were written against.
- `89b78a4f04`:
  the mend.
  It holds the type that carries parts and the four builders that come back as their parts.
  It also holds the five places that hand them to `say_lines` and the nesting note's place and the README's sentences.
- `b1b02f2acb`:
  `src/toolchain/error_tests.rs`.
  The commit before it named that file and did not carry it.
  A commit whose paths name a folder carries only files git already tracks.
- `3c1f7105c0` and `0616c505c1`:
  two merges of `origin/main`,
  neither of which changed a file of this crate.
- `5426e0adf7`:
  the third merge of `origin/main`,
  which brought another round's sweep of abandoned start folders into the crate.
- `f1eb622547`:
  the fourth merge of `origin/main`,
  which changed no file of this crate.
- The last commit of this round carries this record's final numbers.
