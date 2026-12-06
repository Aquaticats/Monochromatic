# What a capped run of `du`, `tree`, `tokei` and `cloc` did with each remedy its stop line names

Unapproved and non-final:
the owner declares completion.

Written by the round that ran the four,
in a worktree of its own,
with a `HOME`,
a `PATH` and a `TMPDIR` of its own for every run.
The round that left this open merged on 2026-11-30 and said its rows for these four rested on help text alone;
this is the run of each that fills that gap.
Nothing here is a comment on an issue:
the round posted none.

## What was run, and where

- The shadow was built with `mise run //package/search-shadow/cli:build` from this branch,
  and linked with `search-shadow link` into a folder of the round's.
  It named itself `search-shadow 0.2.3-alpha.3, a shadow of rg, grep, ...` when the measurements were taken,
  and `0.2.3-alpha.4` once `main`'s version bump was merged in;
  the stop lines below are those of the runs,
  and a `du` run repeated from the later build printed the same line,
  its `du` row unchanged.
- `du` is the one of the four this workstation has:
  `/usr/bin/du`,
  GNU coreutils 9.12.
- `tree` (2.3.2),
  `tokei` (15.0.0) and `cloc` (2.10) are not on this workstation.
  They ran inside a container of the round's own,
  `search-shadow-remedies-2026-12-01T0430-0500`,
  started from `localhost/monochromatic/search-shadow-test:latest`
  (image id `bd3c4f01ed21d09d1fac795894a1ea1bb35abca9eba3b77270b8c8159fc4449e`,
  the image this package's `Containerfile` builds),
  with `--cpus 2`,
  `--memory 2g`,
  `--pids-limit 256`,
  `--blkio-weight 10` and `--network=none`,
  and the round's `search-shadow` copied in with `podman cp`.
  The fixture was copied in with `tar | podman exec tar --extract`,
  no mount.
  Nothing was installed on this workstation.
- The fixture:
  ten chains of 900 folders,
  each chain ending in a `vendor` folder of 330 Rust files and a `kept` folder of 110 Python files:
  9,030 folders and 4,400 files,
  82,332 KiB on disk.
  Its builder is `tests/ways_to_read_less_measured/make_the_deep_forest_fixture.ts` in the branch.
- Every capped run went through a shadow link named for the tool,
  so its standard output was a pipe and the cap was on;
  every remedy was then the same request with the option the line names added.

## `du`

The capped run,
kept whole in the round's measurement log:

```text
search-shadow: stopped `du <forest>` after 8388608 bytes of output (the shadow's output cap, named `limit=output-cap`, exit status 124). Everything the real tool printed past that cap was dropped, so the output above is only its beginning, and its last line may be cut. To read less, narrow the request: a narrower path, and whatever that tool's own `--help` offers: `-d/--max-depth=N` prints fewer totals, and `-s/--summarize` prints one total per argument. To read all of it, run the real tool itself, whose path is /usr/bin/du; count the whole answer first, as `/usr/bin/du ... | wc --bytes`, and send it to a file only if there is room for that many bytes, because the run this cap answers filled a 16 GiB disk. An output a terminal shows is never capped.
```

- the whole answer,
  from `/usr/bin/du <forest>`:
  13,617,413 bytes in 9,031 lines,
  so the cap kept 8,388,608 of them,
  61.60 percent;
- `du --max-depth=2 <forest>`:
  3,283 bytes in 21 lines,
  0.02 percent of the whole answer;
- `du --summarize <forest>`:
  153 bytes in one line;
- `du -d 1 <forest>`,
  the short spelling:
  1,703 bytes in 11 lines.

Both named options narrow the answer,
and both end 0 through the shadow with no stop line.
`du`'s row holds as it stands.
## `tree`

The capped run,
kept whole in the round's measurement log:

```text
search-shadow: stopped `tree <forest>` after 8388608 bytes of output (the shadow's output cap, named `limit=output-cap`, exit status 124). Everything the real tool printed past that cap was dropped, so the output above is only its beginning, and its last line may be cut. To read less, narrow the request: a narrower path, and whatever that tool's own `--help` offers: `-L LEVEL` descends fewer levels, and `--filelimit N` does not descend folders holding more than N files. To read all of it, run the real tool itself, whose path is /usr/sbin/tree; count the whole answer first, as `/usr/sbin/tree ... | wc --bytes`, and send it to a file only if there is room for that many bytes, because the run this cap answers filled a 16 GiB disk. An output a terminal shows is never capped.
```

- the whole answer,
  from `/usr/sbin/tree <forest>`:
  33,046,996 bytes in 13,433 lines,
  so the cap kept 8,388,608 of them,
  25.38 percent;
- `tree -L 2 <forest>`:
  221 bytes in 23 lines;
- `tree --filelimit 3 <forest>`:
  87 bytes in 3 lines,
  and the three lines are the whole of it:

  ```text
  /fixture/forest  [10 entries exceeds filelimit, not opening dir]

  1 directory, 0 files
  ```

**The row was corrected.**
`--filelimit N` does not filter the walk and does not count files:
it stops at the first folder between the command line and the rest that holds more than N entries,
and it answers the command line and the folders above it.
On a tree whose top folder holds ten entries it therefore answers one line,
which is narrower than the cap but useless to the reader the line is for.
`tree`'s own notice says "entries" where the help says "files";
the run says the notice is right.
The row now reads,
copied from `src/output_cap/ways_to_read_less.rs`:

```text
`-L LEVEL` descends fewer levels, and `--filelimit N` stops at a folder holding more than N entries, which only a depth that leaves that folder out of the walk keeps from being the first one
```

## `tokei`

`tokei` is the one of the four whose table output cannot pass the cap:
its rows are 80 characters wide whatever the path,
so `tokei --files <forest>` printed 358,432 bytes,
and `tokei <forest>` printed 1,300.
The capped run is the machine format `--output json --files`,
which prints each file's whole path.
Its stop line,
kept whole in the round's measurement log,
names all three options of the row.

- the whole answer,
  from `/usr/sbin/tokei --output json --files <forest>`:
  26,158,303 bytes,
  so the cap kept 8,388,608 of them,
  32.07 percent;
- `--exclude vendor`:
  6,536,401 bytes,
  24.99 percent of the whole answer,
  ending 0 through the shadow with no stop line;
- `--types Rust`:
  19,621,997 bytes,
  75.01 percent:
  it counts one language where the fixture holds two,
  and what it leaves is still past the cap,
  so the shadow stopped this run again;
- `--compact`:
  26,158,303 bytes,
  byte for byte the whole answer,
  and `tokei --files <forest>` printed 358,432 bytes with and without it.

`-C` does shorten the language table,
by one line per embedded language,
which a table of one HTML page with a script showed:

```text
 HTML                      1            9            9            0            0
 |- JavaScript             1            9            9            0            0
 (Total)                               18           18            0            0
```

and,
with `-C`,
one line for HTML and no `|- JavaScript` row.
Every `tokei` answer that reaches the cap is a per-file or machine-format one,
so `-C` is not a way to read less of it.

**The row was corrected.**
It now reads:

```text
`-e/--exclude PATTERN` and `-t/--types LANG` count fewer files or languages in any output, and `-C/--compact` shortens only the table, by one line per language
```

A capped `tokei` run also prints one line of its own after the shadow's:

```text
thread 'main' panicked at library/std/src/io/stdio.rs:1166:9:
failed printing to stdout: Broken pipe (os error 32)
```

because `tokei` writes again after the cap has closed its pipe.
Standard error is not capped,
so a reader sees it.

Note of 2026-12-06T10:58:16-05:00:
that last sentence describes the release that ran on 2026-12-01.
Since `0.2.3-alpha.5` standard error is capped on its own,
at 8,388,608 bytes,
and both pipes close once either stream passes that cap,
so a line a tool writes on standard error after that closure is not passed on.
The measurement is in the release read of `0.2.3-alpha.5`,
[its case `e1` and its L2](second-pass-read-of-0.2.3-alpha.5-of-2026-12-06.md):
a stand-in that wrote 9 MiB to standard error ended with status 124 and 8,389,909 bytes on `0.2.3-alpha.5`,
where `0.2.3-alpha.4` passed all 9,437,184 bytes and ended 0;
[the tool-by-tool page](what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md)
states the cap as it stands and holds no stop line of either release.

## `cloc`

The capped run,
kept whole in the round's measurement log:

```text
search-shadow: stopped `cloc --by-file <forest>` after 8388608 bytes of output (the shadow's output cap, named `limit=output-cap`, exit status 124). Everything the real tool printed past that cap was dropped, so the output above is only its beginning, and its last line may be cut. To read less, narrow the request: a narrower path, and whatever that tool's own `--help` offers: `--exclude-dir=D1,D2` and `--exclude-ext=EXT` count fewer files, and `--quiet` drops the progress lines. To read all of it, run the real tool itself, whose path is /usr/sbin/cloc; count the whole answer first, as `/usr/sbin/cloc ... | wc --bytes`, and send it to a file only if there is room for that many bytes, because the run this cap answers filled a 16 GiB disk. An output a terminal shows is never capped.
```

- the whole answer,
  from `/usr/sbin/cloc --by-file <forest>`:
  13,037,428 bytes in 4,407 lines,
  so the cap kept 8,388,608 of them,
  64.34 percent
  (`cloc` writes its own elapsed time into its first line,
  so its count moves by a byte or two between runs;
  the branch's table holds 13,037,427 for its own run);
- `--exclude-dir=vendor`:
  3,270,516 bytes,
  25.09 percent;
- `--exclude-ext=rs`:
  3,270,515 bytes,
  25.09 percent;
- `--quiet`:
  13,037,428 bytes,
  byte for byte the whole answer,
  and the shadow stopped that run again.

`cloc` was found to write no progress line at all until its first run without `--quiet` was repeated through a
pseudo-terminal,
where the same command printed its progress lines:
`     100 files ... 4400 files. 4400 text files.`,
`classified 4400 files`,
`Duplicate file check 4400 files (6 known unique)`,
`Counting:  100 ...`,
13,043,364 bytes with them and 13,041,835 without,
and both went to standard error.

**The row was corrected.**
It now reads:

```text
`--exclude-dir=D1,D2` and `--exclude-ext=EXT` count fewer files, and `--quiet` drops the progress lines only when the output is a terminal, which the cap never sees
```

## What the round changed in the branch

- `863f9bdd42`:
  three tests that ask the built line for the word only the measured behaviour supports,
  shown red against the rows as they stood
  (`--filelimit` where it stops,
  `--compact` shortening only the table,
  `--quiet` and the terminal).
- `359f330de5`:
  the three corrected rows,
  the measured table `tests/ways_to_read_less_measured/table.json`,
  the generator that takes it again,
  the builder of the fixture,
  and `src/output_cap/ways_to_read_less_measured_tests.rs`,
  shown red against the `-C` wording as it stood and green after.
- The package doc that backs the rows was renamed to
  `doc/what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md`
  and holds the four measured sections above,
  and the package README points at it.

## What was not verified, and why

- **A `tree` remedy that bounds the answer without being useless.**
  `--filelimit` on a tree whose top folder is wide answers one line,
  and nothing in `tree --help` bounds how many lines a walk prints otherwise.
  The row says so;
  no option was found that does better.
- **A `tokei` table answer that passes the cap.**
  Reaching it with 80-character rows needs about 105,000 files;
  the machine format was used instead,
  and the doc says so.
- **A `cloc --quiet` answer through the cap.**
  The option drops lines that exist only on a terminal,
  so there is no capped run it can shorten;
  what it drops was measured through a pseudo-terminal instead.
- **The other thirteen shadowed names under the cap.**
  This round ran the four it was given.
- **`monochromatic-lint`'s `rust/avoidable-closure` rule inside a capped scope.**
  It failed there with `dylint-link` and the line `Error: environment variable not found: RUSTUP_TOOLCHAIN`,
  the same failure the round of 2026-11-30 recorded
  (`doc/troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md`);
  the same command outside a scope reported no finding.

## What was not run, and why

- `mise run //package/search-shadow/cli:test:container`
  and any `podman build`:
  the checks this round added are read by the crate's own test suite,
  and a container build needs the network the image already had.
- No release,
  no workflow dispatch,
  no mutation campaign.

## The tasks this round ran, and what their output said

- `mise run //package/search-shadow/cli:build`:
  `Finished \`release\` profile [optimized] target(s)`,
  and the binary named itself and the seventeen tools it shadows.
- `mise run //package/search-shadow/cli:lint`:
  `Finished \`dev\` profile [unoptimized + partial debuginfo] target(s)`,
  with no warning.
- `mise run //package/search-shadow/cli:lint:clippy`:
  the same release `Finished` line,
  with `--deny warnings`,
  and nothing denied.
- `mise run //package/search-shadow/cli:test`:
  `Summary [   4.873s] 264 tests run: 264 passed, 0 skipped`,
  across 9 test binaries,
  as its own line `Starting 264 tests across 9 binaries` said.
  The crate's lib suite `monochromatic-search-shadow` holds the names below.
  The round's new names,
  read from that output,
  are:
  `output_cap::ways_to_read_less::measured_tests::each_whole_tree_reader_has_a_capped_run_in_the_table`,
  `output_cap::ways_to_read_less::measured_tests::every_option_a_whole_tree_row_names_was_measured_and_narrows_the_answer`,
  `output_cap::ways_to_read_less::measured_tests::the_version_the_table_names_is_the_installed_one`,
  `output_cap::what_a_stopped_or_failed_run_prints::tests::the_stopped_line_says_where_the_filelimit_stops_the_walk`,
  `output_cap::what_a_stopped_or_failed_run_prints::tests::the_stopped_line_says_compact_shortens_only_the_table`,
  and `output_cap::what_a_stopped_or_failed_run_prints::tests::the_stopped_line_says_quiet_drops_lines_the_cap_never_sees`.

This round's work rests on `main` at `2536c809fc`,
the merge of `refactor/search-shadow-cli-the-policy-file-comes-under-the-linters-line-bound-split-by-what-its-parts-decide`
(committed 2026-12-01T05:09:35-05:00),
which was merged into the branch as `1d0f04e07d`,
and the tasks above were re-run on it.
Before the round's first commit the branch also took `main` at `5ac217d8ba`
(`chore(git-policy/cli): release 0.6.1-alpha.59: ...`) as a fast-forward,
after `main` had moved the crate to `0.2.3-alpha.4`.

## What this round chose that its brief did not decide

- **One fixture for all four tools instead of one per tool.**
  Way not taken:
  a small folder per tool,
  which cannot reach an 8 MiB answer for any of the four without a shape built for it anyway.
  Cost of the one fixture:
  9,030 folders and 4,400 files,
  82,332 KiB,
  and 900 levels of depth to make `du` and `cloc` print long lines.
- **The capped `tokei` run is `--output json --files`.**
  Way not taken:
  `tokei --files` over about 105,000 files,
  whose 80-character rows are the only way the plain table reaches the cap.
  Cost of the machine format:
  a reader of this record has to know that `tokei`'s table cannot reach the cap,
  which the doc says;
  the benefit is a fixture a person can rebuild in a second.
- **The measured table is committed beside a generator and a fixture builder.**
  Way not taken:
  four hand-written assertions on the rows' wording.
  Cost:
  300 lines of data and two scripts more than the assertions;
  the benefit is that every number a row is held against is in the repository,
  re-derivable,
  and named with the command that took it.
- **The two rows that narrow nothing keep the option,
  with the reason it narrows nothing.**
  Way not taken:
  drop `-C/--compact` and `--quiet` from the rows altogether.
  Cost:
  a longer sentence for each;
  the benefit is that a reader who knows the option learns from the line itself why it does not help,
  instead of trying it.
- **The package doc was renamed** to `what-each-shadowed-tool-offers-to-print-less-and-what-a-capped-run-showed.md`,
  because it now holds the runs as well as the help text.
  Way not taken:
  a second doc for the runs,
  which splits the backing of one table over two files.

## The state of the round

- No process,
  unit,
  container or guest of this round is left:
  the container `search-shadow-remedies-2026-12-01T0430-0500` was removed with `podman rm --force`,
  and `podman ps --all` and `systemctl --user list-units` name nothing of this round's.
- The work is unapproved and non-final:
  the owner declares completion.
