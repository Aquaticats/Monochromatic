# The findings of the second-pass read of `search-shadow` 0.2.3-alpha.2: checked, filed and briefed

Unapproved and non-final.
Written by a round that checks,
files and writes briefs,
and changes no code.
Checked against `main` in this round's worktree on 2026-11-30.
The crate is unchanged since the release commit:
`git diff 92d5099fb9 HEAD -- package/search-shadow/cli` is empty.
The review is the one at `/home/user/temp/agent/search-shadow-alpha-2-release-read-2026-11-30/keep/review.md`
(505 lines,
a reader on Claude Sonnet,
so a second pass and not an independent review).
Every count below is measured by the command beside it,
and every quoted review sentence was checked to hold no host name,
address,
account name or folder of the home folder that is not this project's.

## How each finding was checked

Three ways,
in this order:
the lines the review cites,
read in this worktree;
one cheap command where one settles it;
and a search of the issue tracker for work already filed
(`gh issue list --search '<words> in:title,body' --state all`,
and `--search 'shadow in:title'`).
No test suite and no build of the crate was run.

The commands run against the installed shadow (`monochromatic-search-shadow 0.2.3-alpha.2`) in a fixture folder of
this round's own,
with its own `HOME` and `XDG_RUNTIME_DIR` and a `PATH` built for each case:
a folder of links to the installed program,
a folder holding the bad program,
then `/usr/bin:/bin`.
The shadow's own links come first,
as `search-shadow link` installs them,
and the real tool lookup finds the bad program behind them.
Each probe ran under `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax=256`,
`IOWeight=1` and `RuntimeMaxSec`.

## Per finding

### Finding 1 (High): `egrep` and `fgrep` never run through the shadow

**Holds.**
Shown by a run:
with the real `egrep` (GNU's four-line script ending `exec grep -E "$@"`) behind the shadow's `grep` link,
`egrep needle a.txt` prints GNU's obsolescence warning and then
`monochromatic-search-shadow 0.2.3-alpha.2: stopped at once, ... as the real `grep` ...` and exits 2,
where the direct run prints the match and exits 0;
`fgrep` the same;
`egrep --version` prints the stop line and the announcement and exits 2;
`grep` through the shadow exits 0.
The lines that decide:
`src/shim.rs:166` (the arrival check),
`src/shadow_identity/arrival_marker.rs:136-146` (`is_meant_for`,
which compares only the process number and birth time) and `src/launch.rs:118` (`mark_start`,
which writes no tool name).
No issue covered it before this round.
Filed as **#6769**.
Brief:
`6769-egrep-and-fgrep-run-through-the-shadow.brief.txt`.

### Finding 2 (High): `rg -f - PATH` and `rg --in - PATTERN` are refused with a wrong explanation

**Holds.**
Shown by a run:
`printf 'needle\n' | rg -f - a.txt`,
`--file=- a.txt`,
`--file - a.txt`,
`-f- a.txt` and `printf 'a.txt\n' | rg --in - needle` all print the match and exit 0 with the real `rg` (`/usr/bin/rg`,
ripgrep 16.0.0) and all end with the pipe refusal and status 2 through the shadow;
`--in=-` passes,
so the spelling decides.
The lines that decide:
`src/policy.rs:231-379` (`describe_walk` sets `pattern_from_flag` for `-f`/`--file` and never reads the value;
`--in`/`--in0` are unknown) and `:422-433` (`pipe_would_be_ignored`).
Filed as **#6770**.
Brief:
`6770-the-pipe-refusal-reads-ripgreps-flag-values.brief.txt`,
together with finding 3.

### Finding 3 (Medium): value flags missing from the lists give false refusals and a missed refusal

**Holds.**
Shown by runs:
`printf x | rg -G '*.txt' needle` and `printf x | rg --max-bytes 10000 needle` print nothing and exit 1 for the real `rg` and are refused with status 2 through the shadow;
at a repository root `rg --hidden needle` is refused with status 2 and `rg --hidden --max-bytes 100000 needle` runs and prints the matches in hidden files with status 0.
`rg -G '*.md' needle` runs,
so ripgrep has the flag;
`rg --generate man` holds `-G GLOB`,
`--glob-not=GLOB`,
`--max-bytes`,
`--hostname-bin`,
`--in` and `--in0`.
The lines that decide:
`src/policy.rs:81-115` (`VALUE_LONG_FLAGS`),
`:128` (`VALUE_SHORT_LETTERS`,
`"ABCEMTdefgjmrt"`) and `:352-362`.
Filed as **#6771**,
and briefed together with finding 2 because both are one rewrite of how `describe_walk` reads a flag's value.

### Finding 4 (Medium): links in other worktrees dangle after this upgrade

**Holds.**
Shown by the lines and by a measurement,
not by the review's own count:
`src/cli.rs:155` (`env::current_exe()`) and `src/link.rs:220` (`symlink(executable, &link_path)`).
Measured on 2026-11-30 with a loop over `find .claude/worktrees -maxdepth 3 -type d -name search-shadow-bin` and `test -e` on every entry:
52 such folders,
416 links,
128 dangling,
all naming a `0.2.3-alpha.1` folder that is gone;
the main checkout's 8 links name `0.2.3-alpha.2` and resolve.
With one such worktree's folder first on `PATH`,
`command -v rg` answered `.cache/toolchain-bin/rg` and `rg --version` answered `ripgrep 16.0.0`,
so a search there runs unshadowed,
as the review inferred and did not run.
The review's own count (37 worktrees,
296 links) was the machine's state when it read;
this round measured the state above.
Filed as **#6772**.
Brief:
`6772-links-survive-an-upgrade.brief.txt`.

