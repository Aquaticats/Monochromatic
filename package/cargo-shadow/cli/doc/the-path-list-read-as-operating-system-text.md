# The list of folders, read as operating-system text

Unapproved and non-final.
Written 2026-12-01 by the round for issue 6802,
on branch
`fix/cargo-shadow-cli-issue-6802-path-is-read-as-operating-system-text-and-an-entry-that-is-not-utf-8-hides-no-real-tool`,
from `main` `dd513d710f`.
The owner declares completion.
What this record holds is what was run and what it found;
`package/cargo-shadow/cli/README.md`,
section "The list the shadow searches,
and the entry that is not text",
is where a person reads the behaviour.

## What was wrong

`PATH` was read as text in five places of the shipped code
(`std::env::var("PATH").unwrap_or_default()`),
and `env::var` answers the same error for a value that is not valid UTF-8 as for a variable that is not set.
Both became the empty text,
so the search walked no folder at all.

Measured 2026-12-01T07:41:02-05:00 against a binary built from `main` `dd513d710f`,
started under its shadowed name by its full path,
with a `PATH` whose first entry is a folder name holding byte `0xFF` and a stand-in `cargo` in the entry behind it:

```text
cargo-shadow: no real cargo found on PATH
```

and status `127`,
where the same fixture without that entry ran the stand-in with status `0`.
With the variable removed the shadow printed the same sentence,
which sends a reader to repair a list that is not there.

The same three shapes for the two programs a person compares a shadow with,
measured 2026-12-01T07:49:53-05:00 with bash 5.3.20 and coreutils 9.12:

```text
bash, first entry holding byte 0xFF:      ran the stand-in, status 0
env (execvp), the same list:              "Invalid or incomplete multibyte or wide character", status 126
bash, no PATH at all:                     found /usr/bin/cargo through a list of its own, status 0
env, no PATH at all:                      ran /usr/bin/cargo through confstr(3)'s default list, status 0
```

So `bash` skips the entry,
`execvp` refuses the whole list on it,
and both invent a default list when the variable is absent.
The shadow copies neither `execvp`'s refusal nor a shell's fallback.

## Every read of the list, before the mend

- `src/real_binary.rs:628`,
  `find_real_cargo`:
  the install step's and the catalog CLI's search for the real `cargo`.
  With an entry that is not text,
  both reported that no real `cargo` existed instead of running it.
- `src/shim.rs:344`,
  `run_shim`:
  the shadow's own search,
  and so the line `cargo-shadow: no real cargo found on PATH` with status 127.
- `src/shim.rs:257`,
  the guard's arrival message:
  the list that message shows,
  and the files it lists.
  It showed such a list as empty,
  so the two fixes it prints were computed from no entry.
- `src/control_group_route_discovery.rs:310`,
  `on_path`:
  whether `systemd-run` is on the list.
  A command that needs a delegated scope declined for a capability it had.
- `src/git_system_config_lookup.rs:156`,
  `system_config_of_git`:
  the search for the Git program whose system configuration file decides the trust base.
  It was not found on the search path,
  so the trust base could not be resolved.

Each of the five was a text read.
Two other places already read the list as operating-system text
(`src/bounded_run_start.rs:211` and the shared `src/shadow_identity/arrival_stops.rs:400`,
which four crates carry byte for byte and this round did not change).
Both turn an unset variable into an empty list,
so they still cannot tell "not set" from "set and empty";
neither prints a line,
and the brief leaves the shared file to the four crates,
so this round changed neither.

## The mend

- `src/real_binary.rs` holds the crate's one read of the list,
  `path_variable`:
  `std::env::var_os(PATH_VARIABLE)`.
  It answers `Some(value)` for a variable that is set,
  whatever bytes it holds,
  and `None` for one that is not set.
- `find_in_path` and `find_in_path_with_image` take the list as `impl AsRef<OsStr>` and split it with `std::env::split_paths`,
  so an entry whose bytes are not text is an entry like any other and the platform's separator is not re-spelled here.
- `no_real_cargo_line` words the two states:
  a list that was read and holds no real `cargo` keeps the sentence it had,
  and a variable that is not set gets its own line,
  naming the variable and saying that the shadow keeps no default path of its own.
  The install step passes `" for the install step"` and keeps its own sentence.
  The words are `concat!` pieces filled by name,
  because a line break inside a Rust string literal is a newline in the sentence.
- `src/shim.rs` reads the list once,
  searches only when there is a list,
  prints the line above,
  and hands the same list to the arrival message.
- `src/arrival.rs` takes the list as `Option<&OsStr>`,
  lists the files from the bytes,
  and says that the variable is not set rather than showing an empty list.
  Where the message prints the list itself,
  bytes that are not text show a replacement character;
  the files below it are read from the bytes.
- `src/control_group_route_discovery.rs` and `src/git_system_config_lookup.rs` read and split the list the same way.
  The Git lookup keeps its rule that an empty entry is the folder the Git runs in,
  which is what `execvp` does.
- `src/constants.rs` names the variable once,
  `PATH_VARIABLE`,
  and the two places that compared a name from the command line against the literal use it.

