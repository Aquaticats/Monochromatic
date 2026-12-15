# Second-pass read of `monochromatic-search-shadow` 0.2.3-alpha.3, read on 2026-11-30

Second pass (same vendor),
not an independent review.

Unapproved and non-final.
A Claude Sonnet reader wrote this for the session that released the version;
the session copied it here from scratch that expires,
with the account's home path written as `~` and the checkout's path as `<the checkout>`.
A round that mends a finding writes what it did under that finding's own heading and nowhere else in this file.

Unapproved and non-final.
Written by one reader on Claude Sonnet,
from the same vendor as the code's writers.
It is a second pass and says nothing an independent reviewer would not have to check again.
It changes nothing in the repository and files nothing.

Finished at 2026-11-30T18:41:17-05:00 (`date --iso-8601=seconds`).
The probe files made while reading (the ripgrep manual,
fixture programs,
a FIFO) were deleted from the scratch folder afterwards,
and the one background search a probe left was stopped;
this file is all that remains.

Where this file writes `src/policy.rs` with a line number,
it names the file as it stood at that release.
On 2026-12-01 the walk reader moved to `src/walk_reader.rs`
and the ripgrep refusals to `src/rg_refusal.rs`,
and `src/policy.rs` kept the invocation record and the choice of policy by tool name
(`doc/the-policy-file-split-by-what-its-parts-decide.md`).

## What was read

- Older tag `monochromatic-search-shadow-v0.2.3-alpha.2`:
  `92d5099fb957fa4280c79c64e97f3ee860933432`.
- Newer tag `monochromatic-search-shadow-v0.2.3-alpha.3`:
  `e36f056c841a6cd6813bf15222b1006a0ef61b4f`
  (the release commit,
  2026-11-30T23:10:07Z,
  a version bump of two lines on top of the merges).
- The five merges of `git log --first-parent` over `package/search-shadow`,
  with their own messages read whole:
  `f62a42e60d` (a candidate the caller may not execute),
  `2b8fa45c8a` (links survive an upgrade),
  `b4a0743b6f` (ripgrep's flag values),
  `7c85f16143` (`egrep` and `fgrep`),
  `f9c9ad9609` (the copies check).
- `git diff <older> <newer> -- package/search-shadow` whole (26 files,
  4296 insertions).
- As they stand at the newer tag,
  whole:
  `src/shadow_identity/arrival_marker.rs`,
  `src/shim.rs`,
  `src/link.rs`,
  `src/rg_flags.rs`,
  `src/policy.rs`,
  `src/policy_grep.rs`,
  `src/cli.rs`,
  `src/launch.rs`,
  `src/real_binary.rs`,
  `src/shadow_identity/vetted_program.rs`,
  `src/shadow_identity/launcher_chain.rs`,
  `src/stdin_kind.rs`,
  `tests/a_candidate_the_caller_may_not_execute.rs`,
  `tests/shadow_identity_copies.rs`,
  `src/rg_flags_tests.rs`,
  the package `README.md` and `mise.toml`.
  Read as a diff only (the rest of each file is unchanged prose or code this release does not touch):
  `src/announce.rs`,
  `src/lib.rs`,
  `src/priority.rs`,
  `src/shadow_identity.rs`,
  and the test files `src/policy_tests.rs`,
  `src/link_tests.rs`,
  `src/real_binary_tests.rs`,
  `src/shadow_identity_tests.rs`,
  `src/announce_tests.rs`,
  `tests/shim.rs`,
  `tests/never_start_another_shadow/the_arrival_marker.rs`.
  Not read:
  `src/policy_find.rs`,
  `src/walk_target.rs`,
  `src/refused_start.rs`,
  `src/invoked_name.rs`,
  `src/shadow_identity/elf_section.rs`,
  `same_file.rs`,
  `identity_text.rs` (none changed).
- The package has no `SPEC.md` at either tag (`git ls-tree -r` of `package/search-shadow` lists none),
  so the passages "on what each change touches" are the README's.
- The earlier release's read is recorded in
  `doc/handover/briefs-written-by-rounds-2026-11-30/pi-handover-the-findings-of-the-read-of-search-shadow-0-2-3-alpha-2-are-checked-filed-as-issues-and-briefed/triage.md`
  (fourteen findings,
  issues 6769 to 6784),
  not in the package.

## What was run, and which version answered

- `/usr/bin/rg`:
  ripgrep 16.0.0 (rev 669cb4c755).
  Its `--generate man` and `--help` were written to the scratch folder and compared with the flag vocabulary.
- The installed shadow:
  `monochromatic-search-shadow 0.2.3-alpha.2` (links in `.cache/search-shadow-bin`,
  program in `~/.local/share/monochromatic-dev/toolchain/cargo-monochromatic-search-shadow/0.2.3-alpha.2/`).
  It is not the release under read.
  Only code this release leaves byte-identical was exercised through it:
  `src/shadow_identity/vetted_program.rs` and the wide-walk gate lines of `src/policy.rs` that the diff does not move.
  Every statement about the release's own behaviour below is from reading,
  and is marked so.
- `/usr/bin/bash` 5.3.20 and `/usr/bin/env` (coreutils 9.12),
  against files built in the scratch folder,
  for the README's claims about what a shell and `execvp` do with a candidate.
- `pgrep` (procps-ng 4.0.7),
  for the process-name measurement.
- `gh` read-only:
  the release's asset list,
  and `gh issue list --search` for filed issues.
- Not run:
  the release binary,
  any build,
  any test,
  `search-shadow link`,
  anything that installs.

## Count of findings by rank

- High: 0.
- Medium: 1.
- Low: 7.

## Verdict per change

All five changes are sound at their core.
The reasons follow each change.
Two of the five carry a low gap in what they hold (the flag values,
the marker),
and the release's own evidence for the fifth is thinner than its merge message reads.

### 1. A candidate the caller may not execute is passed over (merge `f62a42e60d`, issue 6774): sound

- `src/real_binary.rs:139`:
  `let answer: libc::c_int = unsafe { libc::euidaccess(c_call_path.as_ptr(), libc::X_OK) };`
  replaces the mode test `(mode & 0o111) != 0`.
  The unsafe block is the one C call,
  over a NUL-terminated buffer the function owns,
  and a path holding a NUL answers false.
  Both release targets (`aarch64` and `x86_64`,
  `-unknown-linux-gnu`,
  from `gh release view`) have `euidaccess`.
- The lookup order is `is_file`,
  then the access check,
  then the same-file skip,
  then the identity check
  (`real_binary.rs`,
  `find_in_path`).
  A candidate that carries the shadow identity and may be executed is still skipped without being started;
  the test `skips_a_candidate_that_is_a_shadow` holds that.
- Measured with the real tools (scratch folder,
  mode `011` script,
  a good script behind it):
  `bash -c 'PATH=d1:d2; yy'` and `env PATH=d1:d2 yy` both skip the mode `011` file and print the program behind it.
  So the README's sentence on mode `011` and `411` holds.
- The README's second claim also holds for a script whose interpreter is gone:
  `env` goes on to the next program and prints it,
  and `bash` stops with `bad interpreter` and status 126.
  Two edges of that paragraph are in finding L5.
- The new test goes red for the reason it claims:
  with the old mode test the `011` candidate is chosen and the run ends with status 126,
  where the program behind it prints.
  The control `runs_the_first_candidate_the_caller_may_execute` and the guard `skips_a_candidate_that_is_a_shadow`
  each fail under one wrong implementation (skip everything,
  or skip nothing).
  The tests skip for root;
  see L5.
- Answers the earlier read's finding 6 (issue 6774) fully.

### 2. Links survive an upgrade (merge `2b8fa45c8a`, issue 6772): sound

- `src/link.rs`,
  `surviving_target`:
  walks the program's ancestors for `<ancestor>/current/<name>` and returns it only
  when `fs::canonicalize` of it equals the program's own canonical path;
  otherwise the program's own path.
  So a `current` that leads to another release is never named,
  and a program outside an install is named by its path.
- Checked against this machine's real layout:
  `…/cargo-monochromatic-search-shadow/current -> 0.2.3-alpha.2`,
  `…/0.2.3-alpha.2/search-shadow -> monochromatic-search-shadow-0.2.3-alpha.2-x86_64-unknown-linux-gnu/search-shadow`.
  The walk finds `…/cargo-monochromatic-search-shadow/current/search-shadow`,
  which resolves to the program.
  The two claims `link.rs` makes of `mpm-shadow` (`remove_older_archives` in `published_archive.rs`,
  `link_stable_programs` in `install_archive.rs`) both exist at the newer tag and say what `link.rs` says.
- The repair keeps the rule of the release before it:
  `is_a_shadow_link` still accepts a symlink that resolves to this program,
  a symlink whose target is spelled `…/search-shadow` (the dangling case),
  or one that leads to a shadow;
  anything else is left alone (`leaves_a_dangling_link_to_another_program_alone` holds the last).
  A link a person made by hand to another program is therefore not touched.
  A hand-made symlink whose target merely ends in a file named `search-shadow` is treated as this tool's own;
  that rule is the older release's (`link.rs` `is_a_shadow_link`,
  third step,
  unchanged by this diff) and is not new.