### Finding 5 (Medium): a corrupt ELF named like the tool ends as a shell message with status 127

**Holds.**
Shown by a run:
a file of the ELF magic followed by garbage,
named `grep` and executable,
behind the shadow,
makes a search end with `/bin/sh: /proc/self/fd/3: No such file or directory` and status 127;
`bash` running the same file says `cannot execute binary file: Exec format error` and exits 126;
the shadow's spawn path (a lone `grep --version`) prints `search-shadow: could not start <path>: Exec format error (os error 8)` and exits 126.
The lines that decide:
`src/launch.rs:128` (`command.exec()`),
`src/shadow_identity/vetted_program.rs:186` and `:207-219` (the start through `/proc/self/fd/<n>`).
Filed as **#6773**.
Brief:
`6773-a-failed-start-says-its-cause.brief.txt`,
together with finding 11:
the exec path must produce the crate's line before any sentence about that line can be checked.

### Finding 6 (Medium): a file with an execute bit the user cannot use stops the search

**Holds.**
Shown by runs:
a copy of `grep` of mode `011` behind the shadow ends the search with
`search-shadow: could not start <path>: Permission denied (os error 13)` and status 126,
where `bash -c 'grep needle a.txt'` and `env grep needle a.txt` with the same `PATH` print the match and exit 0;
mode `411` behaves the same.
The line that decides:
`src/real_binary.rs:127`,
`(metadata.permissions().mode() & EXECUTE_BITS) != 0`.
Filed as **#6774**.
Brief:
`6774-a-tool-the-caller-cannot-execute-is-skipped.brief.txt`.

### Finding 7 (Medium): a `PATH` that is not valid text, or is unset, ends as "no real tool found"

**Holds**,
on the half a shell settles;
the unset half is weaker.
Shown by runs:
with a `PATH` entry holding byte `0xFF` first and the shadow's links after it,
`bash -c 'grep needle a.txt'` prints the match and exits 0,
and the shadow prints `search-shadow: no real `grep` found on PATH (the shadow links themselves are skipped). Install `grep` or fix PATH.` and exits 127.
With `PATH` unset,
`env -i ... env grep needle a.txt` prints the match and exits 0 through `execvp`'s default path,
while the shadow answers that no tool is installed with status 127;
a shell with `PATH` unset finds nothing either,
so that half is a wording fix,
not a search that is lost,
and the issue says so.
The lines that decide:
`src/shim.rs:179` and `src/cli.rs:173` (`env::var("PATH").unwrap_or_default()`),
`src/real_binary.rs:164` (`split(':')`).
Filed as **#6775**.
Brief:
`6775-reads-path-as-the-shell-reads-it.brief.txt`.

### Finding 8 (Medium): the README says the shadow caps its own output

**Holds.**
Shown by a run and by a search:
a tree of 100 files holding 20,000 matching lines,
with no `.git`,
prints 20,000 lines and 485,000 bytes through the shadow and through the real `rg`,
and `rg --hidden needle` there exits 0;
`package/search-shadow/cli/README.md:316` says `So the shadow caps its own output`,
and no file of `src/` or `tests/` measures,
limits or truncates output,
the launch being `Command::exec` at `src/launch.rs:128`.
The section's citation holds:
issue 3474's closing question was moved to the owner questions on 2026-11-09 and answered at 2026-11-10T08:23:02-05:00 with "Cap its output (Recommended)",
and the answer was given its home in the README by commit `cc9f941429` on 2026-11-19.
Filed as **#6776**.
Brief:
`6776-the-readme-says-what-the-output-answer-delivers.brief.txt`.

### Finding 9 (Low): the real tool gets its full path as `argv[0]`

**Holds.**
Shown by runs:
`grep needle no-such-file` prints `grep: no-such-file: No such file or directory` directly and `/usr/bin/grep: no-such-file: ...` through the shadow,
both with status 2;
`du --help` prints `Usage: du [OPTION]... [FILE]...` directly and `Usage: /usr/bin/du ...` through the shadow.
The line that decides:
`src/shadow_identity/vetted_program.rs:215`,
`command.arg0(&self.spelled)`.
Filed as **#6779**.
Brief:
`6779-the-real-tool-names-itself-as-typed.brief.txt`.

