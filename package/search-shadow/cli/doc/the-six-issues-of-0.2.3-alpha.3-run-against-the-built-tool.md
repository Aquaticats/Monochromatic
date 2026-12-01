# The six issues the 0.2.3-alpha.3 release answers, each run against the built tool

Unapproved and non-final.
Written on 2026-11-30T19:17:26-05:00 (`date --iso-8601=seconds`) by a round
that ran each issue's own reproduction against a release build of this crate at `main`,
in a scratch folder of its own with a `HOME` and a `PATH` of its own.
Each entry says what was run,
what the built tool did,
and whether the issue is answered whole,
in part or not.
Nothing here is a comment on an issue:
the round posted none and closed none by hand.

## What the runs had in common

- The shadow was built with `mise run //package/search-shadow/cli:build` from the commit this file landed beside,
  and linked with `search-shadow link` into a folder of the fixture's own,
  so a link names `install/current/search-shadow` (what "What a link names" in the package README describes).
- The real tools were the machine's own:
  `/usr/bin/rg` (ripgrep 16.0.0,
  rev 669cb4c755),
  `/usr/bin/grep` (GNU grep 3.12-modified),
  `/usr/bin/egrep` and `/usr/bin/fgrep` (the four-line scripts the installed GNU grep package ships),
  and `/usr/bin/find`.
- The released `0.2.2` program in 6782 is the archive `monochromatic-search-shadow-0.2.2-x86_64-unknown-linux-gnu.tar.gz`
  from its GitHub release,
  whose `sha256` matches the release's own sums file:
  `readelf --string-dump=.monochromatic_shadow_identity` on it answers that the section does not exist,
  and the tags `monochromatic-search-shadow-v0.2.0`,
  `v0.2.1` and `v0.2.2` each hold no `src/shadow_identity.rs`,
  where `v0.2.3-alpha.1` holds the three identity files of that release.
- The two `2`s in 6770's and 6771's paragraphs are the policy's refusal status,
  and a `0` is the real tool's own answer printed through the shadow.

## 6769: `egrep` and `fgrep` end at the arrival stop

Reproduction:
in a folder holding `a.txt` (the line `needle here`),
with the shadow's links first on `PATH` and `/usr/bin` behind them,
`egrep needle a.txt`,
`fgrep needle a.txt` and `egrep --version`.

What the built tool did:
`egrep needle a.txt` printed the script's own warning
(`egrep: warning: egrep is obsolescent; using grep -E`),
then `needle here`,
and exited 0;
`fgrep needle a.txt` did the same with `-F`;
`egrep --version` printed the script's warning,
GNU grep's version text and exactly one `search-shadow 0.2.3-alpha.3, shadowing egrep at /usr/bin/egrep` line,
and exited 0.
A direct `/usr/bin/egrep needle a.txt` printed the same warning and the same match.
The release's own tests hold the two facts the issue asked for
(`gnu_egrep_and_fgrep_run_their_search_through_the_shadowed_grep`,
`an_egrep_version_request_adds_one_line_beside_the_real_tools_output`),
and the loop the marker exists for is still ended by
`a_script_that_starts_the_other_shadow_stops_on_arrival_with_one_line_and_a_non_zero_status`.

Answered whole.

## 6770: `rg -f - PATH` and `rg --in - PATTERN` with a pipe

Reproduction:
with `a.txt` holding `needle here`,
each of these with a pipe:
`printf 'needle\n' | rg -f - a.txt`,
`rg --file=- a.txt`,
`rg --file - a.txt`,
`rg -f- a.txt`,
`printf 'a.txt\n' | rg --in - needle`,
`rg --in0 - needle`,
and `rg --in=- needle` beside them;
then the refusal that must still fire,
`printf 'other\n' | rg needle a.txt`.

What the built tool did:
every spelling that hands the pipe to ripgrep printed `needle here` and exited 0,
`--in=-` included;
`printf 'other\n' | rg needle a.txt` printed the refusal naming the command,
the ignored pipe and the four flags that read it,
and exited 2.
The refusal message and the README's paragraph name the same four flags.

Answered whole.

## 6771: value flags missing from the flag lists

Reproduction:
with a pipe,
`rg --max-bytes 10000 needle`,
`rg -G '*.txt' needle`,
`rg --glob-not '*.txt' needle` and `rg --hostname-bin /usr/bin/hostname needle`;
then at a repository root,
`rg --hidden needle` and `rg --hidden --max-bytes 100000 needle`.