The lookup keeps its rule of skipping an empty entry,
which a shell and `execvp` read as the folder the command stands in:
that folder is the one a cargo command was pointed at,
and a plain file named `cargo` there would become the program that runs it.
Measured 2026-12-01T08:10:08-05:00,
with `PATH=:/usr/bin` in a folder holding an executable file named `cargo`:
`env` ran the file in the folder and ended with its status `7`,
the shadow ran the real `cargo` from `/usr/bin`,
whose rustup proxy answered its own line about a missing default toolchain.
The one case this loses is a real `cargo` reachable only through the empty entry.

## What the three shapes do now, measured

Measured 2026-12-01T09:01:30-05:00 with the release binary built from this branch,
started under its shadowed name by its full path,
with a stand-in `cargo` behind an entry holding byte `0xFF`:

```text
=== arm bad-first-entry: status 0
--- bad-first-entry standard output
stand-in real cargo ran, arguments: --version
cargo-shadow 0.1.5-alpha.29, shadowing cargo at <the fixture>/standin/cargo
--- bad-first-entry standard error

=== arm good: status 0
--- good standard output
stand-in real cargo ran, arguments: --version
cargo-shadow 0.1.5-alpha.29, shadowing cargo at <the fixture>/standin/cargo
--- good standard error

=== arm unset: status 127
--- unset standard output
--- unset standard error
cargo-shadow: PATH is not set, so there is no list of folders to search for the real cargo, and the shadow keeps no default path of its own; set PATH and run the command again
```

The same three arms were run again after the last merge of `main`,
at 2026-12-01T09:19:07-05:00,
with the same answers.
The `127` of the unset arm is the status `bash` and `env` give a program they cannot find,
measured 2026-12-01T08:10:08-05:00:
both answered `127` about a program no machine here has.
The shadow invents no default list,
because a shadow that silently searched a list of its own would run a `cargo` its caller did not name;
`bash` and `env` do invent one,
which is the difference the README states.

## The guard

`src/path_read_as_text_guard_tests.rs` reads the crate's own sources through `src/test_scratch/source_tree_files.rs`
and fails on every line of shipped code that reads an environment variable as text while naming the variable.
Test files,
the fixtures they share and the failpoints are not shipped code and are not read,
because a control may build a `PATH` as text.
The guard holds no full copy of the line it forbids:
the variable's name,
the name in code and the calls it looks for are assembled from pieces.
Its own positive control,
`the_scan_sees_a_text_read_of_the_list_where_a_fixture_puts_it`,
plants one text read in a shipped source and one in a test source of a fixture folder and requires exactly one finding,
in the shipped one.

What it does not catch,
and says so where it defines the rule:
a read whose variable name is built in a variable rather than written beside the call.
The crate names the variable once in `src/constants.rs`,
so the shapes it does catch (`"PATH"` and `PATH_VARIABLE` beside a text read) are where such a line would be written.