### Finding 10 (Low): the wide-walk refusals read the command line only

**Holds**,
and the `bfs` half is a real bypass outside a repository root.
Shown by runs with a stand-in `bfs` that prints its words,
in a folder that is not a repository root:
`bfs / -name x` is refused with `Walking the whole filesystem (from `/`) ...`,
and `bfs -S dfs / -name x`,
`bfs -j 2 / -name x` and `bfs -f / -name x` all run (the stand-in prints them),
while at a repository root the same three are refused with `Walking a whole repository (from `.`) ...`,
a start point the command does not have.
With a file holding `--hidden` and `--no-ignore` named by `RIPGREP_CONFIG_PATH`,
`rg needle` at a repository root lists every file and exits 0,
where the same flags on the command line are refused with status 2.
The lines that decide:
`src/policy_find.rs:50` (`LEADING_FLAGS`) and `find_start_points`;
`src/policy.rs` reads `arguments` only.
The `bfs` manual was fetched,
not recalled:
`bfs(1)` of 2026-11-11 lists `-S bfs|dfs|ids|eds`,
`-jN` and `-f PATH` among the flags.
`bfs` itself is not installed here,
so the stand-in shows this crate's decision and nothing about `bfs`'s own behaviour.
Filed as **#6780**.
Brief:
`6780-the-wide-walk-refusals-read-beyond-the-first-tokens.brief.txt`.

### Finding 11 (Low): the refused-start line never says what to type, and misleads when the file exists

**Holds.**
Shown by a run:
a 27-byte script named `grep` whose interpreter is `/nonexistent/interpreter`,
behind the shadow,
ends with `search-shadow: could not start <path>: No such file or directory (os error 2)` and status 126,
where `bash` says `bad interpreter: No such file or directory`.
The lines that decide:
`src/refused_start.rs:40-48`,
`describe_refused_start(program, cause: &str)`,
which takes text so the error's kind is used for nothing,
and `src/shadow_identity/vetted_program.rs`,
whose comment keeps the kind for an arm this crate does not have.
Filed as **#6781**;
briefed with finding 5.

### Finding 12 (Low): the README says "of any version"; `0.2.2` carries no identity

**Holds.**
Shown by a run with the released program:
`gh release download monochromatic-search-shadow-v0.2.2 --pattern '*x86_64*'`,
its binary named `rg`,
ahead of the new links and behind them.
Both orders print the stop line and exit 2;
`readelf --string-dump=.monochromatic_shadow_identity` on the `0.2.2` binary answers that the section does not exist,
where the `0.2.3-alpha.2` binary carries it;
the `0.2.2` tag's source holds no `src/shadow_identity.rs` and no arrival marker.
The README says `of any version` at lines 95,
125,
260 and 267.
Filed as **#6782**.
Brief:
`6782-the-identity-rule-names-the-releases-it-covers.brief.txt`.

### Finding 13 (Low): `link` rewrites a non-UTF-8 directory argument and links somewhere else

**Holds.**
Shown by a run:
`search-shadow link /path/linkdir<0xFF>` printed seven `linked /path/linkdir<U+FFFD>/...` lines and exited 0,
and the listing then held `linkdir` followed by bytes `357 277 275`,
the replacement character.
The lines that decide:
`src/main.rs:86-89`,
`argument.to_string_lossy()` before `run_cli`,
where `run_shim` keeps the original `OsString` values.
Filed as **#6783**.
Brief:
`6783-link-keeps-the-bytes-of-its-directory-argument.brief.txt`.

### Finding 14 (Low): test and check gaps

**Holds**,
on all four counts,
by reading and one search.
The copied-files list is nine names (`tests/shadow_identity_copies.rs`,
`COPIED_FILES`),
so a part added to one crate alone passes.
No test in `tests/shim.rs` runs a failed start in exec mode:
`rg -n '126|could not start|EXEC_FAILED' tests/*.rs` finds only `tests/announce.rs:398-411`,
the spawn path of a lone `--version`.
`a_flags_value_is_not_a_positional` (`src/policy_tests.rs:226-232`) asserts three flags,
`--glob`,
`-g` and `-A`.
The container check's last recorded result is `search-shadow/cli` `b2b8297ff6` (test:container 44 PASS) in `doc/handover/cachyos-base-distro.md`,
of 2026-10-29,
and the check cannot pass for `egrep` and `fgrep` today:
the run above shows the shadow's standard error carries the stop line where the real tool's carries only its warning.
Filed as **#6784**.
Brief:
`6784-the-copies-check-compares-the-whole-shared-folder.brief.txt`;
the exec-mode test is the #6773 round's work,
because it is the control that round's fix rests on,
and the #6784 brief says so and leaves that test to it.

