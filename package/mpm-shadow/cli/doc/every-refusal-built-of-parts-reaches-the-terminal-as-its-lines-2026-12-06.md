# Every refusal built of parts reaches the terminal as its lines

Unapproved and non-final.
The owner declares completion.
This file is the round's record.
It reports the work on the branch `fix/mpm-shadow-cli-every-refusal-built-with-line-breaks-prints-them-and-the-program-holds-its-lines`,
in a worktree of this repository made from `main`,
for the L1, L2, L4 and L5 findings of
`doc/second-pass-read-of-0.2.7-alpha.37-of-2026-12-06.md`.
Every `mpm-shadow` it ran was that worktree's own release build.

The round before this one mended the three refusals the shim builds
(`doc/a-refusals-own-line-breaks-reach-the-terminal-as-line-breaks-2026-12-06.md`, issue 6882)
and named one builder it left alone:
the `cargo binstall` refusal of `src/toolchain/binstall_no_archive.rs`,
because its text is built as one string inside `ToolchainError`,
whose `Display` hands out a string and nothing else.
This round finds every builder of that kind,
mends them all,
and holds the terminal's lines with controls at the built program.

## The builders, found with `rg`, and what each does now

The search was `rg -n '\\n' package/mpm-shadow/cli/src --glob '!*_tests.rs'`,
read line by line and sorted into three answers:
a string handed to a printer,
a string handed to an error,
and a string written into a file.
Only the first two can put a line break where a person reads a line.

Handed to an error, and mended here:

- `src/toolchain/agree.rs`, `refusal` (line 449:
  `let mut message: String = String::from("the toolchain plan and lock disagree:\n");`,
  and the `push('\n')` at line 453).
  This is L1.
- `src/toolchain/sync/the_frozen_policy.rs`, `frozen_refusal` (line 89:
  `"{}\nmpm-shadow install did not resolve them itself because {why}; run `{}` (or `{}`), commit the lock, then install again"`).
  It builds on the refusal above.
- `src/toolchain/sync/preparing_the_lock.rs` (line 126:
  `"mpm-shadow install could not resolve the plan entries the lock lacks, so it wrote nothing and installed nothing:\n"`,
  one `push_str` per failed lookup at line 133,
  and the remedy after them).
- `src/toolchain/binstall_no_archive.rs` (line 152:
  `return Some(ToolchainError::failure(lines.join("\n")));`),
  the builder the previous round left.

Handed to a printer, and left as they are:

- `src/toolchain/sync_report_text.rs`, `src/toolchain/observe.rs`,
  `src/toolchain/status_cmd.rs`, `src/toolchain/update/the_update_report.rs`,
  and `src/toolchain/install_bin.rs` build a command's report,
  which `notices::report` writes to standard output exactly as given.
  A report's own line ends have always reached the terminal as line ends,
  which is why no report of several lines was ever printed as one.
- `src/toolchain/exposure/the_postinstall_steps.rs` line 337 builds the reason a postinstall step failed,
  and that reason is a field of the same report
  (`toolchain install: <id> failed: <reason>`).
  It carries the started program's own standard output and standard error,
  so its breaks are the captured program's and not this crate's.
- `src/shadow_notice.rs` builds the line after mpm's `--version`
  (line 206) and the section after mpm's `--help` (lines 226 to 234),
  and both go to standard output through the same `report` writer.
  The section is a report of several lines and is written as one text with real line ends.

Written into a file, and no printer's business:
`src/toolchain/tool_env.rs`, `src/toolchain/lock.rs`,
`src/toolchain/plan_insert.rs`, `src/toolchain/the_programs_a_finished_install_recorded.rs`,
`src/toolchain/worktrees/the_locks_this_tool_has_read.rs`,
`src/toolchain/the_units_that_start_the_pass.rs`,
`src/toolchain/archive_staging/the_completion_marker.rs`
and the record writers beside them.
A file's line ends are the file's, and no person reads them on a terminal.

## What the terminal showed before this round

Every capture is of the release build of this tree, started with `env --ignore-environment`
and a throwaway `HOME`, from a fixture folder.