- `cli.rs` prints `repaired <link>: the program it named (<old>) is gone, … it now names <new>` for a link that
  dangled,
  and `linked …` for any other.
  The end-to-end test `a_dangling_link_from_an_older_release_is_repaired_and_then_survives_an_upgrade` runs the built
  program from a fixture `current` link,
  removes the version folder,
  and asserts the link still resolves and runs;
  it is red against the old `link_shadows(&executable)` call.
- Answers the earlier read's finding 4 (issue 6772) for every link written from now on.
  It does not and cannot repair the links already written in other checkouts:
  the earlier round measured 128 dangling links in 52 worktree folders,
  and they stay dangling until `search-shadow link` is run in each.
  The README says exactly that (section "After an install or an upgrade"),
  and the merge message leaves the question
  whether one install should repair the other checkouts' folders with the owner.

### 3. The pipe refusal and the wide-walk refusal read ripgrep's flag values (merge `b4a0743b6f`, issues 6770 and 6771): sound, with L2

- The vocabulary in `src/rg_flags.rs` was checked against `rg --generate man` of ripgrep 16.0.0 by hand,
  apart from the crate's own test:
  - Long flags:
    the manual names 152 flags besides prose `--print0`;
    the source's `KNOWN_LONG_FLAGS` holds 152;
    the two sets are equal.
  - Long flags with a value:
    39 are written `--name=VALUE` in the manual's synopses;
    the source's `VALUE_LONG_FLAGS` holds those 39 and `--maxdepth`,
    which the manual gives only as prose (the alias of `--max-depth`).
  - One-letter flags:
    the manual's synopses show 42 letters;
    `KNOWN_SHORT_LETTERS` holds the same 42.
    The 15 that take a value (`A B C d E e f G g j M m r T t`) equal `VALUE_SHORT_LETTERS`.
- Every spelling of the earlier read's findings 2 and 3 goes through `describe_walk` as the earlier runs intended:
  `-f - a.txt`,
  `--file=- a.txt`,
  `--file - a.txt`,
  `-f- a.txt`,
  `--in - needle`,
  `--in0 - needle` set `stdin_marker_named`,
  so no pipe refusal;
  `-G '*.txt' needle`,
  `--max-bytes 10000 needle`,
  `--glob-not '*.txt' needle`,
  `--hostname-bin X needle` have their value skipped,
  so no path is counted;
  `--hidden --max-bytes 100000 needle` has one positional (the pattern),
  so at a repository root it is refused.
  (From reading `policy.rs:248-445` (`describe_walk`),
  not run against the release.)
- ripgrep's own behaviour for `--in` was run:
  `rg --in paths.txt needle` searches the listed files;
  with a pipe beside it,
  the pipe lines are dropped (so the new refusal is right);
  `rg --in paths.txt` alone is an error "requires at least one pattern",
  so the file's paths are not taken as a pattern;
  `rg --in empty.txt needle` is an error "requires at least one path",
  so `paths_from_a_flag` may over-count when the list is empty,
  which only declines a refusal.
- The decline rule (`unknown_flag_seen`) is safe in the direction that matters here:
  with the ripgrep this vocabulary was taken from,
  an unknown flag is an error before any walk,
  so the real tool decides and walks nothing.
- No argument is rewritten,
  reordered or dropped on the way to ripgrep:
  `launch.rs` and `announce.rs` pass the original `OsString` list (`command.args(arguments)`),
  and the policy reads lossy copies and only decides.
  So there is no path in this release by which a search returns the wrong lines.
- Tests:
  the four manual-comparison tests (`rg_flags_tests.rs`) are strong where they run
  (set equality both ways,
  value or switch,
  letter by letter);
  the new refusal tests have red cases against the old lists.
  See L5 for the skip branch.

### 4. `egrep` and `fgrep` run through the shadow (merge `7c85f16143`, issue 6769): sound for exec hand-offs, with L3 and L4

- The rule (`arrival_marker.rs:330-360`,
  `arrival_stop`):
  an arrival meant for this process stops when the marker holds no tool name (`NoToolName`),
  when it holds this shadow's own name (`SameTool`),
  or when its count is 8 or more
  (`TooManyHops`);
  otherwise the shadow runs.
  `shim.rs` keeps `in_a_chain` and skips the announcement when the arrival passed,
  so one `egrep --version` adds one line.
- Traced by hand for GNU's `egrep` (`exec grep -E "$@"`),
  for exec start and for the announced spawn start:
  exec start:
  the shadow `egrep` execs the script,
  the script execs the `grep` link in the same process,
  and `is_meant_for` (Exec compares own process number and birth) is true;
  names differ (`egrep` against `grep`),
  count is 1;
  the `grep` shadow runs,
  writes count 2 with tool `grep`,
  and replaces itself with the real `grep`.
  Spawn start (`egrep --version`):
  the script is the child,
  `exec grep` keeps the child's number,
  and the marker names the parent (Spawn compares the parent),
  so the same decision is made.
- The older-release direction:
  an older shadow (any of the four crates,
  alpha.2 or before) that this release's shadow starts reads the new marker with `splitn(4, ' ')`,
  takes the two new keyed fields as part of the starter's identity text,
  finds the marker meant for it,
  and stops,
  as before.
  The line it prints names the starter with ` hop=1 tool=egrep` glued to the version;
  that is cosmetic.
  A marker without the fields reaches this release as `NoToolName` and stops,
  as the older release intended
  (`a_marker_from_an_older_release_with_no_tool_name_stops_the_shadow`).
- A marker a person's environment already carries is ignored unless its process number and its birth identity match
  the current process (Exec) or its parent (Spawn);
  `mark_start` reads an inherited count only through the same `arrival_at_this_process()`,
  so a stale or foreign marker adds no count (but see L4:
  no test holds that).
  A forged count cannot overflow:
  a count at or above 8 stops before `hops_in + 1` is reached.
- The eight-start ring ends:
  `a_ring_of_scripts_that_hands_the_search_to_another_name_ends_at_the_hop_limit`
  builds an `egrep`/`fgrep` ring of `exec` scripts and asserts exit 2,
  one line,
  "changed names".
  Without the count that test never ends,
  so it is red against the old rule.
- The four crates carry byte-identical copies:
  git blob ids of `src/shadow_identity.rs`,
  `src/shadow_identity_tests.rs`,
  `tests/shadow_identity_copies.rs` and the six files under `src/shadow_identity/` are equal across `search-shadow`,
  `cargo-shadow`,
  `mpm-shadow` and `pnpm-shadow` at the newer tag.