## The issues, and what each brief covers

- #6769:
  `6769-egrep-and-fgrep-run-through-the-shadow.brief.txt`
- #6770 and #6771:
  `6770-the-pipe-refusal-reads-ripgreps-flag-values.brief.txt`
- #6772:
  `6772-links-survive-an-upgrade.brief.txt`
- #6773 and #6781:
  `6773-a-failed-start-says-its-cause.brief.txt`
- #6774:
  `6774-a-tool-the-caller-cannot-execute-is-skipped.brief.txt`
- #6775:
  `6775-reads-path-as-the-shell-reads-it.brief.txt`
- #6776:
  `6776-the-readme-says-what-the-output-answer-delivers.brief.txt`
- #6779:
  `6779-the-real-tool-names-itself-as-typed.brief.txt`
- #6780:
  `6780-the-wide-walk-refusals-read-beyond-the-first-tokens.brief.txt`
- #6782:
  `6782-the-identity-rule-names-the-releases-it-covers.brief.txt`
- #6783:
  `6783-link-keeps-the-bytes-of-its-directory-argument.brief.txt`
- #6784:
  `6784-the-copies-check-compares-the-whole-folder.brief.txt`

Fourteen findings,
fourteen issues,
twelve briefs.
Three pairs are one piece of work and share a brief:
#6770 with #6771 (one rewrite of how `describe_walk` reads a flag's value),
#6773 with #6781 (the exec path must end with the crate's own line before any sentence about that line holds),
and the read's finding 14 with the exec-mode test the #6773 round writes,
which the #6784 brief leaves to it and names.

## Decisions this round made that the brief did not

- **Grouping.**
  The owner's decision is that every finding is filed and gets a round.
  This round filed one issue per finding and put
  three pairs into one brief each where one change fixes both and fixing one alone would leave the other's evidence unusable.
  The way not taken is one brief per finding:
  fourteen rounds,
  two of which would change the same function and the same file respectively
  and would each need the other's change to show their control.
  What that costs is two rounds' merge order and a shared commit for a pair.
- **Finding 8's scope.**
  The issue is filed and the brief is a docs brief:
  the README must stop claiming a cap nothing builds,
  and must record the owner's answer as unbuilt with what building it would cost.
  The way not taken is a brief that builds the cap:
  it needs a child process and a pipe,
  which the crate's own README rules out,
  so it would change the crate's design on this round's judgement rather than the owner's.
  What that costs is that the cap stays unbuilt,
  and a person reading the README learns that instead of getting the cap.
- **Where finding 4's repair belongs.**
  The brief asks for what this crate can do and puts the toolchain side to the owner in the round's report,
  because the plan's postinstall and the version folder's removal are the toolchain manager's,
  and this crate's owner has not decided
  that question.
  The way not taken is a brief that edits `toolchain.plan.jsonc`:
  it would decide another package's interface here.
- **The field label the format carries.**
  The session that started this round changed the brief format's processor-share label after the first brief was written:
  it is `PROCESSOR:` now,
  with the same value,
  in every brief here.
  A line that opens with the first three capitals of that field's older spelling and a colon is refused by the repository's
  `forbidden-strings` check (rule `ncd-reserved-shortcodes`),
  so a file that carries the older spelling is refused at commit
  and again when another round merges `main` over it.
  The way not taken is leaving the field out,
  which the launcher that sizes a round reads it for.
## What was not verified, and why

- No test suite and no build of the crate was run:
  this round checks,
  files and writes,
  and the brief that started it says so.
- `mise run //package/search-shadow/cli:test:container` was not run:
  it builds a podman image from a CachyOS base that installs packages from the network,
  which is a build of the package's checks and not a cheap command.
  The claim that it cannot pass for `egrep` and
  `fgrep` rests on the two standard errors compared by hand in the finding 1 probe,
  not on the check's own run.
- The aarch64 archive,
  the `Containerfile` image and the release workflow were not touched or run.
- No real `bfs`,
  `ugrep`,
  `ug`,
  `ag`,
  `ack`,
  `tree`,
  `ncdu`,
  `tokei` or `cloc` is installed here,
  so finding 10's `bfs` half rests on a stand-in
  and on `bfs(1)`,
  and the other names' code paths were not exercised at all.
- The `mpm-shadow` launcher with a `.launch` record was not fixtured;
  findings 4 and 12 rest on the files the code writes and on the installed tree,
  not on a launcher run.
- Whether `0.2.3-alpha.1` was removed by the toolchain manager's upgrade was not observed happening;
  the folder listing and the toolchain plan's removal behaviour are what the issue states.
- No measurement of the 0.2 ms start-up cost,
  of signals,
  or of terminal behaviour was made.