- The plan and lock disagreement,
  `mpm-shadow list --global` on a plan that names a row the lock lacks
  (`npm:left-pad`, in a copy of this repository's own plan and lock):
  one line and 277 bytes of standard error,
  status 1.
  The two characters `\` and `n` stand where the parts were meant to break.
- The nesting refusal at the limit (4),
  `mpm installed` with `MPM_SHADOW_NESTING=4`:
  seven lines, status 126.
  The shim's mend of issue 6882 stands, and no test held it (L5).
- A start failure at nesting depth one,
  a real `mpm` whose first line names a missing interpreter,
  with `MPM_SHADOW_NESTING=1`:
  nine lines, status 126,
  and the `nesting:` line stands after the `cause:` line rather than beside the `stage:` line it describes (L2).

## What this round changes

- `src/toolchain/error.rs`: `ToolchainError` carries its parts,
  one per line, as the shim's refusals have since issue 6882.
  `config`, `drift` and `failure` still take one text and make a refusal of one part;
  `config_lines`, `drift_lines` and `failure_lines` take the parts;
  `text()` joins them, which is what `Display` prints;
  and `the_lines_a_reader_reads` puts the program's name in front of the first part, for the writer.
- The four builders above come back as their parts.
- The five places a `ToolchainError` reaches standard error
  (`src/toolchain/commands/what_every_verb_prints.rs` and four in
  `src/toolchain/prune_cargo/the_prune_command.rs`) hand those parts to `notices::say_lines`,
  which is the writer the shim's refusals leave by:
  each line goes through the sentence rule on its own,
  so a line break inside a path is still shown as `\n` and never ends a line.
- `src/start_failure.rs`: the nesting note is pushed before the cause,
  so it stands beside the stage it describes (L2).
- `README.md`: the sentences that described the nesting refusal as one line say what the program prints (L4),
  and the bullet on a notice of several lines names the toolchain refusal and `say_the_refusal`.
- Controls at the built program hold the lines, red before the mend and green after.

## The shape the type carries

`ToolchainError` holds `lines: Vec<String>`.
`config`, `drift` and `failure` still take one text and make a refusal of one part,
which is what every call site but the four builders keeps;
the new `config_lines`, `drift_lines` and `failure_lines` take the parts.
`text()` joins them, and that is what `Display` prints,
so a refusal a caller must hold inside one sentence of its own still reads as one text.

Two builders restate a refusal: `adding_the_copy_this_build_cannot_publish` in
`src/toolchain/install_archive/a_failed_download_names_the_copy_it_cannot_publish.rs`
and `after_removing` in `src/toolchain/prune_cargo/what_a_failed_run_says_it_removed.rs`.
Both join their clause to the refusal's last part,
where the text form would have put it,
and keep every part before it,
so a restated refusal is still its parts.
The sites that read a refusal into a longer sentence of their own call `text()`,
and no site builds the struct literally,
so the parts are the only thing the type holds.

## The controls

Program-level, each on the built binary:

- `tests/toolchain.rs`,
  `the_plan_and_lock_disagreement_refusal_prints_its_parts_as_lines`:
  the refusal's standard error is compared with the exact parts, one per line,
  at the repository scope and at the machine-global scope L1 met,
  and no part holds the two characters `\` and `n`.
- `tests/shim/a_start_that_fails_and_the_nesting_bound.rs`,
  `a_shadow_nested_to_the_limit_refuses_to_start_another_program`:
  it now counts and splits the refusal's lines,
  expecting one line per part and one per `mpm` the lookup read.
- `tests/shim/a_start_that_fails_and_the_nesting_bound.rs`,
  `a_start_failure_at_nesting_depth_one_puts_the_nesting_note_beside_the_stage`:
  the line after `stage:` is the `nesting:` note and the `cause:` line comes after it.

Builder-level:

- `src/toolchain/error_tests.rs` holds the parts of a refusal built of parts,
  the name in front of the first part alone,
  and a part that carries a path's own line break as one part.