- Answers the earlier read's finding 1 (issue 6769):
  `egrep needle a.txt` and `egrep --version` no longer stop;
  the script's stderr warning,
  stdout and exit status are the real script's own (by the test;
  not run on the release).

### 5. The copies check compares the whole shared folder (merge `f9c9ad9609`, issue 6784): the check is sound, its record is thin

- `tests/shadow_identity_copies.rs` enumerates this crate's `src/shadow_identity/` and each sibling's,
  names a file in one set only (both directions),
  compares the bytes of every file in both,
  and still compares the three listed files outside the folder.
  A tenth file in one crate alone fails the suites of the other three and its own.
  It panics rather than passes when a folder cannot be read or resolved.
  That is the right shape.
- The merge message says "the container check has a record of its run".
  The record is the body of commit `5f7953c339`:
  a run at `da86d88cee` that printed 31 PASS and 2 FAIL
  (`egrep --version`,
  `fgrep --version`) and then did not end;
  an earlier run at the same commit was ended by its own 3600-second limit.
  The record is honest.
  It is not evidence about the release (see L7),
  and its hang is a defect of the release (see M1).
- The earlier read's finding 14 had four counts:
  the nine-name list (answered),
  the exec-mode failed-start test (not in this release;
  it belongs to issue 6773),
  `a_flags_value_is_not_a_positional` asserting three flags (answered by the new tests),
  and the container check predating the marker (a record now exists,
  of a failing run;
  no run at the release).

## Findings

### M1 (medium): a shadowed tool runs under a process name that is a digit, so `pgrep`, `pkill` and `killall` by name find nothing

Not in the diff;
the same bytes ship in alpha.2 and alpha.3,
found because the fifth merge's record names it.
Not filed:
`gh issue list --search` for the process name,
`pgrep`,
`/proc/self` and `comm` finds no issue,
and the README does not say it.

Where it stands (`src/shadow_identity/vetted_program.rs:214-215` at the newer tag):

```rust monochromatic-lint-skip-rustdoc
Command::new(format!("/proc/self/fd/{}", self.file.as_raw_fd()));
command.arg0(&self.spelled);
```

A compiled program with no launcher record is started through the open descriptor.
The kernel names a process after the file name of what it executed,
and that name is the descriptor's number.
`argv[0]` is the spelled path,
so `ps -f` and `cat /proc/PID/cmdline` still show `rg`,
but `comm` does not.

The input and what then happens,
run with the installed alpha.2 shadow (this file is byte-identical in alpha.3),
in the scratch folder,
`rg needle` reading a FIFO so it stays alive:

- `comm` of the process:
  `4`.
- `exe`:
  `~/.local/share/monochromatic-dev/toolchain/bin/rg`.
- `cmdline`:
  `<the checkout>/.cache/toolchain-bin/rg needle`.
- `pgrep --exact rg`:
  no output,
  status 1.

So a person who starts a search through the shadow and then runs `pkill rg`,
`killall rg` or `pgrep -x rg` to stop it matches nothing (`pgrep` run;
`pkill` and `killall` match on the same name,
by reading,
not run);
`top`,
`htop` and a process list show `3` or `4` where `rg` should be.
The same fact is what makes the container check hang (the recorded run:
`pgrep --newest --exact grep` answers nothing,
so the check's `kill` has no target and `wait` never returns),
so `mise run //package/search-shadow/cli:test:container` cannot finish on this release.

What would mend it:
a design choice for the owner,
none tried here.
Either the start keeps a path whose last segment is the tool's name (the way a script is already started,
with the arrival marker covering the window between check and start),
or the limit is accepted and written down.
Either way the README should say what `comm` shows,
and the container check's two `pgrep --newest --exact` lines should match on the full command line.
Measured,
not from reading alone,
apart from `pkill` and `killall`.

#### What the round for this finding did, written on 2026-11-30

Mended,
and the finding above is right about what a person sees.
Its sentence for the cause is not:
the kernel does not name a process after the file name of what it executed,
it names it after the last segment of the path the start was given
(`kbasename(bprm->filename)` in `fs/exec.c`,
and `bprm->comm_from_dentry` for a start by a descriptor with an empty name).
That distinction is what the route below turns on,
and it is why a link of the tool's name,
which still opens the checked file,
is named the way the tool is.
Measured on both kernels named below,
and copied from the kernel's source in
`doc/troubleshooting/a-process-is-named-after-the-last-segment-of-the-path-its-start-was-given.md`.

The route built is the first one that reading suggests,
taking the whole route rather than a part of it:
the start is given a symbolic link whose own name is the tool's name
(`<folder>/<tool>`),
in a folder made for that one start,
pointing at `/proc/self/fd/<n>`.
The kernel names a process after the last segment of the path as written
(`kbasename(bprm->filename)`,
`fs/exec.c`),
so the name is the tool's on every kernel,
and it follows the link to the descriptor,
so the file that runs is still the file that was checked.
Measured with a probe that opens a program,
removes its name and puts another program there:
the descriptor route and the link route both ran the checked file,
while the tool's own path ran the impostor.
Measured on `7.3.6-3-cachyos` and on `6.12.100+deb13-cloud-amd64`
(`doc/start-names/start-routes-on-7.3.6-3-cachyos.txt`,
`doc/start-names/start-routes-on-6.12.100-deb13-cloud-amd64.txt`).

`argv[0]` is the name the caller used rather than the real tool's path,
which is the second half of the same two lines
(`command.arg0(&self.spelled)`),
so the tool's own messages name the program the way a person typed it.

What it gives up,
stated so a reader can weigh it:
the link is a name in a folder this account owns (mode `0700`),
so a process running as the same account could replace the link in the instant between its creation and the start.
The descriptor path could not be changed by anyone,
and that is the one way the route is weaker than the release before it.
The folder of a start that replaces the process cannot be removed by that process,
so the next start removes a folder older than a minute,
and the cost of the whole machinery measured 1 % to 6 % of one start
(rounds interleaved with a same-binary control;
`doc/start-names/start-cost-arms.txt`).

The README says what `comm` shows,
what a person sees on a machine that gives the start no folder of ours
(the descriptor start,
and the number as the name),
and how the process is found then,
by its command line.
The container check's two lines now look for the process by its command line
and print the name the kernel gave it,
so they work on a kernel that names the process after the link and on one that does not.