What the built tool did:
each piped search printed `needle here` and exited 0,
where the release before refused them;
`rg --hidden needle` was refused with status 2 naming the directory and the escape variable,
and `rg --hidden --max-bytes 100000 needle` was refused the same way,
where it used to walk the whole repository.
The flag lists are held against ripgrep's manual by `ripgreps_manual_and_the_known_long_flags_name_the_same_flags`,
`ripgreps_manual_and_the_value_list_agree_on_which_long_flags_take_a_value` and
`ripgreps_manual_and_the_letter_lists_agree_on_every_one_letter_flag`,
which now fail rather than pass when no real ripgrep is on `PATH`
(the read's L5,
mended beside this file's commit).

Answered whole.

## 6772: `link` writes the versioned install path

Reproduction:
two version folders in one fixture,
`0.2.3-alpha.1` holding the built program and `0.2.3-alpha.2` holding a copy,
with `current` naming `0.2.3-alpha.1`;
a link folder written by that release (`rg -> <version folder>/search-shadow`) and one written by this release
(`rg -> current/search-shadow`);
then `current` repointed at `0.2.3-alpha.2` and the `0.2.3-alpha.1` folder removed.

What the built tool did:
the link this release wrote still resolved and ran the shadow
(`rg --version` added its line,
and `rg --hidden needle` at a repository root exited 2);
the link the older release wrote dangled,
so `rg needle a.txt` printed the match with no shadow line and `rg --hidden needle` walked the repository and exited 0,
which is the silent unshadowed search the issue measured.
`search-shadow link` run in that folder then printed
`repaired <link>: the program it named (<old>) is gone, so a search through it ran the next tool on PATH; it now names <new>`
and the folder's `rg` resolved through the shadow again.

Answered in part.
The part left,
in words that could be pasted on the issue:
"A folder whose links were written by an older release keeps dangling after an upgrade until someone runs
`search-shadow link` in it,
and a search there runs the bare tool with none of the refusals and says nothing;
this release's links survive the upgrade and `link` repairs a dangling one and names the path it used to name,
but nothing notices the dangling links by itself,
so the 'or a message that says the links are stale' half of this issue is not answered,
and whether that belongs to this crate or to the toolchain manager's install step is still the owner's decision."

## 6774: a program with an execute bit the caller cannot use

Reproduction:
a `grep` of mode `011` in the first folder of a `PATH` and a good `grep` behind it,
then `grep needle a.txt` through the shadow,
`bash -c 'grep needle a.txt'` and `env grep needle a.txt`.

What the built tool did:
the shadow printed the good program's line and exited 0,
as `bash` and `env` did with the same `PATH`;
the mode-011 program was never started.
The candidate whose interpreter or loader is gone is the other decision the issue asks to be stated:
the shadow ends at that candidate with 126 and its own line and does not try the program behind it,
which the README states and `ends_at_a_candidate_whose_interpreter_is_missing` holds.

Answered whole.

## 6782: the README says a shadow of any version is skipped

Reproduction:
the released `0.2.2` program under the name `rg`,
ahead of this release's link folder and behind it,
then `rg needle a.txt`;
and `readelf --string-dump=.monochromatic_shadow_identity` on the program.

What the built tool did:
`readelf` reports the section does not exist;
`rg needle a.txt` ended with status 2 and one line
`monochromatic-search-shadow 0.2.3-alpha.3: stopped at once, before doing anything, because it was started by
monochromatic-search-shadow 0.2.3-alpha.3 (process <pid>) as the real `rg`; a shadow never starts a shadow, …`
in both orders,
where the `0.2.2` program alone printed the match.
A lone `rg --version` in the same `PATH` is worse and was measured too:
the two programs start each other as children until the system refuses another process
(`Resource temporarily unavailable`,
status 126),
because the `0.2.2` release writes no arrival marker,
so the count of starts never reaches the shadow it starts.

Answered whole,
by the README.
The three sentences the issue asks for are there now:
the lookup's bullet says which releases carry the identity text and what a copy older than `0.2.3-alpha.1` does
instead,
the "What it does" bullet no longer says "of any version",
and the `link` section's two claims were checked against the same fact by run:
`link` counts a 0.2.2 program as a real tool (it links it),
takes over a link whose spelled target is `.../search-shadow` (the shape an older release writes,
whether the target stands or has gone),
and leaves a link to another program alone.
A lone `--version` or `--help` beside a pre-identity copy is not ended by anything this crate counts,
and that is reported as a finding of its own rather than answered here.

## 6784: the copies check, a failed start in exec mode, and the container check

Reproduction:
a tenth file planted in this crate's `src/shadow_identity/` and the copies test run;
then the file removed and the test run again;
`rg "could not start|126"` over the crate's tests,
with `tests/announce.rs:398-411` read
as the only end-to-end test of a failed start;
and this file's "What this file does not say" for the container check.

What the built tool did:
with the tenth file in place,
`every_shadow_crate_carries_the_same_files_in_the_identity_folder` failed with
`a_tenth_part_planted_for_one_run.rs is in <this crate>/src/shadow_identity and not in <cargo-shadow>/src/shadow_identity: copy it there, byte for byte`
and the same for `mpm-shadow`;
with the file removed it passed.
The two tests the issue found missing are now there:
`a_candidate_the_caller_may_not_execute.rs` holds the refused-start line in the mode a search runs in,
`ends_at_a_candidate_whose_loader_is_missing`,
which reads the shadow's status 126,
its empty standard output and the stderr line naming the program it was refused on,
and `ends_at_a_candidate_whose_interpreter_is_missing` holds the other cause beside it.

Answered whole,
for the three defects this issue names.
Its first two are held by the runs above:
the copies check enumerates the folder in both directions,
and a failed start in the mode a search runs in has its refused-start line held by a test.
Its third defect had two parts,
both mended before this round:
`test:container` no longer fails on `egrep` and `fgrep`,
and its last recorded result is newer than the arrival marker of 2026-11-07.
That record is the body of `5f7953c339`,
a run at `da86d88cee` on 2026-11-30T13:39:55-05:00.
What is still not held is not this issue's:
the check cannot finish on this release at all,
because its two `pgrep --newest --exact` lines match on a process name no release from 0.2.3-alpha.1 sets,
and the record it has is a failing run of a commit before the release.
Both belong to the read of this release,
as its medium finding M1 and its L7 finding,
and neither carries an issue number yet.

## What this file does not say

- It says nothing about a machine other than the one the runs used,
  and nothing about a `PATH` that holds two shadow folders of different releases beyond 6782's case.
- The container check was not run:
  it builds a `podman` image with `pacman` and would hang on the `pgrep` lines above,
  which is the medium finding of the read of this release and not this round's work.
- Nothing was installed,
  upgraded or linked on the workstation:
  the fixture's links were made in the round's own scratch folder.