The three other readable shadows carry a guard of their own for the same defect,
in their `tests/` folder rather than in `src/`:
`package/pnpm-shadow/cli/tests/reads_of_path_are_operating_system_text.rs` (issue 6751) and
`package/mpm-shadow/cli/tests/no_shipped_code_reads_the_environment_as_text.rs` (issue 6803).
This crate's guard sits in `src/` as a `#[cfg(test)]` module because it reads the sources through the crate's one walk of them
(`src/test_scratch/source_tree_files.rs`,
which is a test's support in this crate),
the same way `src/one_warning_lead_tests.rs` does;
a `tests/` file cannot reach that walk.

## Controls, red first

Each control is a test that fails on the code before the mend and passes after it.
The red runs put the defect back at the crate's one seam,
`path_variable` (`env::var` answering the empty text),
removed the two-state sentence,
added one text read of the list to `src/constants.rs`,
rebuilt,
ran,
and put the two files back from copies taken first.

```text
== runs_the_real_tool_after_a_path_entry_that_is_not_valid_text
thread 'runs_the_real_tool_after_a_path_entry_that_is_not_valid_text' panicked at tests/shim.rs:439:5:
assertion `left == right` failed: the shadow did not run the stand-in behind the entry that is not text:
cargo-shadow: no real cargo found on PATH
  left: ""
 right: "fake-cargo-ran fmt --check"

== an_unset_path_says_that_the_variable_is_missing
thread 'an_unset_path_says_that_the_variable_is_missing' panicked at tests/shim.rs:474:5:
the shadow does not say the variable is missing: cargo-shadow: no real cargo found on PATH

== every_read_of_the_list_takes_operating_system_text, with one text read added
2 line(s) of this crate's shipped code read `PATH` as text, so take the list from
`crate::real_binary::path_variable` instead:
constants.rs:124: return std::env::var(PATH_VARIABLE).unwrap_or_default();
real_binary.rs:729: std::env::var(PATH_VARIABLE).unwrap_or_default(),

== the three arms against the binary carrying the defect
=== arm bad-first-entry: status 127
cargo-shadow: no real cargo found on PATH
=== arm good: status 0
=== arm unset: status 127
cargo-shadow: no real cargo found on PATH
```

Green after the mend:
the full suite below,
whose per-test lines name all five.

`src/real_binary_tests.rs::finds_the_tool_behind_an_entry_that_is_not_valid_text` has no such red run:
`find_in_path` took `&str` before the mend,
so an `OsString` holding byte `0xFF` did not compile against it.
That is its red evidence,
and the end-to-end control above is the one that fails with a sentence.

`tests/shim.rs::an_empty_path_entry_is_skipped_on_purpose` pins a rule the mend keeps;
it is a control of the rule,
not a red-before control.

## Checks

Each ran in `/home/user/Monochromatic/.claude/worktrees/pi-cargo-shadow-cli-issue-6802-path-is-read-as-operating-system-text-and-an-entry-that-is-not-utf-8-hides-no-real-tool`,
each in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.

- `mise run //package/cargo-shadow/cli:build`:
  `Finished` `release` profile,
  exit 0.
- `mise run //package/cargo-shadow/cli:lint` (`cargo check`):
  exit 0,
  no output.
- `mise run //package/cargo-shadow/cli:lint:clippy` (`cargo clippy --release --all-targets -- --deny warnings`):
  exit 0,
  no warning,
  after the last merge.
- `mise run //package/cargo-shadow/cli:test`,
  five times:
  `1331 tests run: 1331 passed, 27 skipped` before the first merge of `main`,
  `1350 tests run: 1350 passed, 27 skipped` after the first,
  `1360 tests run: 1360 passed, 27 skipped` after the second,
  and `1362 tests run: 1362 passed, 27 skipped` after the third and the fourth.
  Each run took the task's gate path (the delegated-control-group probe answered),
  so no test was left out of any total.
  The per-test lines name
  `path_read_as_text_guard_tests::the_scan_sees_a_text_read_of_the_list_where_a_fixture_puts_it`,
  `path_read_as_text_guard_tests::every_read_of_the_list_takes_operating_system_text`,
  `real_binary::real_binary_tests::finds_the_tool_behind_an_entry_that_is_not_valid_text`,
  `shim::runs_the_real_tool_after_a_path_entry_that_is_not_valid_text`,
  `shim::an_unset_path_says_that_the_variable_is_missing`,
  `shim::an_empty_path_entry_is_skipped_on_purpose` and
  `shim::a_missing_real_cargo_is_reported_with_the_not_found_code`.
- `mise run //package/cargo-shadow/cli:test:debug -- <the five names above>`:
  the red and the green runs quoted here.
- `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint` over every file this branch changed,
  from the worktree root:
  no finding on any line the branch wrote (the 184 `markdown/semantic-line-breaks-at-no-boundary` warnings it reports are on lines that were there before it),
  and one `core/processing-failure`:
  `rust/avoidable-closure could not check this package: cargo dylint exited with 1`,
  whose `dylint-link` fails inside the capped scope with `environment variable not found: RUSTUP_TOOLCHAIN`,
  so that one rule checked nothing here.
  The same failure is in the record of the round for issue 6550.
- `mise run format:monochromatic-lint -- <this branch's files>`:
  the linter's own whitespace fix,
  applied to prose.
- `cargo fmt --check` on the package:
  the tree is not clean under it before this branch either
  (`tests/never_start_another_shadow/the_arrival_marker.rs` and `tests/shadow_identity_copies.rs` differ),
  and no file this branch wrote differs.
- `pandoc --from=gfm --to=html5` over the README and this page:
  both render,
  and both were read.

## What this round did not verify, and why

- The arrival message with a list that is not text,
  at the built binary.
  The suite runs that message in full
  (`shim::an_unrecorded_launcher_that_leads_back_stops_the_second_start_at_once_and_its_message_fixes_the_problem_when_copied`),
  and the unit path takes the list as `Option<&OsStr>`,
  but no run here started the guard's stop with an entry holding byte `0xFF` and read the printed list.
  The message prints such an entry with the replacement character,
  which the code does and no measurement here shows.
- The install step's own line with an unset list at the built binary:
  the shared function is measured through the shadow's line,
  and the step's sentence differs only by its phrase.
- Windows and macOS:
  out of scope on this machine,
  and the crate refuses to build off Linux.

## What this round chose that the brief did not decide

- The one read lives in `src/real_binary.rs` (`path_variable`),
  and the variable's name in `src/constants.rs` (`PATH_VARIABLE`),
  so the crate names the variable once.
  The way not taken is five separate `var_os` calls with the literal in each:
  it would leave the guard with five shapes to know and the name in five places.
- The guard sits in `src/` as a `#[cfg(test)]` module,
  not in `tests/` as the three sibling crates' guards do,
  because it reads the sources through this crate's own walk.
  The way not taken is a `tests/` file with a walk of its own,
  which is the second walk the repository's rules avoid.
- An unset list gets its own sentence rather than a default list,
  which is what `search-shadow` chose for issue 6775:
  a shadow that searched a list of its own would run a `cargo` its caller did not name.
  The way not taken is `confstr(3)`'s default list,
  which is what `env` uses;
  it is the one case where a shadow would be more forgiving than it is now.
