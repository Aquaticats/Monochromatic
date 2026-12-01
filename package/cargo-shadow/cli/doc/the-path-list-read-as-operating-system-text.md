# The list of folders, read as operating-system text

Unapproved and non-final.
Written 2026-12-01 by the round for issue 6802,
on branch
`fix/cargo-shadow-cli-issue-6802-path-is-read-as-operating-system-text-and-an-entry-that-is-not-utf-8-hides-no-real-tool`,
from `main` `dd513d710f`.
The owner declares completion.

## What was wrong

`PATH` was read as text in five places of the shipped code
(`std::env::var("PATH").unwrap_or_default()`),
and `env::var` answers the same error for a value that is not valid UTF-8 as for a variable that is not set.
Both became the empty text,
so the search walked no folder at all.

Measured 2026-12-01T07:41:02-05:00 against a binary built from this branch's base,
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

## Every read of the list, and what each fed

- `src/real_binary.rs:628`,
  `find_real_cargo`:
  the install step's and the catalog CLI's search for the real `cargo`.
- `src/shim.rs:344`,
  `run_shim`:
  the shadow's own search,
  and so the line `cargo-shadow: no real cargo found on PATH` with status 127.
- `src/shim.rs:257`,
  the guard's arrival message:
  the list that message shows,
  and the files it lists.
- `src/control_group_route_discovery.rs:310`,
  `on_path`:
  whether `systemd-run` is on the list,
  which names a missing containment capability.
- `src/git_system_config_lookup.rs:156`,
  `system_config_of_git`:
  the search for the Git program whose system configuration file decides the trust base.

Each of the five was a text read.
Two other places already read the list as operating-system text
(`src/bounded_run_start.rs:211` and the shared `src/shadow_identity/arrival_stops.rs:400`,
which four crates carry byte for byte and this round did not change).

What each one changes for a person:

- `real_binary::find_real_cargo`:
  with an entry that is not text,
  the install step and the catalog CLI reported that no real `cargo` existed instead of running it.
- `shim::run_shim`:
  the shadow itself answered that no real `cargo` was on the list and ended 127,
  for a list that held one.
- `shim`'s arrival message:
  it showed the list as empty,
  so the two fixes it prints were computed from no entry.
- `control_group_route_discovery::on_path`:
  a missing `systemd-run` was reported where `systemd-run` was there,
  so a command that needs a delegated scope declined for a capability it had.
- `git_system_config_lookup`:
  the Git program was not found on the search path,
  so the trust base could not be resolved.

An unset list reached all five as an empty list,
which is a folder-less list rather than a missing one.
The two readers that already took operating-system text made "not set" and "not valid text" the same empty value,
so they answered a folder-less list as well;
the mend leaves those two files alone as the brief asks,
and the seam that reads the list for the shadow,
the install step,
the catalog CLI,
the route discovery and the Git lookup is what tells the two states apart.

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

Measured 2026-12-01T08:09:31-05:00 with the release binary built from this branch,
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

The `127` of the unset arm is the status `bash` and `env` give a program they cannot find,
measured 2026-12-01T08:10:08-05:00:
both answered `127` about a program no machine here has.
The shadow invents no default list,
because a shadow that silently searched a list of its own would run a `cargo` its caller did not name;
`bash` and `env` do invent one,
which is the difference the README's new section states.

`package/cargo-shadow/cli/README.md`,
section "The list the shadow searches,
and the entry that is not text",
is where a person reads all three shapes.

## The guard

`src/path_read_as_text_guard_tests.rs` reads the crate's own sources through `src/test_scratch/source_tree_files.rs`
and fails on every line of shipped code that reads an environment variable as text while naming the variable.
Test files,
the fixtures they share and the failpoints are not shipped code and are not read.
The guard holds no full copy of the line it forbids:
the variable's name,
the name in code and the calls it looks for are assembled from pieces.
Its own positive control,
`the_scan_sees_a_text_read_of_the_list_where_a_fixture_puts_it`,
plants one text read in a shipped source and one in a test source of a fixture folder and requires exactly one finding,
in the shipped one.

## Controls, red first

Each control is a test that fails on the code before the mend and passes after it.
The red runs put the defect back into two lines of `src/real_binary.rs` (the read as text,
and the single sentence),
added one text read to a shipped source for the guard,
rebuilt,
ran,
and restored the files from the commit.

The output of all four runs is kept beside this report in the round's records,
and quoted in the round's report:

- `tests/shim.rs`:
  `runs_the_real_tool_after_a_path_entry_that_is_not_valid_text`,
  `an_unset_path_says_that_the_variable_is_missing`,
  `an_empty_path_entry_is_skipped_on_purpose`;
- `src/real_binary_tests.rs`:
  `finds_the_tool_behind_an_entry_that_is_not_valid_text`;
- the guard:
  `every_read_of_the_list_takes_operating_system_text`.

The unit control could not be run against the pre-mend code at all:
`find_in_path` took `&str` then,
so an `OsString` holding byte `0xFF` did not compile against it.
That is the red evidence for that one,
and the end-to-end control is the one that fails with a sentence.

## What is left open

- The two files that already read the list as operating-system text
  (`src/bounded_run_start.rs` and the shared `src/shadow_identity/arrival_stops.rs`)
  turn an unset variable into an empty list,
  so they still cannot tell "not set" from "set and empty".
  Neither prints a line,
  and the brief leaves the shared file to the four crates that carry it byte for byte,
  so this round changed neither.
- The arrival message prints the list with the replacement character where an entry is not text.
  The files it lists below are read from the bytes,
  so the fix it offers does not depend on that line.
- Whether the shadow should search a default list when the variable is absent is not this issue's:
  it searches none and says so (the same answer `search-shadow` gave for issue 6775).