The controls are
`src/shadow_identity_tests.rs` `a_started_program_shows_the_tools_name_where_the_kernel_names_a_process`
and `tests/a_shadowed_start_names_the_process_and_runs_the_checked_file.rs`
`the_kernel_names_a_shadowed_start_after_the_tool`,
which read the process's name and its first argument out of `/proc`,
and `a_shadowed_grep_names_the_program_the_way_the_person_typed_it`,
which compares a shadowed `grep`'s message with a direct run's byte for byte.
Each was red with the release-before start
(the name read back was `3`,
and the message began with the real tool's path) and is green with this one.

### L1 (low): `--files` with a widening flag and readable standard input passes the wide-walk refusal and walks

Where (`src/policy.rs:511`,
and the clause list at `:517`):

```rust monochromatic-lint-skip-rustdoc
    if stdin.reads_input() {
        return None;
    }
```

`StdinKind::reads_input` is true for a pipe,
a file and a socket.
The gate assumes that with input and no path ripgrep reads the input and walks nothing.
That is false for `--files`,
which never reads input;
the pipe refusal above it already knows this
(`&& !walk.files_mode`).

Input and result,
with the installed alpha.2 shadow,
whose gate lines are the same (`.git` made in a scratch folder):

- `rg --hidden --files < /dev/null`:
  refused,
  status 2.
- `printf 'x\n' | rg --hidden --files`:
  prints every file in the folder,
  status 0.
- `rg --hidden --files < a.txt`:
  the same walk,
  status 0.

The README sentence ("no search path and no piped input") matches the code,
so this is not a README break;
it is a refusal that does not hold under the condition it was written for.
It is untouched by this release,
which moved the clause list beside it.
Mend:
`if stdin.reads_input() && !walk.files_mode`.

Mended on 2026-11-30T19:11:54-05:00 by commit `198ae03689` on this branch.
Unapproved and non-final.

The real tool was run first.
ripgrep 16.0.0 in a scratch repository root:
`rg --hidden --files < /dev/null` was refused
(a character device is no input at all)
while `printf 'x\n' | rg --hidden --files` and `rg --hidden --files < a.txt` each listed every hidden file and exited 0.
So the finding holds for the pipe and the file,
and its `/dev/null` line was already the refused case.
The shadow built from `main` passed the pipe and the file with status 0 and the same listing.
The shadow built from this branch refuses both with status 2,
and `rg --hidden --files .` still lists the bounded path.

The gate now reads `if stdin.reads_input() && !walk.files_mode`,
the mend this finding names.
A `--files` that a ripgrep configuration file turns on is read the same way:
a file holding `--files` and `--hidden` with no command-line word is refused too.

The controls are the new tests:
`policy_tests::refuses_a_wide_files_listing_beside_readable_standard_input`
and `shim::refuses_a_wide_files_listing_beside_readable_standard_input`.
The unit case refuses the pipe,
the file and the socket,
still runs `--files .` and `--files` alone,
and refuses a configuration file's `--files`.
The end-to-end case drives a real pipe and a real redirected file through the built binary.
With `&& !walk.files_mode` taken out,
both fail with `Pipe beside --files must not bound the listing` and with status 0 where 2 is expected.

The README's "no search path and no input it reads" sentence was updated with this change,
because the old "no piped input" wording no longer described the gate.

### L2 (low): `-f=-` is refused as a dropped pipe although ripgrep reads the patterns from it

ripgrep 16.0.0 accepts `=` after a short flag:
`printf 'alpha\n' | rg -f=- a.txt` prints `alpha needle` and exits 0 (run,
scratch folder).
Through `describe_walk` (read,
not run against the release):
the token `-f=-` is the letters `f`,
`=`,
`-`;
`f` is a value letter that is not last,
so `src/policy.rs:394` asks `cluster_value_is_stdin_marker`,
which answers only for exactly two letters after the dash (`policy.rs:228`:
`return letters.len() == position + 2 && letters[position + 1] == '-';`).
`stdin_marker_named` stays false,
`a.txt` is one path,
the pipe is a pipe,
and the run ends at the pipe refusal with status 2 and a message that says the pipe would be dropped.
The spellings the tests hold (`-f-`,
`-f -`,
`--file=-`) work;
`-f=-` is the one a person who writes `--file=-` by habit may type.
Mend:
also accept `letters[position + 1] == '=' && letters[position + 2] == '-'` with length `position + 3`.

Mended on 2026-11-30T19:11:54-05:00 by commit `198ae03689` on this branch.
Unapproved and non-final.

The real tool was run first.
ripgrep 16.0.0 in a scratch repository root:
`printf 'alpha\n' | rg -f=- a.txt`,
`-f-`,
`-f -`,
`--file=-` and `--file -` each printed `alpha needle` and exited 0.
`rg -f=patterns.txt a.txt` read that file too,
so ripgrep strips one `=` after a one-letter flag.
The finding's reading is therefore right.
The shadow built from `main` refused `-f=-` with status 2 and the dropped-pipe message.
The shadow built from this branch prints `alpha needle` and exits 0.

`cluster_value_is_stdin_marker` now accepts the rest of the cluster `-` and `=-`.
`-uf=-` is read the same way,
because the value letter need not be the first one.

The controls are the new tests:
`policy_tests::reads_the_patterns_from_a_pipe_named_with_an_equals_sign`
and `shim::runs_a_piped_search_that_names_the_patterns_file_with_an_equals_sign`.
The unit case lets `-f=-` and `-uf=-` through,
still refuses `-f=patterns.txt` because a named file is not the pipe,
and keeps the older spellings passing.
The end-to-end case drives `-f=-` and `-uf=-` through the built binary.
With the `=-` branch taken out of `cluster_value_is_stdin_marker`,
both fail,
the end-to-end case with the same dropped-pipe message this finding quotes.

### L3 (low): the README says the hop count ends a ring of programs that hand the search to one another; it ends only a ring of `exec` hand-offs

`README.md:226-227`:
"A chain that keeps changing names stops the same way once it has made eight shadow starts,
which is what ends a ring of programs that hand the search to one another."

`arrival_marker.rs:471-477` reads the inherited count through `arrival_at_this_process()`,
which is true only for the process the marker names (Exec) or its direct child (Spawn).
A wrapper that starts the next shadow as a child,
`egrep "$@"` without `exec`,
is another process:
the marker is not meant for it,
the count restarts at 1,
the same-name rule does not apply,
and the ring does not end.
That is the older rule's behaviour too (`README.md:230` says a script the real tool runs "is further down and passes"),
so nothing regressed;
but the sentence promises more than the mechanism holds.
By reading,
not run.
Mend:
say "a ring whose every hand-off is an `exec`",
or end such a ring another way.

What a round did about it,
2026-11-30T19:08:40-05:00.
Confirmed by run,
not by reading alone.
With two stand-in tools in one scratch folder of that round's own,
the real `egrep` script handing the search to this shadow's `fgrep` wrote `hop=2`
when its last line was `exec <shadow>/fgrep`,
and `hop=1`
when that line was `<shadow>/fgrep` without `exec`,
and a ring of `exec` hand-offs ended at the eighth start with status 2 and the "changed names" line.
So the sentence promised more than the mechanism holds.
Mended in `README.md`,
"Never starts a shadow",
the Arrival bullet:
the count now says it ends a ring whose every hand-off replaces the process with the next program,
and the sentences after it say what a child hand-off does instead,
with the two measured counts named beside the date.
Control:
a checker that round wrote runs both fixtures against the built tool and reads the sentence,
fails on the README as this read found it (two claims of L3) and passes on the one that round wrote;
its log is kept with that round's report.
This round added no test for a ring of child hand-offs:
a ring whose count restarts never ends,
and a test of it would spawn processes without a bound.
Unapproved and non-final.

### L4 (low): no test holds that a marker not meant for this process adds nothing to the count

`arrival_marker.rs:468-472` (`mark_start`) comments that a marker left for someone else "would limit an unrelated run",
and the code takes an inherited count only through `arrival_at_this_process()`.
No test sets a marker for another process with a high count and checks the count the next start writes
(`rg "hop=" tests src/shadow_identity_tests.rs` finds the stop tests and the ring test only).
A change that read the variable directly keeps every test green:
the ring test needs the inherited count,
and the foreign-marker test (`the_arrival_marker.rs:142`) checks only that the shadow runs.
The effect of that mutation would be a nested `find -exec rg` chain stopping at depth nine.
Mend:
one test that starts the shadow under `exec <other pid> <birth> … hop=7 tool=egrep` and has the real tool print
the marker it receives (expect `hop=1`).

What a round did about it,
2026-11-30T19:08:40-05:00.
Confirmed:
no test held it,
and the source holds the rule (`arrival_marker.rs`,
`mark_start`,
reads the inherited count through `arrival_at_this_process()`).
One test now does,
`tests/never_start_another_shadow/the_arrival_marker.rs`,
`a_marker_left_for_another_process_adds_nothing_to_the_count`:
the shadow is started with `MONOCHROMATIC_SHADOW_STARTED_BY` naming process 1 with birth identity 1
and `hop=7 tool=egrep`,
and the stand-in real tool prints the marker it was started with.
It passes on that code,
and the run with the same chain was also seen by hand:
the marker the start wrote read `hop=1 tool=grep`,
the same as a start with no marker at all.
Guard:
the same test fails when `mark_start` reads the variable directly instead of through `arrival_at_this_process()`:
it then reports `hop=8 tool=grep`,
the foreign count carried one below the limit.
The mutation was put in and taken out again in the same round,
and no commit holds it.
Unapproved and non-final.

### L5 (low): tests that pass without testing, and one malformed line

- `src/rg_flags_tests.rs:259-279` (`manual_or_skip`):
  when no real ripgrep is on `PATH`,
  or `rg --generate man` fails,
  the three manual tests print `skipping:` and return,
  so they pass.
  The vocabulary's only anchor is then absent,
  and a version of ripgrep that differs from 16.0.0 makes the same tests fail for a reason that is not a defect.
  The README names this ("holds it against the installed ripgrep's own `rg --generate man`") but not the skip.
- `src/real_binary_tests.rs:143,178` and `tests/a_candidate_the_caller_may_not_execute.rs:306`:
  the `011` and `411` controls return when the caller is root.
  A suite run as root (a container) is green with the new rule untested.
- `tests/shim.rs:642` is not formatted:
  `fn runs_a_piped_search_whose_flag_the_shadow_does_not_know() {    let (root, path_variable) = make_world();`.
- `tests/a_candidate_the_caller_may_not_execute.rs`,
  `ends_at_a_candidate_whose_interpreter_is_missing`:
  the assertion `!stdout.contains("REAL")` follows `stdout.is_empty()` and cannot fail alone.
Each is small;
  the first two are the ones worth a line in the test's own doc.

What a round did about it,
2026-11-30T19:08:40-05:00.
All four points confirmed by run.
- `manual_or_skip` is now `manual_or_fail` (`src/rg_flags_tests.rs`):
nothing on `PATH`,
a ripgrep that cannot be started and a `rg --generate man` that fails
all fail the test with one sentence naming the two repairs,
and the three manual tests read that text without an `if` to return through.
Control:
the suite as this read found it,
run with a `PATH` holding no `ripgrep`,
printed the line `skipping: no real ripgrep on PATH, so no manual to compare the flag lists with`
and passed all three tests;
the suite this round wrote,
in the same `PATH`,
fails all three with the sentence naming the install,
and passes them with the repository's ripgrep on `PATH`.
- The three root returns now `panic!` with a sentence that names the repair,
"run the suite as a user that is not root",
so a container's green run cannot report a rule nothing tested.
Control:
with `the_caller_is_root()` answering as root does (a planted guard,
taken out again in the same round),
the three tests fail with that sentence;
the suite as this read found it printed the line `skipped: root may execute a file with any execute bit, …`
and passed them.
- `tests/shim.rs:642` is one line again.
`rustfmt --check` on that file still reports two other places this read did not name,
at the `let output = run_rg_with_piped_stdin(` call and one assertion in the same test;
they are older than this release and no task of the package runs `rustfmt`,
so they were left alone.
- The assertion that could not fail alone is gone from `ends_at_a_candidate_whose_interpreter_is_missing`.
The `stdout.is_empty()` above it holds the same fact and fails on its own.
Unapproved and non-final.

### L6 (low): the README's paragraph on a candidate that will not start is right for a script and wrong for a missing ELF loader

`README.md:162-170`:
"which happens when its interpreter or its loader is gone,
the search ends with exit code 126 … `bash` ends at such a candidate too,
and `execvp`,
which `env` uses,
goes on only when the interpreter is missing …".
Run in the scratch folder,
with a copy of `/usr/bin/true` whose `PT_INTERP` string was changed to a path that does not exist:
`env PATH=d1:d2 tt` goes on to the next program and exits 0 (so `execvp` goes on for a missing loader too),
and `bash` stops with `cannot execute: required file not found` and status 127,
not 126.
For a script with a bad shebang the README holds:
`env` goes on,
`bash` stops with status 126.
For a corrupt ELF both stop with status 126 and `cannot execute binary file`,
as the README says.
Mend:
name the missing-loader case in that sentence.
The shadow's own status for both is 126 (`EXEC_FAILED_EXIT_CODE`),
by reading `shim.rs`.

What a round did about it,
2026-11-30T19:08:40-05:00.
Confirmed for the missing loader,
and wrong in one more case than the paragraph names.
Run with bash 5.3.20,
coreutils 9.12's `env`,
and a copy of `/usr/bin/true` whose `PT_INTERP` names a path that does not exist:
`env` runs the next program of that name and exits 0,
`bash` stops with `cannot execute: required file not found` and status 127,
and this shadow ends at the candidate with status 126 and its own line.
For a four-line script whose first line names a missing interpreter:
`env` runs the next program,
`bash` stops with 126,
and the shadow stops with 126.
So this read's sentence that `execvp` goes on only for a missing interpreter is refuted,
by the same run that confirms the rest.
Mended in `README.md`,
"Which program runs":
the paragraph now says the shadow ends at the candidate with 126 for both,
that `bash` answers 126 for the interpreter and 127 for the loader,
and that `execvp` runs the next program in both cases,
with the versions and the two fixtures named beside the date.
The case this read got wrong is a corrupt ELF:
an ELF cut off at 120 bytes ends at status 127 with the line
`/bin/sh: /proc/self/fd/3: No such file or directory` from `/bin/sh`,
and not at 126 with the shadow's own line,
because the start is made through `/proc/self/fd/<n>`
and the loader's fallback to `/bin/sh` finds the descriptor closed.
So `shim.rs`'s 126 is not what a corrupt program gets,
and the "Exit codes" section's 127 line does not cover it either.
That is a defect of the start and not of this paragraph,
and this round left it to the round that owns the start:
it is reported with its transcript and not mended here.
The paragraph names only the two cases it holds for.
Unapproved and non-final.

### L7 (low): the release's evidence for the container check is a run of an earlier commit that failed and did not end

The fifth merge's message says the container check "has a record of its run".
The record (`5f7953c339`,
in a commit body,
not in a doc) is of `da86d88cee` (2026-11-30T13:39:55-05:00) and ends at 31 PASS,
2 FAIL and a hang.
The two failures are the arrival stop's,
which the fourth merge removes,
so a run at the release commit would no longer print them;
no run at `e36f056c84` or at any commit after the egrep merge is recorded.
The hang is M1 and is still there.
`mise.toml` `test:container` also still carries the two `pgrep --exact` snippets.
Also seen:
when this read ran,
on 2026-11-30,
the issues the five merges answer (6769,
6770,
6771,
6772,
6774, 6784) were all OPEN (`gh issue list --search 'search-shadow in:title' --state all`);
a reader of the tracker cannot tell the release answered them.

#### What the round for this finding did, written on 2026-11-30

The hang is mended and the finding about the record stands.

`mise run //package/search-shadow/cli:test:container` now runs to its end:
it prints `PASS` 46 times,
fails no check,
and its last line is `Finished in 7.60s`.
Its two lines that looked a process up by the kernel's own name
(`pgrep --newest --exact grep`,
`pgrep --newest --exact find`) look it up by its command line instead
(`pgrep --newest --full --exact "grep foo"`),
which is right on a kernel that names the process after the link the start was given
and on one that names it after the descriptor,
and each of them prints the name the kernel gave the process,
so the log says which kernel the check ran on.
The whole output of that run is kept as `doc/container-check-runs/run-of-2026-11-30T19-34-29-05-00.txt`.
A second run of the same check,
from the merge commit `1523a8880c`,
is kept as `doc/container-check-runs/run-of-2026-11-30T19-56-16-05-00.txt`;
it prints `PASS` 46 times,
fails no check,
and its last line is `Finished in 7.56s`.
A third run,
from `98eb709704`,
the last commit of the branch after the second merge of `origin/main`,
is kept as `doc/container-check-runs/run-of-2026-11-30T20-25-46-05-00.txt`,
with the same 46 `PASS` lines and its own `Finished in 18.76s`.
Beside the first run's output in that file are the two lines as 0.2.3-alpha.3 shipped them,
run in the same container image against a program started the way that release started one:
there `comm` was `3` and `pgrep --newest --exact grep` found 0 processes,
which is the hang,
while a start through a link named `grep` was found.
The runner was this workstation's kernel,
`7.3.6-3-cachyos`;
a container shares its host's kernel,
so a container run cannot show the older behaviour.

## Earlier findings this release does not answer

For the record,
from the earlier read's triage,
none of which the five merges touch:
5 and 11 (issues 6773,
6781:
a failed start's cause and wording),
7 (6775:
`PATH` as text),
8 (6776:
`README.md:464-465` still says "So the shadow caps its own output",
and nothing caps anything),
9 (6779:
`argv[0]` is the full path),
10 (6780:
`bfs` flags and `RIPGREP_CONFIG_PATH`),
12 (6782:
"of any version" for a release before 0.2.2's identity),
13 (6783:
a non-UTF-8 `link` directory).
Finding 8's README sentence is a statement of behaviour that is false at this release.

### Finding 7 (issue 6775): `PATH` is read as bytes, and an absent `PATH` says it is absent

Mended by a later round on the branch `fix/search-shadow-cli-a-path-variable-that-is-not-text-or-is-not-set-is-read-as-the-kernel-reads-it`,
in commit `dd158c801b` and the merge `42389eca9c`.
What follows is that round's own account,
written by the same vendor as the code and as this file,
so it is a third pass and no independent review.
Unapproved and non-final.

#### What `bash` and `env` do in the three shapes, measured

Run in a folder of the round's own,
with a `HOME` and a `PATH` of that folder,
`bash` 5.3.20 and `env` from coreutils 9.12,
glibc 2.44's `execvp`.
Each fixture holds a stand-in `grep` that prints its name and its arguments.

An entry that is not valid text stands first on `PATH`,
and the real tool stands in the entry behind it.
Both `bash` and `env` read the entry as bytes and run the tool in it.
The entry holding the tool has to live on a tmpfs mounted in the round's own private mount namespace,
because this machine's home file system refuses a name holding byte `0xFF` with `EILSEQ`:

```sh
bash -c 'PATH="<dir holding 0xFF>/bad-entry-\xFF:/usr/bin:/bin"; command -v grep; grep needle a.txt'
# <dir holding 0xFF>/bad-entry-\xFF/grep
# BADENTRY needle a.txt
# [status 0]
env PATH="<dir holding 0xFF>/bad-entry-\xFF:/usr/bin:/bin" grep needle a.txt
# BADENTRY needle a.txt
# [status 0]
```

An entry that is not valid text stands first on `PATH` and holds no tool,
and the tool stands behind it.
`bash` skips the entry and runs the tool.
`env`'s `execvp` does not:
it tries the entry,
and when the lookup of the name inside it answers `EILSEQ` it stops with that error and status 126 rather than trying the rest of the list.
`strace` shows the one `execve` and no second attempt.
On a file system whose lookup answers `ENOENT` for such a name,
`execvp` continues instead,
so this half is a fact about a file system and not about `PATH`;
the shell's answer is the one the shadow copies,
and skipped entries cost it nothing:

```sh
bash -c 'PATH="<no such dir>-0xFF:<tools>:/usr/bin:/bin"; command -v grep; grep needle a.txt'
# <tools>/grep
# REAL needle a.txt
# [status 0]
env PATH="<no such dir>-0xFF:<tools>:/usr/bin:/bin" grep needle a.txt
# env: 'grep': Invalid or incomplete multibyte or wide character
# [status 126]
```

No `PATH` in the environment at all.
`bash` and `env` both search the default path each was built with,
and one of them finds a tool the other does not:
`getconf PATH` answers `/bin:/usr/bin`,
and `bash` also holds `/usr/local/bin`,
where this host keeps `setMaxCpuTemp`:

```sh
env --unset=PATH bash -c 'command -v grep; command -v setMaxCpuTemp'
# /usr/bin/grep
# /usr/local/bin/setMaxCpuTemp
env --unset=PATH setMaxCpuTemp --help
# env: 'setMaxCpuTemp': No such file or directory
# [status 127]
env --unset=PATH bash -c 'no-such-command'; echo $?
# bash: line 1: no-such-command: command not found
# 127
```

An empty entry,
which both read as the folder they stand in:

```sh
bash -c 'cd <standing>; PATH=":<tools>:/usr/bin:/bin"; command -v grep; grep needle a.txt'
# ./grep
# STANDING needle a.txt
# [status 0]
```

#### What the lookup reads now

`src/shim.rs` and `src/cli.rs` read the variable with `env::var_os`,
which answers `None` only when the variable is absent,
so a value that is not valid UTF-8 is a value like any other.
`src/real_binary.rs`'s `find_in_path` takes it as `impl AsRef<OsStr>` and splits it with `env::split_paths`,
the platform's own reading of a path list,
so each entry keeps its bytes and a missing or unusable entry costs only itself.
`src/link.rs` takes the same shape,
so `search-shadow link` links from such a `PATH`.

The absent variable is now its own state,
and the two states print different lines.

A `PATH` that was read and holds no real tool,
which is the line this release prints:

```text
search-shadow: no real `grep` found on PATH (the shadow links themselves are skipped). Install `grep` or fix PATH.
status 127
```

No `PATH` at all:

```text
search-shadow: PATH is not set, so there is no list of folders to look for the real `grep` on (the shadow links themselves are skipped). The shadow keeps no default path of its own; set PATH and run the search again.
status 127
```

`search-shadow link DIR` with no `PATH` says the same on standard error,
prints `skipped, no real tool looked for: rg, grep, egrep, ...` on standard output,
and ends with status 0.

The shadow keeps no default path,
which is the one place it is older than `bash` and `env`:
both search one when the variable is absent,
and the shadow cannot know which program started it,
so it says the variable is missing instead of choosing a list for the person.
The cost is the search it declines,
and it is a state a shell reaches only by starting the shadow with an empty environment on purpose,
since a shell with no `PATH` finds the shadow only through its own default path.

#### An empty entry

A shell and `execvp` read an empty entry as the folder the search stands in,
and the shadow keeps its older rule of skipping it.
The reason stands at the rule now:
the folder a search is pointed at would otherwise choose the program that runs the search,
so a plain file named `grep` in the folder being searched would become the tool.
The cost is one shape:
a tool reachable only through the empty entry,
where the search stands in a folder holding the real tool and that tool is nowhere else on `PATH`.
The end-to-end test `an_empty_path_entry_is_skipped_and_the_tool_behind_it_runs` pins the rule,
and it fails the moment the entry is read as the folder.

#### The controls, red then green

`real_binary_tests::finds_the_tool_behind_an_entry_that_is_not_valid_text`.
On the code before the fix the test does not compile,
because the lookup takes only text.

```text
error[E0308]: mismatched types
   --> src/real_binary_tests.rs:364:36
    |                 ------------       ^^^^^^^^^^^^^^ expected `&str`, found `&OsString`
error: could not compile `monochromatic-search-shadow` (lib test) due to 1 previous error
```

`shim::runs_the_real_tool_after_a_path_entry_that_is_not_valid_text`,
before the fix:

```text
assertion `left == right` failed: the shadow's status differs from the real tool's:
search-shadow: no real `rg` found on PATH (the shadow links themselves are skipped). Install `rg` or fix PATH.
  left: Some(127)
 right: Some(0)
```

`shim::an_unset_path_says_the_variable_is_missing`,
before the fix:

```text
the line does not name the missing variable: search-shadow: no real `grep` found on PATH (the shadow links
themselves are skipped). Install `grep` or fix PATH.
```

`shim::the_link_subcommand_links_from_a_path_whose_first_entry_is_not_text`,
before the fix:

```text
read the link the run made: Os { code: 2, kind: NotFound, message: "No such file or directory" }
```

`shim::the_link_subcommand_says_path_is_not_set`,
before the fix:
`the run did not say PATH is missing:` with nothing after it.

`shim::an_empty_path_entry_is_skipped_and_the_tool_behind_it_runs` passes on both,
because it guards a rule this change keeps.
With that rule taken out,
so the entry is read as the folder,
it fails:
`the tool behind the empty entry did not run: STANDING needle a.txt`.

With `env::var` put back in place of `env::var_os` in both readers,
and nothing else changed,
two of the controls fail again:
`runs_the_real_tool_after_a_path_entry_that_is_not_valid_text` with `left: Some(127)`,
and `the_link_subcommand_links_from_a_path_whose_first_entry_is_not_text` with the missing link.
`an_unset_path_says_the_variable_is_missing` still passes,
because that reader distinguishes the absent variable either way.

All of them are green on the merged branch.
`mise run //package/search-shadow/cli:test` printed `167 tests run: 167 passed, 0 skipped` before the later merges of
`origin/main`,
and `174 tests run: 174 passed, 0 skipped` after them,
and `mise run //package/search-shadow/cli:lint:clippy` printed `Finished` with no warning.
Two merges of `origin/main` resolved conflicts in `src/cli.rs` and `tests/shim.rs` (issue 6783's directory bytes)
and left everything else of this section as it stands.

#### What the README says, and what this round left alone

`README.md` says the lookup "Runs the first program on `PATH` that this user may execute,
as a shell's own search does,",
that "The lookup walks `PATH` in order and answers the first regular file this user may execute.",
and that exit code `127` means "no real tool on PATH."
None of the three became false:
the lookup reads the list a shell reads,
and 127 still means no real tool was found.
No sentence there says what an absent `PATH` prints,
so one belongs there,
and this round left the README to the rounds that are changing it,
as the brief for this round asked.

#### What this round did not verify

- The unit test of the lookup could not be made red in behaviour,
  only in its type:
  the old signature takes `&str`,
  so a value holding `0xFF` cannot reach it at all.
  The behavioural red is the end-to-end test's.
- A directory whose name holds byte `0xFF` cannot be created under this machine's home (`ZFS` answers `EILSEQ`),
  so no test in the repository can stand the real tool inside an entry that is not valid text.
  The unit test and the end-to-end tests put the meaningless entry before the entries that hold the tools,
  and the case that holds its own tool was measured by a probe on a tmpfs in a private mount namespace,
  not by a test.
- `pkill`,
  `killall` and `pgrep` are untouched by this finding;
  M1's process name is unchanged.
- The default path a shell holds is not read by the shadow at all,
  so what `bash` finds there and the shadow does not is a documented difference and not a tested one.
- The container check (`mise run //package/search-shadow/cli:test:container`) was not run:
  it builds an image with `pacman`,
  needs a local `localhost/monochromatic/search-shadow-test` image and the network,
  and M1 says it hangs on this release for a reason this finding does not touch.

## What was not verified, and why

- The release binary was never run.
  Only the installed alpha.2 shadow and `/usr/bin/rg` were,
  as allowed,
  so every claim about alpha.3's own behaviour
  (egrep chains,
  the vocabulary's decisions,
  `link` and its repair message) is from reading
  and from the crate's test sources,
  not from a run,
  except where a line above says "run".
- No test or build was run,
  so whether the new tests are green,
  and whether the red cases the merge messages report are red,
  is not checked here;
  each test was read only for what it can and cannot fail.
- `euidaccess` for root,
  on a `noexec` mount,
  with an ACL,
  and on a file system that records no permission bits were not tried;
  the README's paragraphs on them rest on the system call's documented meaning.
- A `PATH` that holds two shadow folders of different releases,
  and an older `egrep` or `grep` shadow met by a newer one in the same chain,
  were reasoned (the older one stops,
  as before) and not run.
- The `mpm-shadow` launcher behind `.cache/toolchain-bin/rg` was not fixtured;
  whether an older `mpm-shadow` launcher copes with the new marker rests on the sibling shim code,
  which checks the marker only under the name `mpm`.
- The aarch64 archive and the release workflow were not examined beyond the asset list and the sums file name;
  `tool_directory/current` behaviour under a different install route (not `mpm-shadow`'s archive route) was not read.
- `pkill` and `killall` matching on `comm` is stated from how those tools work,
  not from running them
  (only `pgrep --exact` was).
- Whether a Claude Code Bash tool starts its commands with a pipe,
  a file or no standard input (decides how often L1 bites) was not measured.
- Files unchanged by the release and listed above as not read were not read.

## Issue 6780: the value options of `bfs` and a ripgrep configuration file (mended on 2026-11-30)

Written by the round that mended it,
not by the second-pass reader.
Unapproved and non-final.

### The `bfs` value options

The real tool was run first.
bfs 4.1.7 from the test image of this package,
in a scratch folder holding `deep/deeper/needle.txt`:
`bfs -S dfs deep`,
`bfs -Sdfs deep`,
`bfs -j2 deep`,
`bfs -f deep` (twice,
because `deep` is both the value and a start point),
`bfs -O2 deep` and `bfs -maxdepth 2 deep` each found the file.
`bfs -j 2 deep` and `bfs -O 2 deep` ended with `-j needs a value` and `-O needs a value`,
and `bfs -fdeep deep` was an unknown argument.
So `-j` and `-O` take their value glued,
and `-f` takes the next word only.
GNU find refuses `-O 2` the same way,
takes `-D tree` as a pair and rejects `-Dtree`.
`bfs -help` lists the leading flags as `-f PATH`,
`-D FLAG`,
`-S bfs|dfs|ids|eds`,
`-ON` and `-jN`.
The man page's roff writes `-O N` and `-j N` with a space,
so the help text is what tells the glued forms apart,
and the test holds the parser against it.

The issue's reproduction was run against the shadow built from `main`,
with the stand-in `bfs` the issue asks for.
In a folder that is not a repository,
`bfs -S dfs / -name x`,
`bfs -j 2 / -name x` and `bfs -f / -name x` all reached the stand-in and exited 0.
At a repository root they were refused,
and the message named `.` where the walk is `/`.
The shadow built from this branch refuses all three in both folders with status 2,
and the message names `/`.
`bfs -Sdfs /` and `bfs -j2 /` are refused as well,
because the same reading covers the glued spellings.
`bfs -maxdepth 2 / -name x` still runs.

`find_start_points` now reads three shapes of leading option:
the switches,
the flags whose value is the next word (`-D`,
`-S`,
`-f`),
and the flags whose value is glued (`-j`,
`-O`,
and `-Sdfs` as bfs accepts it).
`-f`'s value is kept as a start point of its own,
because bfs searches it.
The parser test,
`policy_find::tests::the_leading_flags_are_the_ones_bfs_help_names`,
compares all three lists with `bfs -help` in both directions and skips when no bfs is on PATH.
It ran here with bfs 4.1.7 on PATH and passed.
The controls are `policy_walk_tests::find_start_points_skips_a_leading_value_option_and_its_value`,
`policy_walk_tests::refuses_a_bfs_whose_value_option_sits_before_a_wide_start_point`
and `shim::refuses_a_wide_bfs_walk_whose_value_option_sits_before_the_start_point`.
With `-S` and `-f` taken out of the separate-value list and `-S` out of the either-way list,
all three fail,
and the end-to-end case receives status 0 where it expects 2.

### The ripgrep configuration file

The real tool was run first.
ripgrep 16.0.0 in a scratch repository root:
a file holding `--hidden` and `--no-ignore`,
one per line,
named by `RIPGREP_CONFIG_PATH`,
made `rg needle` list the hidden file and the ignored file.
`rg --no-config needle` listed neither,
an empty variable read nothing,
a `#` comment and blank lines were ignored,
and two flags on one line were an unrecognized flag.
A missing,
unreadable or directory path made ripgrep warn (`failed to read the file specified in RIPGREP_CONFIG_PATH`) and search without it,
so nothing in that file can widen the walk.
A file with a 0xff byte made ripgrep stop with `pattern given is not valid UTF-8`.
A FIFO was read to end of file and its flags applied.

What the shadow can know before ripgrep reads the file:
whether `RIPGREP_CONFIG_PATH` is set and non-empty,
whether `--no-config` stands on the command line before `--`,
and the bytes of a regular file it may open.
What it cannot know:
the content of anything that is not a regular file (a FIFO or a device would lose the bytes ripgrep needs if the shadow read it),
and a regular file that changes after the shadow's read.
`src/rg_config.rs` reads the regular file and parses it with the manual's two rules.
`rg_refusal_with_ripgrep_config` puts its words in front of the command line and describes the walk over both,
which is the order ripgrep uses.
When the shadow cannot read the file,
it declines and lets ripgrep decide,
as it does for a flag word it cannot place.

The README now says what the reading covers and leaves open,
including the two cases above.
The issue allowed either closing the case or writing it down as a limit;
the regular-file case is closed and the rest is written down.

The shadow built from `main` passed `RIPGREP_CONFIG_PATH=$PWD/rgrc rg needle` and the real ripgrep walked the repository (status 0).
The shadow built from this branch refuses it with status 2 and names the file in the message,
while `rg --no-config` and a command line that turns the file's widening off again still run.

Reading the file correctly needed ripgrep's last-flag-wins reading for the parts of a wide walk,
so the walk reader now keeps the hidden switch and one switch per ignore source.
`--no-hidden`,
`--ignore` and `--ignore-*` narrow an earlier widening flag,
and `-u` is counted as the manual describes it.
That also mends a defect `main` had without any file involved:
the shadow refused `rg --hidden --no-hidden needle`,
`rg -u --ignore needle` and `rg --no-ignore-vcs --ignore-vcs needle`,
all of which ripgrep runs bounded (measured).
The control is `policy_tests::a_later_flag_that_turns_a_widening_off_narrows_the_walk`,
which passes now and fails when the hidden and ignore change functions are taken out.

The controls for the file itself are the new tests
`rg_config::tests::a_readable_file_is_split_into_the_words_ripgrep_prepends`,
`rg_config::tests::an_unset_variable_reads_no_file`,
`rg_config::tests::an_empty_variable_reads_no_file`,
`rg_config::tests::no_config_on_the_command_line_stops_the_read`,
`rg_config::tests::no_config_after_a_double_dash_does_not_stop_the_read`,
`rg_config::tests::a_missing_file_is_unknown`,
`rg_config::tests::a_directory_is_unknown`,
`rg_config::tests::a_file_that_is_not_utf8_is_unknown`,
`policy_tests::reads_a_ripgrep_configuration_files_words_before_the_command_line`
and `shim::refuses_a_wide_walk_that_a_ripgrep_configuration_file_adds`.
With the file's words taken out of the decision in `rg_refusal_with_ripgrep_config`,
the last two fail,
and the end-to-end case receives status 0 where it expects 2.

The commit that mends this issue is `198ae03689`.
It carries no `Closes #6780` line,
because this round's rules forbid a `Closes` line in a commit;
the issue's own reproduction was run and is mended,
so the owner may close it.

### Every ordered pair of the widening flags (measured on 2026-12-01)

Written by the round that measured it,
not by the second-pass reader.
Unapproved and non-final.

What the last-flag-wins reading rested on until now:
a set of combinations run by hand,
plus the manual's "This flag can be disabled with ..." sentence for each source.
It is now measured on every flag of ripgrep's own help that turns an ignore source or hidden files on or off,
for each such flag alone and for every ordered pair of two of them,
in both orders.

The flags,
taken from `rg --help` of ripgrep 16.0.0 and never from memory:

- `-., --hidden` and `--no-hidden`;
- `--no-ignore` / `--ignore`;
- `--no-ignore-dot` / `--ignore-dot`,
  `--no-ignore-exclude` / `--ignore-exclude`,
  `--no-ignore-files` / `--ignore-files`,
  `--no-ignore-global` / `--ignore-global`,
  `--no-ignore-parent` / `--ignore-parent`,
  `--no-ignore-vcs` / `--ignore-vcs`;
- `-u`,
  `-uu`,
  `-uuu` and `--unrestricted`;
- `--no-config`.

`--ignore-file` is not in that list:
it names the rule file of a source rather than turning the source on or off,
so the measurement names one in its first arm and leaves it out in its second.

What was measured:
ripgrep 16.0.0 at commit `669cb4c755db20b26c3af3d923c042ae224c7496`,
by `tests/widening_flag_pairs/measure_the_widening_flag_pairs.ts`,
into `tests/widening_flag_pairs/table.json`
(631 rows and 6 refused rows,
the version and the revision in the table's header).
One row is one `rg --files` run over a fixture that hides one file per place ripgrep reads rules from
and one hidden file,
so the names a run printed say which parts of the walk were not respected.
484 rows name the rule file of the `files` source,
106 rows are the flag alone and the pairs that mention one of its two flags without naming it,
and 41 rows were measured with a configuration file holding `--hidden`,
`--no-ignore-dot` and `--no-ignore-vcs` in front of the command line.
The 6 refused rows are `-u` repeated past three times,
which ripgrep rejects before walking anything.

`src/widening_flag_pair_tests.rs` reads the table at compile time,
compares the parts the reader names with the marks the real tool printed,
row by row,
and fails when the installed ripgrep is not the version the table was measured on,
saying the command that measures it again.

Two differences the table found,
both mended here:

- `--no-ignore-files` and `--ignore-files` widened and narrowed a walk that named no rule file for them,
  so `rg --no-ignore-files needle` at a repository root was refused although ripgrep walks what `rg needle` walks.
  Measured:
  with the rule file left out,
  neither flag changes any part of the walk.
  The reader now counts that source only when an `--ignore-file` word names a rule for it
  (ripgrep 16.0.0,
  `hiargs.rs`:
  `if !no_ignore_files { for path in ignore_file { builder.add_ignore(path) } }`).
- The reader gave each ignore source one switch,
  and ripgrep reads three of the parts of the walk through two switches:
  `--no-ignore-vcs` also stops a repository's `.git/info/exclude` and git's global ignore file,
  and a parent directory's `.ignore` rules need `.ignore` files read as well.
  `WalkDescription` now carries `widened_parts`,
  and `widened` is derived from it,
  so a reader of the answer sees the same parts the walk actually loses.

Guard,
measured by putting each wrong reading back and running the suite:

- with the narrowing words taken out of `rg_flags.rs`,
  which is the "any widening word widens" rule this tool had before `9ce5f17374`,
  30 rows of the table fail;
- with each part taken as its raw switch in `widened_parts_of`,
  88 rows fail;
- with the `--ignore-file` condition taken out,
  42 rows fail.

Each mutation was put in and taken out in the same round;
no commit holds one.

What the table cannot show:
the `files` part of a row that names no rule file at all.
That arm's marked file is listed there whether or not a flag turns the source off,
so the arm is compared over the other six parts,
and its rows are held as "the flag changes nothing" plus the source line above.
The readings behind those three sentences are in
`doc/troubleshooting/ripgrep-ignore-switches-are-not-one-per-source.md`.

The commit that measures and holds this is `1c96f2f810`;
the tasks that ran,
and the suite and test names their output printed,
are in that round's report.
